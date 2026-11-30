//! The stylized facts the model is checked against (docs/model.md, section
//! 15), as data: each fact names its variants (paired runs on the same seeds)
//! and its checks. Callers run the simulations however they like (the tests
//! sequentially, the command-line runner in parallel) and hand the histories
//! to [`Fact::evaluate`].
//!
//! Each check has two readings: `passed` judges the effect on the seed means
//! alone, as the regression tests do; `verdict` judges the 95% t-interval of
//! the per-seed effect against the same bounds, as scenario verdicts judge
//! their margins: pass when the interval lies inside, fail when it lies
//! wholly outside, undecided otherwise.

use serde::Serialize;

use crate::config::{
    Config, Deactivation, FEED_EXPERIMENT_SHARE, FeedExperiment, FeedExperimentKind,
    NotificationsOff, RunSettings,
};
use crate::error::ConfigError;
use crate::metrics::{DailyMetrics, MetricId, nan_mean};
use crate::scenarios::Verdict;
use crate::simulation::{Simulation, summary_days};
use crate::stats::MeanInterval;

/// One arm of a fact's paired comparison.
#[derive(Clone, Copy, Debug)]
pub struct Variant {
    /// Short label.
    pub label: &'static str,
    pub(crate) apply: fn(&mut Config),
}

/// What a check measures in one run.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Measure {
    /// Mean of a metric over a share of the run, `[from, to)` as fractions.
    Window(MetricId, f32, f32),
    /// Mean over the last fifth of the run minus mean over the first fifth.
    Rise(MetricId),
    /// Mean over days `[from, to)`, clipped to the run.
    Days(MetricId, u32, u32),
    /// The value on the run's last day.
    Last(MetricId),
    /// The value on the run's last day in units of another metric's value
    /// there: the first over the second, for a quantity whose standard
    /// deviation the run holds as a metric of its own (V1's time in the
    /// field's unit, lab #62). A paired real run and its placebo share that
    /// standard deviation, so the difference of the two is the change in
    /// standard deviations.
    LastOver(MetricId, MetricId),
    /// Mean over the run's summary window: the last days that a run with
    /// the default `summary_window` averages in its summary
    /// (`Simulation::summary_days`), so it equals the summary's value.
    Summary(MetricId),
    /// Mean over the run's last days, clipped to the run.
    LastDays(MetricId, u32),
    /// A ratio pooled over the run's summary window: the sum of `num` over
    /// the window's days divided by the sum of `den`, and, with `over`, that
    /// divided by the pooled ratio of its two metrics. It weighs each day by
    /// its counts, where the mean of daily ratios weighs every day alike and
    /// is biased upward when the denominator varies (Jensen's inequality).
    /// The metrics are daily counts; days without a value are skipped.
    Pooled {
        num: MetricId,
        den: MetricId,
        over: Option<(MetricId, MetricId)>,
    },
}

impl Measure {
    /// The measurement in one run's daily history.
    pub(crate) fn of(self, history: &[DailyMetrics]) -> f32 {
        let n = history.len();
        let mean = |id: MetricId, from: usize, to: usize| {
            let to = to.clamp(1, n.max(1));
            let from = from.min(to - 1);
            nan_mean(history[from..to].iter().map(|d| d.get(id)))
        };
        match self {
            Self::Window(id, from, to) => mean(
                id,
                (from * n as f32) as usize,
                (to * n as f32).ceil() as usize,
            ),
            Self::Rise(id) => {
                let fifth = (n / 5).max(1);
                mean(id, n - fifth, n) - mean(id, 0, fifth)
            }
            Self::Days(id, from, to) => mean(id, from as usize, to as usize),
            Self::Last(id) => history.last().map_or(f32::NAN, |d| d.get(id)),
            Self::LastOver(id, scale) => history
                .last()
                .map_or(f32::NAN, |d| d.get(id) / d.get(scale)),
            Self::Summary(id) => {
                let window = summary_days(n, RunSettings::default().summary_window);
                mean(id, n.saturating_sub(window), n)
            }
            Self::LastDays(id, days) => mean(id, n.saturating_sub(days as usize), n),
            Self::Pooled { num, den, over } => {
                let window = summary_days(n, RunSettings::default().summary_window);
                let days = &history[n.saturating_sub(window)..];
                let sum = |id: MetricId| -> f64 {
                    days.iter()
                        .map(|d| f64::from(d.get(id)))
                        .filter(|v| !v.is_nan())
                        .sum()
                };
                let pooled = |a: MetricId, b: MetricId| {
                    let den = sum(b);
                    if den > 0.0 { sum(a) / den } else { f64::NAN }
                };
                let ratio = pooled(num, den);
                let value = match over {
                    Some((a, b)) => ratio / pooled(a, b),
                    None => ratio,
                };
                value as f32
            }
        }
    }
}

/// The effect a band check measures from the per-seed measurements.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Effect {
    /// Paired mean of `a - b`.
    Difference { a: usize, b: usize },
    /// Mean of variant `a`.
    Mean { a: usize },
    /// Mean of `a` divided by mean of `b`.
    Ratio { a: usize, b: usize },
    /// Relative difference of the means, `(mean a - mean b) / mean b`.
    Relative { a: usize, b: usize },
    /// An elasticity: the relative difference of the means over the relative
    /// change of the lever from `b` to `a`, `change`.
    Elasticity { a: usize, b: usize, change: f32 },
}

/// How a check judges the per-seed measurements of two variants.
#[derive(Clone, Copy, Debug)]
#[allow(dead_code)] // Not every kind of judge is in use at every calibration.
pub(crate) enum Judge {
    /// Paired mean of `a - b` above the margin.
    Exceeds { a: usize, b: usize, margin: f32 },
    /// Mean of variant `a` above the margin.
    Above { a: usize, margin: f32 },
    /// Mean of `a` divided by mean of `b` below the ratio.
    RatioBelow { a: usize, b: usize, ratio: f32 },
    /// Absolute relative difference of the means of `a` and `b` below the tolerance.
    Close { a: usize, b: usize, tolerance: f32 },
    /// The effect strictly between a lower and an upper bound.
    Band { effect: Effect, low: f32, high: f32 },
}

/// One check of a fact.
#[derive(Clone, Copy, Debug)]
pub struct Check {
    /// What the check claims.
    pub label: &'static str,
    pub(crate) measure: Measure,
    pub(crate) judge: Judge,
    /// Whether the model is known to fail this check (docs/model.md, section
    /// 16): it is judged and reported like any other, but the tests do not
    /// require it to hold.
    pub known_limit: bool,
    /// Whether the check is reported beside the required ones without being
    /// one of them (lab #62): it is judged and shown like any other, but it
    /// is not required to hold and does not count among the required checks.
    /// It is no known limit either: nothing says the model must fail it. A
    /// row added post hoc beside a registered check is one (V1's time in the
    /// field's unit); inside the crate, `Check::as_reported_only` sets it.
    pub reported_only: bool,
    /// The value that separates the effect's two directions, or `None` for
    /// the effect's natural neutral: 0 for a difference, a mean, a relative
    /// difference or an elasticity, 1 for a ratio. A mean of a ratio or a
    /// share (V6, V7, V8) sets it explicitly
    /// ([`Check::with_neutral`]); [`CheckDetail::direction`] is measured
    /// from it.
    pub(crate) neutral: Option<f32>,
    /// For an effect in standard deviations, the metric that holds the
    /// standard deviation it divides by, read on the run's last day
    /// ([`Check::with_scale`]); `None` for every other effect.
    pub(crate) scale: Option<MetricId>,
}

