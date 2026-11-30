//! The headline claims at the defaults on small paired runs. `incentive
//! robustness` judges them at full size and across worlds.

use incentive_core::{Fact, FactRun, headline_claims};

/// Checks a claim on seeds 1 to 4 at `N = 600` for 120 days, on the seed
/// means, as the fact tests do.
fn check(id: &str) {
    let claim = headline_claims()
        .iter()
        .find(|c| c.id == id)
        .expect("known claim");
    let run = FactRun {
        seeds: (1..=4).collect(),
        population: 600,
        days: 120,
    };
    let results = claim.run_sequential(&run).expect("valid configurations");
    for r in &results {
        assert!(
            r.passed,
            "{} {}: {} has effect {} (sd {}) outside {}",
            claim.id,
            claim.title,
            r.label,
            r.effect,
            r.spread,
            r.bound.text()
        );
    }
    assert!(Fact::holds(&results));
}

// The tests judge the seed means. At this size every seed's effect of H2 to
// H6 lies in its band, and H1's on three of the four seeds: its harm cut
// reads -0.498 on seed 4 against a band ending at -0.5 (mean -0.582; round 6,
// `exports/analysis-r10/headline-test-size`). H7 holds on the mean of seeds 1
// to 4 but not on every seed (report trust's harassment cut: -2.20, -3.75,
// -1.46, +0.80 per 1,000), so it is left to the runner at full size, where
// every seed holds (lab #31). H8 was retired (lab #67) and the claims keep
// their ids. H9 is left to the runner as well (lab #59): at this size and
// length the coexistence preset keeps 0.788 of the most engaging design's
// engagement against a band above 0.75 (per seed 0.800, 0.761, 0.862,
// 0.739), outside it on one seed; its other three checks hold on every seed
// here (harm 0.30 of the most engaging design's, engagement 1.20 times and
// harm 0.40 of the engagement ranking's).

#[test]
fn calmer_feed_cuts_harm_more_than_engagement() {
    check("H1");
}

#[test]
fn survey_misranks() {
    check("H2");
}

#[test]
fn strict_classifier_cuts_toxicity_and_sanctions_the_innocent() {
    check("H3");
}

#[test]
fn trap_solution_cuts_harm_and_keeps_engagement() {
    check("H4");
}

#[test]
fn notifications_raise_engagement_not_wellbeing() {
    check("H5");
}

#[test]
fn engagement_lead_lasts() {
    check("H6");
}
