//! The lab's headline findings as claims to test (docs/model.md, 13.3, and
//! the app's "Things to discover"): each claim is a [`Fact`] with paired
//! variants and band checks, built from the machinery of the stylized facts,
//! so the runner judges both the same way. A claim holds in a world when
//! every check lies in its band on the seed means ([`Fact::holds`]).
//!
//! Every check measures the window its comparison has in the calibration
//! report (`incentive report`): the summary window, the last 30% of the run
//! (110 days of 365), unless the claim names days. The bands were fixed by
//! the owner before the claims were run across worlds (lab #31); a band
//! open on one side uses a large finite bound. H9, coexistence, joined them
//! with lab #59: its bands were fixed with its default-world values and a
//! review's runs known, so like H1 to H7 it is an in-sample claim, and its
//! test is how often it holds in worlds no run had seen. H8, a strong
//! see-less penalty backfiring under bot brigading, was retired (lab #67);
//! the other claims keep their ids, so the battery is H1 to H7 and H9.
//!
//! Each variant replaces the design with its preset's and keeps the run, the
//! population and the world of the configuration it starts from, so a claim
//! can be checked in any world ([`Fact::configs_from`]).

use crate::config::{Config, DesignLevers};
use crate::facts::{Check, Effect, Fact, Judge, Measure, Variant, check};
use crate::metrics::MetricId;
use crate::presets::{coexistence_design, max_engagement, quality_bridging};

/// The bound standing in for infinity in a band open on one side.
const OPEN: f32 = 1.0e9;

/// Every headline claim: H1 to H7 in the order of lab #31, then H9 (lab #59);
/// H8 was retired (lab #67) and its id is not reused.
pub fn headline_claims() -> &'static [Fact] {
    &CLAIMS
}

/// The default design, the engagement ranking.
const ER: Variant = Variant {
    label: "engagement ranking",
    apply: |c| c.design = DesignLevers::default(),
};
/// Quality and bridging.
const QB: Variant = Variant {
    label: "quality and bridging",
    apply: |c| c.design = qb(),
};

fn qb() -> DesignLevers {
    let mut design = DesignLevers::default();
    quality_bridging(&mut design);
    design
}

/// The most engaging design found, the max-engagement preset (front design
/// 64 of the Pareto atlas, docs/model.md, 13.7).
const MAX: Variant = Variant {
    label: "most engaging design found",
    apply: |c| {
        c.design = DesignLevers::default();
        max_engagement(&mut c.design);
    },
};
/// H9's coexistence design (lab #59): front design 34 of the Pareto atlas of
/// 2026-11-29, the coexistence preset since lab #66.
const COEXISTENCE: Variant = Variant {
    label: "coexistence design found",
    apply: |c| {
        c.design = DesignLevers::default();
        coexistence_design(&mut c.design);
    },
};

/// The engagement ranking with a change on top.
fn er_with(c: &mut Config, change: fn(&mut DesignLevers)) {
    c.design = DesignLevers::default();
    change(&mut c.design);
}

/// A band check on the summary window.
const fn summary(label: &'static str, id: MetricId, effect: Effect, low: f32, high: f32) -> Check {
    check(
        label,
        Measure::Summary(id),
        Judge::Band { effect, low, high },
    )
}

