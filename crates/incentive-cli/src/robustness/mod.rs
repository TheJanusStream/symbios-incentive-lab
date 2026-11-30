//! `incentive robustness`: runs a battery of paired checks (the stylized
//! facts, the headline claims, the out-of-sample validation checks) in many
//! sampled worlds and reports how often
//! each check, fact and claim holds, with the spread of its effect and, for
//! global sampling, the world assumptions that drive it.
//!
//! - Worlds come from the sample seed ([`sample`]); world 0 is always the
//!   default world, the reference whose signs the summary compares against,
//!   and the summary counts the sampled worlds 1 to K only.
//! - `--set` assignments are conditions (lab #58): they apply in every
//!   world, the default world included, to the world's configuration after
//!   its sampled assumptions and before each variant's own change
//!   ([`world_configs`]), so a condition holds in every world and wins over
//!   a sampled value of the same path.
//! - Each world runs every variant of every selected fact or claim on the
//!   same seeds 1 to S, paired across variants and the same in every world, and
//!   the default design on those seeds as the world's baseline: a world is
//!   degenerate when the baseline's user share on its last day, averaged over
//!   the seeds, lies below [`DEGENERATE_USER_SHARE`]. The noisy facts and
//!   claims ([`is_noisy`]) run on seeds 1 to `--seeds-noisy` instead; a fact's
//!   variants run on the same seeds for all its checks, so noisiness is a
//!   property of the fact or claim, not of one check.
//! - The summary classes each failure of a check in a world as compatible
//!   with seed noise or clear ([`seed_noise`], [`noise_compatible`]), and at
//!   the level of a fact or claim, and in global mode marks
//!   the PRCC values beyond two standard errors and gives each check's
//!   rank-regression R2 ([`stats::rank_regression`]).
//! - A check that is reported and not required (lab #62: V1's time in the
//!   field's unit) keeps a row and shares of its own, marked "(reported)";
//!   its fact holds without it, and its failures do not class the fact's.
//!   `checks.csv` keeps its columns, so there the row is known by its label;
//!   `worlds.json` and `summary.json` name it with `reported_only`.
//! - Runs go through the runner's parallel batch (`runs::run_unique`) a chunk
//!   of worlds at a time, identical runs once (the default design is variant
//!   0 of several facts and claims); every run is a pure function of its
//!   configuration, so a command reproduces its files exactly. The files hold
//!   no times; the elapsed time goes to standard error.
//!
//! A battery is a list of [`Fact`]s with its full run size ([`Battery`]); a
//! new battery needs a variant of [`BatteryChoice`] and an entry in
//! [`batteries`]. The validation battery runs its judged checks, under the
//! integrity preset; its engagement-ranking twin is `incentive validate`'s
//! sensitivity and does not run here.

pub mod sample;
pub mod stats;

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::PathBuf;
use std::time::Instant;

use clap::ValueEnum;
use incentive_core::{
    Bound, CheckDetail, CheckResult, Config, Fact, FactRun, MetricId, facts, headline_claims,
    validation_battery,
};
use serde::Serialize;
use serde_json::{Value as Json, json};

use crate::error::CliError;
use crate::facts_cmd::mark;
use crate::report::{self, table};
use crate::runs;
use sample::{Kind, Plan, Ranges, Value, Varied};

/// User share below which a world is degenerate: on the last day of the
/// baseline (the default design), averaged over the seeds.
pub const DEGENERATE_USER_SHARE: f32 = 0.05;

/// A band end at least this large in magnitude stands in for infinity (the
/// headline claims' open bands use 1e9).
const OPEN_BOUND: f32 = 1.0e8;

/// Worlds whose runs go to the parallel batch together.
const CHUNK_WORLDS: usize = 8;

/// The facts and claims whose seed share exceeded 0.4 in lab #31's local run
/// (docs/validation.md, section 8, recommendation 4(d)): fact 2's second
/// check, fact 5, H5's wellbeing, V1's toxic share, V3's time and
/// engagement, V4, V5's extremes, V9 and V10. They run on `--seeds-noisy`
/// seeds.
pub const NOISY_LOCAL: [&str; 9] = [
    "outrage-learning",
    "harassment-exit",
    "H5",
    "V1",
    "V3",
    "V4",
    "V5",
    "V9",
    "V10",
];

/// The facts and claims noisy in lab #31's global run beside
/// [`NOISY_LOCAL`]: H7.
pub const NOISY_GLOBAL_EXTRA: [&str; 1] = ["H7"];

/// The noisiest checks, among [`NOISY_LOCAL`]: V3, V5 and V9, whose local
/// seed shares stayed 0.84 (V3's time), 0.82 (V5's extremes) and 0.59 at 4
/// seeds in milestone 2 (docs/validation.md, 5.2; lab #43). They run on
/// `--seeds-noisiest` seeds.
pub const NOISIEST: [&str; 3] = ["V3", "V5", "V9"];

/// The block of seeds each sampled world draws from: world `w` runs on
/// `w * SEED_BLOCK + 1` onwards (lab #46), far above any tier's seed count,
/// so the worlds' seeds never overlap and the default world's seeds (1 to
/// `--reference-seeds`) stay its own.
pub const SEED_BLOCK: u64 = 1000;

/// Whether a fact or claim, by id, runs on the noisy seeds in this mode.
pub fn is_noisy(mode: Mode, id: &str) -> bool {
    NOISY_LOCAL.contains(&id) || (mode == Mode::Global && NOISY_GLOBAL_EXTRA.contains(&id))
}

/// How worlds are sampled.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Mode {
    /// Multiplicative jitter around the defaults.
    Local,
    /// A Latin hypercube over the ranges to explore.
    Global,
}

impl Mode {
    /// The mode's name, as on the command line.
    pub fn name(self) -> &'static str {
        match self {
            Self::Local => "local",
            Self::Global => "global",
        }
    }
}

/// Which battery runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum BatteryChoice {
    /// The stylized facts (docs/model.md, section 15).
    Facts,
    /// The headline claims H1 to H7 and H9 (docs/model.md, 13.3 and 13.7;
    /// H8 was retired).
    Headline,
    /// The out-of-sample validation checks V1 to V10 (lab #31), under the
    /// integrity preset.
    Validation,
    /// Every battery.
    All,
}

impl BatteryChoice {
    /// The choice's name, as on the command line.
    pub fn name(self) -> &'static str {
        match self {
            Self::Facts => "facts",
            Self::Headline => "headline",
            Self::Validation => "validation",
            Self::All => "all",
        }
    }
}

/// A battery: facts or claims with the run size they are judged at.
#[derive(Clone, Copy, Debug)]
pub struct Battery {
    /// Short id, as on the command line.
    pub id: &'static str,
    /// The facts or claims.
    pub items: &'static [Fact],
    /// Individuals per run at full size.
    pub population: u32,
    /// Days per run at full size.
    pub days: u32,
}

/// The selected batteries, in order.
pub fn batteries(choice: BatteryChoice) -> Vec<Battery> {
    let facts_battery = Battery {
        id: "facts",
        items: facts(),
        population: 2_000,
        days: 365,
    };
    let headline = Battery {
        id: "headline",
        items: headline_claims(),
        population: 2_000,
        days: 365,
    };
    let validation = Battery {
        id: "validation",
        items: validation_battery(),
        population: 2_000,
        days: 365,
    };
    match choice {
        BatteryChoice::Facts => vec![facts_battery],
        BatteryChoice::Headline => vec![headline],
        BatteryChoice::Validation => vec![validation],
        BatteryChoice::All => vec![facts_battery, headline, validation],
    }
}

/// The options of `incentive robustness`.
#[derive(Clone, Debug)]
pub struct Options {
    /// Local or global sampling.
    pub mode: Mode,
    /// Sampled worlds, beside the default world.
    pub worlds: usize,
    /// Seeds 1 to this, paired across variants.
    pub seeds: u64,
    /// Seeds 1 to this for the noisy facts and claims ([`is_noisy`]);
    /// `None` runs them on `seeds` too.
    pub seeds_noisy: Option<u64>,
    /// Seeds 1 to this for the noisiest checks ([`NOISIEST`]); `None` runs
    /// them on the noisy seeds.
    pub seeds_noisiest: Option<u64>,
    /// Seeds 1 to this for every item and the baseline of the default world
    /// (world 0), so its effects are many-seed ones (lab #46); `None` runs
    /// it on the tiers' seeds like any other world.
    pub reference_seeds: Option<u64>,
    /// Seed of the world sampling.
    pub sample_seed: u64,
    /// Which battery.
    pub battery: BatteryChoice,
    /// Individuals per run instead of each battery's full size.
    pub population: Option<u32>,
    /// Days per run instead of each battery's full size.
    pub days: Option<u32>,
    /// Half-width of the local factor's range.
    pub jitter: f64,
    /// The global ranges: as documented, or revised by lab #31's rule.
    pub ranges: Ranges,
    /// Assignments `path=value` applied in every world, the default world
    /// included, after its sampled assumptions and before each variant's
    /// own change (lab #58); empty for none.
    pub set: Vec<String>,
    /// Output directory.
    pub out: Option<PathBuf>,
}

/// One check in one world.
#[derive(Clone, Debug, Serialize)]
struct CheckRecord {
    label: &'static str,
    /// The effect on the seed means.
    effect: f32,
    /// The effect from its neutral value ([`CheckDetail::direction`]).
    direction: f32,
    per_seed: Vec<f32>,
    bound: Bound,
    bound_text: String,
    in_band: bool,
    known_limit: bool,
    /// Reported and not required (lab #62); left out of JSON when it is not.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    reported_only: bool,
}

impl CheckRecord {
    /// Whether the check has to hold: neither a known limit nor reported
    /// only.
    fn required(&self) -> bool {
        !self.known_limit && !self.reported_only
    }
}

/// One fact or claim in one world.
#[derive(Clone, Debug, Serialize)]
struct ItemRecord {
    id: &'static str,
    /// Every required check lies in its band: every check that is neither a
    /// known limit nor reported only.
    holds: bool,
    checks: Vec<CheckRecord>,
}

/// One battery in one world.
#[derive(Clone, Debug, Serialize)]
struct BatteryRecord {
    battery: &'static str,
    population: u32,
    days: u32,
    baseline_user_share: f32,
    degenerate: bool,
    items: Vec<ItemRecord>,
}

/// One world.
#[derive(Clone, Debug, Serialize)]
struct WorldRecord {
    world: usize,
    reference: bool,
    values: BTreeMap<&'static str, Json>,
    batteries: Vec<BatteryRecord>,
}

/// Where a group's runs sit in a chunk's job list: `start + seed * k + v`,
/// for `seeds` seeds.
struct Slot {
    start: usize,
    variants: usize,
    seeds: usize,
}

impl Options {
    /// The seeds of the baseline and of the facts and claims that are not
    /// noisy: 1 to `seeds`.
    fn base_seeds(&self) -> Vec<u64> {
        (1..=self.seeds.max(1)).collect()
    }

    /// Seeds of the noisy facts and claims: 1 to `seeds_noisy`, or to
    /// `seeds` without it.
    fn noisy_seeds(&self) -> u64 {
        self.seeds_noisy.unwrap_or(self.seeds).max(1)
    }

    /// Seeds of the noisiest checks: 1 to `seeds_noisiest`, or to the noisy
    /// seeds without it.
    fn noisiest_seeds(&self) -> u64 {
        self.seeds_noisiest
            .unwrap_or_else(|| self.noisy_seeds())
            .max(1)
    }

    /// The seeds a fact or claim runs on, by id.
    fn seeds_of(&self, id: &str) -> Vec<u64> {
        if NOISIEST.contains(&id) {
            (1..=self.noisiest_seeds()).collect()
        } else if is_noisy(self.mode, id) {
            (1..=self.noisy_seeds()).collect()
        } else {
            self.base_seeds()
        }
    }

    /// Whether the noisy facts and claims run on other seeds than the rest.
    fn noisy_differs(&self) -> bool {
        self.noisy_seeds() != self.seeds.max(1)
    }

    /// Whether the noisiest checks run on other seeds than the noisy ones.
    fn noisiest_differs(&self) -> bool {
        self.noisiest_seeds() != self.noisy_seeds()
    }

    /// The seeds a fact or claim runs on in a world: in sampled world `w`
    /// its tier's seeds offset by `w` * [`SEED_BLOCK`], so no two worlds
    /// share seeds (lab #46); in the default world 1 to `reference_seeds`,
    /// or the tier's seeds without it.
    fn world_seeds(&self, world: usize, id: &str) -> Vec<u64> {
        self.in_world(world, self.seeds_of(id))
    }