impl Check {
    /// Whether the check has to hold: it is neither a known limit nor
    /// reported only. A fact holds when its required checks do
    /// ([`Fact::holds`]), and the runners count these.
    pub const fn required(&self) -> bool {
        !self.known_limit && !self.reported_only
    }

    /// The same check reported and not required ([`Check::reported_only`]).
    pub(crate) const fn as_reported_only(self) -> Self {
        Self {
            reported_only: true,
            ..self
        }
    }

    /// The same check as a known limit ([`Check::known_limit`]).
    pub(crate) const fn as_known_limit(self) -> Self {
        Self {
            known_limit: true,
            ..self
        }
    }

    /// The same check with the metric of the standard deviation its effect
    /// is scaled by, reported as [`CheckResult::scale`].
    pub(crate) const fn with_scale(self, scale: MetricId) -> Self {
        Self {
            scale: Some(scale),
            ..self
        }
    }

    /// The same check with an explicit neutral value
    /// ([`CheckDetail::direction`] is measured from it).
    pub(crate) const fn with_neutral(self, neutral: f32) -> Self {
        Self {
            neutral: Some(neutral),
            ..self
        }
    }
}

/// The verdict on one check.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CheckResult {
    /// What the check claims.
    pub label: &'static str,
    /// The effect: a paired mean difference, a mean, a ratio or a relative
    /// difference, depending on the check.
    pub effect: f32,
    /// Standard deviation of the per-seed effect: of the paired differences,
    /// of the values, of the per-seed ratios `a / b` for a ratio, or of the
    /// per-seed relative differences `(a - b) / b` for a relative difference.
    pub spread: f32,
    /// The value the effect had to beat or stay under; for a band, its
    /// lower bound.
    pub threshold: f32,
    /// Where the effect had to lie.
    pub bound: Bound,
    /// The mean of the per-seed effect with its 95% t-interval: of the
    /// paired differences, of the values, of the per-seed ratios `a / b`, or
    /// of the per-seed relative differences `(a - b) / b` (signed, also for
    /// a check that bounds their absolute value). For a ratio or a relative
    /// difference its mean is the mean of the per-seed values, which need not
    /// equal `effect`, the ratio of the means.
    pub interval: MeanInterval,
    /// Whether the effect on the seed means lies within the bound.
    pub passed: bool,
    /// The verdict on [`CheckResult::interval`]: pass when the interval lies
    /// within the bound, fail when it lies wholly outside it, undecided when
    /// it straddles a bound (or with fewer than two seeds). A check that
    /// bounds an absolute relative difference below a tolerance judges the
    /// signed interval against minus to plus the tolerance.
    pub verdict: Verdict,
    /// Whether the model is known to fail this check ([`Check::known_limit`]).
    pub known_limit: bool,
    /// Whether the check is reported and not required
    /// ([`Check::reported_only`]); left out of JSON when it is not.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub reported_only: bool,
    /// For an effect in standard deviations, the standard deviation it was
    /// scaled by: the mean over the seeds of the participants' standard
    /// deviation at the experiment's start (for V1's time in the field's
    /// unit, of the treated's daily time in the week before it, lab #62),
    /// read in the effect's first arm (the paired arms share it, since they
    /// are identical until the experiment starts). `None` for every other
    /// effect; left out of JSON then.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scale: Option<f32>,
}

impl CheckResult {
    /// Whether the check has to hold ([`Check::required`]).
    pub const fn required(&self) -> bool {
        !self.known_limit && !self.reported_only
    }
}

/// A check's verdict with the per-seed effects behind it, for callers that
/// study effects across worlds (the runner's `robustness`).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CheckDetail {
    /// The verdict, exactly as [`Fact::evaluate`] gives it.
    pub result: CheckResult,
    /// The per-seed effects behind [`CheckResult::interval`], in seed order:
    /// paired differences, values, per-seed ratios or per-seed relative
    /// differences (signed, also for a check that bounds their absolute
    /// value).
    pub per_seed: Vec<f32>,
    /// The effect measured from the check's neutral value, whose sign is the
    /// direction of the effect: the effect minus the neutral
    /// (`Check::with_neutral`; by default the effect itself for a
    /// difference, a mean, a relative difference or an elasticity, and the
    /// ratio minus 1 for a ratio), and the signed relative difference of the
    /// means for a check that bounds its absolute value.
    pub direction: f32,
}

/// Where a check's effect has to lie.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub enum Bound {
    /// Above this value.
    Above(f32),
    /// Below this value.
    Below(f32),
    /// Strictly between a lower and an upper bound.
    Between(f32, f32),
}

impl Bound {
    /// A band end at least this large in magnitude is open: the headline
    /// claims and the direction-only checks use 1e9 for one.
    pub const OPEN_END: f32 = 1.0e8;

    /// The bound as short text: `> 0.0200`, `< 0.9000` or `0.5000 to 0.8000`;
    /// a band with an open end reads as the bound on its other end.
    pub fn text(self) -> String {
        match self {
            Self::Above(v) => format!("> {v:.4}"),
            Self::Below(v) => format!("< {v:.4}"),
            Self::Between(low, high) if low <= -Self::OPEN_END && high < Self::OPEN_END => {
                format!("< {high:.4}")
            }
            Self::Between(low, high) if high >= Self::OPEN_END && low > -Self::OPEN_END => {
                format!("> {low:.4}")
            }
            Self::Between(low, high) => format!("{low:.4} to {high:.4}"),
        }
    }

    /// The verdict on a 95% interval `[low, high]` of the effect: pass when
    /// it lies within the bound, fail when it lies wholly outside, undecided
    /// otherwise and without an interval. The bounds are strict, so an
    /// interval that ends exactly on one passes only on the outer side.
    pub fn verdict(self, low: f32, high: f32) -> Verdict {
        if low.is_nan() || high.is_nan() {
            return Verdict::Undecided;
        }
        let (pass, fail) = match self {
            Self::Above(t) => (low > t, high <= t),
            Self::Below(t) => (high < t, low >= t),
            Self::Between(a, b) => (low > a && high < b, high <= a || low >= b),
        };
        if pass {
            Verdict::Pass
        } else if fail {
            Verdict::Fail
        } else {
            Verdict::Undecided
        }
    }
}

/// A stylized fact.
#[derive(Clone, Copy, Debug)]
pub struct Fact {
    /// Stable id.
    pub id: &'static str,
    /// Title.
    pub title: &'static str,
    /// The empirical finding it reproduces.
    pub reference: &'static str,
    /// The paired arms.
    pub variants: &'static [Variant],
    /// The checks.
    pub checks: &'static [Check],
}

/// Run size of a fact check.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FactRun {
    /// Seeds, paired across variants.
    pub seeds: Vec<u64>,
    /// Individuals per run.
    pub population: u32,
    /// Days per run.
    pub days: u32,
}