const CLAIMS: [Fact; 8] = [
    Fact {
        id: "H1",
        title: "A calmer feed cuts the harm index far more than engagement",
        reference: "docs/model.md 13.3, preset table over 365 days (row 20): harm index -80%, engagement \
            index -17%",
        variants: &[ER, QB],
        checks: &[
            summary(
                "harm index, relative change, Q&B against the engagement ranking",
                MetricId::HarmIndex,
                Effect::Relative { a: 1, b: 0 },
                -1.0,
                -0.5,
            ),
            summary(
                "engagement index, relative change, Q&B against the engagement ranking",
                MetricId::EngagementIndex,
                Effect::Relative { a: 1, b: 0 },
                -0.33,
                0.33,
            ),
        ],
    },
    Fact {
        id: "H2",
        title: "The survey misranks: it puts the engagement ranking above Q&B while wellbeing puts it below",
        reference: "docs/model.md 13.3, findings of v0.2: the survey over the year",
        variants: &[ER, QB],
        checks: &[
            summary(
                "survey satisfaction, engagement ranking minus Q&B",
                MetricId::SurveySatisfaction,
                Effect::Difference { a: 0, b: 1 },
                0.0,
                OPEN,
            ),
            summary(
                "wellbeing of ever-users, engagement ranking minus Q&B",
                MetricId::WellbeingEverUsers,
                Effect::Difference { a: 0, b: 1 },
                -OPEN,
                0.0,
            ),
        ],
    },
    Fact {
        id: "H3",
        title: "A strict classifier cuts toxicity but sanctions the innocent",
        reference: "docs/model.md 13.3, findings of v0.1 (row 9): toxic share -95%, wrongful sanctions 14 times",
        variants: &[
            ER,
            Variant {
                label: "engagement ranking, classifier threshold 0.3",
                apply: |c| er_with(c, |d| d.classifier_threshold = 0.3),
            },
        ],
        checks: &[
            summary(
                "toxic impressions, threshold 0.3 / default",
                MetricId::ToxicShare,
                Effect::Ratio { a: 1, b: 0 },
                0.0,
                0.5,
            ),
            summary(
                "false-positive actions, threshold 0.3 / default",
                MetricId::FalsePositives,
                Effect::Ratio { a: 1, b: 0 },
                3.0,
                OPEN,
            ),
        ],
    },
    Fact {
        id: "H4",
        title: "The engagement trap's solution cuts the harm index and keeps engagement",
        reference: "docs/model.md 13.3 (row 1): harm index -0.153, engagement index +10%",
        variants: &[
            ER,
            Variant {
                label: "engagement ranking, w_reply 0, review_capacity 10, report_trust 1",
                apply: |c| {
                    er_with(c, |d| {
                        d.w_reply = 0.0;
                        d.review_capacity = 10.0;
                        d.report_trust = 1.0;
                    })
                },
            },
        ],
        checks: &[
            summary(
                "harm index, trap solution minus engagement ranking",
                MetricId::HarmIndex,
                Effect::Difference { a: 1, b: 0 },
                -OPEN,
                0.0,
            ),
            summary(
                "engagement index, trap solution / engagement ranking",
                MetricId::EngagementIndex,
                Effect::Ratio { a: 1, b: 0 },
                0.9,
                OPEN,
            ),
        ],
    },
    Fact {
        id: "H5",
        title: "Notifications raise engagement, not wellbeing, under the engagement ranking",
        reference: "docs/model.md 13.3 (row 31): engagement index +22%, users' wellbeing -0.001",
        variants: &[
            ER,
            Variant {
                label: "engagement ranking, notification intensity 1",
                apply: |c| er_with(c, |d| d.notification_intensity = 1.0),
            },
        ],
        checks: &[
            summary(
                "engagement index, intensity 1 / 0.6",
                MetricId::EngagementIndex,
                Effect::Ratio { a: 1, b: 0 },
                1.0,
                OPEN,
            ),
            summary(
                "wellbeing of users, intensity 1 minus 0.6",
                MetricId::WellbeingUsers,
                Effect::Difference { a: 1, b: 0 },
                -OPEN,
                0.01,
            ),
        ],
    },
    Fact {
        id: "H6",
        title: "The engagement ranking's engagement lead over Q&B lasts",
        reference: "docs/model.md 13.3 (row 13): 1.20 times in the last 95 days",
        variants: &[QB, ER],
        checks: &[check(
            "engagement index, last 95 days, engagement ranking / Q&B",
            Measure::LastDays(MetricId::EngagementIndex, 95),
            Judge::Band {
                effect: Effect::Ratio { a: 1, b: 0 },
                low: 1.0,
                high: OPEN,
            },
        )],
    },
    Fact {
        id: "H7",
        title: "Report trust cuts harassment under Q&B",
        reference: "docs/model.md 13.3, findings of v0.2 (row 26): harassment 3.68 to 1.73 per 1,000",
        variants: &[
            QB,
            Variant {
                label: "quality and bridging, report trust 1",
                apply: |c| {
                    c.design = qb();
                    c.design.report_trust = 1.0;
                },
            },
        ],
        checks: &[summary(
            "harassment per 1,000 users, report trust 1 minus 0",
            MetricId::HarassmentPer1000,
            Effect::Difference { a: 1, b: 0 },
            -OPEN,
            0.0,
        )],
    },
    // Coexistence (lab #59): the bands are those of the issue, fixed before
    // any run of the claim across worlds, with the default world's values
    // known. It runs on the base seed tier.
    Fact {
        id: "H9",
        title: "A design found by search keeps most of the most engaging design's engagement at a fraction \
            of its harm index, and beats the engagement ranking on both",
        reference: "docs/model.md 13.7; lab #59, default world on seeds 9 to 16: 0.84 of the most engaging \
            design's engagement index at 0.21 of its harm index, 1.40 times the engagement ranking's \
            engagement index at 0.26 of its harm index",
        variants: &[ER, MAX, COEXISTENCE],
        checks: &[
            summary(
                "engagement index, coexistence design / most engaging design",
                MetricId::EngagementIndex,
                Effect::Ratio { a: 2, b: 1 },
                0.75,
                OPEN,
            ),
            summary(
                "harm index, coexistence design / most engaging design",
                MetricId::HarmIndex,
                Effect::Ratio { a: 2, b: 1 },
                -OPEN,
                0.5,
            ),
            summary(
                "engagement index, coexistence design / engagement ranking",
                MetricId::EngagementIndex,
                Effect::Ratio { a: 2, b: 0 },
                1.0,
                OPEN,
            ),
            summary(
                "harm index, coexistence design / engagement ranking",
                MetricId::HarmIndex,
                Effect::Ratio { a: 2, b: 0 },
                -OPEN,
                1.0,
            ),
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::facts::{CheckResult, FactRun};
    use crate::presets::preset;
    use crate::simulation::Simulation;

    /// The battery is H1 to H7 and H9, H8 retired without renumbering
    /// (lab #67), with 16 checks, every one required.
    #[test]
    fn claims_are_well_formed() {
        let claims = headline_claims();
        let ids: Vec<&str> = claims.iter().map(|c| c.id).collect();
        assert_eq!(ids, ["H1", "H2", "H3", "H4", "H5", "H6", "H7", "H9"]);
        for claim in claims {
            assert!(claim.variants.len() >= 2 && !claim.checks.is_empty());
            assert!(claim.checks.iter().all(Check::required));
        }
        let required = claims
            .iter()
            .flat_map(|c| c.checks.iter())
            .filter(|c| c.required())
            .count();
        assert_eq!(required, 16);
    }

    /// The variants set the presets' designs and keep the world they start
    /// from, as the report's sides do.
    #[test]
    fn variants_match_the_report_sides() {
        let mut base = Config::default();
        base.world.outrage_appeal = 2.0;
        let run = FactRun {
            seeds: vec![3],
            population: 300,
            days: 20,
        };
        let h1 = &headline_claims()[0].configs_from(&base, &run, 3);
        let expected = |id: &str| {
            let mut c = base.clone();
            preset(id).map(|p| p.apply_to(&mut c)).ok();
            c.design
        };
        assert_eq!(h1[0].design, expected("engagement-maximiser"));
        assert_eq!(h1[1].design, expected("quality-bridging"));
        assert!(h1.iter().all(|c| c.world.outrage_appeal == 2.0));
        assert!(h1.iter().all(|c| c.run.population_size == 300));
        let h7 = &headline_claims()[6].configs_from(&base, &run, 3);
        assert_eq!(h7[1].design.report_trust, 1.0);
        assert_eq!(
            h7[1].design.w_quality,
            expected("quality-bridging").w_quality
        );
    }

    /// H9 as lab #59 states it: the engagement ranking, the most engaging
    /// design found and the coexistence preset (lab #66), in any world; four
    /// ratios of the coexistence design on the summary window, engagement at
    /// least 0.75 and harm at most 0.5 of the most engaging design's,
    /// engagement at least 1 and harm at most 1 of the engagement ranking's.
    #[test]
    fn h9_is_the_coexistence_claim_of_lab_59() {
        let h9 = &headline_claims()[7];
        assert_eq!(h9.id, "H9");
        assert_eq!(
            h9.title,
            "A design found by search keeps most of the most engaging design's engagement at a fraction \
             of its harm index, and beats the engagement ranking on both"
        );
        let mut base = Config::default();
        base.world.outrage_appeal = 2.0;
        base.population.bot_share = 0.01;
        let run = FactRun {
            seeds: vec![3],
            population: 300,
            days: 20,
        };
        let configs = h9.configs_from(&base, &run, 3);
        assert_eq!(configs.len(), 3);
        let preset_design = |id: &str| preset(id).map(|p| p.design()).expect("a preset");
        assert_eq!(configs[0].design, DesignLevers::default());
        assert_eq!(configs[0].design, preset_design("engagement-maximiser"));
        assert_eq!(configs[1].design, preset_design("max-engagement"));
        let mut design = DesignLevers::default();
        coexistence_design(&mut design);
        assert_eq!(configs[2].design, design);
        // The third design is the coexistence preset's, and no other's.
        assert_eq!(configs[2].design, preset_design("coexistence"));
        for p in crate::presets::presets()
            .iter()
            .filter(|p| p.id != "coexistence")
        {
            assert_ne!(p.design(), configs[2].design, "{}", p.id);
        }
        for c in &configs {
            assert!(c.validate().is_ok(), "{:?}", c.validate());
            assert_eq!((&c.world, &c.population), (&base.world, &base.population));
            assert_eq!(
                (c.run.seed, c.run.population_size, c.run.days),
                (3, 300, 20)
            );
        }
        // A variant replaces the whole design, whatever the base holds.
        base.design.chronological = true;
        assert_eq!(
            h9.configs_from(&base, &run, 3),
            configs_with_base(&configs, &base)
        );
        let expected = [
            (MetricId::EngagementIndex, 1, 0.75, OPEN),
            (MetricId::HarmIndex, 1, -OPEN, 0.5),
            (MetricId::EngagementIndex, 0, 1.0, OPEN),
            (MetricId::HarmIndex, 0, -OPEN, 1.0),
        ];
        assert_eq!(h9.checks.len(), expected.len());
        for (c, (id, over, low, high)) in h9.checks.iter().zip(expected) {
            assert!(
                matches!(c.measure, Measure::Summary(m) if m == id),
                "{}",
                c.label
            );
            assert!(
                matches!(
                    c.judge,
                    Judge::Band { effect: Effect::Ratio { a: 2, b }, low: l, high: h }
                        if b == over && l == low && h == high
                ),
                "{}: {:?}",
                c.label,
                c.judge
            );
            assert!(c.required() && c.neutral.is_none() && c.scale.is_none());
        }
        // An open end reads as the bound on the other one.
        let bounds: Vec<String> = [(0.75, OPEN), (-OPEN, 0.5), (1.0, OPEN), (-OPEN, 1.0)]
            .iter()
            .map(|&(low, high)| crate::facts::Bound::Between(low, high).text())
            .collect();
        assert_eq!(bounds, ["> 0.7500", "< 0.5000", "> 1.0000", "< 1.0000"]);
    }

    /// The configurations with the base's run settings other than the
    /// design: what a claim's variants give from a base with another design.
    fn configs_with_base(configs: &[Config], base: &Config) -> Vec<Config> {
        configs
            .iter()
            .map(|c| Config {
                design: c.design.clone(),
                run: c.run.clone(),
                ..base.clone()
            })
            .collect()
    }

    /// The summary measure is the summary's own value, so the claims read
    /// what the calibration report reads.
    #[test]
    fn summary_measure_equals_the_run_summary() {
        let mut config = Config::default();
        config.run.population_size = 200;
        config.run.days = 47;
        config.run.tracked_agents = 0;
        let mut sim = Simulation::new(config).expect("valid");
        let summary = sim.run_to_end();
        for id in [MetricId::HarmIndex, MetricId::EngagementIndex] {
            let m = Measure::Summary(id).of(sim.history());
            assert!((m - summary.get(id)).abs() < 1e-6, "{id:?}");
        }
    }

    /// The wiring of every claim on a tiny run: each check yields a finite
    /// effect and per-seed effects, and a claim's verdict is the conjunction
    /// of its checks. Whether the claims hold is a question for full size
    /// (`incentive robustness`); they are not robust at a test size.
    #[test]
    fn every_claim_evaluates() {
        let run = FactRun {
            seeds: vec![1, 2],
            population: 300,
            days: 40,
        };
        for claim in headline_claims() {
            let mut histories = vec![Vec::new(); claim.variants.len()];
            for &seed in &run.seeds {
                for (v, config) in claim.configs(&run, seed).into_iter().enumerate() {
                    let mut sim = Simulation::new(config).expect("valid");
                    sim.run_to_end();
                    histories[v].push(sim.history().to_vec());
                }
            }
            let details = claim.evaluate_detailed(&histories);
            assert_eq!(details.len(), claim.checks.len());
            for d in &details {
                assert_eq!(d.per_seed.len(), 2, "{}: {}", claim.id, d.result.label);
            }
            let results: Vec<CheckResult> = details.into_iter().map(|d| d.result).collect();
            assert_eq!(Fact::holds(&results), results.iter().all(|r| r.passed));
        }
    }
}