    /// The baseline's seeds in a world, as [`Options::world_seeds`] for the
    /// base tier.
    fn baseline_seeds(&self, world: usize) -> Vec<u64> {
        self.in_world(world, self.base_seeds())
    }

    fn in_world(&self, world: usize, tier: Vec<u64>) -> Vec<u64> {
        match (world, self.reference_seeds) {
            (0, Some(r)) => (1..=r.max(1)).collect(),
            (0, None) => tier,
            (w, _) => tier
                .into_iter()
                .map(|s| w as u64 * SEED_BLOCK + s)
                .collect(),
        }
    }
}

/// `incentive robustness`.
pub fn robustness(options: &Options) -> Result<(), CliError> {
    if !(0.0..=1.0).contains(&options.jitter) {
        return Err(CliError::Explore(format!(
            "--jitter must lie in 0 to 1, not {}",
            options.jitter
        )));
    }
    let varied = sample::varied(options.ranges)?;
    let plan = match options.mode {
        Mode::Local => Plan::Local {
            jitter: options.jitter,
        },
        Mode::Global => Plan::Global,
    };
    let selected = batteries(options.battery);
    let seeds = options.base_seeds();
    let mut values = vec![default_values(&varied)];
    values.extend(sample::sample(
        &varied,
        plan,
        options.worlds,
        options.sample_seed,
    ));
    let configs = world_configs(&varied, &values, &options.set)?;
    let runs_of = |b: &Battery| FactRun {
        seeds: seeds.clone(),
        population: options.population.unwrap_or(b.population),
        days: options.days.unwrap_or(b.days),
    };
    print_header(options, &varied, &selected, &runs_of)?;

    let started = Instant::now();
    let mut records = Vec::with_capacity(configs.len());
    for (chunk_index, chunk) in configs.chunks(CHUNK_WORLDS).enumerate() {
        let first_world = chunk_index * CHUNK_WORLDS;
        let mut jobs: Vec<(Config, u64)> = Vec::new();
        let mut slots: Vec<Vec<(Slot, Vec<Slot>)>> = Vec::new();
        for (offset, world) in chunk.iter().enumerate() {
            let world_index = first_world + offset;
            let mut per_battery = Vec::new();
            for b in &selected {
                let run = runs_of(b);
                let baseline_seeds = options.baseline_seeds(world_index);
                let baseline = Slot {
                    start: jobs.len(),
                    variants: 1,
                    seeds: baseline_seeds.len(),
                };
                for &s in &baseline_seeds {
                    let mut c = world.clone();
                    c.run.seed = s;
                    c.run.population_size = run.population;
                    c.run.days = run.days;
                    c.run.tracked_agents = 0;
                    jobs.push((c, s));
                }
                let mut items = Vec::new();
                for item in b.items {
                    let item_seeds = options.world_seeds(world_index, item.id);
                    let slot = Slot {
                        start: jobs.len(),
                        variants: item.variants.len(),
                        seeds: item_seeds.len(),
                    };
                    for &s in &item_seeds {
                        for c in item.configs_from(world, &run, s) {
                            c.validate()?;
                            jobs.push((c, s));
                        }
                    }
                    items.push(slot);
                }
                per_battery.push((baseline, items));
            }
            slots.push(per_battery);
        }
        let (outputs, index) = runs::run_unique(&jobs)?;
        let history = |slot: &Slot, seed: usize, variant: usize| {
            &outputs[index[slot.start + seed * slot.variants + variant]].history
        };
        for (w, per_battery) in slots.iter().enumerate() {
            let world = first_world + w;
            let mut battery_records = Vec::new();
            for (b, (baseline, items)) in selected.iter().zip(per_battery) {
                let run = runs_of(b);
                let share = mean_f32(
                    (0..baseline.seeds)
                        .map(|s| last_value(history(baseline, s, 0), MetricId::UserShare)),
                );
                let mut item_records = Vec::new();
                for (item, slot) in b.items.iter().zip(items) {
                    let histories: Vec<Vec<_>> = (0..slot.variants)
                        .map(|v| {
                            (0..slot.seeds)
                                .map(|s| history(slot, s, v).clone())
                                .collect()
                        })
                        .collect();
                    item_records.push(item_record(item, item.evaluate_detailed(&histories)));
                }
                battery_records.push(BatteryRecord {
                    battery: b.id,
                    population: run.population,
                    days: run.days,
                    baseline_user_share: share,
                    degenerate: share < DEGENERATE_USER_SHARE,
                    items: item_records,
                });
            }
            records.push(WorldRecord {
                world,
                reference: world == 0,
                values: world_values(&varied, &configs[world])?,
                batteries: battery_records,
            });
        }
        eprintln!(
            "worlds {} to {} of 0 to {} done ({} runs, {} distinct), {:.0} s",
            first_world,
            first_world + chunk.len() - 1,
            configs.len() - 1,
            jobs.len(),
            outputs.len(),
            started.elapsed().as_secs_f32()
        );
    }
    let elapsed = started.elapsed().as_secs_f32();
    eprintln!(
        "{} worlds (the default world included) in {elapsed:.1} s, {:.1} s per world",
        records.len(),
        elapsed / records.len() as f32
    );

    let summary = summarise(options, &varied, &selected, &records);
    print_summary(&summary)?;
    let dir = out_dir(options);
    report::ensure_dir(&dir)?;
    let settings = settings_json(options, &varied, &selected, &runs_of);
    report::write_json(
        &dir.join("worlds.json"),
        &json!({"settings": settings, "worlds": records}),
    )?;
    report::write_file(&dir.join("worlds.csv"), &worlds_csv(&varied, &records))?;
    report::write_file(&dir.join("checks.csv"), &checks_csv(&records))?;
    report::write_json(
        &dir.join("summary.json"),
        &json!({"settings": settings, "summary": summary}),
    )?;
    report::write_file(
        &dir.join("summary.md"),
        &summary_md(options, &varied, &selected, &runs_of, &summary),
    )?;
    outln!("wrote {}", dir.display());
    Ok(())
}

/// Each world's configuration: its sampled assumptions, then the `--set`
/// assignments in order (lab #58). The assignments are the same in every
/// world, the default world included, so a condition holds everywhere and
/// wins over a sampled value of the same path; every variant's own change
/// applies on top of them ([`Fact::configs_from`]), as `validate` and
/// `facts` apply theirs. Without assignments the configurations are the
/// sampled ones.
fn world_configs(
    varied: &[Varied],
    values: &[Vec<Value>],
    set: &[String],
) -> Result<Vec<Config>, CliError> {
    values
        .iter()
        .map(|v| {
            let mut config = sample::world_config(varied, v)?;
            for assignment in set {
                config.set_assignment(assignment)?;
            }
            Ok(config)
        })
        .collect()
}

/// The varied assumptions a `--set` assignment holds at one value in every
/// world, by short name, in the order given.
fn held_by_set<'a>(varied: &'a [Varied], set: &[String]) -> Vec<&'a str> {
    set.iter()
        .filter_map(|assignment| {
            let path = assignment.split_once('=')?.0.trim();
            varied
                .iter()
                .find(|v| v.info.path == path)
                .map(|v| short(v.info.path))
        })
        .collect()
}

/// The `--set` conditions as a sentence for the header and the summary, or
/// `None` without one; `quote` wraps each assignment and name.
fn set_text(varied: &[Varied], set: &[String], quote: &str) -> Option<String> {
    if set.is_empty() {
        return None;
    }
    let quoted = |items: &mut dyn Iterator<Item = &str>| {
        items
            .map(|s| format!("{quote}{s}{quote}"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let mut text = format!(
        "Set in every world, the default world included, after its sampled assumptions and before each \
         variant's own change: {}.",
        quoted(&mut set.iter().map(String::as_str))
    );
    let held = held_by_set(varied, set);
    if !held.is_empty() {
        let _ = write!(
            text,
            " Of the varied assumptions, {} {} held at the set value in every world, whatever the sampling \
             rule says.",
            quoted(&mut held.iter().copied()),
            if held.len() == 1 { "is" } else { "are" }
        );
    }
    Some(text)
}

/// The default world's values.
fn default_values(varied: &[Varied]) -> Vec<Value> {
    varied
        .iter()
        .map(|v| match v.kind {
            Kind::Continuous { default, .. } => Value::Number(default),
            Kind::Categorical { default, .. } => Value::Choice(default),
        })
        .collect()
}

/// A world's values as its configuration holds them.
fn world_values(
    varied: &[Varied],
    config: &Config,
) -> Result<BTreeMap<&'static str, Json>, CliError> {
    varied
        .iter()
        .map(|v| {
            let value = config.get_path(v.info.path)?;
            let value = value.as_f64().map_or(value, |x| json!(sample::shortest(x)));
            Ok((short(v.info.path), value))
        })
        .collect()
}

/// A path without its `world.` or `population.` prefix.
fn short(path: &str) -> &str {
    path.strip_prefix("world.")
        .or_else(|| path.strip_prefix("population."))
        .unwrap_or(path)
}

fn last_value(history: &[incentive_core::DailyMetrics], id: MetricId) -> f32 {
    history.last().map_or(f32::NAN, |d| d.get(id))
}

fn mean_f32(values: impl Iterator<Item = f32>) -> f32 {
    let v: Vec<f32> = values.collect();
    if v.is_empty() {
        f32::NAN
    } else {
        v.iter().sum::<f32>() / v.len() as f32
    }
}

/// A band's ends, a bound standing in for infinity read as infinite.
fn open_ends(bound: Bound) -> (f32, f32) {
    let (low, high) = match bound {
        Bound::Above(t) => (t, f32::INFINITY),
        Bound::Below(t) => (f32::NEG_INFINITY, t),
        Bound::Between(a, b) => (a, b),
    };
    let open = |x: f32| x.abs() >= OPEN_BOUND;
    (
        if open(low) { f32::NEG_INFINITY } else { low },
        if open(high) { f32::INFINITY } else { high },
    )
}

/// A band as text: `> 0`, `< 0.01` or `0.15 to 0.6`.
fn bound_text(bound: Bound) -> String {
    let n = |x: f32| num(f64::from(x));
    match open_ends(bound) {
        (low, high) if low.is_infinite() && high.is_infinite() => "any".into(),
        (low, high) if high.is_infinite() => format!("> {}", n(low)),
        (low, high) if low.is_infinite() => format!("< {}", n(high)),
        (low, high) => format!("{} to {}", n(low), n(high)),
    }
}

fn item_record(item: &Fact, details: Vec<CheckDetail>) -> ItemRecord {
    let results: Vec<CheckResult> = details.iter().map(|d| d.result.clone()).collect();
    ItemRecord {
        id: item.id,
        holds: Fact::holds(&results),
        checks: details
            .into_iter()
            .map(|d| CheckRecord {
                label: d.result.label,
                effect: d.result.effect,
                direction: d.direction,
                per_seed: d.per_seed,
                bound: d.result.bound,
                bound_text: bound_text(d.result.bound),
                in_band: d.result.passed,
                known_limit: d.result.known_limit,
                reported_only: d.result.reported_only,
            })
            .collect(),
    }
}

/// Across worlds, one check.
#[derive(Clone, Debug, Serialize)]
struct CheckSummary {
    label: &'static str,
    bound: String,
    known_limit: bool,
    /// Reported and not required (lab #62); left out of JSON when it is not.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    reported_only: bool,
    reference_effect: f32,
    reference_in_band: bool,
    /// Share of the sampled worlds where the effect lies in its band.
    in_band_share: f64,
    /// The same over the non-degenerate worlds.
    in_band_share_nondegenerate: f64,
    /// Share of the sampled worlds whose direction has the reference's sign.
    same_sign_share: f64,
    /// The same over the non-degenerate worlds.
    same_sign_share_nondegenerate: f64,
    /// Quantiles of the effect over the sampled worlds with a value.
    median: f64,
    q05: f64,
    q95: f64,
    /// The same over the non-degenerate worlds.
    median_nondegenerate: f64,
    q05_nondegenerate: f64,
    q95_nondegenerate: f64,
    /// Sampled worlds with a value (not NaN).
    with_value: usize,
    /// Seed noise over the non-degenerate sampled worlds.
    noise: SeedNoise,
    /// The failing non-degenerate sampled worlds, by class.
    failures: FailureCounts,
    /// Global mode only: what drives the effect.
    #[serde(skip_serializing_if = "Option::is_none")]
    sensitivity: Option<Sensitivity>,
}

/// One world's value of a check, as the failure classes read it.
#[derive(Clone, Copy, Debug)]
pub struct WorldCheck<'a> {
    /// The effect on the seed means.
    pub effect: f32,
    /// The per-seed effects.
    pub per_seed: &'a [f32],
    /// The band.
    pub bound: Bound,
    /// Whether the effect lies in its band.
    pub in_band: bool,
}

/// A check's seed noise across worlds (docs/validation.md, 5.2).
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct SeedNoise {
    /// Seeds per world.
    pub seeds: usize,
    /// The seed SD: the SD of the per-seed effects within a world, robust
    /// over the worlds ([`stats::robust_sd`], lab #42): the median of the
    /// worlds' SDs over its normal consistency factor; NaN with one seed, and
    /// NaN when that median is 0 while some world's seeds spread (most
    /// worlds' seeds agree exactly, as for a share pinned at a bound, so no
    /// common seed SD exists and failures stay unclassed instead of all
    /// clear).
    pub seed_sd: f64,
    /// Worlds whose seeds agree exactly (a seed SD of 0), among those with a
    /// seed SD.
    pub zero_spread_worlds: usize,
    /// The SD of the per-seed effects within a world pooled over the worlds
    /// ([`stats::pooled_sd`]), the seed SD before lab #42: inflated by the
    /// few worlds whose spread is outlying (docs/validation.md, 5.3). Reported
    /// beside the seed SD, used for nothing.
    pub seed_sd_pooled: f64,
    /// The standard error of a world's seed mean: seed SD / sqrt(seeds).
    pub standard_error: f64,
    /// The seed share: the squared standard error over the variance of the
    /// worlds' effects, the part of the spread across worlds that seed noise
    /// alone would make (1 or more: no detectable effect of the world).
    pub seed_share: f64,
}

/// A check's seed noise over these worlds' values.
pub fn seed_noise(worlds: &[WorldCheck]) -> SeedNoise {
    let groups: Vec<Vec<f64>> = worlds
        .iter()
        .map(|w| w.per_seed.iter().map(|x| f64::from(*x)).collect())
        .collect();
    let seeds = worlds.iter().map(|w| w.per_seed.len()).max().unwrap_or(0);
    let pooled = stats::pooled_sd(&groups);
    let robust = stats::robust_sd(&groups);
    // A median of zeros while some world spreads: no common seed SD.
    let seed_sd = if robust == 0.0 && pooled > 0.0 {
        f64::NAN
    } else {
        robust
    };
    let zero_spread_worlds = groups
        .iter()
        .filter(|g| g.len() >= 2 && g.iter().all(|x| x.is_finite()) && stats::variance(g) == 0.0)
        .count();
    let standard_error = seed_sd / (seeds.max(1) as f64).sqrt();
    let effects: Vec<f64> = worlds.iter().map(|w| f64::from(w.effect)).collect();
    let between = stats::variance(&effects);
    SeedNoise {
        seeds,
        seed_sd,
        zero_spread_worlds,
        seed_sd_pooled: pooled,
        standard_error,
        seed_share: if between > 0.0 {
            standard_error.powi(2) / between
        } else {
            f64::NAN
        },
    }
}

/// Whether a world's failure of a check is compatible with seed noise: its
/// effect lies within two standard errors of the band
/// (docs/validation.md, 5.2), so the interval of the effect +- 2 SE overlaps
/// the band. `None` when the check holds, or when the effect or the standard
/// error is not a number.
pub fn noise_compatible(w: &WorldCheck, standard_error: f64) -> Option<bool> {
    if w.in_band || w.effect.is_nan() || standard_error.is_nan() {
        return None;
    }
    let (low, high) = open_ends(w.bound);
    let e = f64::from(w.effect);
    let distance = if e < f64::from(low) {
        f64::from(low) - e
    } else {
        e - f64::from(high)
    };
    Some(distance <= 2.0 * standard_error)
}

/// Failing worlds by class: compatible with seed noise, clear failures, and
/// those that cannot be classed (one seed, or no value).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct FailureCounts {
    /// Worlds where it fails.
    pub failing: usize,
    /// Of those, failures within seed noise.
    pub noise_compatible: usize,
    /// Of those, failures beyond seed noise.
    pub clear: usize,
    /// Of those, failures without a class.
    pub unclassified: usize,
}