impl Fact {
    /// The configuration of each variant for one seed.
    pub fn configs(&self, run: &FactRun, seed: u64) -> Vec<Config> {
        self.configs_from(&Config::default(), run, seed)
    }

    /// The configuration of each variant for one seed, starting from `base`
    /// (a world in which to check the fact) instead of the defaults; each
    /// variant's change applies on top.
    pub fn configs_from(&self, base: &Config, run: &FactRun, seed: u64) -> Vec<Config> {
        self.variants
            .iter()
            .map(|v| {
                let mut config = base.clone();
                config.run.seed = seed;
                config.run.population_size = run.population;
                config.run.days = run.days;
                config.run.tracked_agents = 0;
                (v.apply)(&mut config);
                config
            })
            .collect()
    }

    /// Judges the histories, indexed `[variant][seed]`.
    pub fn evaluate(&self, histories: &[Vec<Vec<DailyMetrics>>]) -> Vec<CheckResult> {
        self.checks.iter().map(|c| judge(c, histories)).collect()
    }

    /// Judges the histories, indexed `[variant][seed]`, as
    /// [`Fact::evaluate`] does, and keeps each check's per-seed effects and
    /// direction.
    pub fn evaluate_detailed(&self, histories: &[Vec<Vec<DailyMetrics>>]) -> Vec<CheckDetail> {
        self.checks
            .iter()
            .map(|c| judge_detailed(c, histories))
            .collect()
    }

    /// Whether the fact holds on the seed means: every required check, one
    /// that is neither a known limit nor reported only
    /// ([`CheckResult::required`]), lies within its bound.
    pub fn holds(results: &[CheckResult]) -> bool {
        results.iter().filter(|r| r.required()).all(|r| r.passed)
    }

    /// Runs every variant on every seed, one after the other, and judges them.
    pub fn run_sequential(&self, run: &FactRun) -> Result<Vec<CheckResult>, ConfigError> {
        let mut histories = vec![Vec::new(); self.variants.len()];
        for &seed in &run.seeds {
            for (v, config) in self.configs(run, seed).into_iter().enumerate() {
                let mut sim = Simulation::new(config)?;
                sim.run_to_end();
                histories[v].push(sim.history().to_vec());
            }
        }
        Ok(self.evaluate(&histories))
    }
}

fn mean_sd(values: &[f32]) -> (f32, f32) {
    let n = values.len() as f32;
    if values.is_empty() {
        return (f32::NAN, 0.0);
    }
    let mean = values.iter().sum::<f32>() / n;
    let var = if values.len() > 1 {
        values.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / (n - 1.0)
    } else {
        0.0
    };
    (mean, var.sqrt())
}

impl Effect {
    /// The effect's first arm, `a`.
    fn first(self) -> usize {
        match self {
            Self::Difference { a, .. }
            | Self::Mean { a }
            | Self::Ratio { a, .. }
            | Self::Relative { a, .. }
            | Self::Elasticity { a, .. } => a,
        }
    }

    /// The effect, its per-seed spread and the per-seed effects from the
    /// measurements, indexed `[variant][seed]`.
    pub(crate) fn of(self, values: &dyn Fn(usize) -> Vec<f32>) -> (f32, f32, Vec<f32>) {
        let paired = |a: usize, b: usize, f: &dyn Fn(f32, f32) -> f32| -> Vec<f32> {
            values(a)
                .iter()
                .zip(values(b))
                .map(|(x, y)| f(*x, y))
                .collect()
        };
        let with_spread = |effect: f32, per_seed: Vec<f32>| {
            let sd = mean_sd(&per_seed).1;
            (effect, sd, per_seed)
        };
        match self {
            Self::Difference { a, b } => {
                let d = paired(a, b, &|x, y| x - y);
                with_spread(mean_sd(&d).0, d)
            }
            Self::Mean { a } => {
                let v = values(a);
                with_spread(mean_sd(&v).0, v)
            }
            Self::Ratio { a, b } => {
                let r = mean_sd(&values(a)).0 / mean_sd(&values(b)).0;
                with_spread(r, paired(a, b, &|x, y| x / y))
            }
            Self::Relative { a, b } => {
                let (ma, mb) = (mean_sd(&values(a)).0, mean_sd(&values(b)).0);
                with_spread((ma - mb) / mb, paired(a, b, &|x, y| (x - y) / y))
            }
            Self::Elasticity { a, b, change } => {
                let (ma, mb) = (mean_sd(&values(a)).0, mean_sd(&values(b)).0);
                with_spread(
                    (ma - mb) / mb / change,
                    paired(a, b, &|x, y| (x - y) / y / change),
                )
            }
        }
    }
}

fn judge(check: &Check, histories: &[Vec<Vec<DailyMetrics>>]) -> CheckResult {
    judge_detailed(check, histories).result
}

fn judge_detailed(check: &Check, histories: &[Vec<Vec<DailyMetrics>>]) -> CheckDetail {
    let values = |v: usize| -> Vec<f32> {
        histories
            .get(v)
            .map(|runs| runs.iter().map(|h| check.measure.of(h)).collect())
            .unwrap_or_default()
    };
    // The bound the interval is judged against differs from the reported
    // bound only for `Close`, whose interval is of the signed difference.
    // `signed` is the value whose side of the neutral gives the direction,
    // `natural` the neutral used when the check sets none.
    let (effect, spread, per_seed, bound, interval_bound, signed, natural) = match check.judge {
        Judge::Exceeds { a, b, margin } => {
            let (m, sd, v) = Effect::Difference { a, b }.of(&values);
            (m, sd, v, Bound::Above(margin), Bound::Above(margin), m, 0.0)
        }
        Judge::Above { a, margin } => {
            let (m, sd, v) = Effect::Mean { a }.of(&values);
            (m, sd, v, Bound::Above(margin), Bound::Above(margin), m, 0.0)
        }
        Judge::RatioBelow { a, b, ratio } => {
            let (r, sd, v) = Effect::Ratio { a, b }.of(&values);
            (r, sd, v, Bound::Below(ratio), Bound::Below(ratio), r, 1.0)
        }
        Judge::Close { a, b, tolerance } => {
            let (rel, sd, v) = Effect::Relative { a, b }.of(&values);
            let band = Bound::Between(-tolerance, tolerance);
            (rel.abs(), sd, v, Bound::Below(tolerance), band, rel, 0.0)
        }
        Judge::Band { effect, low, high } => {
            let (m, sd, v) = effect.of(&values);
            let band = Bound::Between(low, high);
            let natural = match effect {
                Effect::Ratio { .. } => 1.0,
                _ => 0.0,
            };
            (m, sd, v, band, band, m, natural)
        }
    };
    let direction = signed - check.neutral.unwrap_or(natural);
    let scale = check.scale.map(|id| {
        let arm = match check.judge {
            Judge::Exceeds { a, .. }
            | Judge::Above { a, .. }
            | Judge::RatioBelow { a, .. }
            | Judge::Close { a, .. } => a,
            Judge::Band { effect, .. } => effect.first(),
        };
        let values: Vec<f32> = histories
            .get(arm)
            .map(|runs| runs.iter().map(|h| Measure::Last(id).of(h)).collect())
            .unwrap_or_default();
        mean_sd(&values).0
    });
    let interval = MeanInterval::of(per_seed.iter().copied());
    let verdict = interval_bound.verdict(interval.low, interval.high);
    let (threshold, passed) = match bound {
        Bound::Above(t) => (t, effect > t),
        Bound::Below(t) => (t, effect < t),
        Bound::Between(low, high) => (low, effect > low && effect < high),
    };
    CheckDetail {
        result: CheckResult {
            label: check.label,
            effect,
            spread,
            threshold,
            bound,
            interval,
            passed,
            verdict,
            known_limit: check.known_limit,
            reported_only: check.reported_only,
            scale,
        },
        per_seed,
        direction,
    }
}

