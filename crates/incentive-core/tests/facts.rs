//! The stylized facts of docs/model.md, section 15, on small paired runs. The
//! command-line runner's `facts` command runs the same checks at full size.

use incentive_core::{Fact, FactRun, facts};

/// Individuals per run at the test size.
const TEST_POPULATION: u32 = 600;

/// Departures accumulate slowly, so the harassment fact runs longer than the
/// others to hold with a reliable margin.
fn check(id: &str, days: u32) {
    check_sized(id, TEST_POPULATION, days);
}

fn check_sized(id: &str, population: u32, days: u32) {
    let fact = facts().iter().find(|f| f.id == id).expect("known fact");
    check_fact(fact, population, days);
}

fn check_fact(fact: &Fact, population: u32, days: u32) {
    let run = FactRun {
        seeds: (1..=4).collect(),
        population,
        days,
    };
    let results = fact.run_sequential(&run).expect("valid configurations");
    // These are regression checks of direction at a small size: they judge
    // the effect on the seed means against the band, as before. The runner
    // (`incentive facts`, `incentive report`) gives each check the verdict
    // on the 95% interval of its per-seed effect at full size, which 4 seeds
    // cannot settle. A check the model is known to fail (docs/model.md,
    // section 16) is reported by the runner but not required here.
    for r in results.iter().filter(|r| r.required()) {
        assert!(
            r.passed,
            "{}: {} has effect {} (sd {}) against threshold {}",
            fact.title, r.label, r.effect, r.spread, r.threshold
        );
    }
}

/// Fact 1's last two checks, its size in the field's designs (lab #73), are
/// declared post hoc and read once, by the registered full-size run; no
/// other run reads them. So the test judges the first three checks on the
/// first two variants alone, which they read, as before lab #73: the
/// engagement ranking (with the audit on, which changes none of its
/// metrics) against the chronological feed.
#[test]
fn engagement_ranking_amplifies_divisive_content() {
    let fact = facts()
        .iter()
        .find(|f| f.id == "amplification")
        .expect("known fact");
    assert_eq!((fact.variants.len(), fact.checks.len()), (4, 5));
    let before_lab_73 = Fact {
        variants: &fact.variants[..2],
        checks: &fact.checks[..3],
        ..*fact
    };
    check_fact(&before_lab_73, TEST_POPULATION, 120);
}

/// Both checks of the learning fact are judged against a band from 0.01
/// to 0.15, and in a short run the rise is large: at `N = 600`, on seeds 1
/// to 4, after 120 days the rise is 0.118 (standard deviation 0.037, about two
/// standard errors of the 4-seed mean below the upper bound) and the rise
/// minus the rise without learning 0.099 (0.034). Since the exposure
/// contagion (lab #38) carries part of the rise, the difference shrinks over
/// a longer run: 0.075 after 240 days, 0.053 after 365, and 0.032 at full
/// size (`N = 2,000`, 365 days). At `N = 1,000` after 120 days the rise is
/// at 0.106 (0.021, about four standard errors inside the upper bound) and
/// the difference at 0.093 (0.024, about seven inside the lower bound): the
/// cheapest size at which both lie at least three standard errors inside
/// both bounds (at `N = 600` after 240 days, 3.2 and 3.5).
#[test]
fn social_reward_teaches_outrage() {
    check_sized("outrage-learning", 1_000, 120);
}