impl FailureCounts {
    fn add(&mut self, class: Option<bool>) {
        self.failing += 1;
        match class {
            Some(true) => self.noise_compatible += 1,
            Some(false) => self.clear += 1,
            None => self.unclassified += 1,
        }
    }
}

/// An item's failure class in one world from its failing required checks'
/// classes (known limits and checks reported only left out): compatible
/// with noise when every one is, clear when one is clear, otherwise
/// unclassed.
fn item_class(classes: impl Iterator<Item = Option<bool>>) -> Option<bool> {
    let mut all = Some(true);
    for c in classes {
        match c {
            Some(false) => return Some(false),
            None => all = None,
            Some(true) => {}
        }
    }
    all
}

/// Across worlds, one fact or claim.
#[derive(Clone, Debug, Serialize)]
struct ItemSummary {
    id: &'static str,
    title: &'static str,
    reference_holds: bool,
    holds_share: f64,
    holds_share_nondegenerate: f64,
    /// Seeds per world.
    seeds: usize,
    /// Whether it runs on the noisy seeds.
    noisy: bool,
    /// The non-degenerate sampled worlds where it fails, by class: within
    /// noise when every failing required check is.
    failures: FailureCounts,
    checks: Vec<CheckSummary>,
}

/// Across worlds, one battery.
#[derive(Clone, Debug, Serialize)]
struct BatterySummary {
    battery: &'static str,
    worlds: usize,
    degenerate_worlds: usize,
    reference_degenerate: bool,
    items: Vec<ItemSummary>,
}

/// One assumption's rank correlations with a check's effect.
#[derive(Clone, Debug, Serialize)]
struct Driver {
    assumption: &'static str,
    spearman: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    prcc: Option<f64>,
    /// |PRCC| above two standard errors.
    #[serde(skip_serializing_if = "Option::is_none")]
    significant: Option<bool>,
}

/// A check's sensitivity to the varied assumptions (global mode).
#[derive(Clone, Debug, Serialize)]
struct Sensitivity {
    /// Non-degenerate worlds with a value, the observations.
    worlds: usize,
    /// Why PRCC is missing, when it is.
    #[serde(skip_serializing_if = "Option::is_none")]
    note: Option<String>,
    /// The standard error of a PRCC under no association,
    /// 1/sqrt(n - k - 2) (`stats::prcc_se`).
    #[serde(skip_serializing_if = "Option::is_none")]
    prcc_se: Option<f64>,
    /// The rank regression of the effect on every varied assumption.
    #[serde(skip_serializing_if = "Option::is_none")]
    rank_regression: Option<Fit>,
    /// The five largest by absolute PRCC, or by absolute Spearman without it.
    top: Vec<Driver>,
    /// Every continuous assumption, in catalogue order.
    all: Vec<Driver>,
    /// The median effect per choice of each categorical assumption.
    by_choice: BTreeMap<&'static str, BTreeMap<&'static str, (usize, f64)>>,
}

/// A rank regression's fit, for the summary.
#[derive(Clone, Copy, Debug, Serialize)]
struct Fit {
    r2: f64,
    adjusted_r2: f64,
    terms: usize,
}

/// Where a check sits in a world's record: battery, item, check.
#[derive(Clone, Copy, Debug)]
struct Index {
    bi: usize,
    ii: usize,
    ci: usize,
}

/// The parts of a check's record the summary reads.
#[derive(Clone, Copy, Debug)]
struct Point {
    effect: f32,
    direction: f32,
    in_band: bool,
}

impl Point {
    fn of(c: &CheckRecord) -> Self {
        Self {
            effect: c.effect,
            direction: c.direction,
            in_band: c.in_band,
        }
    }
}

fn world_check(c: &CheckRecord) -> WorldCheck<'_> {
    WorldCheck {
        effect: c.effect,
        per_seed: &c.per_seed,
        bound: c.bound,
        in_band: c.in_band,
    }
}

fn item_at(w: &WorldRecord, bi: usize, ii: usize) -> &ItemRecord {
    &w.batteries[bi].items[ii]
}

fn check_at(w: &WorldRecord, at: Index) -> &CheckRecord {
    &item_at(w, at.bi, at.ii).checks[at.ci]
}

fn share(flags: impl Iterator<Item = bool>) -> f64 {
    let (mut n, mut yes) = (0usize, 0usize);
    for f in flags {
        n += 1;
        yes += usize::from(f);
    }
    if n == 0 {
        f64::NAN
    } else {
        yes as f64 / n as f64
    }
}

fn sign(x: f32) -> Option<i8> {
    if x.is_nan() {
        None
    } else if x > 0.0 {
        Some(1)
    } else if x < 0.0 {
        Some(-1)
    } else {
        Some(0)
    }
}

fn summarise(
    options: &Options,
    varied: &[Varied],
    selected: &[Battery],
    records: &[WorldRecord],
) -> Vec<BatterySummary> {
    let reference = &records[0];
    let sampled = &records[1..];
    selected
        .iter()
        .enumerate()
        .map(|(bi, b)| {
            let degenerate: Vec<bool> =
                sampled.iter().map(|w| w.batteries[bi].degenerate).collect();
            let kept: Vec<&WorldRecord> = sampled
                .iter()
                .zip(&degenerate)
                .filter(|(_, d)| !**d)
                .map(|(w, _)| w)
                .collect();
            let items = b
                .items
                .iter()
                .enumerate()
                .map(|(ii, item)| {
                    let ref_item = &reference.batteries[bi].items[ii];
                    let item_of = |w: &WorldRecord| item_at(w, bi, ii).holds;
                    let checks = (0..item.checks.len())
                        .map(|ci| {
                            let rc = &ref_item.checks[ci];
                            let at = Index { bi, ii, ci };
                            let check_of = |w: &WorldRecord| Point::of(check_at(w, at));
                            let effects: Vec<f64> = sampled
                                .iter()
                                .map(|w| f64::from(check_of(w).effect))
                                .collect();
                            let nondeg: Vec<f64> = effects
                                .iter()
                                .zip(&degenerate)
                                .filter(|(_, d)| !**d)
                                .map(|(e, _)| *e)
                                .collect();
                            let ref_sign = sign(rc.direction);
                            let same = |w: &WorldRecord| {
                                ref_sign.is_some() && sign(check_of(w).direction) == ref_sign
                            };
                            let sensitivity = (options.mode == Mode::Global)
                                .then(|| sensitivity(varied, sampled, &degenerate, at));
                            let values: Vec<WorldCheck> =
                                kept.iter().map(|w| world_check(check_at(w, at))).collect();
                            let with_values: Vec<WorldCheck> = values
                                .iter()
                                .filter(|v| !v.effect.is_nan())
                                .copied()
                                .collect();
                            let noise = seed_noise(&with_values);
                            let mut failures = FailureCounts::default();
                            for v in values.iter().filter(|v| !v.in_band) {
                                failures.add(noise_compatible(v, noise.standard_error));
                            }
                            CheckSummary {
                                label: rc.label,
                                bound: rc.bound_text.clone(),
                                known_limit: rc.known_limit,
                                reported_only: rc.reported_only,
                                reference_effect: rc.effect,
                                reference_in_band: rc.in_band,
                                in_band_share: share(sampled.iter().map(|w| check_of(w).in_band)),
                                in_band_share_nondegenerate: share(
                                    sampled
                                        .iter()
                                        .zip(&degenerate)
                                        .filter(|(_, d)| !**d)
                                        .map(|(w, _)| check_of(w).in_band),
                                ),
                                same_sign_share: share(sampled.iter().map(same)),
                                same_sign_share_nondegenerate: share(
                                    sampled
                                        .iter()
                                        .zip(&degenerate)
                                        .filter(|(_, d)| !**d)
                                        .map(|(w, _)| same(w)),
                                ),
                                median: stats::quantile(&effects, 0.5),
                                q05: stats::quantile(&effects, 0.05),
                                q95: stats::quantile(&effects, 0.95),
                                median_nondegenerate: stats::quantile(&nondeg, 0.5),
                                q05_nondegenerate: stats::quantile(&nondeg, 0.05),
                                q95_nondegenerate: stats::quantile(&nondeg, 0.95),
                                with_value: effects.iter().filter(|e| !e.is_nan()).count(),
                                noise,
                                failures,
                                sensitivity,
                            }
                        })
                        .collect::<Vec<CheckSummary>>();
                    let mut failures = FailureCounts::default();
                    for w in kept.iter().filter(|w| !item_at(w, bi, ii).holds) {
                        let record = item_at(w, bi, ii);
                        failures.add(item_class(
                            record
                                .checks
                                .iter()
                                .zip(&checks)
                                .filter(|(c, _)| c.required() && !c.in_band)
                                .map(|(c, s)| {
                                    noise_compatible(&world_check(c), s.noise.standard_error)
                                }),
                        ));
                    }
                    ItemSummary {
                        id: item.id,
                        title: item.title,
                        reference_holds: ref_item.holds,
                        holds_share: share(sampled.iter().map(item_of)),
                        holds_share_nondegenerate: share(
                            sampled
                                .iter()
                                .zip(&degenerate)
                                .filter(|(_, d)| !**d)
                                .map(|(w, _)| item_of(w)),
                        ),
                        seeds: options.seeds_of(item.id).len(),
                        noisy: is_noisy(options.mode, item.id),
                        failures,
                        checks,
                    }
                })
                .collect();
            BatterySummary {
                battery: b.id,
                worlds: sampled.len(),
                degenerate_worlds: degenerate.iter().filter(|d| **d).count(),
                reference_degenerate: reference.batteries[bi].degenerate,
                items,
            }
        })
        .collect()
}