/// Every stylized fact, in the order of docs/model.md, section 15.
pub fn facts() -> &'static [Fact] {
    &FACTS
}

const ENGAGEMENT: Variant = Variant {
    label: "engagement ranking",
    apply: |_| {},
};
const CHRONOLOGICAL: Variant = Variant {
    label: "chronological",
    apply: |c| c.design.chronological = true,
};
/// The engagement ranking with the same-user audit of lab #73 on: each
/// opener's day also gets a shadow chronological feed, counted and never
/// shown. Measurement only, so every metric but the audit's own counts is
/// that of [`ENGAGEMENT`] on the same seed.
const ENGAGEMENT_AUDITED: Variant = Variant {
    label: "engagement ranking, with a shadow chronological feed counted (measurement only)",
    apply: |c| c.run.audit_chronological = true,
};
/// Days of fact 3's holdback, Guess et al. (2023)'s three months.
pub(crate) const CHRONOLOGICAL_HOLDBACK_DAYS: u32 = 90;

/// The integrity preset with a feed experiment that moves a random 0.2 of
/// the regular users to the chronological feed of their in-network posts
/// for the last 90 days, or, in its placebo, keeps them on the ranked feed:
/// fact 3's exposure checks on the follow graph the ranked feed built.
fn integrity_holdback(c: &mut Config, placebo: bool) {
    crate::presets::integrity_ranking(&mut c.design);
    c.run.feed_experiment = Some(FeedExperiment {
        kind: FeedExperimentKind::Chronological,
        days: CHRONOLOGICAL_HOLDBACK_DAYS,
        share: FEED_EXPERIMENT_SHARE,
        placebo,
    });
}
const INTEGRITY_HOLDBACK: Variant = Variant {
    label: "engagement ranking with integrity, 0.2 of the regular users on the chronological feed for 90 days",
    apply: |c| integrity_holdback(c, false),
};
const INTEGRITY_HOLDBACK_PLACEBO: Variant = Variant {
    label: "engagement ranking with integrity, the same users kept on the ranked feed as a placebo",
    apply: |c| integrity_holdback(c, true),
};
/// The integrity preset with a deactivation experiment that sends every
/// regular user on the break, or none of them in its placebo.
fn integrity_deactivation(c: &mut Config, placebo: bool) {
    crate::presets::integrity_ranking(&mut c.design);
    c.run.deactivation = Some(Deactivation {
        share: 1.0,
        placebo,
        ..Deactivation::default()
    });
}
const INTEGRITY_DEACTIVATION: Variant = Variant {
    label: "engagement ranking with integrity, every regular user on a break",
    apply: |c| integrity_deactivation(c, false),
};
const INTEGRITY_PLACEBO: Variant = Variant {
    label: "engagement ranking with integrity, the same break as a placebo",
    apply: |c| integrity_deactivation(c, true),
};

/// The integrity preset with a notifications-off experiment that switches
/// notifications off for every regular user for the last week, or for none
/// of them in its placebo.
fn integrity_notifications_off(c: &mut Config, placebo: bool) {
    crate::presets::integrity_ranking(&mut c.design);
    c.run.notifications_off = Some(NotificationsOff {
        share: 1.0,
        placebo,
        ..NotificationsOff::default()
    });
}
const INTEGRITY_NOTIFICATIONS_OFF: Variant = Variant {
    label: "engagement ranking with integrity, notifications off for every regular user",
    apply: |c| integrity_notifications_off(c, false),
};
const INTEGRITY_NOTIFICATIONS_PLACEBO: Variant = Variant {
    label: "engagement ranking with integrity, the same switch-off as a placebo",
    apply: |c| integrity_notifications_off(c, true),
};

/// A check that has to hold.
pub(crate) const fn check(label: &'static str, measure: Measure, judge: Judge) -> Check {
    Check {
        label,
        measure,
        judge,
        known_limit: false,
        reported_only: false,
        neutral: None,
        scale: None,
    }
}