/// Fact 3's exposure checks read a holdback over the last 90 days of the run
/// on the follow graph the ranked feed built (docs/model.md, 13.2), so they
/// need a ranked year before it: at `N = 600`, seeds 1 to 4, the
/// misinformation ratio is 0.644 after 120 days (below its bound of 1.05),
/// then 1.120 after 240 (about two standard errors above it) and 1.519
/// after 365, where the toxic ratio, 0.817 (0.077), lies about two standard
/// errors below its bound of 0.9. At `N = 1,000` after 365 days the toxic
/// ratio is at 0.721 (0.045) and the misinformation ratio at 1.654 (0.116),
/// each at least eight standard errors inside its band: the cheapest size
/// with a reliable margin (at `N = 2,000` after 240 days, 0.664 and 1.278,
/// about four). After lab #50's milder Outrage posts the toxic ratio at
/// `N = 1,000` fell to 0.460 (0.172), below its lower bound of 0.5, while
/// at full size the toxic check passes (8 seeds: 0.696, 0.568 to 0.836) and
/// the fact holds on its seed means (its polarisation check is undecided
/// there). By the rule of lab #50 for a test that fails at its size while
/// its fact holds at full size, it takes the smallest larger size the integration tests
/// already use, fact 6's `N = 2,000` for 365 days, with the band and the
/// seeds unchanged: there the toxic ratio is 0.677 (0.215) and the
/// polarisation check 0.0485 (0.0037), both inside their bounds on the
/// seed mean. Since lab #68 the polarisation check is the treated's change
/// in standard deviations, chronological minus placebo, within -0.03 to
/// +0.03, and the day-90 comparison is reported only. At this size it read
/// -0.0167 (0.0155) before lab #69's order of a day's posts and -0.0480
/// (0.0108) at lab #70's constants, outside its band, so by the owner's
/// decision it is a known limit, which this test does not require.
#[test]
fn chronological_feed_cuts_time_and_barely_moves_polarisation() {
    check_sized("chronological-feed", 2_000, 365);
}

#[test]
fn forwarding_limits_slow_viral_spread() {
    check("forwarding-limits", 120);
}

#[test]
fn harassment_drives_targets_away() {
    check("harassment-exit", 240);
}

/// The deactivation fact needs the whole year: its effect builds up over
/// the year. With the paired design (docs/model.md, 13.2) the per-seed
/// effects scatter widely (standard deviation about 0.07 at full size), and
/// at the default `time_cost` of the time (0.06 in hub #23's round; 0.03
/// since lab #50) the effect lies close to its lower bound of 0.02, so the
/// size is chosen by what this test judges, the mean of
/// seeds 1 to 4 after 365 days, at the default and its neighbours on the
/// calibration grid (0.055 and 0.065). In the round of hub #23 only the full
/// size held the bound at both neighbours (at `N = 1,500`, 0.017 at 0.055).
/// At the fixed point after labs #32, #38 and #34, at `N = 600` it is -0.028
/// at the default and at `N = 1,000` -0.003, both below the bound; at
/// `N = 1,500` it is 0.036 (0.046 and 0.079 at the neighbours), less than a
/// third of a standard error of the 4-seed mean (0.057) above the bound; at
/// `N = 2,000` it is 0.081 (standard deviation 0.050, about two and a half
/// standard errors above), with 0.075 and 0.097 at the neighbours. The full
/// size is kept.
#[test]
fn leaving_the_platform_raises_wellbeing() {
    check_sized("deactivation", 2_000, 365);
}

/// The notifications-off fact (docs/model.md, 13.2) measures the run's last
/// week against the week before. With the paired design and one session a
/// day, its sessions check (the one closest to its bound of -0.4) is -0.322
/// SD at full size (`N = 2,000`, 365 days, 8 seeds). At `N = 600`, seeds 1
/// to 4, it is -0.376 after 120 days (standard deviation 0.064, under one
/// standard error of the 4-seed mean inside the bound), -0.325 after 240
/// days (0.061, about two and a half standard errors inside) and -0.323
/// after 365 days (0.065, about two and a half); at `N = 1,000` it is -0.350
/// after 240 days (0.046, about two). So the test runs 240 days at the small
/// population, the cheapest size with the widest margin (about five standard
/// errors there in the round of hub #23).
#[test]
fn a_week_without_notifications_barely_changes_use_or_wellbeing() {
    check("notifications-off", 240);
}