/// Spearman and, with enough worlds, PRCC between every varied continuous
/// assumption and a check's effect, over the non-degenerate worlds with a
/// value. The categorical assumptions enter PRCC as dummy controls and get
/// their median effect per choice.
fn sensitivity(
    varied: &[Varied],
    sampled: &[WorldRecord],
    degenerate: &[bool],
    at: Index,
) -> Sensitivity {
    let check_of = |w: &WorldRecord| Point::of(check_at(w, at));
    let used: Vec<&WorldRecord> = sampled
        .iter()
        .zip(degenerate)
        .filter(|(w, d)| !**d && !check_of(w).effect.is_nan())
        .map(|(w, _)| w)
        .collect();
    let y: Vec<f64> = used.iter().map(|w| f64::from(check_of(w).effect)).collect();
    let number = |w: &WorldRecord, path: &str| {
        w.values
            .get(short(path))
            .and_then(Json::as_f64)
            .unwrap_or(f64::NAN)
    };
    // An assumption whose range is one value (a number whose default is 0
    // under a rule that scales its default) is constant across worlds: it
    // drives nothing.
    let continuous: Vec<&Varied> = varied
        .iter()
        .filter(|v| matches!(v.kind, Kind::Continuous { .. }) && v.spans())
        .collect();
    let inputs: Vec<Vec<f64>> = continuous
        .iter()
        .map(|v| used.iter().map(|w| number(w, v.info.path)).collect())
        .collect();
    let mut controls = Vec::new();
    let mut by_choice = BTreeMap::new();
    for v in varied {
        if let Kind::Categorical { choices, .. } = v.kind {
            let chosen: Vec<Option<&str>> = used
                .iter()
                .map(|w| w.values.get(short(v.info.path)).and_then(Json::as_str))
                .collect();
            for c in choices.iter().skip(1) {
                controls.push(
                    chosen
                        .iter()
                        .map(|x| f64::from(u8::from(*x == Some(c.id))))
                        .collect(),
                );
            }
            let medians = choices
                .iter()
                .map(|c| {
                    let e: Vec<f64> = chosen
                        .iter()
                        .zip(&y)
                        .filter(|(x, _)| **x == Some(c.id))
                        .map(|(_, e)| *e)
                        .collect();
                    (c.id, (e.len(), stats::quantile(&e, 0.5)))
                })
                .collect();
            by_choice.insert(short(v.info.path), medians);
        }
    }
    let n = used.len();
    let spearman: Vec<f64> = inputs.iter().map(|x| stats::spearman(x, &y)).collect();
    let enough = n > varied.len() + 10;
    let prcc = enough.then(|| stats::prcc(&inputs, &controls, &y));
    let fit = enough.then(|| stats::rank_regression(&inputs, &controls, &y));
    let prcc_se = fit
        .map(|f| stats::prcc_se(f.n, f.terms))
        .filter(|se| !se.is_nan());
    let all: Vec<Driver> = continuous
        .iter()
        .enumerate()
        .map(|(j, v)| {
            let p = prcc.as_ref().map(|p| p[j]);
            Driver {
                assumption: short(v.info.path),
                spearman: spearman[j],
                prcc: p,
                significant: p
                    .zip(prcc_se)
                    .filter(|(p, _)| !p.is_nan())
                    .map(|(p, se)| p.abs() > 2.0 * se),
            }
        })
        .collect();
    let mut top = all.clone();
    let key = |d: &Driver| {
        let k = d.prcc.unwrap_or(d.spearman).abs();
        if k.is_nan() { -1.0 } else { k }
    };
    top.sort_by(|a, b| key(b).total_cmp(&key(a)));
    top.truncate(5);
    Sensitivity {
        worlds: n,
        note: (!enough).then(|| {
            format!(
                "PRCC needs more than {} usable worlds (the {} varied assumptions plus 10); {n} here, \
                 so Spearman alone",
                varied.len() + 10,
                varied.len()
            )
        }),
        prcc_se,
        rank_regression: fit.map(|f| Fit {
            r2: f.r2,
            adjusted_r2: f.adjusted_r2,
            terms: f.terms,
        }),
        top,
        all,
        by_choice,
    }
}

fn fmt(x: f64, digits: usize) -> String {
    if x.is_nan() {
        "-".into()
    } else {
        format!("{x:.digits$}")
    }
}

fn pct(x: f64) -> String {
    if x.is_nan() {
        "-".into()
    } else {
        format!("{:.0}%", 100.0 * x)
    }
}

/// The output directory: `--out`, or `exports/robustness/<mode>-<sample
/// seed>`, with `-documented` or `-plausible` for those global ranges.
fn out_dir(options: &Options) -> PathBuf {
    options.out.clone().unwrap_or_else(|| {
        report::default_out(&format!(
            "robustness/{}-{}{}",
            options.mode.name(),
            options.sample_seed,
            match (options.mode, options.ranges) {
                (Mode::Global, Ranges::Documented) => "-documented",
                (Mode::Global, Ranges::Plausible) => "-plausible",
                _ => "",
            }
        ))
    })
}

/// The command that reproduces the run, its output directory included.
fn command_text(options: &Options) -> String {
    let mut c = format!(
        "incentive robustness --mode {} --worlds {} --seeds {} --sample-seed {} --battery {}",
        options.mode.name(),
        options.worlds,
        options.seeds.max(1),
        options.sample_seed,
        options.battery.name()
    );
    if let Some(n) = options.seeds_noisy {
        let _ = write!(c, " --seeds-noisy {}", n.max(1));
    }
    if let Some(n) = options.seeds_noisiest {
        let _ = write!(c, " --seeds-noisiest {}", n.max(1));
    }
    if let Some(n) = options.reference_seeds {
        let _ = write!(c, " --reference-seeds {}", n.max(1));
    }
    match options.mode {
        Mode::Local => {
            let _ = write!(c, " --jitter {}", options.jitter);
        }
        Mode::Global => {
            let _ = write!(c, " --ranges {}", options.ranges.name());
        }
    }
    if let Some(p) = options.population {
        let _ = write!(c, " --population {p}");
    }
    if let Some(d) = options.days {
        let _ = write!(c, " --days {d}");
    }
    for assignment in &options.set {
        let _ = write!(c, " --set {assignment}");
    }
    let _ = write!(c, " --out {}", report::out_arg(&out_dir(options)));
    c
}

/// The sampling rule of an assumption in this mode, as text.
fn rule_text(options: &Options, v: &Varied) -> (String, String) {
    match (options.mode, v.kind) {
        (
            Mode::Local,
            Kind::Continuous {
                default, catalogue, ..
            },
        ) => {
            if default == 0.0 {
                ("default (0: mechanism off)".into(), "-".into())
            } else {
                let (a, b) = (
                    default * (1.0 - options.jitter),
                    default * (1.0 + options.jitter),
                );
                let (lo, hi) = (a.min(b).max(catalogue.0), a.max(b).min(catalogue.1));
                (
                    format!(
                        "x U({:.2}, {:.2})",
                        1.0 - options.jitter,
                        1.0 + options.jitter
                    ),
                    format!("{} to {}", num(lo), num(hi)),
                )
            }
        }
        (Mode::Local, Kind::Categorical { .. }) => ("default (categorical)".into(), "-".into()),
        (Mode::Global, Kind::Continuous { global, source, .. }) => (
            format!("Latin hypercube, {}", source.label()),
            format!("{} to {}", num(global.0), num(global.1)),
        ),
        (Mode::Global, Kind::Categorical { choices, drawn, .. }) if drawn => (
            "uniform choice".into(),
            choices.iter().map(|c| c.id).collect::<Vec<_>>().join(", "),
        ),
        (
            Mode::Global,
            Kind::Categorical {
                choices, default, ..
            },
        ) => (
            "default (categorical, held under the plausible ranges)".into(),
            choices[default].id.to_string(),
        ),
    }
}

/// The plausible rule of an assumption, as short text for the rule table.
fn plausible_text(v: &Varied) -> &'static str {
    match (v.kind, sample::plausible_rule(v.info.path)) {
        (Kind::Categorical { .. }, _) => "held (categorical)",
        (_, Some(sample::PlausibleRule::Scale)) => "scale",
        (_, Some(sample::PlausibleRule::Share)) => "share or weight",
        (_, Some(sample::PlausibleRule::LeaveThreshold)) => "leave threshold",
        (_, Some(sample::PlausibleRule::Population)) => "population",
        (_, None) => "unclassified",
    }
}

/// Which seeds each world draws (lab #46): the sampled worlds' blocks and the
/// default world's seeds.
fn seed_scheme_text(options: &Options) -> String {
    let reference = match options.reference_seeds {
        Some(r) => format!("on seeds 1 to {} for every item", r.max(1)),
        None => "on the tiers' seeds 1 onwards".to_string(),
    };
    format!(
        "Each sampled world w runs on the tiers' seeds offset by w x {SEED_BLOCK}, so no two worlds \
         share seeds; the default world runs {reference}."
    )
}

/// The seeds as text: `1 to S`, the noisy items' when they differ, and the
/// noisiest items' when theirs differ from the noisy ones'.
fn seeds_text(options: &Options, quote: &str) -> String {
    let mut text = format!("seeds 1 to {}", options.seeds.max(1));
    let split = options.noisiest_differs();
    if options.noisy_differs() {
        let noisy: Vec<String> = NOISY_LOCAL
            .iter()
            .chain(NOISY_GLOBAL_EXTRA.iter())
            .filter(|id| is_noisy(options.mode, id) && !(split && NOISIEST.contains(id)))
            .map(|id| format!("{quote}{id}{quote}"))
            .collect();
        let _ = write!(
            text,
            ", 1 to {} for the noisy facts and claims ({})",
            options.noisy_seeds(),
            noisy.join(", ")
        );
    }
    if split {
        let noisiest: Vec<String> = NOISIEST
            .iter()
            .map(|id| format!("{quote}{id}{quote}"))
            .collect();
        let _ = write!(
            text,
            ", 1 to {} for the noisiest ({})",
            options.noisiest_seeds(),
            noisiest.join(", ")
        );
    }
    text
}

/// A number in its shortest form.
fn num(x: f64) -> String {
    let s = format!("{:.6}", x);
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".into() } else { s.to_string() }
}

fn default_text(v: &Varied) -> String {
    match v.kind {
        Kind::Continuous { default, .. } => num(default),
        Kind::Categorical {
            choices, default, ..
        } => choices[default].id.to_string(),
    }
}

fn print_header(
    options: &Options,
    varied: &[Varied],
    selected: &[Battery],
    runs_of: &dyn Fn(&Battery) -> FactRun,
) -> Result<(), CliError> {
    let sizes: Vec<String> = selected
        .iter()
        .map(|b| {
            let r = runs_of(b);
            format!("{} at N = {}, {} days", b.id, r.population, r.days)
        })
        .collect();
    outln!(
        "Robustness, {} mode: the default world and {} sampled worlds (sample seed {}), paired {}; {}. {}",
        options.mode.name(),
        options.worlds,
        options.sample_seed,
        seeds_text(options, ""),
        sizes.join("; "),
        seed_scheme_text(options)
    );
    if let Some(text) = set_text(varied, &options.set, "") {
        outln!("{text}");
    }
    let names: Vec<&str> = varied.iter().map(|v| short(v.info.path)).collect();
    outln!(
        "Varied ({}): {}.\nKept at their defaults: {} (the checking habits, the interruption cost and the \
         session length change the model's time scale: docs/model.md, 6.1, 11 and 13.2, lab #35; the Outrage \
         level's two assumptions are lab #78's diagnostic levers, their ranges unset until a model round), and \
         every run and design setting and the rest of the population.",
        varied.len(),
        names.join(", "),
        sample::EXCLUDED
            .iter()
            .map(|p| short(p))
            .collect::<Vec<_>>()
            .join(", ")
    );
    match options.mode {
        Mode::Local => {
            let kept: Vec<&str> = varied
                .iter()
                .filter(|v| !v.jittered())
                .map(|v| short(v.info.path))
                .collect();
            outln!(
                "Local: each varied number with a nonzero default times U({:.2}, {:.2}), clamped to its \
                 catalogue range; kept at their defaults: {} (default 0, a mechanism off, or categorical).\n",
                1.0 - options.jitter,
                1.0 + options.jitter,
                kept.join(", ")
            );
        }
        Mode::Global => outln!(
            "Global: a Latin hypercube over each number's range; {}. {}\n",
            categorical_text(options.ranges),
            ranges_text(options.ranges, varied, "")
        ),
    }
    Ok(())
}