const FACTS: [Fact; 7] = [
    Fact {
        id: "amplification",
        title: "Engagement ranking amplifies divisive content that users do not value",
        reference: "Milli et al. (2025)",
        // Variant 0 is the engagement ranking with the same-user audit on
        // (lab #73), measurement only, so the checks that read it read the
        // engagement ranking's values; variants 2 and 3 are fact 3's switch
        // on the integrity preset, real and placebo.
        variants: &[
            ENGAGEMENT_AUDITED,
            CHRONOLOGICAL,
            INTEGRITY_HOLDBACK,
            INTEGRITY_HOLDBACK_PLACEBO,
        ],
        checks: &[
            // Re-derived from the field (lab #68): the field agrees on the
            // direction, so that is the required check, with a band open
            // above, while its sizes vary with the platform and the measure.
            check(
                "more outrage impressions than chronological",
                Measure::Window(MetricId::OutrageShare, 0.5, 1.0),
                Judge::Band {
                    effect: Effect::Difference { a: 0, b: 1 },
                    low: 0.0,
                    high: Bound::OPEN_END,
                },
            ),
            // The size as a ratio of the outrage shares of two whole worlds,
            // everyone on the engagement ranking over everyone on the
            // chronological feed, after half a year of adaptation in each,
            // shown beside the ratios the field reports (engagement ranking
            // over chronological, from 1.0 to 1.8). A known limit after lab
            // #68, it is a reported row since lab #73, decided on design
            // grounds: no field study measured whole worlds. The field's
            // designs are the last two checks.
            check(
                "outrage impressions, engagement ranking / chronological, whole worlds (reported: no \
                field study measured whole worlds)",
                Measure::Window(MetricId::OutrageShare, 0.5, 1.0),
                Judge::Band {
                    effect: Effect::Ratio { a: 0, b: 1 },
                    low: 1.0,
                    high: 1.8,
                },
            )
            .as_reported_only(),
            check(
                "lower reflective value per impression than chronological",
                Measure::Window(MetricId::ReflectivePerImpression, 0.5, 1.0),
                Judge::Band {
                    effect: Effect::Difference { a: 1, b: 0 },
                    low: 0.05,
                    high: 0.4,
                },
            ),
            // Fact 1's size in the field's designs (lab #73), both declared
            // post hoc (the whole-world ratio was known, these were not) and
            // last in the list, so the other checks keep their numbers; the
            // band is the field's ratios, Milli et al.'s own 1.19 to 1.41
            // inside. Milli et al.'s same-user audit: in the engagement
            // ranking's world, the Outrage share of the served impressions
            // over that of the counted shadow chronological items, each
            // pooled over the summary window, per seed; the effect is the
            // mean over the seeds, a ratio, so its neutral is 1.
            check(
                "Outrage share, served / shadow chronological feed of the same users at the same \
                moment (Milli et al.'s audit design)",
                Measure::Pooled {
                    num: MetricId::OutrageImpressionCount,
                    den: MetricId::ImpressionCount,
                    over: Some((
                        MetricId::AuditChronologicalOutrageCount,
                        MetricId::AuditChronologicalItemCount,
                    )),
                },
                Judge::Band {
                    effect: Effect::Mean { a: 0 },
                    low: 1.0,
                    high: 1.8,
                },
            )
            .with_neutral(1.0),
            // Guess et al.'s switch: fact 3's holdback on the integrity
            // preset, a fifth of the regular users on the chronological feed
            // for the last 90 days; the Outrage share of the treated's
            // impressions, ranked with integrity (the placebo) over
            // chronological (the real run), on the last day as fact 3's
            // exposure checks read theirs.
            check(
                "Outrage share of the treated's impressions, last 90 days, ranked with integrity / \
                chronological (Guess et al.'s switch design)",
                Measure::Last(MetricId::FeedExperimentOutrageShare),
                Judge::Band {
                    effect: Effect::Ratio { a: 3, b: 2 },
                    low: 1.0,
                    high: 1.8,
                },
            ),
        ],
    },
    Fact {
        id: "outrage-learning",
        title: "Social reward teaches outrage",
        reference: "Brady et al. (2021)",
        variants: &[
            ENGAGEMENT,
            Variant {
                label: "no learning",
                apply: |c| c.world.learning_rate = 0.0,
            },
        ],
        checks: &[
            check(
                "Outrage share of posts rises under the engagement ranking",
                Measure::Rise(MetricId::PostShareOutrage),
                Judge::Band {
                    effect: Effect::Mean { a: 0 },
                    low: 0.01,
                    high: 0.15,
                },
            ),
            check(
                "it rises more than without learning",
                Measure::Rise(MetricId::PostShareOutrage),
                Judge::Band {
                    effect: Effect::Difference { a: 0, b: 1 },
                    low: 0.01,
                    high: 0.15,
                },
            ),
        ],
    },
    Fact {
        id: "chronological-feed",
        title: "A chronological feed cuts time spent, barely moves polarisation in three months, and shifts \
            exposure from incivility toward untrustworthy content",
        reference: "Guess et al. (2023)",
        variants: &[
            ENGAGEMENT,
            CHRONOLOGICAL,
            INTEGRITY_HOLDBACK,
            INTEGRITY_HOLDBACK_PLACEBO,
        ],
        checks: &[
            check(
                "time spent under chronological / engagement ranking",
                Measure::Window(MetricId::TimeSpent, 0.25, 1.0),
                Judge::Band {
                    effect: Effect::Ratio { a: 1, b: 0 },
                    low: 0.4,
                    high: 0.9,
                },
            ),
            // The field moved users to the chronological feed for three
            // months (docs/model.md, section 15) and measured their
            // polarisation change against those left on the ranked feed, in
            // standard deviations; since lab #68 the polarisation check
            // copies that design and unit, as V1's polarisation check does:
            // the treated of the holdback below, real against placebo, over
            // the participants' standard deviation at its start. Its band
            // was fixed by the owner with the check (lab #68). Required at
            // first, it became a known limit by the owner's decision after
            // the refits of lab #70, where it read -0.039 SD on seeds 1 to
            // 16 (95% interval -0.049 to -0.030), its mean outside the band
            // (it read -0.013 before lab #69 fixed the order of a day's
            // posts): the model's switch lowers polarisation a little more
            // than the field allows, and nothing in it is tuned to the check.
            check(
                "polarisation change of the treated, chronological minus placebo, in SDs (the field's \
                design and unit)",
                Measure::Last(MetricId::FeedExperimentPolarisation),
                Judge::Band {
                    effect: Effect::Difference { a: 2, b: 3 },
                    low: -0.03,
                    high: 0.03,
                },
            )
            .with_scale(MetricId::FeedExperimentPolarisationSd)
            .as_known_limit(),
            // Since lab #33 the two exposure checks copy the same design:
            // the treated of a holdback on the integrity preset's follow
            // graph, real against placebo (a declared change to an in-sample
            // fact, 13.4). Known limits on separate platforms before, they
            // are required since the fixed point that followed labs #32, #38
            // and #34, where both pass.
            check(
                "toxic share of the treated's impressions, last 90 days, chronological / ranked \
                with integrity",
                Measure::Last(MetricId::FeedExperimentToxicShare),
                Judge::Band {
                    effect: Effect::Ratio { a: 2, b: 3 },
                    low: 0.5,
                    high: 0.9,
                },
            ),
            check(
                "misinformation share of the treated's impressions, last 90 days, chronological / \
                ranked with integrity",
                Measure::Last(MetricId::FeedExperimentMisinformationShare),
                Judge::Band {
                    effect: Effect::Ratio { a: 2, b: 3 },
                    low: 1.05,
                    high: 3.0,
                },
            ),
            // The required polarisation check before lab #68: the whole
            // society under a chronological platform against an engagement
            // ranked one, around day 90. It compares separate platforms, not
            // the field's design, so it is reported and not required. Last
            // in the list, so the required checks keep their numbers.
            check(
                "relative difference in polarisation around day 90",
                Measure::Days(MetricId::PolarisationSociety, 80, 90),
                Judge::Close {
                    a: 1,
                    b: 0,
                    tolerance: 0.05,
                },
            )
            .as_reported_only(),
        ],
    },
    Fact {
        id: "forwarding-limits",
        title: "Forwarding limits slow viral spread",
        reference: "de Freitas Melo et al. (2019)",
        variants: &[
            ENGAGEMENT,
            Variant {
                label: "reshare depth cap 1",
                apply: |c| c.design.reshare_depth_cap = Some(1),
            },
        ],
        checks: &[check(
            "largest cascades with cap 1 / without cap",
            Measure::Window(MetricId::LargestCascade, 0.25, 1.0),
            Judge::Band {
                effect: Effect::Ratio { a: 1, b: 0 },
                low: 0.3,
                high: 0.85,
            },
        )],
    },
    Fact {
        id: "harassment-exit",
        title: "Harassment drives its targets away",
        reference: "Pew Research Center (2017)",
        variants: &[
            ENGAGEMENT,
            Variant {
                label: "four times the trolls",
                apply: |c| c.population.archetype_shares.troll = 0.12,
            },
        ],
        checks: &[check(
            "more Vulnerable users leave with more trolls",
            Measure::Window(MetricId::VulnerableLeftShare, 0.9, 1.0),
            Judge::Band {
                effect: Effect::Difference { a: 1, b: 0 },
                low: 0.03,
                high: 0.3,
            },
        )],
    },
    // A paired design only a simulation can run: the same people with and
    // without the break, on the same seed, so which people happen to be in
    // the break group no longer adds noise (docs/model.md, 13.2). The
    // integrity preset is the model's realistic ranked feed, as in fact 3
    // (docs/model.md, 14.1).
    Fact {
        id: "deactivation",
        title: "Leaving the platform raises wellbeing",
        reference: "Allcott, Gentzkow, Wittenbrink et al. (2025); Allcott et al. (2020)",
        variants: &[INTEGRITY_DEACTIVATION, INTEGRITY_PLACEBO],
        checks: &[check(
            "break group's wellbeing change, break minus placebo, in SDs, under integrity",
            Measure::Last(MetricId::BreakChange),
            Judge::Band {
                effect: Effect::Difference { a: 0, b: 1 },
                low: 0.02,
                high: 0.25,
            },
        )
        .with_scale(MetricId::BreakWellbeingSd)],
    },
    // The same paired design for a week with the platform's notifications
    // off (docs/model.md, 13.2). The field switched off every app's
    // notifications on the phone, so switching off one platform's may cut
    // its own use more: the lower bounds of time and sessions are wider than
    // the field's null.
    Fact {
        id: "notifications-off",
        title: "A week without notifications barely changes use or wellbeing",
        reference: "Dekker et al. (2024); Kushlev et al. (2016); Fitz et al. (2019)",
        variants: &[INTEGRITY_NOTIFICATIONS_OFF, INTEGRITY_NOTIFICATIONS_PLACEBO],
        checks: &[
            check(
                "daily time on the platform, change off minus placebo, in SDs, under integrity",
                Measure::Last(MetricId::NotificationsOffTime),
                Judge::Band {
                    effect: Effect::Difference { a: 0, b: 1 },
                    low: -0.4,
                    high: 0.1,
                },
            )
            .with_scale(MetricId::NotificationsOffTimeSd),
            check(
                "sessions a day, change off minus placebo, in SDs, under integrity",
                Measure::Last(MetricId::NotificationsOffSessions),
                Judge::Band {
                    effect: Effect::Difference { a: 0, b: 1 },
                    low: -0.4,
                    high: 0.1,
                },
            )
            .with_scale(MetricId::NotificationsOffSessionsSd),
            check(
                "wellbeing, change off minus placebo, in SDs, under integrity",
                Measure::Last(MetricId::NotificationsOffWellbeing),
                Judge::Band {
                    effect: Effect::Difference { a: 0, b: 1 },
                    low: -0.15,
                    high: 0.15,
                },
            )
            .with_scale(MetricId::NotificationsOffWellbeingSd),
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    /// Histories of one day each, `[variant][seed]`, with the outrage share
    /// set to the given values.
    fn histories(values: &[&[f32]]) -> Vec<Vec<Vec<DailyMetrics>>> {
        values
            .iter()
            .map(|seeds| {
                seeds
                    .iter()
                    .map(|&v| {
                        let mut day = DailyMetrics::empty(0);
                        day.set(MetricId::OutrageShare, v);
                        vec![day]
                    })
                    .collect()
            })
            .collect()
    }

    fn check(judge: Judge) -> Check {
        super::check(
            "test",
            Measure::Window(MetricId::OutrageShare, 0.0, 1.0),
            judge,
        )
    }

    #[test]
    fn band_checks_have_both_bounds() {
        let h = histories(&[&[0.5, 0.6, 0.7], &[0.2, 0.2, 0.2]]);
        let band = |low, high| {
            check(Judge::Band {
                effect: Effect::Difference { a: 0, b: 1 },
                low,
                high,
            })
        };
        let inside = judge(&band(0.2, 0.6), &h);
        assert!((inside.effect - 0.4).abs() < 1e-6);
        assert!((inside.spread - 0.1).abs() < 1e-6);
        assert_eq!(inside.threshold, 0.2);
        assert_eq!(inside.bound, Bound::Between(0.2, 0.6));
        assert_eq!(inside.bound.text(), "0.2000 to 0.6000");
        // A band with an open end reads as its other end (lab #48).
        assert_eq!(Bound::Between(-1.0e9, 0.0).text(), "< 0.0000");
        assert_eq!(Bound::Between(0.05, 1.0e9).text(), "> 0.0500");
        assert!(
            judge(&band(-1.0e9, 0.5), &h).passed,
            "below the open band's top"
        );
        assert!(
            !judge(&band(-1.0e9, 0.3), &h).passed,
            "above the open band's top"
        );
        assert!(inside.passed);
        assert!(!judge(&band(0.2, 0.35), &h).passed, "above the band");
        assert!(!judge(&band(0.45, 0.9), &h).passed, "below the band");
        let ratio = judge(
            &check(Judge::Band {
                effect: Effect::Ratio { a: 0, b: 1 },
                low: 2.5,
                high: 3.5,
            }),
            &h,
        );
        assert!((ratio.effect - 3.0).abs() < 1e-5 && ratio.passed);
    }

    #[test]
    fn verdicts_judge_the_interval_of_the_per_seed_effect() {
        let band = |low, high| {
            check(Judge::Band {
                effect: Effect::Difference { a: 0, b: 1 },
                low,
                high,
            })
        };
        // Differences 0.3, 0.4, 0.5: mean 0.4, sd 0.1, interval 0.4 +- 4.303
        // * 0.1 / sqrt(3), about 0.152 to 0.648.
        let h = histories(&[&[0.5, 0.6, 0.7], &[0.2, 0.2, 0.2]]);
        let r = judge(&band(0.1, 0.7), &h);
        assert_eq!(r.interval.n, 3);
        assert!((r.interval.mean - 0.4).abs() < 1e-6);
        assert!((r.interval.half_width() - 4.303 * 0.1 / 3f32.sqrt()).abs() < 1e-4);
        assert_eq!(r.verdict, Verdict::Pass);
        // The seed mean lies inside, but the interval straddles a bound.
        let r = judge(&band(0.2, 0.6), &h);
        assert!(r.passed);
        assert_eq!(r.verdict, Verdict::Undecided);
        // Wholly above the band, wholly below it.
        assert_eq!(judge(&band(0.0, 0.1), &h).verdict, Verdict::Fail);
        assert_eq!(judge(&band(0.7, 0.9), &h).verdict, Verdict::Fail);
        // One seed has no interval.
        let one = histories(&[&[0.5], &[0.2]]);
        assert_eq!(judge(&band(0.1, 0.7), &one).verdict, Verdict::Undecided);
        // A closeness check judges the signed relative differences, here
        // -0.02, 0, 0.02, against minus to plus the tolerance.
        let h = histories(&[&[0.49, 0.5, 0.51], &[0.5, 0.5, 0.5]]);
        let close = |tolerance| {
            check(Judge::Close {
                a: 0,
                b: 1,
                tolerance,
            })
        };
        let r = judge(&close(0.1), &h);
        assert!(r.interval.low < 0.0 && r.interval.high > 0.0);
        assert_eq!(r.verdict, Verdict::Pass);
        let h = histories(&[&[0.6, 0.62, 0.64], &[0.5, 0.5, 0.5]]);
        assert_eq!(judge(&close(0.1), &h).verdict, Verdict::Fail);
    }

    #[test]
    fn an_elasticity_scales_the_relative_change() {
        // Relative changes 0.02, 0.04, 0.06 over a lever change of -0.5.
        let h = histories(&[&[1.02, 1.04, 1.06], &[1.0, 1.0, 1.0]]);
        let r = judge(
            &check(Judge::Band {
                effect: Effect::Elasticity {
                    a: 0,
                    b: 1,
                    change: -0.5,
                },
                low: -0.15,
                high: -0.01,
            }),
            &h,
        );
        assert!((r.effect + 0.08).abs() < 1e-5, "{r:?}");
        assert!((r.interval.mean + 0.08).abs() < 1e-5 && r.passed);
        assert!((r.spread - 0.04).abs() < 1e-5, "{r:?}");
    }

    #[test]
    fn direction_is_measured_from_the_neutral_value() {
        // A mean of a ratio at 0.9 on every seed: on the positive side of the
        // natural neutral 0, below 1 once the neutral is set to 1.
        let h = histories(&[&[0.9, 0.9, 0.9]]);
        let mean = check(Judge::Band {
            effect: Effect::Mean { a: 0 },
            low: 0.85,
            high: 1.0,
        });
        assert!((judge_detailed(&mean, &h).direction - 0.9).abs() < 1e-6);
        let d = judge_detailed(&mean.with_neutral(1.0), &h);
        assert!((d.direction + 0.1).abs() < 1e-6, "{d:?}");
        // The neutral changes the direction only, not the verdict.
        assert_eq!(d.result, judge(&mean, &h));
        // A ratio keeps its natural neutral 1: ratio of means 0.9 / 0.6.
        let h = histories(&[&[0.9, 0.9, 0.9], &[0.6, 0.6, 0.6]]);
        let ratio = check(Judge::Band {
            effect: Effect::Ratio { a: 0, b: 1 },
            low: 1.0,
            high: 2.0,
        });
        assert!((judge_detailed(&ratio, &h).direction - 0.5).abs() < 1e-5);
    }

    /// A pooled ratio sums its counts over the summary window: here the
    /// last 30 of 40 days (the window's floor), a hand computation.
    #[test]
    fn a_pooled_ratio_sums_its_counts_over_the_summary_window() {
        let history: Vec<DailyMetrics> = (0..40u32)
            .map(|d| {
                let mut day = DailyMetrics::empty(d);
                // Days 10 to 39 count; the earlier ones must not.
                let (num, den, a, b) = if d < 10 {
                    (1000.0, 1.0, 1000.0, 1.0)
                } else if d % 2 == 0 {
                    (1.0, 10.0, 3.0, 10.0)
                } else {
                    (9.0, 30.0, 1.0, 10.0)
                };
                day.set(MetricId::InNetworkOutgroupLikeCount, num);
                day.set(MetricId::InNetworkLikeCount, den);
                day.set(MetricId::InNetworkOutgroupImpressionCount, a);
                day.set(MetricId::InNetworkImpressionCount, b);
                day
            })
            .collect();
        assert_eq!(summary_days(40, RunSettings::default().summary_window), 30);
        let share = Measure::Pooled {
            num: MetricId::InNetworkOutgroupLikeCount,
            den: MetricId::InNetworkLikeCount,
            over: None,
        };
        // 15 even days of 1 / 10 and 15 odd days of 9 / 30: (15 + 135) /
        // (150 + 450) = 0.25, where the mean of the daily ratios is 0.2.
        assert!((share.of(&history) - 0.25).abs() < 1e-6);
        let ratio = Measure::Pooled {
            num: MetricId::InNetworkOutgroupLikeCount,
            den: MetricId::InNetworkLikeCount,
            over: Some((
                MetricId::InNetworkOutgroupImpressionCount,
                MetricId::InNetworkImpressionCount,
            )),
        };
        // Over (45 + 15) / (150 + 150) = 0.2: 0.25 / 0.2.
        assert!((ratio.of(&history) - 1.25).abs() < 1e-6);
        // Without a denominator there is no ratio.
        let empty: Vec<DailyMetrics> = (0..40).map(DailyMetrics::empty).collect();
        assert!(share.of(&empty).is_nan());
    }

    /// An effect in standard deviations reports the mean standard deviation
    /// of its first arm; other effects report none.
    #[test]
    fn a_scaled_effect_reports_its_standard_deviation() {
        let arm = |values: &[(f32, f32)]| -> Vec<Vec<DailyMetrics>> {
            values
                .iter()
                .map(|&(effect, sd)| {
                    let mut day = DailyMetrics::empty(0);
                    day.set(MetricId::BreakChange, effect);
                    day.set(MetricId::BreakWellbeingSd, sd);
                    vec![day]
                })
                .collect()
        };
        let h = vec![
            arm(&[(0.3, 0.1), (0.5, 0.3)]),
            arm(&[(0.1, 0.1), (0.1, 0.3)]),
        ];
        let c = super::check(
            "test",
            Measure::Last(MetricId::BreakChange),
            Judge::Band {
                effect: Effect::Difference { a: 0, b: 1 },
                low: 0.0,
                high: 1.0,
            },
        );
        assert_eq!(judge(&c, &h).scale, None);
        let r = judge(&c.with_scale(MetricId::BreakWellbeingSd), &h);
        assert!((r.scale.expect("a scale") - 0.2).abs() < 1e-6, "{r:?}");
        assert!((r.effect - 0.3).abs() < 1e-6);
    }

    /// A measure over another metric reads both on the last day; a check
    /// reported only is judged like any other, but it is not required, and
    /// the fact holds without it (lab #62).
    #[test]
    fn a_reported_check_is_judged_and_not_required() {
        // Time 6 and 4 with a standard deviation of 20 in both arms: the
        // difference is 2 / 20 = 0.1 standard deviations on each seed.
        let arm = |time: f32| -> Vec<Vec<DailyMetrics>> {
            (0..3)
                .map(|_| {
                    let mut early = DailyMetrics::empty(0);
                    early.set(MetricId::FeedExperimentDwell, 1000.0);
                    early.set(MetricId::FeedExperimentDwellSd, 1.0);
                    let mut day = DailyMetrics::empty(1);
                    day.set(MetricId::FeedExperimentDwell, time);
                    day.set(MetricId::FeedExperimentDwellSd, 20.0);
                    vec![early, day]
                })
                .collect()
        };
        let h = vec![arm(6.0), arm(4.0)];
        let measure = Measure::LastOver(
            MetricId::FeedExperimentDwell,
            MetricId::FeedExperimentDwellSd,
        );
        assert!((measure.of(&h[0][0]) - 0.3).abs() < 1e-6);
        assert!(measure.of(&[]).is_nan());
        let outside = super::check(
            "test",
            measure,
            Judge::Band {
                effect: Effect::Difference { a: 0, b: 1 },
                low: -0.05,
                high: 0.004,
            },
        )
        .with_scale(MetricId::FeedExperimentDwellSd);
        assert!(outside.required() && !outside.reported_only);
        let reported = outside.as_reported_only();
        assert!(!reported.required() && reported.reported_only && !reported.known_limit);
        let r = judge(&reported, &h);
        assert!((r.effect - 0.1).abs() < 1e-6, "{r:?}");
        assert_eq!(r.scale, Some(20.0));
        assert_eq!((r.passed, r.verdict), (false, Verdict::Fail));
        assert!(r.reported_only && !r.known_limit && !r.required());
        // The flag changes nothing else about the result.
        let plain = judge(&outside, &h);
        assert!(plain.required());
        assert_eq!(
            CheckResult {
                reported_only: false,
                ..r.clone()
            },
            plain
        );
        // A fact holds on its required checks alone, as with a known limit.
        assert!(!Fact::holds(std::slice::from_ref(&plain)));
        assert!(Fact::holds(std::slice::from_ref(&r)));
        let limit = CheckResult {
            known_limit: true,
            ..plain.clone()
        };
        assert!(!limit.required() && Fact::holds(&[limit, r.clone()]));
        // JSON names the flag only where it is set.
        let json = serde_json::to_value(&r).unwrap_or_default();
        assert_eq!(json.get("reported_only"), Some(&serde_json::json!(true)));
        let json = serde_json::to_value(&plain).unwrap_or_default();
        assert!(json.get("reported_only").is_none());
    }

    /// Facts 1 and 3 as lab #68 re-derived them from the field: fact 1's
    /// direction required and, since lab #73, its whole-world size reported
    /// only and its size in the field's two designs required, last in its
    /// list; fact 3's polarisation in the field's design and unit a known
    /// limit (the owner's decision after lab #70) and the day-90 comparison
    /// of separate platforms reported only.
    #[test]
    fn facts_one_and_three_follow_the_field() {
        let fact = |id: &str| facts().iter().find(|f| f.id == id).expect("a fact");
        let amplification = fact("amplification");
        // Variant 0 is the engagement ranking with the audit on, nothing
        // else changed; 1 the chronological feed; 2 and 3 fact 3's switch.
        let labels: Vec<&str> = amplification.variants.iter().map(|v| v.label).collect();
        let chronological = fact("chronological-feed");
        assert_eq!(
            labels[1..],
            [
                chronological.variants[1].label,
                chronological.variants[2].label,
                chronological.variants[3].label,
            ]
        );
        let run = FactRun {
            seeds: vec![1],
            population: 300,
            days: 120,
        };
        let configs = amplification.configs(&run, 1);
        let plain = chronological.configs(&run, 1);
        assert!(configs[0].run.audit_chronological);
        assert!(configs[1..].iter().all(|c| !c.run.audit_chronological));
        let mut unaudited = configs[0].clone();
        unaudited.run.audit_chronological = false;
        assert_eq!(unaudited, plain[0], "the engagement ranking otherwise");
        assert_eq!(configs[1..], plain[1..4]);
        assert_eq!(amplification.checks.len(), 5);
        let (direction, size, reflective, audit, switch) = (
            &amplification.checks[0],
            &amplification.checks[1],
            &amplification.checks[2],
            &amplification.checks[3],
            &amplification.checks[4],
        );
        assert_eq!(
            direction.label,
            "more outrage impressions than chronological"
        );
        assert!(direction.required());
        assert!(matches!(
            direction.judge,
            Judge::Band { effect: Effect::Difference { a: 0, b: 1 }, low, high }
                if low == 0.0 && high >= Bound::OPEN_END
        ));
        assert!(size.reported_only && !size.known_limit && !size.required());
        assert!(matches!(
            size.judge,
            Judge::Band { effect: Effect::Ratio { a: 0, b: 1 }, low, high }
                if low == 1.0 && high == 1.8
        ));
        for c in [direction, size] {
            assert!(matches!(
                c.measure,
                Measure::Window(MetricId::OutrageShare, from, to) if from == 0.5 && to == 1.0
            ));
        }
        assert!(reflective.required());
        // Milli et al.'s audit: served over shadow Outrage shares, pooled,
        // the mean over the seeds of variant 0; Guess et al.'s switch: the
        // treated's Outrage share, placebo over real.
        assert!(audit.required() && switch.required());
        assert!(matches!(
            audit.measure,
            Measure::Pooled {
                num: MetricId::OutrageImpressionCount,
                den: MetricId::ImpressionCount,
                over: Some((
                    MetricId::AuditChronologicalOutrageCount,
                    MetricId::AuditChronologicalItemCount
                )),
            }
        ));
        assert!(matches!(
            audit.judge,
            Judge::Band { effect: Effect::Mean { a: 0 }, low, high } if low == 1.0 && high == 1.8
        ));
        assert_eq!(audit.neutral, Some(1.0));
        assert!(matches!(
            switch.measure,
            Measure::Last(MetricId::FeedExperimentOutrageShare)
        ));
        assert!(matches!(
            switch.judge,
            Judge::Band { effect: Effect::Ratio { a: 3, b: 2 }, low, high }
                if low == 1.0 && high == 1.8
        ));
        assert!(audit.label.contains("Milli") && switch.label.contains("Guess"));
        assert_eq!(
            amplification.checks.iter().filter(|c| c.required()).count(),
            4
        );
        assert_eq!(chronological.checks.len(), 5);
        let polarisation = &chronological.checks[1];
        assert!(
            polarisation.known_limit && !polarisation.reported_only && !polarisation.required()
        );
        assert!(matches!(
            polarisation.measure,
            Measure::Last(MetricId::FeedExperimentPolarisation)
        ));
        assert!(matches!(
            polarisation.judge,
            Judge::Band { effect: Effect::Difference { a: 2, b: 3 }, low, high }
                if low == -0.03 && high == 0.03
        ));
        assert_eq!(
            polarisation.scale,
            Some(MetricId::FeedExperimentPolarisationSd)
        );
        let day_90 = &chronological.checks[4];
        assert_eq!(
            day_90.label,
            "relative difference in polarisation around day 90"
        );
        assert!(day_90.reported_only && !day_90.known_limit && !day_90.required());
        assert!(matches!(
            day_90.judge,
            Judge::Close { a: 1, b: 0, tolerance } if tolerance == 0.05
        ));
        assert_eq!(
            chronological.checks.iter().filter(|c| c.required()).count(),
            3
        );
    }

    #[test]
    fn one_sided_bounds_have_verdicts() {
        use Verdict::{Fail, Pass, Undecided};
        assert_eq!(Bound::Above(0.1).verdict(0.2, 0.3), Pass);
        assert_eq!(Bound::Above(0.1).verdict(0.0, 0.1), Fail);
        assert_eq!(Bound::Above(0.1).verdict(0.05, 0.3), Undecided);
        assert_eq!(Bound::Below(0.1).verdict(0.0, 0.05), Pass);
        assert_eq!(Bound::Below(0.1).verdict(0.1, 0.2), Fail);
        assert_eq!(Bound::Between(0.0, 1.0).verdict(f32::NAN, 0.5), Undecided);
    }

    #[test]
    fn every_kind_of_check_reports_a_spread() {
        let h = histories(&[&[0.5, 0.6, 0.7], &[0.25, 0.3, 0.35]]);
        // Per-seed ratios are all 2: no spread, ratio of means 2.
        let ratio = judge(
            &check(Judge::RatioBelow {
                a: 0,
                b: 1,
                ratio: 3.0,
            }),
            &h,
        );
        assert!((ratio.effect - 2.0).abs() < 1e-6 && ratio.spread.abs() < 1e-6);
        assert!(ratio.passed && ratio.bound == Bound::Below(3.0));
        let h = histories(&[&[0.5, 0.6, 0.7], &[0.5, 0.5, 0.5]]);
        // Relative differences 0, 0.2, 0.4: spread 0.2, effect 0.2.
        let close = judge(
            &check(Judge::Close {
                a: 0,
                b: 1,
                tolerance: 0.1,
            }),
            &h,
        );
        assert!((close.effect - 0.2).abs() < 1e-6, "{close:?}");
        assert!((close.spread - 0.2).abs() < 1e-6, "{close:?}");
        assert!(!close.passed);
    }
}