/// The global ranges in use, as a sentence listing the assumptions by where
/// their range comes from; `quote` wraps each name.
fn ranges_text(ranges: Ranges, varied: &[Varied], quote: &str) -> String {
    use sample::RangeSource as S;
    let rule = match ranges {
        Ranges::Documented => {
            "Ranges as documented in docs/model.md, section 11, before lab #31 (`--ranges \
            documented`)"
        }
        Ranges::Revised => {
            "Ranges revised by lab #31's rule with lab #35's judgement ranges (`--ranges revised`, \
            docs/model.md, section 11)"
        }
        Ranges::Plausible => {
            "Plausible ranges by lab #35's rule (`--ranges plausible`, docs/model.md, section 11)"
        }
    };
    use sample::PlausibleRule as P;
    let groups: Vec<String> = [
        S::Docs,
        S::DocsClipped,
        S::Catalogue,
        S::Scaled,
        S::DefaultThirds,
        S::Population,
        S::Judgement,
        S::Plausible(P::Scale),
        S::Plausible(P::Share),
        S::Plausible(P::LeaveThreshold),
        S::Plausible(P::Population),
        S::Unclassified,
    ]
    .iter()
    .filter_map(|&src| {
        let names: Vec<String> = varied
            .iter()
            .filter(|v| matches!(v.kind, Kind::Continuous { source, .. } if source == src))
            .map(|v| format!("{quote}{}{quote}", short(v.info.path)))
            .collect();
        match (src, names.is_empty()) {
            (_, true) => None,
            (S::Docs, false) => Some(format!("{} from section 11", names.len())),
            (_, false) => Some(format!("{}: {}", src.label(), names.join(", "))),
        }
    })
    .collect();
    let fixed: Vec<String> = varied
        .iter()
        .filter(|v| matches!(v.kind, Kind::Continuous { .. }) && !v.spans())
        .map(|v| format!("{quote}{}{quote}", short(v.info.path)))
        .collect();
    let mut text = format!("{rule}: {}.", groups.join("; "));
    if !fixed.is_empty() {
        text.push_str(&format!(
            " A range of one value keeps {} at its default in every world.",
            fixed.join(", ")
        ));
    }
    text
}

/// How global mode treats the categorical assumptions under these ranges.
fn categorical_text(ranges: Ranges) -> &'static str {
    match ranges {
        Ranges::Plausible => "categorical assumptions kept at their defaults",
        _ => "categorical assumptions drawn uniformly",
    }
}

/// A check's or item's failure classes as text: `failing (noise, clear)`,
/// with the unclassed count where there is one.
fn failures_text(f: &FailureCounts) -> String {
    if f.failing == 0 {
        return "0".into();
    }
    let mut t = format!("{} ({}, {}", f.failing, f.noise_compatible, f.clear);
    if f.unclassified > 0 {
        let _ = write!(t, ", {} unclassed", f.unclassified);
    }
    t.push(')');
    t
}

fn print_summary(summary: &[BatterySummary]) -> Result<(), CliError> {
    for b in summary {
        outln!(
            "{}: {} sampled worlds, {} degenerate (user share below {DEGENERATE_USER_SHARE} on the baseline's \
             last day){}",
            b.battery,
            b.worlds,
            b.degenerate_worlds,
            if b.reference_degenerate {
                "; the default world is degenerate at this size"
            } else {
                ""
            }
        );
        let mut rows = Vec::new();
        for item in &b.items {
            rows.push(vec![
                format!(
                    "{}: holds{}",
                    item.id,
                    if item.noisy {
                        format!(" ({} seeds)", item.seeds)
                    } else {
                        String::new()
                    }
                ),
                if item.reference_holds { "yes" } else { "no" }.into(),
                pct(item.holds_share),
                pct(item.holds_share_nondegenerate),
                String::new(),
                failures_text(&item.failures),
                String::new(),
            ]);
            for c in &item.checks {
                rows.push(vec![
                    format!(
                        "  {}{}",
                        truncate(c.label, 64),
                        mark(c.known_limit, c.reported_only)
                    ),
                    format!(
                        "{} {}",
                        fmt(f64::from(c.reference_effect), 3),
                        if c.reference_in_band { "in" } else { "out" }
                    ),
                    pct(c.in_band_share),
                    pct(c.in_band_share_nondegenerate),
                    pct(c.same_sign_share),
                    failures_text(&c.failures),
                    format!(
                        "{} [{}, {}]",
                        fmt(c.median, 3),
                        fmt(c.q05, 3),
                        fmt(c.q95, 3)
                    ),
                ]);
            }
        }
        out!(
            "{}",
            table(
                &[
                    "item and check",
                    "default",
                    "holds",
                    "non-degen.",
                    "sign",
                    "fails (noise, clear)",
                    "median [5%, 95%]"
                ],
                &rows
            )
        );
        outln!("");
    }
    outln!(
        "\"default\" is the default world's effect and whether it lies in its band; \"holds\" the share of \
         sampled worlds in which the check lies in its band (a fact or claim: every check that is not a known \
         limit), also over the non-degenerate worlds; \"sign\" the share whose effect lies on the default \
         world's side of its neutral value (0, 1 for a ratio or for a ratio or share read as a mean); \
         \"fails\" the non-degenerate worlds where it fails, those within two standard errors of a world's \
         seed mean of the band (noise) and the clear failures (a fact or claim is within noise when every \
         failing check is); then the effect's quantiles."
    );
    if has_reported(summary) {
        outln!("{REPORTED_NOTE}");
    }
    Ok(())
}

/// What the mark of a check that is reported and not required means, for
/// the summaries of a battery that has one (lab #62).
const REPORTED_NOTE: &str = "A check marked \"(reported)\" is reported and not required: it is judged \
    and counted like any other check on its own row, but its fact or claim holds without it, its failures \
    do not class the fact's or claim's, and it is no known limit.";

/// Whether any check of these batteries is reported and not required.
fn has_reported(summary: &[BatterySummary]) -> bool {
    summary
        .iter()
        .flat_map(|b| &b.items)
        .flat_map(|i| &i.checks)
        .any(|c| c.reported_only)
}

fn truncate(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        s.to_string()
    } else {
        format!("{}...", s.chars().take(n - 3).collect::<String>())
    }
}

fn settings_json(
    options: &Options,
    varied: &[Varied],
    selected: &[Battery],
    runs_of: &dyn Fn(&Battery) -> FactRun,
) -> Json {
    let assumptions: Vec<Json> = varied
        .iter()
        .map(|v| {
            let (rule, range) = rule_text(options, v);
            let mut entry = json!({
                "assumption": short(v.info.path),
                "default": default_text(v),
                "rule": rule,
                "range": range,
                "plausible_rule": plausible_text(v),
            });
            if let Kind::Continuous {
                catalogue,
                global,
                source,
                ..
            } = v.kind
            {
                entry["catalogue_range"] = json!([catalogue.0, catalogue.1]);
                entry["global_range"] = json!([global.0, global.1]);
                entry["global_range_source"] = json!(source);
                entry["jittered_in_local_mode"] = json!(v.jittered());
            }
            entry
        })
        .collect();
    let mut settings = json!({
        "command": command_text(options),
        "mode": options.mode.name(),
        "worlds": options.worlds,
        "seeds": options.base_seeds(),
        "seeds_noisy": (1..=options.noisy_seeds()).collect::<Vec<u64>>(),
        "noisy_items": NOISY_LOCAL.iter().chain(NOISY_GLOBAL_EXTRA.iter())
            .filter(|id| is_noisy(options.mode, id)).collect::<Vec<_>>(),
        "seeds_noisiest": (1..=options.noisiest_seeds()).collect::<Vec<u64>>(),
        "noisiest_items": NOISIEST,
        "seed_block": SEED_BLOCK,
        "reference_seeds": options.reference_seeds,
        "sample_seed": options.sample_seed,
        "jitter": (options.mode == Mode::Local).then_some(options.jitter),
        "ranges": (options.mode == Mode::Global).then_some(options.ranges),
        "batteries": selected.iter().map(|b| {
            let r = runs_of(b);
            json!({"battery": b.id, "population": r.population, "days": r.days,
                   "items": b.items.iter().map(|i| json!({"id": i.id, "title": i.title, "reference": i.reference}))
                       .collect::<Vec<_>>()})
        }).collect::<Vec<_>>(),
        "degenerate_user_share": DEGENERATE_USER_SHARE,
        "excluded": sample::EXCLUDED.iter().map(|p| short(p)).collect::<Vec<_>>(),
        "varied": assumptions,
    });
    // The conditions (lab #58), named only when there are any, so a run
    // without them writes the settings it always wrote.
    if !options.set.is_empty() {
        settings["set"] = json!(options.set);
        settings["held_by_set"] = json!(held_by_set(varied, &options.set));
    }
    settings
}

fn csv_cell(text: &str) -> String {
    if text.contains([',', '"', '\n']) {
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        text.to_string()
    }
}

fn json_cell(v: Option<&Json>) -> String {
    match v {
        Some(Json::String(s)) => csv_cell(s),
        Some(Json::Number(n)) => n.to_string(),
        Some(other) => csv_cell(&other.to_string()),
        None => String::new(),
    }
}

fn f32_cell(x: f32) -> String {
    if x.is_nan() {
        String::new()
    } else {
        x.to_string()
    }
}

/// One row per world: its values, then each battery's baseline user share
/// and degenerate flag.
fn worlds_csv(varied: &[Varied], records: &[WorldRecord]) -> String {
    let mut out = String::from("world,reference");
    for v in varied {
        let _ = write!(out, ",{}", short(v.info.path));
    }
    if let Some(first) = records.first() {
        for b in &first.batteries {
            let _ = write!(out, ",{0}_baseline_user_share,{0}_degenerate", b.battery);
        }
    }
    out.push('\n');
    for w in records {
        let _ = write!(out, "{},{}", w.world, w.reference);
        for v in varied {
            let _ = write!(out, ",{}", json_cell(w.values.get(short(v.info.path))));
        }
        for b in &w.batteries {
            let _ = write!(out, ",{},{}", f32_cell(b.baseline_user_share), b.degenerate);
        }
        out.push('\n');
    }
    out
}

/// One row per world and check; per-seed effects joined by `;`.
fn checks_csv(records: &[WorldRecord]) -> String {
    let mut out = String::from(
        "world,reference,battery,degenerate,item,item_holds,check,label,known_limit,effect,direction,low,high,\
         in_band,per_seed\n",
    );
    for w in records {
        for b in &w.batteries {
            for item in &b.items {
                for (ci, c) in item.checks.iter().enumerate() {
                    let (low, high) = open_ends(c.bound);
                    let per_seed: Vec<String> = c.per_seed.iter().map(|x| f32_cell(*x)).collect();
                    let _ = writeln!(
                        out,
                        "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                        w.world,
                        w.reference,
                        b.battery,
                        b.degenerate,
                        item.id,
                        item.holds,
                        ci + 1,
                        csv_cell(c.label),
                        c.known_limit,
                        f32_cell(c.effect),
                        f32_cell(c.direction),
                        low,
                        high,
                        c.in_band,
                        per_seed.join(";")
                    );
                }
            }
        }
    }
    out
}

fn summary_md(
    options: &Options,
    varied: &[Varied],
    selected: &[Battery],
    runs_of: &dyn Fn(&Battery) -> FactRun,
    summary: &[BatterySummary],
) -> String {
    let mut md = String::from("# Robustness\n\n");
    let sizes: Vec<String> = selected
        .iter()
        .map(|b| {
            let r = runs_of(b);
            format!("{} at `N = {}`, {} days", b.id, r.population, r.days)
        })
        .collect();
    let _ = writeln!(
        md,
        "Generated by `{}`: the default world (world 0, the reference) and {} sampled worlds, {} paired \
         across variants (a fact's variants run on the same seeds for all its checks, so a fact or claim is \
         noisy as a whole); {}. {} A check holds in a world when its effect on the seed means lies in its \
         band; a fact or claim when every check that is not a known limit holds. A world is degenerate when \
         the default design's user share on its last day, averaged over the {} seeds of its baseline, lies \
         below {}.\n",
        command_text(options),
        options.worlds,
        seeds_text(options, "`"),
        sizes.join("; "),
        seed_scheme_text(options),
        options.seeds.max(1),
        DEGENERATE_USER_SHARE
    );
    if let Some(text) = set_text(varied, &options.set, "`") {
        let _ = writeln!(md, "{text}\n");
    }
    let _ = writeln!(
        md,
        "## Varied assumptions\n\n{} varied: the world assumptions and two population settings, the troll \
         share and the bot share. Kept at their defaults: {} (the checking habits and the interruption cost, \
         off by the owner's decision, docs/model.md 6.1 and 13.2, and the session length, held by lab #35: \
         all three change the model's time scale; the Outrage level's two assumptions, lab #78's diagnostic \
         levers, their ranges unset until a model round), and every run and design setting and the rest of \
         the population.{}\n",
        varied.len(),
        sample::EXCLUDED
            .iter()
            .map(|p| format!("`{}`", short(p)))
            .collect::<Vec<_>>()
            .join(", "),
        match options.mode {
            Mode::Local => format!(
                " Local mode multiplies each number with a nonzero default by U({:.2}, {:.2}) and clamps it \
                 to its catalogue range; assumptions whose default is 0 (a mechanism off) and categorical \
                 ones keep their defaults.",
                1.0 - options.jitter,
                1.0 + options.jitter
            ),
            Mode::Global => format!(
                " Global mode draws a Latin hypercube over each number's range; {}. {}",
                categorical_text(options.ranges),
                ranges_text(options.ranges, varied, "`")
            ),
        }
    );
    md.push_str(
        "\"Plausible class\" is the rule that gives each number its plausible range (lab #35): a positive \
         scale gets default/1.5 to 1.5 x default, a share or weight in [0, 1] default +- 0.15 (clamped), the \
         leave threshold -0.05 to 0.05, a population setting default/1.5 to 1.5 x default.\n\n\
         | Assumption | Default | Plausible class | Rule | Range |\n| --- | --- | --- | --- | --- |\n",
    );
    for v in varied {
        let (rule, range) = rule_text(options, v);
        let _ = writeln!(
            md,
            "| `{}` | {} | {} | {} | {} |",
            short(v.info.path),
            default_text(v),
            plausible_text(v),
            rule,
            range
        );
    }
    for b in summary {
        let _ = writeln!(
            md,
            "\n## Battery: {}\n\n{} sampled worlds, {} degenerate{}. \"Default\" is the default world's effect; \
             \"holds\" the share of sampled worlds where the check, fact or claim holds, over all and over \
             the non-degenerate worlds; \"sign\" the share whose effect lies on the default world's side of \
             its neutral value (0, 1 for a ratio or for a ratio or share read as a mean); then the effect's \
             median and 5% and 95% quantiles over all sampled worlds. \"Seeds\" is the seeds per world. \
             \"Failing\" counts the non-degenerate worlds where it fails; a failure is noise-compatible when \
             the world's effect lies within two standard errors of its band, so that the interval of the \
             effect +- 2 SE overlaps the band, and clear otherwise (docs/validation.md, 5.2). The SE is \
             the seed SD over sqrt(seeds), the seed SD a robust SD of the per-seed effects within a world \
             over the non-degenerate worlds with a value: the median of the worlds' SDs over its normal \
             consistency factor (0.674 for 2 seeds, 0.888 for 4, 0.952 for 8), so the few worlds where a \
             ratio's denominator nears 0 do not inflate it as they inflate a pooled SD (docs/validation.md, \
             5.3; summary.json keeps the pooled SD beside it). A fact or claim fails within noise when every \
             failing check that is not a known limit does. Without a seed SD a failure is unclassed: with \
             one seed, or where most worlds' seeds agree exactly while some spread, so the median is 0 \
             (summary.json counts the worlds whose seeds agree). One SE serves every world, so \"clear\" \
             means beyond the typical world's seed noise. \"Seed share\" is the squared SE over the \
             variance of the worlds' effects: the part of their spread that seed noise alone would make.\n",
            b.battery,
            b.worlds,
            b.degenerate_worlds,
            if b.reference_degenerate {
                "; the default world itself is degenerate at this size"
            } else {
                ""
            }
        );
        if has_reported(std::slice::from_ref(b)) {
            let _ = writeln!(md, "{REPORTED_NOTE}\n");
        }
        md.push_str(
            "| Item | Check | Bound | Default | Holds | Non-degenerate | Sign | Seeds | Failing | \
             Noise-compatible | Clear | Seed share | Median | 5% | 95% |\n\
             | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |\n",
        );
        let unclassed = |f: &FailureCounts| {
            if f.unclassified > 0 {
                format!(" ({} unclassed)", f.unclassified)
            } else {
                String::new()
            }
        };
        for item in &b.items {
            let f = &item.failures;
            let _ = writeln!(
                md,
                "| **{}** | {} | | {} | {} | {} | | {}{} | {}{} | {} | {} | | | | |",
                item.id,
                item.title,
                if item.reference_holds {
                    "holds"
                } else {
                    "fails"
                },
                pct(item.holds_share),
                pct(item.holds_share_nondegenerate),
                item.seeds,
                if item.noisy { " (noisy)" } else { "" },
                f.failing,
                unclassed(f),
                f.noise_compatible,
                f.clear
            );
            for c in &item.checks {
                let f = &c.failures;
                let _ = writeln!(
                    md,
                    "| | {}{} | {} | {:.4} ({}) | {} | {} | {} | {} | {}{} | {} | {} | {} | {} | {} | {} |",
                    c.label,
                    mark(c.known_limit, c.reported_only),
                    c.bound,
                    c.reference_effect,
                    if c.reference_in_band { "in" } else { "out" },
                    pct(c.in_band_share),
                    pct(c.in_band_share_nondegenerate),
                    pct(c.same_sign_share),
                    c.noise.seeds,
                    f.failing,
                    unclassed(f),
                    f.noise_compatible,
                    f.clear,
                    fmt(c.noise.seed_share, 2),
                    fmt(c.median, 4),
                    fmt(c.q05, 4),
                    fmt(c.q95, 4)
                );
            }
        }
        if options.mode == Mode::Global {
            let _ = writeln!(
                md,
                "\n### Sensitivity: {}\n\nPer check, the five varied assumptions with the largest absolute \
                 partial rank correlation (PRCC) with the effect, or the largest absolute Spearman \
                 correlation where there are too few worlds for PRCC, over the non-degenerate worlds with a \
                 value. A PRCC marked * lies beyond two standard errors from 0, the SE being \
                 1/sqrt(n - k - 2) for n worlds and k regression terms (Fisher's for a partial correlation \
                 with k - 1 columns held fixed). With no association at all, about one assumption in 22 \
                 (4.55%) lies beyond two standard errors by chance, so a lone mark is weak evidence. R2 is \
                 that of the rank regression of the effect on every \
                 varied assumption and the categorical dummies, plain and adjusted for the k terms: the \
                 share of the effect's rank variance that additive monotone effects explain. Every \
                 assumption's values are in summary.json.\n",
                b.battery
            );
            for item in &b.items {
                for c in &item.checks {
                    let Some(s) = &c.sensitivity else { continue };
                    let _ = writeln!(md, "**{}**, {} ({} worlds)", item.id, c.label, s.worlds);
                    if let Some(note) = &s.note {
                        let _ = writeln!(md, "\n{note}.");
                    }
                    if let Some(fit) = &s.rank_regression {
                        let significant =
                            s.all.iter().filter(|d| d.significant == Some(true)).count();
                        // The two-sided chance that a standard normal lies beyond 2.
                        let by_chance = 0.0455 * s.all.len() as f64;
                        let _ = writeln!(
                            md,
                            "\nRank-regression R2 {} (adjusted {}, k = {}); PRCC SE {}, {} of {} assumptions \
                             beyond 2 SE (about {} by chance alone).",
                            fmt(fit.r2, 3),
                            fmt(fit.adjusted_r2, 3),
                            fit.terms,
                            s.prcc_se.map_or("-".into(), |se| fmt(se, 3)),
                            significant,
                            s.all.len(),
                            fmt(by_chance, 1)
                        );
                    }
                    md.push_str("\n| Assumption | PRCC | Spearman |\n| --- | --- | --- |\n");
                    for d in &s.top {
                        let _ = writeln!(
                            md,
                            "| `{}` | {}{} | {} |",
                            d.assumption,
                            d.prcc.map_or("-".into(), |p| fmt(p, 3)),
                            if d.significant == Some(true) {
                                " *"
                            } else {
                                ""
                            },
                            fmt(d.spearman, 3)
                        );
                    }
                    for (name, choices) in &s.by_choice {
                        let parts: Vec<String> = choices
                            .iter()
                            .map(|(id, (n, m))| format!("{id} {} ({n})", fmt(*m, 4)))
                            .collect();
                        let _ = writeln!(md, "\nMedian effect by `{name}`: {}.", parts.join(", "));
                    }
                    md.push('\n');
                }
            }
        }
    }
    md
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batteries_select_and_size() {
        assert_eq!(batteries(BatteryChoice::Facts).len(), 1);
        // H1 to H7 and H9: H8 was retired (lab #67).
        assert_eq!(batteries(BatteryChoice::Headline)[0].items.len(), 8);
        let validation = batteries(BatteryChoice::Validation);
        assert_eq!(validation[0].items.len(), 10);
        assert!(std::ptr::eq(validation[0].items, validation_battery()));
        let all = batteries(BatteryChoice::All);
        assert_eq!(
            all.iter().map(|b| b.id).collect::<Vec<_>>(),
            ["facts", "headline", "validation"]
        );
        assert!(all.iter().all(|b| b.population == 2_000 && b.days == 365));
    }

    /// The "Generated by" command names the output directory, relative to
    /// the repository for the default one.
    #[test]
    fn the_command_text_names_the_output_directory() {
        let mut options = Options {
            mode: Mode::Global,
            worlds: 64,
            seeds: 2,
            seeds_noisy: None,
            seeds_noisiest: None,
            reference_seeds: None,
            sample_seed: 2,
            battery: BatteryChoice::All,
            population: None,
            days: None,
            jitter: 0.25,
            ranges: Ranges::Documented,
            set: Vec::new(),
            out: None,
        };
        assert!(
            command_text(&options).ends_with(
                "--battery all --ranges documented --out exports/robustness/global-2-documented"
            ),
            "{}",
            command_text(&options)
        );
        options.out = Some(PathBuf::from("/elsewhere/run"));
        assert!(command_text(&options).ends_with(" --out /elsewhere/run"));
        options.out = None;
        options.ranges = Ranges::Plausible;
        options.seeds_noisy = Some(4);
        assert!(
            command_text(&options).ends_with(
                "--battery all --seeds-noisy 4 --ranges plausible --out exports/robustness/global-2-plausible"
            ),
            "{}",
            command_text(&options)
        );
        options.seeds_noisiest = Some(8);
        assert!(
            command_text(&options)
                .contains(" --seeds-noisy 4 --seeds-noisiest 8 --ranges plausible "),
            "{}",
            command_text(&options)
        );
        options.reference_seeds = Some(16);
        assert!(
            command_text(&options).contains(" --seeds-noisiest 8 --reference-seeds 16 --ranges "),
            "{}",
            command_text(&options)
        );
    }

    /// Each sampled world draws its own block of seeds, the same for every
    /// variant of an item, so no two worlds share a seed; the default world
    /// keeps seeds 1 onwards, or 1 to `--reference-seeds` for every item and
    /// its baseline (lab #46).
    #[test]
    fn every_world_draws_its_own_seeds() {
        let mut o = options(Mode::Global, 2, Some(4));
        o.seeds_noisiest = Some(8);
        assert_eq!(o.world_seeds(0, "V5"), (1..=8).collect::<Vec<u64>>());
        assert_eq!(o.baseline_seeds(0), vec![1, 2]);
        assert_eq!(o.world_seeds(3, "H7"), vec![3001, 3002, 3003, 3004]);
        assert_eq!(o.baseline_seeds(7), vec![7001, 7002]);
        let ids: Vec<&str> = batteries(BatteryChoice::All)
            .iter()
            .flat_map(|b| b.items.iter().map(|i| i.id))
            .collect();
        let mut seen = std::collections::BTreeMap::new();
        for world in 0..=240 {
            for id in &ids {
                let seeds = o.world_seeds(world, id);
                assert_eq!(seeds.len(), o.seeds_of(id).len(), "{world} {id}");
                for s in seeds {
                    let owner = *seen.entry(s).or_insert(world);
                    assert_eq!(
                        owner, world,
                        "seed {s} of world {world} also in world {owner}"
                    );
                }
            }
        }
        o.reference_seeds = Some(16);
        for id in &ids {
            assert_eq!(o.world_seeds(0, id), (1..=16).collect::<Vec<u64>>(), "{id}");
            assert_eq!(o.world_seeds(1, id), o.in_world(1, o.seeds_of(id)), "{id}");
        }
        assert_eq!(o.baseline_seeds(0).len(), 16);
        assert!(
            seed_scheme_text(&o)
                .ends_with("the default world runs on seeds 1 to 16 for every item.")
        );
    }

    fn options(mode: Mode, seeds: u64, seeds_noisy: Option<u64>) -> Options {
        Options {
            mode,
            worlds: 4,
            seeds,
            seeds_noisy,
            seeds_noisiest: None,
            reference_seeds: None,
            sample_seed: 1,
            battery: BatteryChoice::All,
            population: None,
            days: None,
            jitter: 0.25,
            ranges: Ranges::Revised,
            set: Vec::new(),
            out: None,
        }
    }

    /// `--seeds-noisy` gives the noisy facts and claims of lab #31 their own
    /// seeds, per fact or claim, H7 in global mode only; every id it names
    /// exists in the batteries.
    #[test]
    fn noisy_items_run_on_their_own_seeds() {
        let ids: Vec<&str> = batteries(BatteryChoice::All)
            .iter()
            .flat_map(|b| b.items.iter().map(|i| i.id))
            .collect();
        for id in NOISY_LOCAL.iter().chain(&NOISY_GLOBAL_EXTRA) {
            assert!(ids.contains(id), "{id}");
        }
        let local = options(Mode::Local, 2, Some(4));
        let global = options(Mode::Global, 2, Some(4));
        for id in &ids {
            let expected_local = if NOISY_LOCAL.contains(id) { 4 } else { 2 };
            assert_eq!(local.seeds_of(id).len(), expected_local, "{id}");
            let expected_global = if NOISY_LOCAL.contains(id) || *id == "H7" {
                4
            } else {
                2
            };
            assert_eq!(
                global.seeds_of(id),
                (1..=expected_global).collect::<Vec<u64>>(),
                "{id}"
            );
        }
        assert_eq!(local.seeds_of("H7").len(), 2);
        assert_eq!(local.base_seeds(), vec![1, 2]);
        assert!(local.noisy_differs());
        // Without the flag every item runs on --seeds.
        let plain = options(Mode::Global, 3, None);
        assert!(!plain.noisy_differs());
        assert!(ids.iter().all(|id| plain.seeds_of(id).len() == 3));
        assert_eq!(seeds_text(&plain, ""), "seeds 1 to 3");
        assert!(
            seeds_text(&global, "").ends_with(
                "1 to 4 for the noisy facts and claims (outrage-learning, harassment-exit, H5, V1, V3, \
                 V4, V5, V9, V10, H7)"
            ),
            "{}",
            seeds_text(&global, "")
        );
        // `--seeds-noisiest` gives V3, V5 and V9 their own seeds (lab #43),
        // in both modes; without it they keep the noisy seeds.
        assert!(!global.noisiest_differs());
        assert_eq!(global.seeds_of("V5").len(), 4);
        for mode in [Mode::Local, Mode::Global] {
            let mut tiered = options(mode, 2, Some(4));
            tiered.seeds_noisiest = Some(8);
            for id in &ids {
                let expected = if NOISIEST.contains(id) {
                    8
                } else if is_noisy(mode, id) {
                    4
                } else {
                    2
                };
                assert_eq!(tiered.seeds_of(id).len(), expected, "{id}");
            }
            assert!(tiered.noisiest_differs());
        }
        let mut tiered = options(Mode::Local, 2, Some(4));
        tiered.seeds_noisiest = Some(8);
        assert_eq!(
            seeds_text(&tiered, ""),
            "seeds 1 to 2, 1 to 4 for the noisy facts and claims (outrage-learning, harassment-exit, H5, \
             V1, V4, V10), 1 to 8 for the noisiest (V3, V5, V9)"
        );
        for id in &NOISIEST {
            assert!(NOISY_LOCAL.contains(id), "{id}");
        }
    }

    fn check(effect: f32, per_seed: &[f32], bound: Bound) -> CheckRecord {
        let (low, high) = open_ends(bound);
        CheckRecord {
            label: "synthetic",
            effect,
            direction: effect,
            per_seed: per_seed.to_vec(),
            bound,
            bound_text: bound_text(bound),
            in_band: effect > low && effect < high,
            known_limit: false,
            reported_only: false,
        }
    }

    /// Synthetic per-seed data with a robust seed SD of 0.1: two seeds give
    /// an SE of 0.1 / sqrt 2 = 0.0707, so a failure within 0.141 of the band
    /// is noise-compatible and one farther is clear. Where most worlds' seeds
    /// agree exactly while others spread, there is no seed SD to class by.
    #[test]
    fn failure_classes_follow_the_seed_noise() {
        // Pairs differing by 0.1 * 0.6745 * sqrt 2 have a within-pair SD of
        // 0.06745. With every pair alike, the robust SD is that SD over the
        // consistency factor for two seeds, 0.6745: 0.1; the pooled SD is
        // the pairs' SD.
        let d = 0.1 * 0.674_489_75 * std::f32::consts::SQRT_2 / 2.0;
        let band = Bound::Between(0.0, 1.0);
        let worlds: Vec<CheckRecord> = [0.5, 0.9, -0.1, 1.13, -0.2, 1.5, f32::NAN]
            .iter()
            .map(|&m| check(m, &[m - d, m + d], band))
            .collect();
        let values: Vec<WorldCheck> = worlds.iter().map(world_check).collect();
        let finite: Vec<WorldCheck> = values
            .iter()
            .filter(|v| !v.effect.is_nan())
            .copied()
            .collect();
        let noise = seed_noise(&finite);
        assert_eq!(noise.seeds, 2);
        assert!((noise.seed_sd - 0.1).abs() < 1e-5, "{noise:?}");
        assert!((noise.seed_sd_pooled - 0.067_449).abs() < 1e-5, "{noise:?}");
        assert!((noise.standard_error - 0.1 / 2f64.sqrt()).abs() < 1e-6);
        let classes: Vec<Option<bool>> = values
            .iter()
            .map(|v| noise_compatible(v, noise.standard_error))
            .collect();
        assert_eq!(
            classes,
            [
                None,
                None,
                Some(true),
                Some(true),
                Some(false),
                Some(false),
                None
            ]
        );
        let mut counts = FailureCounts::default();
        for (v, c) in values.iter().zip(&classes) {
            if !v.in_band {
                counts.add(*c);
            }
        }
        assert_eq!(
            counts,
            FailureCounts {
                failing: 5,
                noise_compatible: 2,
                clear: 2,
                unclassified: 1
            }
        );
        assert_eq!(failures_text(&counts), "5 (2, 2, 1 unclassed)");
        // An open band: only its finite end counts.
        let above = check(-0.1, &[-0.1 - d, -0.1 + d], Bound::Above(0.0));
        assert_eq!(
            noise_compatible(&world_check(&above), noise.standard_error),
            Some(true)
        );
        // With one seed there is no seed SD, so no class.
        let single: Vec<CheckRecord> = [0.5, 1.2].iter().map(|&m| check(m, &[m], band)).collect();
        let single: Vec<WorldCheck> = single.iter().map(world_check).collect();
        let none = seed_noise(&single);
        assert!(none.seed_sd.is_nan());
        assert_eq!(noise_compatible(&single[1], none.standard_error), None);
        // Most worlds' seeds agree exactly (a share pinned at 1) while two
        // spread: the median SD is 0, so there is no seed SD and the
        // failures stay unclassed instead of all clear.
        let mut pinned: Vec<CheckRecord> = (0..5)
            .map(|_| check(1.0, &[1.0, 1.0], Bound::Between(0.7, 0.95)))
            .collect();
        pinned.push(check(0.9, &[0.85, 0.95], Bound::Between(0.7, 0.95)));
        pinned.push(check(0.97, &[0.96, 0.98], Bound::Between(0.7, 0.95)));
        let pinned: Vec<WorldCheck> = pinned.iter().map(world_check).collect();
        let flat = seed_noise(&pinned);
        assert!(
            flat.seed_sd.is_nan() && flat.seed_sd_pooled > 0.0,
            "{flat:?}"
        );
        assert_eq!(flat.zero_spread_worlds, 5);
        assert!(
            pinned
                .iter()
                .all(|w| noise_compatible(w, flat.standard_error).is_none())
        );
        // Every world's seeds agree: no seed noise at all, so a failure is
        // clear.
        let exact = seed_noise(&pinned[..5]);
        assert_eq!((exact.seed_sd, exact.zero_spread_worlds), (0.0, 5));
        assert_eq!(
            noise_compatible(&pinned[0], exact.standard_error),
            Some(false)
        );
        assert_eq!(noise.zero_spread_worlds, 0);
        // Seed share: the squared SE over the variance of the world effects.
        let between = stats::variance(
            &finite
                .iter()
                .map(|v| f64::from(v.effect))
                .collect::<Vec<_>>(),
        );
        assert!((noise.seed_share - noise.standard_error.powi(2) / between).abs() < 1e-9);
        // Item level: within noise only when every failing check is.
        assert_eq!(item_class([Some(true), Some(true)].into_iter()), Some(true));
        assert_eq!(
            item_class([Some(true), Some(false)].into_iter()),
            Some(false)
        );
        assert_eq!(item_class([Some(true), None].into_iter()), None);
        assert_eq!(item_class([None, Some(false)].into_iter()), Some(false));
    }

    /// `--set` conditions (lab #58) apply in every world, the default world
    /// included, after the sampled assumptions, so they win over a sampled
    /// value of the same path, and before each variant's own change, which
    /// wins over them; without any the worlds are the sampled ones.
    #[test]
    fn set_conditions_hold_in_every_world() {
        let get = |c: &Config, path: &str| c.get_number(path).ok().flatten().unwrap_or(f64::NAN);
        for (mode, ranges) in [
            (Mode::Local, Ranges::Revised),
            (Mode::Global, Ranges::Plausible),
        ] {
            let varied = sample::varied(ranges).unwrap_or_default();
            let plan = match mode {
                Mode::Local => Plan::Local { jitter: 0.25 },
                Mode::Global => Plan::Global,
            };
            let mut values = vec![default_values(&varied)];
            values.extend(sample::sample(&varied, plan, 6, 2));
            let plain = world_configs(&varied, &values, &[]).unwrap_or_default();
            assert_eq!(plain.len(), 7);
            assert_eq!(plain[0], Config::default());
            for (config, v) in plain.iter().zip(&values) {
                assert_eq!(Some(config), sample::world_config(&varied, v).ok().as_ref());
            }
            // The sampled worlds differ in the two paths the conditions set.
            for path in ["world.habit_gain", "population.bot_share"] {
                assert!(
                    plain[1..]
                        .iter()
                        .any(|c| get(c, path) != get(&plain[0], path)),
                    "{path}"
                );
            }
            let set: Vec<String> = [
                "world.habit_gain=0",
                " population.bot_share = 0.005",
                "world.learning_rate=0.2",
                "design.chronological=true",
            ]
            .map(String::from)
            .to_vec();
            let with = world_configs(&varied, &values, &set).unwrap_or_default();
            assert_eq!(with.len(), plain.len());
            for (w, (config, sampled)) in with.iter().zip(&plain).enumerate() {
                assert_eq!(config.world.habit_gain, 0.0, "world {w}");
                assert_eq!(config.population.bot_share, 0.005, "world {w}");
                assert_eq!(config.world.learning_rate, 0.2, "world {w}");
                assert!(config.design.chronological, "world {w}");
                // Nothing else moves: undoing the conditions gives the
                // sampled world back.
                let mut undone = config.clone();
                undone.world.habit_gain = sampled.world.habit_gain;
                undone.population.bot_share = sampled.population.bot_share;
                undone.world.learning_rate = sampled.world.learning_rate;
                undone.design.chronological = false;
                assert_eq!(&undone, sampled, "world {w}");
                // The world's recorded values are the conditioned ones.
                let recorded = world_values(&varied, config).unwrap_or_default();
                assert_eq!(recorded.get("habit_gain"), Some(&json!(0.0)), "world {w}");
                assert_eq!(recorded.get("bot_share"), Some(&json!(0.005)), "world {w}");
            }
            // A variant's own change applies on top: fact 2's arm without
            // learning sets the rate to 0 over the condition's 0.2, and a
            // claim's variant replaces the design the condition changed.
            let run = FactRun {
                seeds: vec![1],
                population: 300,
                days: 30,
            };
            let world = &with[3];
            let learning = facts()
                .iter()
                .find(|f| f.id == "outrage-learning")
                .map(|f| f.configs_from(world, &run, 1))
                .unwrap_or_default();
            assert_eq!(learning[0].world.learning_rate, 0.2);
            assert_eq!(learning[1].world.learning_rate, 0.0);
            assert!(learning.iter().all(|c| c.world.habit_gain == 0.0));
            assert!(learning.iter().all(|c| c.design.chronological));
            let h1 = headline_claims()[0].configs_from(world, &run, 1);
            assert!(h1.iter().all(|c| !c.design.chronological));
            assert!(h1.iter().all(|c| c.population.bot_share == 0.005));
            assert_eq!(
                held_by_set(&varied, &set),
                ["habit_gain", "bot_share", "learning_rate"]
            );
        }
        // An assignment that does not parse, names no path or leaves the
        // range is an error, not a world.
        let varied = sample::varied(Ranges::Revised).unwrap_or_default();
        let values = vec![default_values(&varied)];
        for bad in ["world.habit_gain", "world.nope=1", "population.bot_share=7"] {
            assert!(
                world_configs(&varied, &values, &[bad.to_string()]).is_err(),
                "{bad}"
            );
        }
    }

    /// The conditions are recorded where a run names its settings: the
    /// header and summary sentence, the command and the settings; a run
    /// without conditions names none, so its files stay what they were.
    #[test]
    fn set_conditions_are_recorded_and_absent_without_any() {
        let varied = sample::varied(Ranges::Revised).unwrap_or_default();
        let selected = batteries(BatteryChoice::Headline);
        let mut o = options(Mode::Local, 2, None);
        o.population = Some(1_000);
        let runs_of = |b: &Battery| FactRun {
            seeds: vec![1, 2],
            population: b.population,
            days: b.days,
        };
        let plain = settings_json(&o, &varied, &selected, &runs_of);
        assert!(plain.get("set").is_none() && plain.get("held_by_set").is_none());
        assert!(!command_text(&o).contains("--set"));
        assert_eq!(set_text(&varied, &o.set, "`"), None);
        let without = command_text(&o);
        o.set = vec![
            "world.churn_base=0".to_string(),
            "world.harassment_exit=0".to_string(),
            "run.offline_ties=4".to_string(),
        ];
        let command = command_text(&o);
        assert!(
            command.ends_with(
                " --population 1000 --set world.churn_base=0 --set world.harassment_exit=0 --set \
                 run.offline_ties=4 --out exports/robustness/local-1"
            ),
            "{command}"
        );
        assert_eq!(
            command.replace(
                " --set world.churn_base=0 --set world.harassment_exit=0 --set run.offline_ties=4",
                ""
            ),
            without
        );
        let settings = settings_json(&o, &varied, &selected, &runs_of);
        assert_eq!(settings.get("set"), Some(&json!(o.set)));
        assert_eq!(
            settings.get("held_by_set"),
            Some(&json!(["churn_base", "harassment_exit"]))
        );
        assert_eq!(settings.get("command"), Some(&json!(command)));
        // Apart from the command and the two new entries, the settings are
        // those of the run without conditions.
        let mut rest = settings.clone();
        if let Some(map) = rest.as_object_mut() {
            map.remove("set");
            map.remove("held_by_set");
            map.insert("command".into(), json!(without));
        }
        assert_eq!(rest, plain);
        assert_eq!(
            set_text(&varied, &o.set, "`").as_deref(),
            Some(
                "Set in every world, the default world included, after its sampled assumptions and \
                 before each variant's own change: `world.churn_base=0`, `world.harassment_exit=0`, \
                 `run.offline_ties=4`. Of the varied assumptions, `churn_base`, `harassment_exit` are \
                 held at the set value in every world, whatever the sampling rule says."
            )
        );
        let one = set_text(&varied, &["design.w_like=2".to_string()], "");
        assert_eq!(
            one.as_deref(),
            Some(
                "Set in every world, the default world included, after its sampled assumptions and \
                 before each variant's own change: design.w_like=2."
            )
        );
        let held = set_text(&varied, &["world.habit_gain=0".to_string()], "");
        assert!(held.unwrap_or_default().ends_with(
            ": world.habit_gain=0. Of the varied assumptions, habit_gain is held at the set value \
                 in every world, whatever the sampling rule says."
        ));
        // The summary names them under the command, and nothing without.
        let summary = Vec::new();
        let md = summary_md(&o, &varied, &selected, &runs_of, &summary);
        assert!(md.contains("\nSet in every world, the default world included"));
        assert!(md.contains(&format!("Generated by `{command}`")));
        o.set.clear();
        let md = summary_md(&o, &varied, &selected, &runs_of, &summary);
        assert!(!md.contains("Set in every world") && !md.contains("--set"));
    }

    /// A check that is reported and not required (lab #62) keeps its own
    /// row and shares, but its fact holds without it and its failures do
    /// not class the fact's; a known limit likewise. The records name the
    /// flag only where it is set.
    #[test]
    fn a_reported_check_does_not_decide_its_fact() {
        use incentive_core::{MeanInterval, Verdict};
        let v1 = &validation_battery()[..1];
        assert_eq!(v1[0].id, "V1");
        assert_eq!(v1[0].checks.len(), 5);
        assert!(v1[0].checks[4].reported_only && v1[0].checks[..4].iter().all(|c| c.required()));
        let band = Bound::Between(0.0, 1.0);
        let detail = |effect: f32, reported_only: bool, known_limit: bool| CheckDetail {
            result: CheckResult {
                label: "synthetic",
                effect,
                spread: 0.1,
                threshold: 0.0,
                bound: band,
                interval: MeanInterval::of([effect - 0.1, effect + 0.1].into_iter()),
                passed: effect > 0.0 && effect < 1.0,
                verdict: Verdict::Undecided,
                known_limit,
                reported_only,
                scale: None,
            },
            per_seed: vec![effect - 0.1, effect + 0.1],
            direction: effect,
        };
        // The required check holds, the reported one and the known limit
        // fail: the item holds.
        let record = item_record(
            &v1[0],
            vec![
                detail(0.5, false, false),
                detail(2.0, true, false),
                detail(3.0, false, true),
            ],
        );
        assert!(record.holds);
        assert_eq!(
            record
                .checks
                .iter()
                .map(CheckRecord::required)
                .collect::<Vec<_>>(),
            [true, false, false]
        );
        let failing = item_record(
            &v1[0],
            vec![detail(1.5, false, false), detail(0.5, true, false)],
        );
        assert!(!failing.holds);
        let json = serde_json::to_value(&record).unwrap_or_default();
        let flags: Vec<Option<&Json>> = (0..3)
            .map(|k| json.pointer(&format!("/checks/{k}/reported_only")))
            .collect();
        assert_eq!(flags, [None, Some(&json!(true)), None]);
        assert_eq!(mark(false, false), "");
        assert_eq!(mark(true, false), " (known limit)");
        assert_eq!(mark(false, true), " (reported)");

        // Across worlds, V1 with its five checks: the four required ones
        // and the row in the field's unit. Seeds 0.1 apart, as in
        // `failure_classes_follow_the_seed_noise`, so the SE is 0.0707.
        let d = 0.1 * 0.674_489_75 * std::f32::consts::SQRT_2 / 2.0;
        let world = |index: usize, required: f32, reported: f32| {
            let mut checks: Vec<CheckRecord> = (0..4)
                .map(|k| {
                    let effect = if k == 2 { required } else { 0.5 };
                    check(effect, &[effect - d, effect + d], band)
                })
                .collect();
            let mut last = check(reported, &[reported - d, reported + d], band);
            last.reported_only = true;
            checks.push(last);
            let holds = checks.iter().filter(|c| c.required()).all(|c| c.in_band);
            WorldRecord {
                world: index,
                reference: index == 0,
                values: BTreeMap::new(),
                batteries: vec![BatteryRecord {
                    battery: "validation",
                    population: 2_000,
                    days: 365,
                    baseline_user_share: 0.5,
                    degenerate: false,
                    items: vec![ItemRecord {
                        id: "V1",
                        holds,
                        checks,
                    }],
                }],
            }
        };
        // World 1: everything required holds, the reported row fails far
        // off. World 2: a required check fails within noise (1.05), the
        // reported row fails far off. World 3: all hold.
        let records = vec![
            world(0, 0.5, 5.0),
            world(1, 0.5, 5.0),
            world(2, 1.05, 5.0),
            world(3, 0.6, 0.5),
        ];
        let selected = [Battery {
            id: "validation",
            items: v1,
            population: 2_000,
            days: 365,
        }];
        let varied = sample::varied(Ranges::Revised).unwrap_or_default();
        let o = options(Mode::Local, 2, None);
        let summary = summarise(&o, &varied, &selected, &records);
        let item = &summary[0].items[0];
        assert!(item.reference_holds);
        assert!(
            (item.holds_share - 2.0 / 3.0).abs() < 1e-9,
            "{}",
            item.holds_share
        );
        // One failing world, and it fails within noise: the reported row's
        // clear failure there does not make it clear.
        assert_eq!(
            item.failures,
            FailureCounts {
                failing: 1,
                noise_compatible: 1,
                clear: 0,
                unclassified: 0
            }
        );
        let reported = &item.checks[4];
        assert!(reported.reported_only && !reported.known_limit);
        assert!((reported.in_band_share - 1.0 / 3.0).abs() < 1e-9);
        assert_eq!(reported.failures.failing, 2);
        assert_eq!(reported.failures.clear, 2);
        assert!(item.checks[..4].iter().all(|c| !c.reported_only));
        assert!(has_reported(&summary));
        let md = summary_md(
            &o,
            &varied,
            &selected,
            &|b: &Battery| FactRun {
                seeds: vec![1, 2],
                population: b.population,
                days: b.days,
            },
            &summary,
        );
        assert!(md.contains("| | synthetic (reported) | 0 to 1 |"), "{md}");
        assert_eq!(md.matches(" (reported) |").count(), 1);
        assert!(md.contains(REPORTED_NOTE));
        let json = serde_json::to_value(&summary).unwrap_or_default();
        assert_eq!(
            json.pointer("/0/items/0/checks/4/reported_only"),
            Some(&json!(true))
        );
        assert_eq!(json.pointer("/0/items/0/checks/3/reported_only"), None);
        // Without such a check nothing is marked or noted.
        let plain: Vec<WorldRecord> = records
            .iter()
            .cloned()
            .map(|mut w| {
                for c in &mut w.batteries[0].items[0].checks {
                    c.reported_only = false;
                }
                w
            })
            .collect();
        let plain = summarise(&o, &varied, &selected, &plain);
        assert!(!has_reported(&plain));
        // The same records, now with every check required: the far failure
        // is the item's, and it is clear.
        assert_eq!(plain[0].items[0].failures.clear, 1);
    }

    /// The command's help lists exactly the varied set and the excluded
    /// assumptions.
    #[test]
    fn help_lists_the_varied_set() {
        use clap::CommandFactory;
        let command = crate::cli::Cli::command();
        let help = command
            .find_subcommand("robustness")
            .and_then(|c| c.get_long_about())
            .map(ToString::to_string)
            .unwrap_or_default();
        let (listed, kept) = help
            .split_once("Kept at their defaults")
            .unwrap_or_default();
        let varied = sample::varied(Ranges::Revised).unwrap_or_default();
        assert!(listed.contains(&format!("Varied, {} assumptions", varied.len())));
        // Each name, or for a population setting the part before its dot.
        let expected: Vec<&str> = varied
            .iter()
            .map(|v| short(v.info.path).split('.').next().unwrap_or_default())
            .collect();
        let words: Vec<&str> = listed
            .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .filter(|w| w.contains('_') || expected.contains(w))
            .collect();
        for v in &varied {
            assert!(listed.contains(short(v.info.path)), "{}", v.info.path);
        }
        assert_eq!(words.len(), varied.len(), "{words:?}");
        for path in sample::EXCLUDED {
            assert!(kept.contains(short(path)), "{path}");
        }
    }

    #[test]
    fn numbers_print_short() {
        assert_eq!(num(0.25), "0.25");
        assert_eq!(num(3.0), "3");
        assert_eq!(num(-0.0), "0");
        assert_eq!(num(0.00015), "0.00015");
    }
}
