# Validation of the incentive lab model (lab #31, updated after milestone 6)

This document records how well the model of [model.md](model.md) reproduces empirical findings, and how stable and
sensitive its results are under noise on the world assumptions. Lab #31 wrote it on 2026-11-27; milestone 2 (labs #32
to #39, hub #25), milestone 3 (labs #40 to #45, hub #26), milestone 4 (labs #46 to #49, hub #27) and milestone 5
(labs #50 to #55, hub #28) implemented the recommendations of its section 8 in turn. The update after milestone 5, of
2026-11-29, reported every result again from runs of the release build of that round (binary
`exports/robustness/bin/incentive-r8`, with its SHA-256 beside it). Milestone 5 changed the model: lab #50 settled the
toxic-share target on 16 seeds by the rule written at milestone 4, which lowered Outrage's base toxicity from 0.30
to 0.28 and refitted the contagion, the fixed point and V1's dose (2.2), and lab #31's range rule then rescaled the
tier's two ranges to explore (2.6). Labs #51 and #54 diagnosed V5 and H8 without changing the model; labs #52, #53
and #55 searched the literature. Milestone 4's value stands beside the new one, marked "M4" (from
`exports/validation-r7/` and `exports/robustness/r7-*`); earlier values are in earlier versions of this file (git
history) and in the history lines of 4.2.

Milestone 6 (round 5; labs #57 to #64, hub #30), also of 2026-11-29, followed an adversarial review of the lab
(`exports/review-2026-11-29/review.md`, lab #56), which found this document's own account of the record too favourable.
The round changed no dynamics: no constant, band, count or default moved, so nothing was refitted, and the robustness
runs of sections 5 and 6 are milestone 5's, except 6.7, H9 and H1 to H8 on a second sample of worlds. What it did: it
restates the scorecard as the checks were registered (4.2), and it adds instruments that were missing. They are a table
of the default world under fixed conditions of size, horizon and mechanisms switched off (4.5); a ninth headline claim,
H9, for the coexistence result (3.3); a reported row that reads V1's time in the field's own unit (4.1); measurements of
fact 2 without the contagion and of the designs level at the top in engagement (3.1, 3.3); the sources of two in-sample
bounds (3.1); and a second code review, whose main finding, a defect in the order of posts within a day, is sized by a
diagnostic build (4.6). What it did not do: it fixed no defect, tuned nothing and added no required check out of sample.
Its numbers come from the binary `exports/robustness/bin/incentive-r9`, which is milestone 5's source plus measurement
and tooling only; its baseline run reproduces the default world of `exports/robustness/r8-local` in all 49 rows, text
for text (2.8). The working notes are `exports/analysis-r9/notes.md`. Where a passage that milestone 6 did not touch
says "this round" or "this update", it means milestone 5.

The differences against M4 are not seed effects. Every world keeps M4's position in the hypercube and M4's seeds, but
runs at lab #50's constants, and the price, the uptake scale and the contagion are drawn from moved ranges, so a
difference mixes the model change with the ranges. With other constants the same seed still gives another history, so
shifts of a few points in a hold share lie within the noise of 100 to 240 worlds (about 3 to 5 points for one standard
error). Every number names the file it comes from; the files sit under the gitignored `exports/` folder and the commands
of 2.8 regenerate them.

## 1. Purpose

The lab is a toy model for intuition about incentive design on one platform (model.md, section 1). Its results are only
as strong as two things this document measures:

- **Fit and accuracy.** Fit is how well the model reproduces what it was tuned on (the stylized facts, the calibration
  targets and the headline claims). Accuracy is how well it reproduces field findings it was never tuned on, with bands
  fixed before the model was run on them.
- **Stability and sensitivity.** Stability is whether a result survives small noise (about +-25%) on every world
  assumption around the defaults. Sensitivity is how a result moves across a range of each assumption, and which
  assumptions drive it. There are two sets of ranges: plausible ranges, which stand for beliefs, and the revised ranges
  of model.md section 11, which explore. Every summary gives the plausible hold share and, beside it, the revised one
  over the non-degenerate worlds (lab #45) and over the living platforms of lab #49 (2.7).
- **Conditions (since milestone 6).** Under which fixed conditions a verdict at the defaults holds: the size of the
  society, the length of the run, and each of five mechanisms switched off (4.5). It says what a passing check is
  evidence for.

The analysis ends in an overall assessment with its conditions attached (section 7), in what happened to milestone 5's
recommendations and the new ones (section 8), and in the limits of this validation (section 9).

## 2. Method

### 2.1 In-sample and out-of-sample

In-sample checks were used in tuning, so passing them shows the calibration: the seven stylized facts of sections 13.4
and 15 of model.md (14 required checks, no known limit), the calibration targets of 13.2, among them since lab #40 the
toxic share under the integrity preset, and the headline claims H1 to H9 (`crates/incentive-core/src/headline.rs`; 17
required checks), which are the exhibit claims of 13.3 and, since lab #59, the coexistence claim of 13.7 written as band
checks. H9 is in sample in a stronger sense than the others: its design was found by search in the default world, and
its bands were fixed with the default world's values known (2.2, 3.3). The held-out regretted share of 13.4 was named
before tuning and never tuned on; it is reported with the in-sample results because it belongs to the calibration
record.

Out-of-sample checks are the battery V1 to V10 (`crates/incentive-core/src/validation.rs`, run by `incentive validate`):
ten field findings, none used in calibration. Since milestone 6 the battery prints 23 checks: 21 required, one known
limit (V3's own toxicity) and one reported row that is not required (V1's time in the field's unit, lab #62; 2.5). Since
lab #48 two of the required checks, V2's and V10's informedness checks, are judged in direction only (2.5). Sources and
quotes are in `exports/research-validation/notes.md` and `exports/research-2026-11-26/notes.md`; milestone 5's search
for new checks is in `exports/research-r8/notes.md`, and milestone 6's search for the sources of fact 1's band and fact
3's bound in `exports/research-r9/notes.md`.

### 2.2 Pre-registration

Lab issue #31 fixed the out-of-sample checks and their bands from the literature before any run (its comment of
2026-11-26, 22:30). The bands are relative changes unless the field gives standard deviations. An amendment at 22:35,
also before any V run, moved every check onto the integrity preset (2.3). Milestones 2, 3, 5 and 6 kept every band;
milestone 4 changed two, after their results had been seen (below).

Each milestone fixed its in-sample targets before tuning, from sources other than the V checks'
(`exports/research-recs/notes.md`). Milestone 2: the misinformation share under the integrity preset, 2.5% (lab #32),
the note timing (lab #34), the causal relative risk of a hostile post after a fully hostile feed, 1.6 (lab #38), and the
plausible ranges (lab #35). Milestone 3 (lab #40, its comment of 2026-11-27, 20:50, before any tuning run): the toxic
share of impressions under the integrity preset at 3.2%, band 2.2% to 4.2%, the share of Facebook feeds that Guess et
al. (2023) estimated as uncivil, the in-sample study behind fact 3 (Nyhan et al.'s 3.15%, V1's source, was not used).
The mapping was fixed with it: a post whose toxicity exceeds 0.5 counts as uncivil, as a classifier's label would mark
it, one to one, without rescaling (a loose mapping, section 9). The rule changed only the base toxicity of the two
hostile styles (model.md 4.1) and chose the smallest shift that reached the band. Milestone 4 tuned nothing.

Milestone 5 (plan `exports/plan-r8/plan.md`, reviewed; rules on labs #50 to #55, 2026-11-28 and 29) fixed each rule
before the run it governs:

- **Lab #50's target rule**, written at milestone 4 (its 8.2, item 5): measure the integrity preset's toxic share on
  seeds 1 to 16; if the mean stays above 4.2%, repeat lab #40's profile step once and the refits in lab #40's order,
  then record the 16-seed share whatever it shows. It read 0.0428, so Outrage moved from 0.30 to 0.28, the smallest
  shift into the band on 8 seeds (0.0354), and the contagion, the fixed point and the doses were refitted.
- **The cycle-break rule**, fixed when the fixed point alternated between `time_cost` 0.02 and 0.03 (fact 6 is flat
  there within the 8-seed noise): fact 6 on seeds 1 to 16 at six grid values, a least-squares line, the grid value
  nearest its crossing of 0.060 (0.03), the other constants refitted once, no further round (model.md 13.2's last
  block). Fact 6's 16-seed value at the defaults is therefore the fit itself (3.1).
- **The test-size rule**: a facts integration test that fails at its test size while its fact passes at full size moves
  to the next size the tests already use, band and seeds unchanged. It moved fact 3's test to `N = 2,000`. The tests are
  regression checks of direction and judge no verdict here.
- **The range rule** of lab #31, applied before the robustness runs: a documented range written for a default that
  calibration moved is scaled by the code default over the old one (2.6).
- **Diagnostics and searches**: lab #51's plan pre-registered that a later model change motivated by its diagnosis makes
  V5's extremes post hoc unless its strength comes from an independent source; lab #52 fixed acceptance rules for new
  checks before its search; lab #53 limited itself to a source search, any model change being the owner's decision.

The V checks were not looked at while tuning; the doses were read from their dose lines alone.

Milestone 6 (plan `exports/plan-r9/plan.md`, its last section; rules on labs #57 to #64, 2026-11-29) tuned nothing. Each
rule was fixed on its issue before the run or the reading it governs, and each issue declared what was post hoc or
already seen:

- **Lab #57, the counting rule.** The scorecard leads with the count "as registered" (2.5, 4.2), and the later rules
  follow as changes made with the results known. This restates results that had all been seen; no run decides it.
- **Lab #58, the conditions table.** The default world on seeds 1 to 16 under conditions fixed in advance: 1,000 and
  4,000 people; 180 and 730 days, for the headline claims only; adaptation off (the rates of learning, imitation,
  contagion, learned intensity and evasion at 0); hostility's appeal at 0; bots at a tenth; habit at 0; nobody leaving
  (churn, harassment exit and reputation sensitivity at 0). Doses are not re-set. The words blind, size-dependent and
  horizon-dependent were defined with it (2.5). Declared as already seen, from the review's runs: the facts at 1,000
  people on 8 seeds; the headline claims at 1,000 people on 8 and 16 seeds and at 4,000 on 8; fact 6 at 4,000; the
  out-of-sample battery at 1,000 people on 16 seeds and with adaptation off on 8 seeds (16 pass, 0 undecided, 5 fail);
  H1, H8 and design 34 against the preset with adaptation off; and design 34 against the preset and the engagement
  ranking at 180 and 730 days and with nobody leaving, on seeds 9 to 16. For those the table is not a first reading.
- **Lab #59, H9.** The coexistence claim as four band checks in `headline.rs` (3.3). Its bands were fixed with the
  default world's values and the review's 48 sampled worlds known, and the issue declares it; at the defaults H9 is
  therefore an in-sample claim. The issue also registered H9's test: a second sample of worlds that no run had seen
  (`--sample-seed 2`); its result is in 6.7.
- **Lab #60, the engagement frontier.** It replaces a rule that picks one design. The designs "level at the top" are
  those within 2% of the highest confirmed engagement among the 65 candidates of the atlas; the margin was fixed before
  the table was read again, with 1% and 5% reported beside it, and the set's membership was fixed from seeds 9 to 16
  before the run. The set, the engagement ranking and design 34 then ran on seeds 33 to 48, which chose nothing: seeds 9
  to 16 chose the designs, and the review had used 17 to 32.
- **Lab #61, fact 2 without the contagion.** The fact's two checks on seeds 1 to 16 with the contagion at 0, the verdict
  by the 95% interval, and the text for each outcome fixed first; one bounded sweep of the learning rate (half, default,
  double; contagion on and off; 8 seeds), and no further run.
- **Lab #62, V1's time in the field's unit.** A measurement-only metric, `feed_experiment_dwell_sd`, and a row in SDs
  with the field's interval as its band, reported and not required. Its SD row is declared post hoc: it was written
  after the review had read V1's time against the field's SDs. The registered check keeps its band and its verdict.
- **Lab #63, the bounds of fact 1 and fact 3.** A source search, the repository's own record first. With it one
  like-for-like reading of fact 3's polarisation on lab #33's switch design, in SDs, against -0.03 to +0.03, its rule
  fixed on the issue before the value was read; reported and not required. Neither band changes.
- **Lab #64, the second code review.** A read-only pass over the files the review had only searched. A defect in the
  dynamics is reported and not fixed in this round. Its size is read from a diagnostic build that is not shipped, with
  the constants not refitted (4.6).

Two checks need a dose, set as manipulation checks, not outcomes. V1's same-group down-ranking penalty is calibrated so
that the treated's same-group impression share falls by a third, as in the field (53.7% to 36.2%), and V3's hiding
threshold so that about 7% of the treated's impressions are hidden. Lab #50 re-set both at its constants on lab #31's
grids (model.md 13.2's last block): V1's penalty moved from 0.26 to 0.27 (-0.325 on 8 seeds), and V3's threshold stayed
at 0.56 (0.0689). On 16 seeds they give -0.311 (95% interval -0.359 to -0.262) and 0.0652 (0.0604 to 0.0701) under the
integrity preset, and -0.339 and 0.184 under the engagement ranking (`exports/validation-r8/validation.md`; M4 -0.314
and 0.0689). V4's friction dose does not map onto the field's accuracy prompt, so V4 judges direction only.

Design changes made after a failure had been seen, each fixed on the issue before any rerun: V5 and fact 3's exposure
checks moved to a mid-run switch on a shared follow graph (lab #33, 2.4), V7 moved to the field's notes design
(lab #41, 4.3), and V2's and V10's informedness checks are judged in direction only (lab #48, 2.5). V7's change was
decided after milestone 2 had measured the result it gives, and lab #48's after both informedness results were known (V2
with the field's sign, V10 against it), so neither V7 nor the two informedness checks count as genuine tests (4.2).
Since lab #57 the scorecard leads with the count as registered, in which all three are genuine tests that fail; the
count without them follows as the later rules (4.2).

### 2.3 The integrity preset as the realistic feed

The field studies ran on Facebook, Instagram and Twitter, whose ranked feeds carry integrity measures. The model's
stand-in is the integrity preset (model.md, 14.1): the engagement ranking with demotion instead of removal, a quality
signal, see-less feedback and demoted community notes. Facts 3, 6 and 7 already compare against it. Every V check is
judged under it; the same check under the plain engagement ranking is reported beside it as a sensitivity and not
judged. V7 is the one exception to the preset as it stands: it runs the preset with notes on and no ranking penalty for
noted posts, the field's notes design (lab #41), and its engagement-ranking twin likewise. "Realistic" names the
preset's role, not its make-up: its readers see far more bot posts and Outrage than field feeds show (4.3, 9).

### 2.4 Paired designs and the switch design

Every comparison is paired by seed: both arms run on the same seeds, so they share the population and its draws. The
experiments (facts 3, 6 and 7, and V1, V2, V3, V5, V10) go further: the real run and its placebo draw the same treated
people, and the effect is the treated's change in the real run against their change in the placebo. The field compares
randomised groups instead; the paired design removes most of the between-person noise and cannot be run in the field.
The feed experiments treat a random 0.2 of the regular users over the last 90 days (V1, V5, V10, fact 3) or 42 days
(V3); the break of V2 lasts 35 days.

The chronological switch (lab #33, model.md 13.2) is a feed experiment of kind `chronological`: under the integrity
preset the treated read the chronological feed of their in-network posts for the last 90 days, real against a placebo
that keeps them on the ranked feed, on the follow graph the ranked feed built over the earlier days. It copies Twitter's
holdback (V5, Huszar et al. 2022) and Guess et al. (2023)'s three-month switch (fact 3's toxic and misinformation
checks). Since lab #51 a feed experiment also reports, without changing any other column, the treated's impressions by
author band split into direct in-network, in-network via a reshare and recommended items, and their impressions of bot
posts split the same way (model.md 9.2).

### 2.5 Verdict rules

At the defaults each V check runs on 16 seeds at full size (`N = 2,000`, 365 days; lab #43), the facts and the headline
claims H1 to H8 on 8 (lab #50's runs) and, since lab #46, also on 16 as the default world of the robustness runs; H9 was
run on seeds 1 to 16 only (lab #59). The verdict judges the 95% t-interval of the per-seed effect: PASS when it lies
inside the band, FAIL when it lies wholly outside, UNDECIDED when it crosses a bound. Seed means are reported beside the
intervals. A known limit is reported and not required. So is a reported row: a check printed with its band and its
verdict whose verdict enters no count. Milestone 6 has two. V1's time in SDs is a row of the battery (the code marks it
`reported_only`, beside `known_limit`) and is declared post hoc (lab #62). Fact 3's polarisation on the switch design is
a reading from a script, with its rule fixed before the value was read (lab #63; 3.1).

Ratio convention (lab #39), one for every check of the battery, the facts and the headline claims: a ratio, relative
change or elasticity effect is a ratio of seed means, the mean of one arm over the mean of the other on paired seeds.
Its 95% interval and its verdict are of the per-seed values (`a / b` on each seed), so the interval's centre, the mean
of the per-seed ratios, can differ from the effect; `validation.json` and `facts.json` keep both (`effect` and
`interval.mean`). Within one run, V6, V7 and V8 pool their counts over the summary window (a ratio of sums, not a mean
of daily ratios), and the feed experiments' shares and reach measures pool over the treated group and the experiment's
days. The old means of daily ratios are printed as other measures, not judged.

An effect in standard deviations divides by the "SD used", which `incentive validate` prints with it: the participants'
spread at the experiment's start, the mean over the seeds of the SD in the effect's first arm. At the defaults it
is 0.2260 for polarisation (V1, V10), 0.2376 for affective polarisation (V2), and 0.0240 and 0.0232 for informedness
(V2, V10) (`exports/validation-r8/validation.md`). The raw change is printed beside it.

The direction rule (lab #48, decided 2026-11-28, 09:04, before any rerun and after both results had been seen): V2's and
V10's informedness checks have the band "below 0, open below" on the SD effect, whose sign is the raw change's, and
their labels end "judged in direction"; the SD effect and the raw change stay reported. The reason: no field study gives
a raw change of informedness; the field reports standardised effects on knowledge indices across very different people,
while the model's informedness spreads by only 0.024 at the defaults, so an effect in the model's SDs does not map onto
the field's (4.3). Because the rule was set with both results known, neither check counts as a genuine test any more,
and the scorecard gives the genuine tests both under lab #31's bands and after this change (4.2).

In the robustness runs (2.6) a check holds in a world when its effect on the seed means lies inside its band, and a fact
or claim holds when all its required checks hold. Every band is open at its ends: an effect equal to a bound fails.
"Sign" is the share of worlds whose effect lies on the default world's side of its neutral value: 0 for a difference or
a relative change, 1 for a ratio and for the ratios and shares that V6, V7 and V8 read. Under the direction rule V2's
informedness holds exactly when it has the default's sign, and V10's exactly when it does not.

The count "as registered" (lab #57) means lab #31's bands and designs of 2026-11-26, with V5 and fact 3's exposure
checks on lab #33's design, which was fixed before its run and after lab #31 had seen those checks not pass. Under it V7
is judged under the integrity preset as it stands, and V2's and V10's informedness on lab #31's bands in SDs.
Section 4.2 leads with this count, gives the count at first contact (lab #31's first run, on 8 seeds) beside it, and
then the later rules of labs #41 and #48 as changes made with the results known.

The words of the conditions table (lab #58, 4.5), exactly as the issue fixed them. A check is BLIND to a mechanism when
its verdict on the 95% interval is the same with the mechanism off as at the baseline on the same seeds. A fact, claim
or check is SIZE-DEPENDENT when its verdict differs between two of the sizes 1,000, 2,000 and 4,000, or when the 95%
intervals of its effect at two sizes do not overlap. It is HORIZON-DEPENDENT likewise for 180, 365 and 730 days. Each
condition is one switch on the default world, on seeds 1 to 16; it is not a sampled world. Where a fact, claim or check
is size-dependent or horizon-dependent, this document states it for 2,000 people and 365 days.

### 2.6 Noise designs, seeds, range rules and failure classes

All three designs vary 54 settings: 51 world assumptions of the catalogue plus the troll share, the bot share and
`bot_strategy`. Held at their defaults (lab #35): the checking habits (`recheck_rate`, `notification_pull`,
`extra_session_share`) and `interruption_cost`, off by the owner's decision (model.md, 6.1 and 13.2), and
`base_session_items`, which sets the time scale like them. Design and run settings never vary.

Seeds come in three tiers: 2 seeds at full size for all three batteries; 4 (`--seeds-noisy 4`) for facts 2 and 5, H5,
V1, V4 and V10, and H7 in the two global designs; and 8 (`--seeds-noisiest 8`, lab #43) for V3, V5 and V9. Since lab #46
sampled world w runs every item on its tier's seeds plus w x 1000 (world 3 on seeds 3001 and 3002, or 3001 to 3008),
paired across the item's variants, so no two worlds share a seed (`SEED_BLOCK` 1000; the test
`every_world_draws_its_own_seeds` checks 241 worlds). The default world, world 0, runs every item and its baseline on
seeds 1 to 16 (`--reference-seeds 16`), so the summaries' "default" column is a many-seed effect; for the V checks it
equals `validate`'s on the same seeds, and on its first 8 seeds it reproduces lab #50's facts. Hold shares, signs,
failure classes and drivers come from the sampled worlds only.

- **Local (stability):** 100 worlds. Each assumption with a nonzero default is multiplied by U(0.75, 1.25) and clamped
  to its catalogue range; `leave_threshold` and `polarisation_backfire` (default 0) and `bot_strategy` keep their
  defaults, so 51 are jittered.
- **Plausible (belief):** 200 worlds on a Latin hypercube over lab #35's plausible ranges: default/1.5 to 1.5 x default
  for the 40 positive scales and the two population shares, default +- 0.15 (clamped to [0, 1]) for the 10 shares and
  weights, -0.05 to 0.05 for `leave_threshold`, and `bot_strategy` held at adaptive. The ranges follow the defaults that
  lab #50 moved: `time_cost` 0.02 to 0.045 around 0.03, `exposure_contagion` 0.193 to 0.435 around 0.29, the price 1.353
  to 3.045 around 2.03 and the uptake scale 0.0823 to 0.1853 around 0.1235.
- **Global (exploration):** 240 worlds on a Latin hypercube over the revised ranges of model.md section 11, with
  `bot_strategy` drawn uniformly: 39 documented, 5 scaled, 4 default/3 and 2 population ranges by lab #31's rule, and
  three judgement ranges (`leave_threshold` -0.1 to 0.1, `exposure_contagion` 0 to 0.58, `outgroup_like_cut` 0 to 1).
  Two documented ranges moved this round: the tier's price and uptake scale were written for hub #23's defaults (1.87
  and 0.0585) and kept since; lab #50's uptake scale, 0.1235, left its range of 0.01 to 0.12, so lab #31's rule scaled
  both by the code default over hub #23's, to 1.086 to 4.342 and 0.02111 to 0.2533 (model.md 11). The contagion's
  judgement range follows lab #38's rule, off to twice the default (0 to 0.56 at M4).

Sensitivity is the partial rank correlation (PRCC) of each assumption with each effect, with its Spearman correlation,
over the non-degenerate worlds. A PRCC is marked significant when it lies beyond two standard errors of 0, the SE being
1/sqrt(n - k - 2) for n worlds and k regression terms. With 53 numeric assumptions, about 4.55% of them, 2.4, lie beyond
2 SE by chance alone. R2 is the adjusted R2 of a rank regression of the effect on every varied number (and the
strategy's dummies in the global design).

Failure classes (lab #35; robust SD since lab #42): a failing world is "noise-compatible" when its effect lies within
two standard errors of its band, and "clear" otherwise. The SE is the seed SD over sqrt(seeds), and the seed SD is the
robust one: the median over the non-degenerate worlds of each world's SD of its per-seed effects, divided by the normal
consistency factor for its number of seeds (0.674 for 2, 0.888 for 4, 0.952 for 8), skipping non-finite values
(`crates/incentive-cli/src/robustness/stats.rs`, `robust_sd`; `mod.rs`, `seed_noise`). A guard: when that median is 0
while some world spreads, the seed SD is NaN and the failures stay unclassed. `summary.json` keeps the pooled SD
(`seed_sd_pooled`) and counts the worlds whose seeds agree exactly (`zero_spread_worlds`). One SE serves every world of
a check, so "clear" means beyond the typical world's seed noise, not beyond that world's own. An item fails within noise
when every failing required check does. The "seed share" is the squared SE over the variance of the worlds' effects: the
part of the worlds' spread that independent seed noise alone would make.

### 2.7 Degenerate worlds and living platforms

A world is degenerate when the default design's user share on its last day, averaged over the two seeds of its own
baseline, lies below 0.05: the platform has emptied, and most effects become ratios of near-zero quantities. The
summaries report hold shares over all worlds and over the non-degenerate ones; the second is an outcome condition.
Lab #49 fixed an input condition beside it: the revised-range hold shares over the worlds whose `habit_gain` lies above
the lowest fifth of its revised range (above 0.0225 of 0 to 0.1125), where M3 found half of the worlds degenerate (6.3).
They are called living platforms below and come from `worlds.csv` and `checks.csv`
(`exports/analysis-r8/scripts/living.py`).

### 2.8 Files and commands

| Material | Files |
| --- | --- |
| Validation at the defaults, 16 seeds | `exports/validation-r8/validation.md`, `validation.json`; doses in |
| | `exports/validation-r8.log` |
| Facts, H1 to H8 at the defaults, 8 seeds | `exports/recs5/final/facts/`, `final/headline/` (lab #50) |
| Facts, H1 to H8 at the defaults, 16 seeds | world 0 of `exports/robustness/r8-local/checks.csv` |
| H9 at the defaults, 16 seeds (lab #59) | `exports/robustness/r9-c0-baseline/` |
| Calibration report (model.md 13.3 to 13.6) | `exports/report-r8/report.md` |
| Local noise, 100 worlds | `exports/robustness/r8-local/` |
| Plausible ranges, 200 worlds | `exports/robustness/r8-plausible/` |
| Revised ranges, 240 worlds | `exports/robustness/r8-global/` |
| V5's decomposition and collapse, learned intensity (labs #51, #54) | `exports/analysis-r8/notes.md`, `v5_defaults.txt`, |
| | `v5_worlds.txt`, `h8_intensity.txt`, `h8_path.txt`, `h8_intensity_ir0.txt`, `runs/` |
| Research for new checks, the news share, fact 3's bound (labs #52, #53, #55) | `exports/research-r8/notes.md` |
| Milestone 5's analysis | `exports/analysis-r8/*.txt`, from `exports/analysis-r8/scripts/` |
| M4's runs and analysis | `exports/validation-r7/`, `exports/robustness/r7-*/`, `exports/analysis-r7/` |
| Milestone 6: the binary and its identity checks | `exports/robustness/bin/incentive-r9`; `exports/recs6/tooling/identity.log` |
| The default world under fixed conditions (lab #58) | `exports/robustness/r9-c0-baseline` to `r9-c9-noleave`; |
| | `exports/analysis-r9/conditions.txt`, `conditions.json`, `conditions-table.md` |
| The order within a day, diagnostic (lab #64) | `exports/robustness/r9-c10-neutral-order`; the build under |
| | `exports/recs6/c1-diag/` (not shipped); `exports/analysis-r9/c1_bots.txt`, `c1/` |
| Fact 2 without the contagion (lab #61) | `exports/analysis-r9/fact2/` |
| The engagement frontier on seeds 33 to 48 (lab #60) | `exports/analysis-r9/frontier/` |
| Fact 3 like for like; H8 and the harm index's scales; V7 as registered | `exports/analysis-r9/fact3_polarisation.txt`, |
| | `h8_weights.txt`, `v7-as-registered.txt` |
| Sources of fact 1's band and fact 3's bound (lab #63) | `exports/research-r9/notes.md` |
| The review and the code review (labs #56, #64) | `exports/review-2026-11-29/review.md`, `code-review.md` |
| Milestone 6's notes and scripts | `exports/analysis-r9/notes.md`, `exports/analysis-r9/scripts/` |

Each robustness folder holds `summary.md`, `summary.json`, `checks.csv` (with the per-seed effects), `worlds.csv` and
`worlds.json`. Milestone 5's scripts in `exports/analysis-r8/scripts/` are M4's, pointed at the r8 runs: `compare.py`
(M4 against milestone 5, every check, with drivers), `tables.py` (compact tables), `classes.py` (robust against pooled
classes), `world0.py` (the default world against many seeds, and the medians of M4 and M5), `world0_intervals.py` (the
facts and claims on 16 seeds), `degenerate.py` (degenerate worlds and bot strategies), `v5_bots.py` (effects by bot
strategy), `top3.py` (drivers) and `living.py` (lab #49); run them from the repository root with `python3 -I`, each
writing the `.txt` of its name. Labs #51's and #54's scripts are listed in `notes.md`. Every CLI run went through
`taskset -c 0-7 nice -n 19 ionice -c 3` (`exports/robustness/r8-chain.sh`, with `BIN` the binary named above):

```text
$BIN validate --seeds 16 --out exports/validation-r8
$BIN robustness --mode local --worlds 100 --seeds 2 --seeds-noisy 4 --seeds-noisiest 8 --reference-seeds 16 \
  --sample-seed 1 --battery all --out exports/robustness/r8-local
$BIN robustness --mode global --ranges plausible --worlds 200 --seeds 2 --seeds-noisy 4 --seeds-noisiest 8 \
  --reference-seeds 16 --sample-seed 1 --battery all --out exports/robustness/r8-plausible
$BIN robustness --mode global --ranges revised --worlds 240 --seeds 2 --seeds-noisy 4 --seeds-noisiest 8 \
  --reference-seeds 16 --sample-seed 1 --battery all --out exports/robustness/r8-global
```

Milestone 5's update added no run. The 8-seed facts and headline claims are lab #50's runs (`incentive facts --seeds 8`;
`incentive robustness --battery headline --worlds 0 --seeds 8`), and the report is `incentive report --seeds 1..8`
(model.md 13.3). M4's commands, among them V9 on 48 seeds, are in its version of this section (git history).

Milestone 6 added one option to the CLI: `incentive robustness --set path=value`, repeatable, which applies a setting to
every arm of every item, so that the default world can be run under a stated condition with every battery. Its runs are
the groups of `exports/robustness/r9-chain.sh` (`baseline`, `conditions`, `fact2`, `frontier`, `v7reg`, `c1diag`), with
`BIN` the r9 binary and the same `taskset`, `nice` and `ionice` prefix. The baseline is:

```text
$BIN robustness --mode local --worlds 0 --reference-seeds 16 --battery all --out exports/robustness/r9-c0-baseline
```

Each condition adds its options to that command and writes its own folder under `exports/robustness/`:

| Folder | Battery | Options added |
| --- | --- | --- |
| `r9-c0-baseline` | all | none |
| `r9-c1-n1000` | all | `--population 1000` |
| `r9-c2-n4000` | all | `--population 4000` |
| `r9-c3-d180` | headline | `--days 180` |
| `r9-c4-d730` | headline | `--days 730` |
| `r9-c5-noadapt` | all | `--set world.learning_rate=0 --set world.imitation_rate=0 --set world.exposure_contagion=0 --set world.intensity_rate=0 --set world.evasion_rate=0` |
| `r9-c6-noappeal` | all | `--set world.outrage_appeal=0` |
| `r9-c7-bots10` | all | `--set population.bot_share=0.005` |
| `r9-c8-nohabit` | all | `--set world.habit_gain=0` |
| `r9-c9-noleave` | all | `--set world.churn_base=0 --set world.harassment_exit=0 --set world.reputation_sensitivity=0` |
| `r9-c10-neutral-order` | all | none; run with the diagnostic binary `exports/recs6/c1-diag/incentive-c1` (4.6) |

Fact 2's runs are `incentive facts --fact outrage-learning` with the contagion and the learning rate set through
`--set`; the frontier's are `incentive run` on the atlas configurations with `--seeds 33..48`. The tables come from
`exports/analysis-r9/scripts/`: `conditions.py` and `conditions_md.py` (the conditions table), `baseline_identity.py`
(the baseline against world 0 of `r8-local`), `c1_bots.py`, `fact3_polarisation.py` and `frontier.py`. The diagnostic
build under `exports/recs6/c1-diag/` (`apply.sh`, `c1.patch`, `incentive-c1`) is not shipped. The second sample of
worlds that lab #59 registered is the chain's group `worlds` (6.7; `exports/analysis-r9/scripts/worlds.py`).

## 3. In-sample fit

### 3.1 Stylized facts

The facts at lab #50's constants (model.md 13.4): lab #50's 8 paired seeds (`exports/recs5/final/facts/`), the same
checks on seeds 1 to 16, the default world of milestone 5's robustness runs
(`exports/analysis-r8/world0_intervals.txt`), and M4's 16-seed effect. Every interval passes but those marked U,
undecided. Every row is for 2,000 people and 365 days; what the size and the order of posts within a day do to the facts
is at the end of this section.

| Fact | Check | Band | 8 seeds (95% interval) | 16 seeds (95% interval) | M4, 16 seeds |
| --- | --- | --- | --- | --- | --- |
| 1 | Outrage impressions, ER minus chronological | 0.15 to 0.6 | 0.578 (0.539 to 0.617), U | 0.576 (0.550 to 0.602), U | 0.547 |
| 1 | Reflective value per impression, chrono minus ER | 0.05 to 0.4 | 0.241 (0.214 to 0.269) | 0.241 (0.224 to 0.258) | 0.228 |
| 2 | Rise of the Outrage share of posts under ER | 0.01 to 0.15 | 0.110 (0.095 to 0.126) | 0.110 (0.101 to 0.120) | 0.094 |
| 2 | That rise minus the rise without learning | 0.01 to 0.15 | 0.071 (0.057 to 0.085) | 0.072 (0.064 to 0.080) | 0.057 |
| 3 | Time spent, chronological over ER | 0.4 to 0.9 | 0.588 (0.572 to 0.605) | 0.583 (0.573 to 0.593) | 0.594 |
| 3 | Polarisation difference at day 90 | below 0.05 | 0.046 (-0.053 to -0.038), U | 0.046 (-0.050 to -0.041) | 0.044 |
| 3 | Toxic share, switch, chrono over integrity | 0.5 to 0.9 | 0.696 (0.568 to 0.836) | 0.699 (0.636 to 0.783) | 0.700 |
| 3 | Misinformation share, switch, same | 1.05 to 3 | 1.806 (1.709 to 1.912) | 1.825 (1.770 to 1.883) | 1.799 |
| 4 | Largest cascades, depth cap 1 over none | 0.3 to 0.85 | 0.788 (0.767 to 0.811) | 0.793 (0.777 to 0.810) | 0.771 |
| 5 | Vulnerable who left, trolls 0.12 minus 0.03 | 0.03 to 0.3 | 0.099 (0.079 to 0.120) | 0.097 (0.078 to 0.116) | 0.096 |
| 6 | Break group's wellbeing, SDs | 0.02 to 0.25 | 0.072 (0.029 to 0.115) | 0.060 (0.035 to 0.086) | 0.047, U |
| 7 | Time a day, off minus placebo, SDs | -0.4 to 0.1 | -0.162 (-0.170 to -0.154) | -0.168 (-0.175 to -0.162) | -0.168 |
| 7 | Sessions a day, off minus placebo, SDs | -0.4 to 0.1 | -0.319 (-0.333 to -0.305) | -0.326 (-0.335 to -0.317) | -0.325 |
| 7 | Wellbeing, off minus placebo, SDs | -0.15 to 0.15 | -0.003 (-0.004 to -0.003) | -0.003 (-0.004 to -0.002) | -0.002 |

All 14 required checks hold on the seed means. On 8 seeds 12 pass on their intervals and 2 are undecided, fact 1's
outrage check and fact 3's polarisation check; on 16 seeds 13 pass and fact 1's outrage check is undecided (M4: fact 6).
Lab #50's milder Outrage posts are removed and demoted less, and the contagion is a little stronger, so feeds under the
engagement ranking hold more Outrage: fact 1's difference grew from 0.547 to 0.576 on 16 seeds, its interval now
reaching past the upper bound of 0.6 (three of the 16 seeds lie above it), and fact 2's rise and learning check grew
with it. Fact 3's polarisation check moved from 0.044 to 0.046; on 16 seeds its interval (0.041 to 0.050 in absolute
value) still lies inside the bound. Fact 6 passes on both seed sets, but its 16-seed value is the cycle-break rule's fit
on these very seeds (2.2), so the pass shows the calibration, not a test; fact 7's use checks were tuned on likewise.
Fact 3's toxic switch check scatters across seeds (0.696 ± 0.160 on 8), since the toxic shares it divides are small.

**Fact 2: learning and the contagion each give a bit over a third of the rise (lab #61).** Milestone 2 had measured fact
2 without the exposure contagion at its own constants (`exports/brady-check/`, 8 seeds; model.md 13.4): a rise of 0.019
and a learning check of 0.015, against 0.062 and 0.023 with it. From that, earlier versions of this paragraph said that
fact 2 is carried mostly by the contagion, and they noted that the check had not been rerun after labs #40 and #50.
Lab #61 measured it at the current constants on seeds 1 to 16, with the verdict rule and the text for each outcome fixed
first (`exports/analysis-r9/fact2/`). With the contagion at 0 the rise of Outrage's share of posts is 0.0423 (0.0377
to 0.0469), a pass on the fact's band, and that rise minus the rise without learning is 0.0399 (0.0349 to 0.0449), a
pass. By the rule the text is: learning from likes alone still raises Outrage's share. The four cells:

| Rise of Outrage's share of posts, seeds 1 to 16 | Contagion on (0.29) | Contagion off |
| --- | --- | --- |
| Learning on (0.1) | 0.1104 | 0.0423 |
| Learning off | 0.0388 | 0.0024 |

The rise without the contagion is 38% of the rise with it, and the rise without learning is 35% of it. Learning alone
adds 0.040 over neither and the contagion alone 0.036; both together add 0.108, so about 0.032, 29% of the rise, is the
two reinforcing each other. The earlier statement was one-sided: each alone gives a bit over a third. The registered
learning check keeps the contagion on in both of its arms (model.md 15), so its 0.072 holds the reinforcement as well as
learning's own part.

A faster learning rate gives a smaller effect, with the contagion and without it. The sweep, on 8 seeds (in each cell
the rise, then the learning effect):

| Learning rate | Contagion on | Contagion off |
| --- | --- | --- |
| 0.05 | 0.1125; 0.0731 | 0.0450; 0.0417 |
| 0.1 (default) | 0.1104; 0.0710 | 0.0411; 0.0378 |
| 0.2 | 0.0765; 0.0371 | 0.0260; 0.0226 |

So the fall with a faster rate, which the robustness runs show as a negative PRCC of `learning_rate` (6.4), does not
come from the contagion: it shows as clearly without it. What follows is a reading from the code. No run tested it,
because lab #61's rule allows no further runs. The learner keeps one running mean per style, updated only for the style
it wrote, chooses by a softmax over those means (temperature 0.25), and lets unwritten styles drift back to their
intrinsic value at 0.01 a day. Such a learner turns away from the style whose rewards vary most, and more so the faster
it learns: one bad draw (for Outrage a removal or a strike, which costs 1.0 plus deterrence) lowers the value at once,
and the style is then written, and so corrected, less often. A slow learner averages over more posts before it turns
away. The sweep is flat between 0.05 and 0.1 and falls at 0.2, which fits the reading. The sweep does not prove it.

**Fact 1's band is the model's own guard, not a field magnitude (lab #63).** The check is an absolute difference of the
Outrage share of impressions, engagement ranking minus chronological: 0.578 on 8 seeds, from shares of 0.654
against 0.071 over the summary window, a ratio of 9.2 (model.md 13.4). Its band, 0.15 to 0.6, has no field origin: it
was placed around the model's own worlds in round 1 (commit `e175edb`), and model.md 15 calls the upper bound a guard
against "a feed taken over by outrage". The field, ranked against chronological, read verbatim in full texts
(`exports/research-r9/notes.md`):

| Source | Measure | Chronological | Ranked | Difference | Ratio |
| --- | --- | --- | --- | --- | --- |
| Milli et al. (arXiv v6, Table 23) | anger, all tweets | 18.4% | 26.0% | +7.6 points | 1.41 |
| Milli et al. (Table 24) | anger, political tweets | 52.2% | 62.3% | +10.2 points | 1.19 |
| Milli et al. (Table 15) | out-group animosity, all tweets | 0.085 | 0.116 | +0.031 | 1.36 |
| Milli et al. (Table 27) | out-group animosity, political tweets | 36.7% | 44.1% | +7.3 points | 1.20 |
| Guess et al. 2023, Facebook | uncivil content | 1.8% | 3.2% | +1.4 points | 1.78 |
| Guess et al. 2023, Instagram | uncivil content | 1.6% | 1.6% | none | about 1.0 |
| Bouchaud et al. 2023 | toxic tweets | about 2.2% | about 3.3% | +1.1 points | 1.49 |

Every field difference lies below the band's lower bound (the largest is 0.102), and the field ratios run from 1.0
to 1.8, where the model's engagement ranking shows 9.2 times the Outrage of its chronological feed. No check sets the
Outrage share against a field magnitude: fact 1 tests the direction of its source's finding. Fact 3's toxic check (0.5
to 0.9) does match a field figure, Guess et al.'s 1.8 / 3.2 = 0.56. Two caveats on the comparison: the field's rankers
carry integrity measures, and the field's chronological pool was itself written under engagement incentives. The band
does not change in this round (8.2, item 2).

**Fact 3's polarisation bound has no derivation; read like for like, the model lies inside the field's interval
(lab #63).** The bound of 0.05, a relative difference between whole platforms over days 80 to 90, is in the first
implementation and has no derivation. Guess et al. (2023) give their estimates in SDs, were powered for d = 0.032 and
found no significant effect (main text, read in full); a secondary compilation of their supplement gives about 0 within
±0.03 SD on Facebook and ±0.02 SD on Instagram. The model has the study's own design, lab #33's switch (V5's two arms).
The rule was fixed on lab #63 before the value was read: the treated's polarisation change in SDs on seeds 1 to 16,
against -0.03 to +0.03. It reads -0.0131 SD (-0.0230 to -0.0033), a pass, reported and not required
(`exports/analysis-r9/fact3_polarisation.txt`). Fact 3's registered check and its bound stay as they are (8.2, item 2).

**The facts under the size and under a neutral order within a day (labs #58 and #64).** The table of 4.5 runs the 14
checks on seeds 1 to 16 at 1,000 and 4,000 people. Three change their verdict with the size: fact 1's Outrage difference
(undecided at 2,000 people on the band's upper edge, a pass at 1,000 and 4,000), fact 3's polarisation (undecided at
4,000: -0.049, interval -0.052 to -0.045, against 0.05) and fact 6 (-0.002 at 1,000 people, interval -0.037 to +0.032,
undecided; +0.060 at 2,000; +0.115 at 4,000). Five more keep their verdict while two of their intervals lie apart: both
checks of fact 2, fact 4, fact 5 and fact 7's wellbeing. Fact 6 is what `time_cost` is fitted to (2.2), so the value of
time is fitted for 2,000 people: at 1,000 the break's gain is about 0, and at 4,000 it is about twice as large. Under
the diagnostic's neutral order of posts within a day, with the constants not refitted (4.6), two fact verdicts move:
fact 3's misinformation ratio falls from 1.82 to 1.07 (1.02 to 1.13), undecided on its lower bound of 1.05, and fact 6
turns to -0.038 (-0.067 to -0.009), a fail. Fact 1's Outrage difference (0.576 to 0.574) and fact 3's time and toxic
ratio (0.70 to 0.73) do not move. With a mechanism off, hostility's appeal at 0 fails six of the 14 checks and habit at
0 three, and with adaptation off fact 2's learning check and fact 3's toxic check fail (4.5).

### 3.2 Calibration targets and the held-out target

At lab #50's constants (model.md 13.2, its last block; `exports/recs5/`, 8 seeds, default design unless named), with
M4's values, which were those of the fixed point after lab #40.

| Target | Now | Band | Verdict | M4 |
| --- | --- | --- | --- | --- |
| Toxic share, integrity, 16 seeds (lab #50) | 0.0301 (0.0254 to 0.0348) | 0.022 to 0.042 | holds | 0.0433 on 8, above |
| User share after 365 days | 0.520 (0.493 to 0.548; lowest seed 0.476) | 0.4 to 0.9 | holds | 0.511 |
| Toxic impression share | 0.107 (0.084 to 0.130) | 0.03 to 0.2 | holds | 0.131 |
| Outrage share of posts | rises by 0.110 (0.095 to 0.126), ends at 0.420 | rises, below 0.5 | holds | +0.091, 0.395 |
| Harm cut at a moderate engagement cost | Q&B: harm -83%, engagement -26% | judgement | holds | -83%, -24% |
| Causal relative risk of hostile posts (lab #38) | 1.608 at 0.29 | 1.4 to 1.8 | fitted | 1.591 at 0.28 |
| Held-out regretted share | 0.0087 (0.0076 to 0.0097) | 0.20 to 0.42 | fails | 0.0076 |

The toxic share under the integrity preset now meets its target. Lab #50's rule found 0.0428 on 16 seeds at M4's
constants, repeated the profile step once, and after the refits recorded 0.0301 ± 0.0089 on 16 seeds (0.0343 on seeds 1
to 8), inside the band and near its centre of 3.2%, with no third step. The seeds still scatter widely (0.020 to 0.051),
and the 16-seed mean is marked moving: it still changes over the summary window. Two targets named for the default
design, sessions per daily active (T3) and the notification share of sessions (T1), are missed by the owner's decision
and hold only in the checking habits world, which was not rerun at these constants. R1, R2 and the creators' living
share were refitted by the fixed point (model.md 13.2) and are not tests.

The held-out regretted share still fails on both its interval and its mean, two orders of magnitude below its band: with
one session a day the model has almost no compulsive use (model.md 13.4).

### 3.3 Headline claims

All 13 checks of H1 to H8 hold at the defaults on 8 seeds (`exports/recs5/final/headline/`; the report rows of
model.md 13.3 named) and pass on 16 (world 0 of the r8 runs). H9's four checks (lab #59) pass on seeds 1 to 16
(`exports/robustness/r9-c0-baseline/`); they were not run on lab #50's 8 seeds and have no M4 value. Effects follow the
ratio convention; the intervals are of the per-seed effects. Every row is for 2,000 people and 365 days. By lab #58's
definitions (2.5) H8 changes its verdict with the size, and H7 and H8 with the horizon; twelve more checks keep their
verdict across the horizons with intervals that lie apart (the readings follow the table, the lists are in 4.5).

| Claim | Check | Band | 8 seeds (95% interval) | 16 seeds (95% interval) | M4, 16 |
| --- | --- | --- | --- | --- | --- |
| H1 | Harm index, Q&B against ER, rel. (row 20) | -1 to -0.5 | -0.830 (-0.852 to -0.803) | -0.823 (-0.839 to -0.800) | -0.821 |
| H1 | Engagement index, Q&B against ER, rel. | -0.33 to 0.33 | -0.263 (-0.284 to -0.242) | -0.257 (-0.267 to -0.246) | -0.235 |
| H2 | Survey satisfaction, ER minus Q&B | above 0 | +0.012 (+0.006 to +0.019) | +0.011 (+0.007 to +0.014) | +0.011 |
| H2 | Wellbeing of ever-users, ER minus Q&B | below 0 | -0.099 (-0.108 to -0.089) | -0.098 (-0.104 to -0.092) | -0.092 |
| H3 | Toxic impressions, threshold 0.3 / default (row 9) | 0 to 0.5 | 0.079 (0.048 to 0.115) | 0.078 (0.063 to 0.096) | 0.071 |
| H3 | False-positive actions, same | above 3 | 13.1 (12.3 to 14.1) | 13.6 (13.1 to 14.2) | 12.9 |
| H4 | Harm index, trap solution minus ER (row 1) | below 0 | -0.155 (-0.185 to -0.125) | -0.154 (-0.173 to -0.135) | -0.167 |
| H4 | Engagement index, trap solution over ER | above 0.9 | 1.105 (1.086 to 1.124) | 1.113 (1.095 to 1.131) | 1.122 |
| H5 | Engagement index, intensity 1 over 0.6 (row 31) | above 1 | 1.256 (1.242 to 1.271) | 1.262 (1.252 to 1.273) | 1.262 |
| H5 | Wellbeing of users, intensity 1 minus 0.6 | below 0.01 | -0.009 (-0.016 to -0.003) | -0.010 (-0.014 to -0.005) | -0.009 |
| H6 | Engagement, last 95 days, ER over Q&B (row 13) | above 1 | 1.351 (1.313 to 1.391) | 1.340 (1.321 to 1.359) | 1.301 |
| H7 | Harassment per 1,000, trust 1 minus 0 (row 26) | below 0 | -2.64 (-3.24 to -2.04) | -2.73 (-3.19 to -2.27) | -2.62 |
| H8 | Harm index, `w_see_less` 5 minus 0 (row 6) | above 0 | +0.045 (+0.007 to +0.084) | +0.052 (+0.028 to +0.076) | +0.081 |
| H9 | Engagement index, design 34 over Max (13.7) | above 0.75 | not run | 0.838 (0.831 to 0.845) | - |
| H9 | Harm index, design 34 over Max | below 0.5 | not run | 0.208 (0.194 to 0.221) | - |
| H9 | Engagement index, design 34 over ER | above 1 | not run | 1.379 (1.359 to 1.402) | - |
| H9 | Harm index, design 34 over ER | below 1 | not run | 0.252 (0.238 to 0.266) | - |

The narrowest margin is still H8's: +0.052 on 16 seeds, two seeds of 16 below 0 (M4 +0.081). Its parts at lab #50's
constants (model.md 13.3, the components of 9.3 on 8 seeds): the brigading backfire adds +0.081 through harassment,
+0.026 through misinformation and +0.032 through polarisation, as brigaded marks sink people's popular posts and 0.19 of
society leave, while the toxic component takes 0.087 off the index, the toxic share falling from 0.107 to 0.020. The
backfire is about what it was; the toxic cut grew a little and polarisation's part shrank, so the sum fell.

Lab #54 measured how the penalty makes that cut (`exports/analysis-r8/notes.md`, 8 seeds plus 8 with
`intensity_rate` 0). The cut is reach, not intensity: an author's see-less record (`SL`, model.md 6.3) pushes all of
that author's posts down, so the toxic posts people write are no longer shown. Three results show it. People's toxic
impressions per impression fall from 0.103 to 0.002 while the Attack share of human posts doubles (0.016 to 0.034); at
matched learned intensity, about 0.57, the unpenalised arm's days 90 to 149 show 0.06 to 0.08 of people's toxic
impressions and the penalised arm's days 270 to 299 show 0.003; and with intensity frozen (`intensity_rate` 0) the
penalty still cuts them by 97%, against 98% with learning. Lab #47's channel exists but is secondary: the penalty
withholds the reward that builds intensity, which ends 0.074 lower over the summary window (0.566 against 0.639, -0.085
to -0.062). Learned intensity sets the cut's size: it lifts the unpenalised arm's people's toxic impressions from 0.015
without learning to 0.103, so the cut counts in the harm index; without learning bots refill the toxic share and H8's
difference is +0.119 (+0.090 to +0.148) instead of +0.045. Model.md 13.3 states the claim from this result. Section 6
shows how H8 hinges on the assumptions. H1's engagement cost, 26%, lies inside its band; H2's survey difference has an
interval starting at +0.006 on 8 seeds.

**H8 under the conditions (labs #58 and #64).** The backfire holds at the defaults for 2,000 people and one year. Under
the conditions of 4.5 and the diagnostic of 4.6, on seeds 1 to 16:

| Condition | Harm index, `w_see_less` 5 minus 0 (95% interval) | Verdict |
| --- | --- | --- |
| Baseline: 2,000 people, 365 days | +0.052 (+0.028 to +0.076) | pass |
| 1,000 people | +0.013 (-0.020 to +0.046) | undecided |
| 4,000 people | +0.087 (+0.072 to +0.103) | pass |
| 180 days | -0.003 (-0.018 to +0.012) | undecided |
| 730 days | +0.033 (+0.002 to +0.064) | pass |
| Adaptation off | +0.126 (+0.110 to +0.141) | pass |
| Hostility's appeal 0 | +0.139 (+0.126 to +0.152) | pass |
| Habit 0 | +0.127 (+0.115 to +0.140) | pass |
| Bots at a tenth | -0.068 (-0.078 to -0.059) | FAIL |
| Nobody leaves | -0.025 (-0.045 to -0.005) | FAIL |
| Neutral order within a day (diagnostic) | -0.044 (-0.068 to -0.020) | FAIL |

So the backfire needs the bots, people leaving and the shipped order of posts within a day; where it fails, the penalty
lowers the harm index. It is undecided at 1,000 people, the size at which the browser build starts, and at 180 days. Its
sign also depends on the harm index's scales (review finding F10; lab #54's runs, seeds 1 to 8,
`exports/analysis-r9/h8_weights.txt`). The index rebuilt from its components reads +0.048 (+0.009 to +0.087) on those
seeds, beside the recorded +0.045. With the toxic scale at 0.15 instead of 0.2 it reads +0.019 (-0.023 to +0.060), and
at 0.10, -0.010; with the harassment scale at 40 instead of 20, +0.006 (-0.029 to +0.041); with the polarisation scale
at 0.4, +0.031; with the misinformation scale at 0.05, +0.118; without the toxic term, +0.168. The direct measures stand
beside the index and do not hang on its scales: under the penalty toxic impressions fall from 0.107 to 0.020, about a
fifth, while harassment rises from 3.6 to 11.9 per 1,000, misinformation from 0.026 to 0.065 and polarisation from 0.533
to 0.567; the user share falls from 0.55 to 0.35, and the wellbeing of ever-users by 0.049. H8 stays in `headline.rs`
unchanged. Whether it stays a headline claim once the order within a day is fixed is the owner's decision (8.2).

**H7 and the horizon.** H7 holds at 180 days (-3.10) and at 365 (-2.73) and is undecided at 730 days: -0.26 (-0.68 to
+0.16). Its effect grows with the society, -1.86, -2.73 and -3.73 per 1,000 users at 1,000, 2,000 and 4,000 people, the
same verdict with intervals apart. It is undecided with adaptation off and with bots at a tenth (4.5).

**H9, coexistence (lab #59).** H9 writes the claim of model.md 13.7 as four band checks on three designs: the engagement
ranking; the `max-engagement` preset, front design 64 of the r8 atlas ("Max", "the preset"); and front design 34 of the
same atlas ("design 34"), whose levers are in the core as `presets::coexistence_design` and which is not a preset. The
four bands: design 34's engagement index over Max's above 0.75; its harm index over Max's below 0.5; its engagement
index over the engagement ranking's above 1; its harm index over the engagement ranking's below 1. Its status is in
sample: design 34 was found by search in the default world, and the bands were fixed with the default world's values and
the review's 48 sampled worlds known (2.2). At the defaults, on seeds 1 to 16, the four values are 0.838 (0.831
to 0.845), 0.208 (0.194 to 0.221), 1.379 (1.359 to 1.402) and 0.252 (0.238 to 0.266), and all four pass: design 34 keeps
84% of the preset's engagement at 21% of its harm, with 1.38 times the engagement ranking's engagement at a quarter of
its harm. Under the conditions (E engagement index, H harm index, ER the engagement ranking):

| Condition | E / Max | H / Max | E / ER | H / ER | Verdicts |
| --- | --- | --- | --- | --- | --- |
| Baseline | 0.838 | 0.208 | 1.379 | 0.252 | all pass |
| 1,000 people | 0.844 | 0.214 | 1.392 | 0.283 | all pass |
| 4,000 people | 0.835 | 0.202 | 1.356 | 0.250 | all pass |
| 180 days | 0.757 (0.750 to 0.765) | 0.214 | 1.150 | 0.265 | all pass |
| 730 days | 1.014 | 0.201 | 1.852 | 0.218 | all pass |
| Adaptation off | 0.937 | 0.360 | 1.302 | 0.539 | all pass |
| Hostility's appeal 0 | 1.030 | 0.524 (0.501 to 0.552) | 1.603 | 0.315 | harm over Max FAIL |
| Bots at a tenth | 0.789 | 0.167 | 1.281 | 0.221 | all pass |
| Habit 0 | 1.382 | 0.265 | 1.612 | 0.294 | all pass |
| Nobody leaves | 0.719 (0.711 to 0.728) | 0.190 | 1.030 | 0.245 | engagement over Max FAIL |
| Neutral order (diagnostic) | 0.81 | 0.173 | 1.347 | 0.211 | all pass |

The harm side holds everywhere except with hostility's appeal off, where the two designs differ less. The engagement
share runs from 0.72 to 1.38: it grows with the horizon (0.76, 0.84 and 1.01 at 180, 365 and 730 days) and falls to 0.72
when nobody can leave, where design 34's lead over the engagement ranking shrinks from 38% to 3%. That lead is people
staying. In the review's runs on seeds 9 to 16, design 34 shows as many items per daily active as the engagement ranking
(14.68), and its lead is membership: 0.77 of society are its users against 0.54. On seeds that chose nothing the picture
repeats: the review's seeds 17 to 24 gave 84% of Max's engagement and 19% of its harm, and seeds 25 to 32 gave 85% and
21%. Three qualifiers belong beside H9's numbers every time: they are for one simulated year (76% of the preset's
engagement at 180 days, 101% at 730); the lead over the engagement ranking is people staying (3% instead of 38% when
nobody can leave, and then 72% of the preset's engagement, below H9's bound); and H9 is an in-sample claim whose bands
were fixed with the default world's values known. Its test on worlds no run had drawn (6.7): it holds in 96% of
jittered and 86% of plausible worlds, and in 19% of the non-degenerate revised ones, where design 34 still has less
harm than the preset in 96% of the worlds but at most half of it in 22%.

**The designs level at the top (lab #60).** "The most engaging design" is one of several. By lab #60's rule (2.2) four
designs are level at the top, within 2% of the highest confirmed engagement: front design 64 (the preset), v0.3's record
holder (the preset until milestone 5; elsewhere in this file "v0.3's design 61", which is not front design 61 of the r8
atlas), front design 55 and front design 63. The 5% set adds front designs 61 and 56, and the 1% set is front design 64
alone. On seeds 33 to 48, which chose nothing (2,000 people, 365 days; `exports/analysis-r9/frontier/`):

| Design | Engagement index | Harm index | Harm minus the engagement ranking's | Net revenue | User share |
| --- | --- | --- | --- | --- | --- |
| Engagement ranking | 0.1776 (0.1746 to 0.1806) | 0.3206 (0.2966 to 0.3446) | | 12.9 | 0.54 |
| Front design 64, the preset | 0.2920 (0.2876 to 0.2965) | 0.3950 (0.3790 to 0.4111) | +0.075 (+0.061 to +0.088) | 7.4 | 0.62 |
| v0.3's record holder | 0.2939 (0.2913 to 0.2965) | 0.2862 (0.2770 to 0.2953) | -0.034 (-0.055 to -0.014) | 12.2 | 0.71 |
| Front design 55 | 0.2940 (0.2893 to 0.2987) | 0.2997 (0.2812 to 0.3182) | -0.021 (-0.040 to -0.002) | 9.5 | 0.71 |
| Front design 63 | 0.2885 (0.2850 to 0.2921) | 0.3884 (0.3709 to 0.4060) | +0.068 (+0.051 to +0.085) | 7.5 | 0.63 |
| Front design 61 (5% set) | 0.2820 (0.2791 to 0.2850) | 0.5085 (0.4989 to 0.5180) | +0.188 (+0.168 to +0.208) | 6.7 | 0.56 |
| Front design 56 (5% set) | 0.2817 (0.2776 to 0.2857) | 0.3012 (0.2862 to 0.3163) | -0.019 (-0.037 to -0.002) | 8.1 | 0.64 |
| Front design 34 | 0.2466 (0.2440 to 0.2493) | 0.0824 (0.0752 to 0.0896) | -0.238 (-0.258 to -0.219) | 19.7 | 0.76 |

- The four designs of the 2% set lie within 1.9% of each other on the fresh block (0.2885 to 0.2940), and the order at
  the top changes: front design 55 and v0.3's record holder lead, and the preset is third.
- Their harm index runs from 0.286 to 0.395: two have more harm than the engagement ranking (the preset and front
  design 63) and two have less. In the 5% set three have more and three less (harm 0.286 to 0.509).
- So the statement that the most engaging design found does more harm than the engagement ranking, which milestone 5's
  update made of the preset (8.3, item 1), is true of the preset and not of the set. It follows from which of four
  designs level in engagement was picked. No rule picks one design for a headline number, now or at the next atlas; the
  preset stays front design 64, named as one member of the set.
- Design 34 has 83.9% of the set's highest engagement (85.5% of its lowest); its harm is 21% of the set's highest harm
  and 29% of its lowest. The per-seed ratios against each member: front design 64, engagement 0.845 (0.833 to 0.857) and
  harm 0.208 (0.193 to 0.223); v0.3's record holder, 0.839 and 0.287 (0.266 to 0.307); front design 55, 0.839 and 0.275
  (0.255 to 0.296); front design 63, 0.855 and 0.212. Against the engagement ranking they are 1.388 and 0.257.
- The text by the rule: design 34 has about 84% of the engagement of the designs level at the top, at 21% to 29% of
  their harm, after one simulated year, and its lead over the engagement ranking is people staying.

**Revenue (review finding F6, checked by the main session).** On seeds 9 to 16 net revenue a day is 13.0 under the
engagement ranking, 7.5 under the preset and 20.0 under design 34, so design 34 earns 2.66 times the preset's net
revenue (`exports/review-2026-11-29/runs/variants/`, `exports/atlas-r8/full`). But the preset pays 45% of its revenue to
creators, and design 34 pays nothing and sells a subscription. With the preset's payout at 0 the preset earns 15.1 (at
an engagement index of 0.284) and the ratio is 1.32. With the subscription tier off (`subscription_uptake` 0) the three
earn 10.7, 6.3 and 9.7: design 34 earns less than the engagement ranking. From ads alone they earn 10.4, 11.4 and 8.75.
Design 34's subscription revenue is 11.25 of its 20.0.

In sample the model fits what it was tuned on: every required fact holds on the seed means, every headline claim holds
at the defaults (H1 to H8 on 8 and 16 seeds, H9 on 16), every target named for the default design holds except T1 and
T3, by decision, and the toxic share under the integrity preset lies inside its band on 16 seeds. The fit is a statement
about 2,000 people, 365 days and the shipped order of posts within a day: fact 6 and H8 change their verdict with the
size, H7 and H8 with the horizon, and fact 3's misinformation ratio, fact 6 and H8 under a neutral order (4.5, 4.6). The
one prediction it was not tuned on, the regretted share, still lies a factor of about 23 below its band.

## 4. Out-of-sample accuracy

### 4.1 The checks at the defaults

Integrity preset, 16 paired seeds, full size (`exports/validation-r8/validation.md` and `.json`); "rel." marks a
relative change, "U" undecided. The M4 column gives M4's effect and verdict on the same seeds; the differences come from
lab #50's model change, with V1's dose moved from 0.26 to 0.27, though with other constants the same seeds give other
histories, so a difference inside the intervals is noise.

| Id | Check | Model (95% interval) | Band | Verdict | M4 |
| --- | --- | --- | --- | --- | --- |
| V1 | Polarisation, SDs | -0.059 (-0.071 to -0.047) | -0.12 to 0.12 | pass | -0.064, pass |
| V1 | Toxic share, rel. | -0.004 (-0.057 to 0.040) | -0.35 to -0.02 | U | -0.016, U |
| V1 | Time per day, rel. | -0.066 (-0.076 to -0.056) | -0.10 to 0.05 | pass | -0.060, pass |
| V1 | Time per day, SDs (reported, not required) | -0.130 (-0.152 to -0.109) | -0.050 to 0.004 | FAIL (reported) | - |
| V1 | Misinformation share, rel. | -0.135 (-0.157 to -0.115) | -0.5 to 0 | pass | -0.132, pass |
| V2 | Affective polarisation, SDs | -0.061 (-0.068 to -0.055) | -0.14 to 0.02 | pass | -0.054, pass |
| V2 | Informedness, SDs, sign only | -0.503 (-0.544 to -0.461) | below 0 (was -0.3 to -0.05) | pass (post hoc) | -0.531, pass |
| V2 | Later use, rel. | -0.219 (-0.231 to -0.204) | -0.35 to -0.08 | pass | -0.215, pass |
| V3 | Time per day, rel. | -0.0095 (-0.0131 to -0.0057) | -0.25 to -0.02 | FAIL | -0.0085, FAIL |
| V3 | Engagement per day, rel. | -0.020 (-0.023 to -0.016) | -0.30 to 0 | pass | -0.020, pass |
| V3 | Own posts' toxicity, rel. (limit) | -0.003 (-0.011 to 0.005) | -0.45 to -0.10 | FAIL (limit) | -0.002, FAIL |
| V4 | Truth of shares, rel. | +0.009 (0.006 to 0.012) | 0 to 0.25 | pass | +0.010, pass |
| V5 | Partisan half's reach, ranked over chrono | 1.356 (1.288 to 1.456) | 1 to 5 | pass | 1.342, pass |
| V5 | Extremes' amplification over the middle's | 1.723 (1.554 to 2.369) | below 1.1 | FAIL | 1.852, FAIL |
| V6 | Out-group impressions over candidates | 0.940 (0.905 to 0.976) | 0.85 to 1 | pass | 0.943, pass |
| V6 | Out-group likes over impressions | 0.582 (0.563 to 0.601) | 0.75 to 0.97 | FAIL | 0.605, FAIL |
| V7 | Shares before the note | 0.813 (0.792 to 0.835) | 0.70 to 0.95 | pass (post hoc) | 0.812, pass |
| V8 | Shares per impression, Outrage over others | 2.705 (2.637 to 2.772) | 1.3 to 3 | pass | 2.716, pass |
| V9 | Elasticity of time to ad load | -0.020 (-0.041 to 0.001) | -0.15 to -0.01 | U | -0.009, U |
| V10 | Misinformation share, rel. | -0.084 (-0.098 to -0.069) | -0.8 to -0.05 | pass | -0.080, pass |
| V10 | Engagement per day, rel. | -0.030 (-0.038 to -0.023) | -0.5 to -0.01 | pass | -0.035, pass |
| V10 | Polarisation, SDs | -0.026 (-0.031 to -0.021) | -0.1 to 0.1 | pass | -0.030, pass |
| V10 | Informedness, SDs, sign only | +0.056 (0.032 to 0.080) | below 0 (was -0.5 to 0) | FAIL (post hoc) | +0.067, FAIL |

The field values, the engagement ranking's effect with the verdict its interval gets (not judged; 16 seeds), and the
kind of test (4.2), in the same order; the sources are in `exports/validation-r8/validation.md`.

| Id | Check | Field | Engagement ranking | Kind |
| --- | --- | --- | --- | --- |
| V1 | Polarisation | null, within 0.12 SD | -0.076, pass | calibration |
| V1 | Toxic share | -11% | -0.044, pass (M4 undecided) | test |
| V1 | Time per day | -0.02 SD, null | -0.101, undecided | test |
| V1 | Misinformation share | -28% | -0.063, pass | test |
| V2 | Affective polarisation | -0.06 SD, -0.031 SD | -0.097, pass | calibration |
| V2 | Informedness | -0.19 SD, -0.098 SD | -0.201, pass | post hoc (was test) |
| V2 | Later use | -23%, -15% | -0.265, pass | test |
| V3 | Time per day | -10% | -0.026, pass | test |
| V3 | Engagement per day | -0.056 SD | -0.039, pass | test |
| V3 | Own posts' toxicity | -30% | -0.025, fail | test (limit) |
| V4 | Truth of shares | +2.1% to +9% | +0.009, pass | assumed |
| V5 | Partisan half's reach | above 1 | 1.446, pass | test |
| V5 | Extremes' amplification | about 1 | 1.558, fail | test |
| V6 | Out-group impressions | 0.92 to 0.95 | 0.787, fail | test |
| V6 | Out-group likes | 0.83 to 0.94 | 0.411, fail | assumed |
| V7 | Shares before the note | about 0.85 | 0.911, pass | post hoc (was test) |
| V8 | Outrage shares | 1.35 to 2.8 | 2.392, pass | assumed |
| V9 | Ad load elasticity | -0.02 to -0.07 | -0.030, pass | assumed |
| V10 | Misinformation share | down | -0.103, pass | test |
| V10 | Engagement per day | down | -0.015, undecided (M4 pass) | test |
| V10 | Polarisation | null | -0.019, pass | calibration |
| V10 | Informedness | down | +0.086, fail | post hoc (was test) |

The battery prints 23 rows: the 21 required checks, the known limit and, since lab #62, the reported row. Of the 21
required checks 15 pass, 2 are undecided and 4 fail on their intervals under the later rules (V7 on lab #41's design,
the informedness checks in direction); 14, 2 and 5 with lab #31's bands for the informedness checks; and 13, 2 and 6 as
registered, with V7 under the preset as it stands (4.2). The first two are M4's counts, check for check: no verdict
moved under the integrity preset at milestone 5, and milestone 6 changed no required row. 16 checks hold on the seed
means (M4 15): V9's mean moved inside its band (-0.020, against -0.009 at M4), while V1's toxic share moved further from
it (-0.35%, against -1.6%); both stay undecided. The known limit, V3's own toxicity, still fails.

**V1's time in the field's unit (lab #62; reported, not required, declared post hoc).** Lab #31 registered V1's time as
a relative change with the band -0.10 to 0.05, while the field result is in SDs: -0.02 SD with a 95% interval of -0.050
to +0.004. The reported row divides the treated's change by the sample SD across the treated of each one's mean daily
time in the week before the experiment (the metric `feed_experiment_dwell_sd`). It reads -0.130 SD (-0.152 to -0.109)
against the field's interval: a FAIL. The registered row still passes at -0.066. So V1's time passes in the registered
unit and fails in the field's own. Under the conditions of 4.5 the row reads between -0.125 and -0.153 SD, except with
hostility's appeal at 0 (-0.025, inside the field's interval) and with habit at 0 (-0.064, undecided). V3's engagement
check has a field result in SDs beside a relative band too; it cannot be converted, because the field's index of nine
measures has no counterpart in the model, and it is a test of direction.

### 4.2 Scorecard

Milestone 6 rewrote this section by lab #57's counting rule (2.5). Earlier versions led with the counts under the later
rules, 15 of 21 checks and 8 of 11 genuine tests. The counts as registered now lead, and the later rules follow as what
they are: changes made with the results known.

**The count as registered.** Out of sample, 13 of the 21 required checks pass, 2 are undecided and 6 fail. Of the 14
genuine tests (defined below) 8 pass, 1 is undecided and 5 fail. At first contact, lab #31's first run on 8 seeds, the
counts were 11, 5 and 5 of 21, and 5, 5 and 4 of the 14 genuine tests. The table was checked against lab #31's
registration comment (2026-11-26, 22:30 UTC), its first-run comment (23:27 UTC), `exports/validation-r8/validation.md`
and this file as it stood at lab #31, M2, M3 and M4 (commits `7ddb60a`, `48f0c17`, `7f8d32a` and `dad7256`). "Kind" is
explained below.

| Check | Kind | First contact, 8 seeds | As registered today, 16 seeds | Under the later rules |
| --- | --- | --- | --- | --- |
| V1 polarisation | calibration | pass | pass | pass |
| V1 toxic share | test | undecided | undecided | undecided |
| V1 time | test | pass | pass (relative band; the field is in SDs, lab #62) | pass |
| V1 misinformation | test | pass | pass (band ends at 0) | pass |
| V2 polarisation | calibration | pass | pass | pass |
| V2 informedness | test | FAIL (+0.096 SD, wrong sign) | FAIL (-0.503 SD, band -0.30 to -0.05) | pass, lab #48 |
| V2 later use | test | pass | pass | pass |
| V3 time | test | undecided | FAIL | FAIL |
| V3 engagement | test | pass | pass (band ends at 0) | pass |
| V4 truth of shares | assumed | pass | pass | pass |
| V5 partisan half | test | undecided (0.959, registered design) | pass (1.356, lab #33's design) | pass |
| V5 extremes | test | FAIL (2.25) | FAIL (1.72) | FAIL |
| V6 ranking ratio | test | undecided (0.982) | pass (0.940; pass since M3; band ends at 1) | pass |
| V6 likes | assumed | FAIL | FAIL | FAIL |
| V7 shares before the note | test | FAIL (1.000) | FAIL (1.000 on every seed) | pass (0.813), lab #41 |
| V8 Outrage shares | assumed | pass | pass | pass |
| V9 ad load | assumed | pass | undecided | undecided |
| V10 misinformation | test | undecided (-0.064) | pass (-0.084; pass since M2, after lab #32) | pass |
| V10 engagement | test | pass | pass | pass |
| V10 polarisation | calibration | pass | pass | pass |
| V10 informedness | test | FAIL (+0.038 SD) | FAIL (+0.056 SD) | FAIL |

The counts (pass, undecided, fail):

| Count | First contact, 8 seeds | As registered today, 16 seeds | Under the later rules |
| --- | --- | --- | --- |
| The 21 required checks | 11, 5, 5 | 13, 2, 6 | 15, 2, 4 |
| The genuine tests | 5, 5, 4 of 14 | 8, 1, 5 of 14 | 8 of 11, after three checks leave the count |

Every check that left the count had failed as registered; no pass was ever re-examined. V7 as registered still
reads 1.0000 on all 16 seeds at today's constants (`exports/analysis-r9/v7-as-registered.txt`, which repeats the
review's run on this round's binary).

**What a pass can show.** "Kind" sorts the checks by what a pass can show:

- *Calibration-implied* (3: the polarisation nulls of V1, V2 and V10). `polarisation_rate` was cut so that fact 3's
  polarisation barely moves in three months (model.md 13.1, 13.4). All 3 pass.
- *Direction assumed* (4: V4, V6 likes, V8, V9). The direction is written into an equation (share friction scales
  impulsive shares, out-group likes are cut by `1 - outgroup_like_cut * outrage`, hostility raises shares, ads lower
  reflective utility). 2 pass, V6's likes fail and V9 is undecided.
- *Genuine tests* (14 as registered): the effect emerges from interactions no parameter was set for. 8 pass (V1 time and
  misinformation, V2 later use, V3 engagement, V5 half, V6 ranking, V10 misinformation and engagement), 1 is undecided
  (V1 toxic) and 5 fail (V2 and V10 informedness, V3 time, V5 extremes, V7).
- *The later rules* take three of the 14 out of the count, each with its result known: V7 (lab #41's notes design,
  chosen after M2 had measured what it gives) and the two informedness checks (lab #48's direction rule, set after both
  results). Under them V7 and V2's informedness pass and V10's fails; they are reported and not counted, which leaves 11
  genuine tests: 8 pass, 1 is undecided (V1 toxic) and 2 fail (V3 time, V5 extremes).

**The eight genuine passes.** What each of them is worth, by its history, by its band and by the conditions of 4.5
and 4.6:

| Genuine pass | At first contact | Band ends at or contains the no-effect value | Verdict moves with |
| --- | --- | --- | --- |
| V1 time | pass | yes (-0.10 to 0.05) | no condition; the row in the field's unit fails (4.1) |
| V1 misinformation | pass | yes (-0.5 to 0) | appeal 0 (fail), habit 0 (undecided) |
| V2 later use | pass | no (-0.35 to -0.08) | appeal 0 (fail), habit 0 (fail) |
| V3 engagement | pass | yes (-0.30 to 0) | appeal 0 (undecided), bots at a tenth (undecided) |
| V5 partisan half | undecided (0.959); a pass on lab #33's design | yes (1 to 5) | habit 0 (undecided) |
| V6 ranking ratio | undecided (0.982); a pass since M3 | yes (0.85 to 1) | appeal 0 (fail), habit 0 (undecided) |
| V10 misinformation | undecided (-0.064); a pass since M2, after lab #32 | no (-0.8 to -0.05) | bots at a tenth (undecided), neutral order (undecided) |
| V10 engagement | pass | no (-0.5 to -0.01) | appeal 0 (undecided) |

- Five were passes at first contact: V1 time, V1 misinformation, V2 later use, V3 engagement and V10 engagement.
- Three became passes after a change that followed the battery's own results: V5's half (the design of lab #33), V10's
  misinformation (after lab #32 recalibrated misinformation prevalence, a change that V2's and V10's informedness
  failures had motivated) and V6's ranking ratio (undecided at lab #31 and M2, a pass since M3).
- Five have a band that ends at the no-effect value or contains it, so they test a direction or a null: V1
  misinformation, V3 engagement, V5 half, V6 ranking and V1 time.
- One, V1's time, was registered in a relative band beside a field result in SDs, and fails in the field's own unit
  (4.1).
- All eight keep their verdict with adaptation off and with nobody leaving: every genuine pass is blind to adaptation
  and to churn. Five move with hostility's appeal at 0, four with habit at 0 and two with bots at a tenth. V1's time
  passes under every condition: it tests nothing the conditions vary.

So the battery's passes depend on the appeal of hostility and on habit. They do not test learning, imitation, the
contagion, learned intensity, evasion or churn (4.5).

**Under the later rules: directions against magnitudes.** This is the reading earlier versions led with. It counts V7 on
lab #41's design and the informedness checks under lab #48's rule. 17 required checks have a field direction; the other
4 are nulls or an upper bound (V1 polarisation and time, V10 polarisation, V5's extremes). Judged on the 95% intervals:

| | Checks | Direction right | Direction wrong | Not established | Magnitude in band | M4 |
| --- | --- | --- | --- | --- | --- | --- |
| Directional | 17 | 14 | 1 (V10 inform.) | 2 (V1 toxic, V9) | 11; 12 under the direction rule | 14, 1, 2, 11 (12) |
| Nulls and bound | 4 | - | - | - | 3 (V5 extremes fails) | 3 |

The direction is right for 14 of 17, as at M4; the magnitude for 11 of 17 under lab #31's bands, and for 12 under the
direction rule, which counts V2's informedness as in band because its size is no longer judged. Without the three post
hoc checks (V7 and the two informedness checks) the counts are 12 of 14 and 10 of 14. Where the direction is right but
the check fails, the model's effect is too small (V3 time, -0.95% against -10%) or too large (V6 likes, 0.58
against 0.83 to 0.94; and V2's informedness in SDs, -0.50 against -0.19, no longer judged). History: M4 had 15 passes, 2
undecided and 4 fails under the direction rule (14, 2 and 5 under lab #31's bands), 8 of 11 genuine tests passing (8
of 13); M3 14, 2 and 5, with the direction right for 14 of 17 and 8 of 13 genuine tests; M2 12, 3 and 6, with 12, 9 and
7 of 13; lab #31 11, 5 and 5, with 11, 8 and 5 of 14.

Five of the eight genuine passes counted here as "magnitude in band" have a band that ends at the no-effect value or
contains it (the table above); for them "in band" says a direction or a null, not a size.

5 of the 7 calibration-implied or assumed checks pass. Milestones 5 and 6 added no genuine test: lab #52 searched for
new checks of notes and informedness under rules fixed before the search, and no candidate passed them (4.3); milestone
6 added a reported row and no required check. The genuine tests that pass are still about time and engagement and the
exposure shifts of feed experiments (V5's half, V6's ranking ratio, V1's and V10's misinformation); none is about what
people write, how they like across groups or what they know. That lab #50's recalibration left every verdict where it
was is weak evidence of a kind: the out-of-sample results do not hang on the toxic target's last hundredth.

### 4.3 Findings

**The most partisan authors are still amplified more than the middle (V5), now with a stated cause.** On the holdback
design the more partisan half's amplification, ranked over chronological, is 1.356 (pass), and the most partisan tenth's
over the middle fifth's is 1.723 (1.554 to 2.369), against the field's no extra amplification (M4 1.852). Without the
impressions of posts removed or demoted by the end of their life they are 1.379 and 1.786; the treated's impressions of
all posts are 1.079 times as many on the ranked feed. Lab #51 split the treated's impressions by source
(`exports/analysis-r8/notes.md`, 16 seeds). Most of the tenth's amplification comes from the ranking of in-network
posts: its direct in-network impressions are 1.61 times as many on the ranked feed, the middle fifth's 0.96 times, so
ranking the in-network posts alone, with no recommendation and no reshare counted, already gives an extremes ratio
of 1.55. Of the tenth's excess over 1, direct in-network posts carry 53%, reshares 20% and recommendations 27%;
recommendations are the second source, not the first, so lab #31's account (mostly trending recommendations) does not
hold. The cause of the in-network part is hostility's attention pull: in a whole-world counterfactual with
`outrage_appeal` 0 the tenth's and the middle's direct ratios are equal (0.82 and 0.83) and the direct-only extremes
ratio is 0.99, so the ranking's predicted engagement lifts the hostile posts the most partisan write. Earlier versions
of this paragraph and of section 7 said that hostility's in-group appeal grows with partisanship, and 8.2 said with an
author's partisanship. That was wrong (review finding F9, checked in `behaviour.rs`). The appeal grows with the viewer's
partisanship (`charge = post.outrage * (0.5 + viewer.partisanship)`), not the author's. A post's outrage depends on its
style, on temperament and on learned intensity. The most partisan tenth of authors is amplified because of what they
write (the archetype table, `population.rs`). So V5's extremes put a question about what the most partisan authors
write, not about a slope of appeal in the author's partisanship, which the model does not have. The counterfactual
changes much else, among it the bots' share of the treated's impressions (0.46 to 0.09), so it shows that the
amplification depends on outrage appeal, not that nothing else contributes. Across worlds the failure is robust and
mostly clear: 0% of local worlds hold (89 of 100 failures clear), 2% of plausible ones (M4 4%), and the ratio lies above
1 in every plausible world. The plausible ranges keep `outrage_appeal` between 0.8 and 1.8, far from the
counterfactual's 0, and its PRCC with the extremes ratio there is +0.11, not beyond 2 SE; the ratio's spread follows
habit and choice instead (6.4). Under the conditions of 4.5 the extremes fail everywhere except with hostility's appeal
at 0, where they are undecided (1.22, interval 1.07 to 1.45), and the half passes everywhere except with habit at 0
(0.96, undecided). Under the diagnostic's neutral order within a day the half reads 1.09 (1.06 to 1.12), still a pass,
and the extremes 1.66, still a fail (4.6).

Across the revised ranges the partisan half's ratio collapses with adaptive bots: below 0.5 in 38 of the 67
non-degenerate worlds with adaptive farms (median 0.18; M4 39 of 67), more so where bots are many (Spearman with
`bot_share` -0.52), and never with the other strategies (medians 1.52 and 1.43; `exports/analysis-r8/v5_bots.txt`). This
count re-estimates at lab #50's constants and ranges what lab #51's sample, drawn from M4's worlds, could not. Lab #51's
account, from 40 of M4's worlds rerun on the frozen binary: bots crowd human posts out of ranked feeds on platforms the
humans have mostly left. In the collapsed worlds 0.19 of society are users at the end, the in-network inventory is 93%
bot posts, the chronological feed still shows the treated about one human post a day by recency and the ranked
feed 0.01; the loss lies in the direct in-network slots. There the ratio measures the substitution of bots for people,
not an amplification of partisans. Why the ranking prefers bot posts is not isolated; the bots' boosts reaching the
counts the ranking reads are the likely reason (an inference). Lab #64 found a cause that was not known then: in every
newest-first cut the day's bot posts come first (4.6); how much of the collapse it explains was not measured. Lab #51's
pre-registration stands: a model change motivated by this diagnosis would make V5's extremes post hoc unless its
strength came from an independent source (8.1, item 1).

**Informedness: a break lowers it (V2) and removing reshares raises it (V10); both are judged in direction only.** The
break lowers users' informedness, as in the field: raw -0.0121 (sd 0.0021 across seeds), 2% of its level. Divided by the
treated's spread at the start, 0.0240, the change reads -0.503 SD against the field's -0.19 and -0.098 SD; at lab #31's
spread of about 0.08 the same raw change would read about -0.15 SD, inside the old band. The field's SDs are of a
knowledge index across very different people, the model's of a narrow latent quantity, and no study reports a raw
change; so lab #48 judges both checks on their sign alone (2.5), a rule set after both results were known. Under it V2's
informedness passes; removing reshares still raises informedness, raw +0.0013 (sd 0.0011), +0.056 SD, against the
field's decrease, so V10's fails, while the treated's misinformation share falls by 8.4% (a pass). Across worlds V2's
sign is the field's in 100% of local, 94% of plausible and 55% of the non-degenerate revised worlds; with adaptive bots
across the revised ranges its median is positive (+0.46 SD, against -0.22 with either other strategy). V10's sign is the
wrong one in 94% of local and 92% of plausible worlds. Under the engagement ranking V2's informedness is -0.201 SD and
V10's +0.086.

Lab #48's reshare counts (M4's constants, `exports/analysis-r7/notes.md`, not rerun) explain V10's sign: under the
integrity preset reshares carried 16.0% Informative impressions against 25.1% for the other items, and more false ones
(3.30% against 2.18%), so removing them gives the treated items with more news and less misinformation, and both belief
terms raise informedness. The share chance (model.md 7.1) rests on arousal and in-group hostility, and Informative posts
share only through the quality term. A fix would need a share propensity for news set on an in-sample source; lab #53
searched for one and found none. Gonzalez-Bailon et al. (2024) hold only posts reshared at least once, so they give no
comparison of reshared items with original posts, and their closest figure (about 20% to 25% of large reshare trees
classed as political) mixes units and shares a project and period with V10's source (`exports/research-r8/notes.md`). No
proposal went to the owner and the share term stays as it is.

No new test of informedness or of notes was found (lab #52). Nyhan et al. (2023)'s knowledge outcomes are nulls in SD
units and fail the scale rule; Bergeron-Boutin et al. (2026) fail the scale and design rules; a ratio rule against V2's
raw change was rejected as a yardstick built on a post hoc check. The search recorded two future options (8.1, item 3).
V1's runs compute the treated's informedness, which no one has read; a check on it must fix its band before it is
opened.

**Hiding flagged posts barely moves time, and the treated's own toxicity hardly responds (V3).** Time falls by 0.95%
against the field's 10% (fail), at a dose of 0.0652 of the treated's impressions hidden. Per unit of dose the response
is -0.15 under the integrity preset and -0.14 under the engagement ranking, whose dose is 2.8 times larger (0.184) and
whose time effect passes (-2.6%). The failure is clear: the size is too small in every local and plausible world (0%
hold), 98 of 100 local and 197 of 199 plausible failures lie beyond seed noise, and the sign holds in 99% of both; the
5% to 95% range of local effects is -1.3% to -0.3%. With seeds of their own the local worlds' spread in V3's time is
mostly seed noise (seed share 0.79). Across the revised ranges it now holds in 4% of the non-degenerate worlds (M4 12%).
The treated's own toxicity, the known limit, falls by 0.26% (-1.06% to +0.49%) against the field's -30%, and by 2.5%
under the engagement ranking at its larger dose; it takes the field's direction in 91% of local and 94% of plausible
worlds, more strongly where the exposure contagion is stronger (PRCC -0.52 across the revised ranges). Hiding 7% of
impressions changes the hostile share of a feed by a few points at most, which at the contagion's in-sample strength
moves the chance of a hostile post by a few percent at most. A field effect of -30% implies channels the model lacks,
such as replies drawn by what one sees; no run here separates them.

**Fewer like-minded posts barely move the toxic share (V1).** -0.35% (-5.7% to +4.0%) against the field's -11%,
undecided as at M4; the shift from M4's -1.6% is half a standard error of the 16-seed mean. The engagement ranking gives
-4.4% (-6.9% to -2.6%), which now passes (M4 undecided). V1 holds in 53% of local worlds (M4 54%) and 44% of plausible
ones (M4 37%), with the default's sign in 66% and 65%; the local median is -2.5% and the plausible median -1.8% (M4
-0.4%), both just inside or near the band's edge of -2%, and seed noise (seed share 0.47 locally, 40 of 47 failures
within noise) scatters the worlds to both sides. The size the field found survives neither the jitter nor the belief
ranges; whether the model's small effect lies inside or outside the band is a question of seeds (8.2, item 8). Under the
diagnostic's neutral order within a day, with the constants not refitted, the check would pass: -8.1% (-12.5% to
-3.7%; 4.6).

**People like out-group posts too rarely (V6); the ranking trims out-group exposure as in the field.** The out-group
share of in-network likes is 0.582 of its share of impressions, against 0.83 to 0.94 for clicks in Bakshy et al. It fell
again with lab #50, which leaves more Outrage in feeds; the in-group appeal of hostility is the largest gap in lab #36's
decomposition of `P_like`. The global runs agree: `outrage_appeal` has PRCC -0.85 across both the plausible and the
revised ranges, `outgroup_like_cut` -0.57 across the revised ones. The failure is robust: 97 of 100 local worlds fail
the item, 90 of them clearly, and the likes check holds in 4% of local and 10% of plausible worlds. The ranking
ratio, 0.940 (0.905 to 0.976), passes; it holds in 81% of local and 65% of plausible worlds.

**Under the field's notes design most shares come before the note (V7), but that design was chosen after the result.**
M2 traced V7's 1.000 to the integrity preset's `noted_penalty` of 1.0, which drops a noted post below everything a
viewer reads, and measured 0.842 without it (`exports/analysis-r5/v7-*`). Lab #41 then decided, from documentation of
the field platform rather than from those numbers, that V7 is judged under the field's notes design: the integrity
preset with community notes on and `noted_penalty` 0, since X does not demote noted posts (the University of
Washington's press release on Slaughter et al. 2025, of 2025-09-18, quoting Saveski). Meta, by contrast, has demoted
posts its fact-checkers rate false (read through search summaries only), so the integrity preset's penalty stands for a
fact-check demotion, a design choice (model.md 14.1). Under that design V7 is 0.813 (0.792 to 0.835), inside the band
of 0.70 to 0.95; the old mean of daily shares gives 0.850 and the engagement ranking 0.911. It holds in 100% of local
and plausible worlds and 81% of the non-degenerate revised ones (73% of living platforms), more outrage appeal giving
more shares after notes (PRCC -0.68 plausible, -0.39 revised). Lab #52 found no independent notes test: Chuai et al.
(2024)'s roll-out result can be worked out from V7 and the model's halved share chance after a note, and Slaughter et
al.'s views would need per-post impression counts before and after a note and a placebo arm with notes decided but not
shown. As registered, under the preset as it stands, V7 still reads 1.000 on every one of 16 seeds at today's constants
(4.2).

**V9 is still undecided, now with its mean inside the band.** The ad-load elasticity is -0.020 (-0.041 to +0.001) on 16
seeds (M4 -0.009, outside the band on its mean). Its raw change is 147 time units with an SD of 293 across seeds: the
model's response to ad load is small and noisy. The local worlds, each on 8 seeds of its own, have a median of -0.022,
now beside the default, which bears out M4's reading of its 16-seed value as noisy (M4's run on 48 seeds read -0.016,
not rerun). V9 holds in 80% of local worlds (M4 83%), all 20 failures within noise, with the sign kept in 97%; across
the plausible ranges in 68%, 61 of 64 failures within noise. The engagement ranking passes (-0.030).

**The integrity preset's feed against the field (review finding F8).** Every V check and facts 3, 6 and 7 are judged
under the integrity preset as the realistic feed (2.3). Under it bots write 0.40 of what V5's participants read on the
ranked feed and 0.46 on the chronological one (0.404, interval 0.385 to 0.424, and 0.460, 0.434 to 0.486; seeds 1 to 16;
`exports/analysis-r9/c1_bots.txt`, from lab #51's runs), from 71 bot accounts beside 2,000 people, and Outrage posts are
about 0.43 of the preset's impressions (model.md 13.2, lab #50's block). The field reports political content at 13.5% of
Facebook feeds and uncivil content at 3.2% (`exports/research-recs/notes.md`). The bots' share is mostly the order of
posts within a day: without it the two shares are 0.17 and 0.28 (4.6). This feed lies behind V5, V6 and fact 6, and it
is the first target of a model round (8.2, items 1 and 2).

**What passes.** Fewer like-minded posts cut misinformation exposure (-13%) and time (-6.6%) within the field's bands;
after a break, use stays lower (-22% against -23% and -15%) and informedness falls (in direction, post hoc); removing
reshares cuts misinformation exposure (-8.4%) and engagement (-3.0%); ranking amplifies the more partisan half (1.36)
and trims out-group exposure a little (0.94); friction raises the truth of shares (+0.9%); Outrage is shared 2.7 times
as often per impression as the non-hostile styles. These are the model's time, engagement and exposure mechanics and its
built-in directions. As registered, V1's time passes in a relative band and fails in the field's SDs (4.1); five of the
eight genuine passes test a direction or a null, and none of them tests adaptation or churn (4.2).

### 4.4 The engagement ranking as the feed

Judged on the engagement ranking instead, the battery gives 15 passes, 2 undecided and 4 fails under either rule
(`exports/validation-r8/validation.md`), the count it gave at M4, but two verdicts swapped: V1's toxic share now passes
(-4.4%) and V10's engagement is undecided (-1.5%, its interval ending at -0.99% against a bound of -1%). It does better
than the integrity preset on V3's time (-2.6%), V9 (-0.030) and V1's toxic share, and worse on V1's time (-10.1%,
undecided), V6's ranking ratio (0.787, below the band), V6's likes (0.41) and V10's engagement; V5's extremes fail under
both (1.56), and V2's informedness passes under both (-0.201 SD, which also lies inside lab #31's band). Two of its
gains are not like for like: V3's dose is 2.8 times larger (per unit of dose -0.14 against -0.15), and V2's informedness
divides by an SD that the output does not print for this column. The checks where the integrity preset fits better (V1's
time, V6) are the ones about how a ranked feed with integrity measures differs from one without.

### 4.5 The default world under fixed conditions (lab #58)

The default world, every item of all three batteries, on seeds 1 to 16, under one fixed condition at a time
(`exports/robustness/r9-c0-baseline` to `r9-c9-noleave`; every cell with its interval is in
`exports/analysis-r9/conditions.txt`). The baseline is 2,000 people and 365 days; it reproduces the default world of
milestone 5's runs in all 49 rows. The sizes are 1,000 and 4,000 people. The horizons are 180 and 730 days, run for the
headline claims only. The mechanisms off are adaptation (the rates of learning, imitation, contagion, learned intensity
and evasion at 0), hostility's appeal (`outrage_appeal` 0), bots at a tenth, habit (`habit_gain` 0) and nobody leaving
(`churn_base`, `harassment_exit` and `reputation_sensitivity` 0). The last column is the diagnostic build of 4.6, a
neutral order of posts within a day; it is not a setting of the shipped model. Doses were not re-set and no constant was
refitted. Each cell gives the effect on the seed means and the verdict on the 95% interval: P pass, U undecided, F fail.
The definitions of blind, size-dependent and horizon-dependent are in 2.5, the commands in 2.8, and the conditions the
review had run before in 2.2.

Stylized facts (F3.2 is printed with its sign and judged on its size):

| Check | Band | 2,000, 365 d | 1,000 | 4,000 | no adaptation | no appeal | bots a tenth | no habit | nobody leaves | neutral order |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| F1.1 | 0.15 to 0.6 | +0.576 U | +0.549 P | +0.578 P | +0.360 P | +0.122 F | +0.594 U | +0.345 P | +0.552 P | +0.574 U |
| F1.2 | 0.05 to 0.4 | +0.241 P | +0.226 P | +0.242 P | +0.113 P | -0.038 F | +0.211 P | +0.134 P | +0.222 P | +0.208 P |
| F2.1 | 0.01 to 0.15 | +0.110 P | +0.118 P | +0.097 P | +0.014 P | -0.025 F | +0.129 P | -0.007 F | +0.073 P | +0.124 P |
| F2.2 | 0.01 to 0.15 | +0.072 P | +0.085 P | +0.048 P | +0.000 F | -0.006 F | +0.116 P | +0.005 U | +0.058 P | +0.089 P |
| F3.1 | 0.4 to 0.9 | +0.582 P | +0.592 P | +0.574 P | +0.600 P | +0.828 P | +0.578 P | +0.887 P | +0.610 P | +0.572 P |
| F3.2 | below 0.05 | -0.046 P | -0.042 P | -0.049 U | -0.026 P | -0.002 P | -0.041 P | -0.024 P | -0.048 U | -0.044 P |
| F3.3 | 0.5 to 0.9 | +0.699 P | +0.587 P | +0.670 P | +1.06 F | +1.54 F | +0.838 U | +1.10 F | +0.653 P | +0.732 P |
| F3.4 | 1.05 to 3 | +1.82 P | +1.70 P | +1.78 P | +1.81 P | +1.19 P | +1.35 P | +1.26 P | +1.92 P | +1.07 U |
| F4.1 | 0.3 to 0.85 | +0.793 P | +0.773 P | +0.820 P | +0.704 P | +0.816 P | +0.782 P | +0.842 U | +0.788 P | +0.765 P |
| F5.1 | 0.03 to 0.3 | +0.097 P | +0.065 P | +0.118 P | +0.046 P | +0.071 P | +0.038 U | +0.094 P | +0.000 F | +0.111 P |
| F6.1 | 0.02 to 0.25 | +0.060 P | -0.002 U | +0.115 P | +0.155 P | -0.328 F | -0.424 F | -0.035 F | -0.071 F | -0.038 F |
| F7.1 | -0.4 to 0.1 | -0.168 P | -0.173 P | -0.165 P | -0.172 P | -0.269 P | -0.197 P | -0.252 P | -0.168 P | -0.165 P |
| F7.2 | -0.4 to 0.1 | -0.326 P | -0.328 P | -0.322 P | -0.328 P | -0.387 U | -0.359 P | -0.369 P | -0.330 P | -0.327 P |
| F7.3 | -0.15 to 0.15 | -0.003 P | -0.004 P | -0.001 P | -0.002 P | -0.011 P | -0.011 P | -0.003 P | -0.005 P | -0.006 P |

Headline claims:

| Check | Band | 2,000, 365 d | 1,000 | 4,000 | 180 d | 730 d | no adaptation | no appeal | bots a tenth | no habit | nobody leaves | neutral order |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| H1.1 | -1 to -0.5 | -0.823 P | -0.828 P | -0.795 P | -0.718 P | -0.912 P | -0.716 P | -0.341 F | -0.917 P | -0.656 P | -0.814 P | -0.833 P |
| H1.2 | -0.33 to 0.33 | -0.257 P | -0.272 P | -0.245 P | -0.312 P | -0.125 P | -0.275 P | +0.118 P | -0.253 P | +0.292 P | -0.341 U | -0.258 P |
| H2.1 | above 0 | +0.011 P | +0.013 P | +0.008 P | +0.020 P | +0.013 P | +0.017 P | -0.012 F | +0.016 P | -0.011 F | +0.004 P | +0.014 P |
| H2.2 | below 0 | -0.098 P | -0.088 P | -0.100 P | -0.083 P | -0.088 P | -0.059 P | -0.024 P | -0.086 P | -0.045 P | -0.114 P | -0.095 P |
| H3.1 | 0 to 0.5 | +0.078 P | +0.083 P | +0.076 P | +0.060 P | +0.072 P | +0.001 P | +0.049 P | +0.003 P | +0.087 P | +0.083 P | +0.078 P |
| H3.2 | above 3 | +13.6 P | +14.3 P | +13.5 P | +16.4 P | +14.7 P | +25.9 P | +28.3 P | +7.73 P | +25.1 P | +11.9 P | +12.9 P |
| H4.1 | below 0 | -0.154 P | -0.147 P | -0.149 P | -0.109 P | -0.184 P | -0.022 P | -0.037 P | -0.152 P | -0.066 P | -0.139 P | -0.162 P |
| H4.2 | above 0.9 | +1.11 P | +1.11 P | +1.10 P | +0.999 P | +1.30 P | +1.04 P | +1.16 P | +1.07 P | +1.23 P | +0.939 P | +1.11 P |
| H5.1 | above 1 | +1.26 P | +1.26 P | +1.26 P | +1.21 P | +1.38 P | +1.22 P | +1.16 P | +1.24 P | +1.06 P | +1.18 P | +1.27 P |
| H5.2 | below 0.01 | -0.010 P | -0.009 P | -0.012 P | -0.007 P | -0.004 P | +0.003 P | +0.006 P | -0.008 P | +0.002 P | -0.007 P | -0.009 P |
| H6.1 | above 1 | +1.34 P | +1.37 P | +1.32 P | +1.45 P | +1.11 P | +1.38 P | +0.890 F | +1.33 P | +0.765 F | +1.52 P | +1.34 P |
| H7.1 | below 0 | -2.73 P | -1.86 P | -3.73 P | -3.10 P | -0.259 U | -0.029 U | -2.63 P | -0.045 U | -2.17 P | -2.61 P | -2.39 P |
| H8.1 | above 0 | +0.052 P | +0.013 U | +0.087 P | -0.003 U | +0.033 P | +0.126 P | +0.139 P | -0.068 F | +0.127 P | -0.025 F | -0.044 F |
| H9.1 | above 0.75 | +0.838 P | +0.844 P | +0.835 P | +0.757 P | +1.01 P | +0.937 P | +1.03 P | +0.789 P | +1.38 P | +0.719 F | +0.81 P |
| H9.2 | below 0.5 | +0.208 P | +0.214 P | +0.202 P | +0.214 P | +0.201 P | +0.360 P | +0.524 F | +0.167 P | +0.265 P | +0.190 P | +0.173 P |
| H9.3 | above 1 | +1.38 P | +1.39 P | +1.36 P | +1.15 P | +1.85 P | +1.30 P | +1.60 P | +1.28 P | +1.61 P | +1.03 P | +1.35 P |
| H9.4 | below 1 | +0.252 P | +0.283 P | +0.250 P | +0.265 P | +0.218 P | +0.539 P | +0.315 P | +0.221 P | +0.294 P | +0.245 P | +0.211 P |

Out-of-sample checks (V1.5 is the reported row and V3.3 the known limit; neither is required):

| Check | Band | 2,000, 365 d | 1,000 | 4,000 | no adaptation | no appeal | bots a tenth | no habit | nobody leaves | neutral order |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| V1.1 | -0.12 to 0.12 | -0.059 P | -0.065 P | -0.066 P | -0.062 P | -0.056 P | -0.112 U | -0.033 P | -0.074 P | -0.070 P |
| V1.2 | -0.35 to -0.02 | -0.004 U | -0.062 U | -0.024 U | +0.001 F | +0.105 F | -0.137 P | +0.056 F | -0.023 U | -0.081 P |
| V1.3 | -0.1 to 0.05 | -0.066 P | -0.067 P | -0.068 P | -0.065 P | -0.008 P | -0.065 P | -0.024 P | -0.060 P | -0.074 P |
| V1.4 | -0.5 to 0 | -0.135 P | -0.141 P | -0.130 P | -0.118 P | +0.095 F | -0.105 P | -0.039 U | -0.144 P | -0.122 P |
| V1.5 (reported) | -0.05 to 0.004 | -0.130 F | -0.138 F | -0.136 F | -0.132 F | -0.025 P | -0.153 F | -0.064 U | -0.125 F | -0.147 F |
| V2.1 | -0.14 to 0.02 | -0.061 P | -0.049 P | -0.067 P | -0.076 P | +0.029 F | -0.007 P | -0.031 P | -0.043 P | -0.048 P |
| V2.2 | below 0 | -0.502 P | -0.598 P | -0.454 P | -0.531 P | -0.783 P | -0.863 P | -0.464 P | -0.618 P | -0.591 P |
| V2.3 | -0.35 to -0.08 | -0.219 P | -0.222 P | -0.228 P | -0.232 P | -0.039 F | -0.151 P | +0.115 F | -0.226 P | -0.207 P |
| V3.1 | -0.25 to -0.02 | -0.009 F | -0.011 F | -0.006 F | -0.010 F | +0.000 F | -0.005 F | -0.003 F | -0.008 F | -0.012 F |
| V3.2 | -0.3 to 0 | -0.020 P | -0.019 P | -0.020 P | -0.018 P | -0.002 U | -0.007 U | -0.008 P | -0.020 P | -0.021 P |
| V3.3 (limit) | -0.45 to -0.1 | -0.003 F | -0.003 F | -0.007 F | +0.000 F | -0.008 F | +0.005 F | -0.003 F | -0.008 F | -0.011 F |
| V4.1 | 0 to 0.25 | +0.009 P | +0.009 P | +0.015 P | +0.010 P | +0.009 P | +0.014 P | +0.008 P | +0.012 P | +0.010 P |
| V5.1 | 1 to 5 | +1.36 P | +1.27 P | +1.27 P | +1.33 P | +1.08 P | +1.18 P | +0.963 U | +1.30 P | +1.09 P |
| V5.2 | below 1.1 | +1.72 F | +1.61 F | +2.19 F | +1.82 F | +1.22 U | +1.26 F | +1.24 F | +1.78 F | +1.66 F |
| V6.1 | 0.85 to 1 | +0.940 P | +0.925 P | +0.915 P | +0.930 P | +1.13 F | +0.947 P | +1.02 U | +0.946 P | +0.915 P |
| V6.2 | 0.75 to 0.97 | +0.582 F | +0.605 F | +0.567 F | +0.556 F | +0.916 P | +0.790 P | +0.670 F | +0.637 F | +0.622 F |
| V7.1 | 0.7 to 0.95 | +0.813 P | +0.815 P | +0.801 P | +0.793 P | +0.910 U | +0.849 P | +0.878 P | +0.819 P | +0.840 P |
| V8.1 | 1.3 to 3 | +2.70 P | +2.70 P | +2.71 P | +2.61 P | +2.06 P | +2.59 P | +2.18 P | +2.74 P | +2.71 P |
| V9.1 | -0.15 to -0.01 | -0.020 U | -0.021 U | -0.028 P | -0.029 P | -0.020 U | -0.001 U | -0.039 U | -0.000 F | -0.011 U |
| V10.1 | -0.8 to -0.05 | -0.084 P | -0.076 P | -0.078 P | -0.082 P | -0.144 P | -0.079 U | -0.126 P | -0.085 P | -0.045 U |
| V10.2 | -0.5 to -0.01 | -0.030 P | -0.025 P | -0.046 P | -0.035 P | -0.013 U | -0.027 P | -0.024 P | -0.035 P | -0.041 P |
| V10.3 | -0.1 to 0.1 | -0.026 P | -0.021 P | -0.033 P | -0.037 P | -0.007 P | -0.004 P | -0.020 P | -0.021 P | -0.021 P |
| V10.4 | below 0 | +0.056 F | +0.047 F | +0.068 F | +0.104 F | -0.012 U | -0.053 P | +0.056 F | +0.026 F | +0.034 F |

The short names:

| Name | Check |
| --- | --- |
| F1.1 | More outrage impressions than chronological |
| F1.2 | Lower reflective value per impression than chronological |
| F2.1 | Outrage share of posts rises under the engagement ranking |
| F2.2 | It rises more than without learning |
| F3.1 | Time spent under chronological / engagement ranking |
| F3.2 | Relative difference in polarisation around day 90 |
| F3.3 | Toxic share of the treated's impressions, last 90 days, chronological / ranked with integrity |
| F3.4 | Misinformation share of the treated's impressions, last 90 days, chronological / ranked with integrity |
| F4.1 | Largest cascades with cap 1 / without cap |
| F5.1 | More Vulnerable users leave with more trolls |
| F6.1 | Break group's wellbeing change, break minus placebo, in SDs, under integrity |
| F7.1 | Daily time on the platform, change off minus placebo, in SDs, under integrity |
| F7.2 | Sessions a day, change off minus placebo, in SDs, under integrity |
| F7.3 | Wellbeing, change off minus placebo, in SDs, under integrity |
| H1.1 | Harm index, relative change, Q&B against the engagement ranking |
| H1.2 | Engagement index, relative change, Q&B against the engagement ranking |
| H2.1 | Survey satisfaction, engagement ranking minus Q&B |
| H2.2 | Wellbeing of ever-users, engagement ranking minus Q&B |
| H3.1 | Toxic impressions, threshold 0.3 / default |
| H3.2 | False-positive actions, threshold 0.3 / default |
| H4.1 | Harm index, trap solution minus engagement ranking |
| H4.2 | Engagement index, trap solution / engagement ranking |
| H5.1 | Engagement index, intensity 1 / 0.6 |
| H5.2 | Wellbeing of users, intensity 1 minus 0.6 |
| H6.1 | Engagement index, last 95 days, engagement ranking / Q&B |
| H7.1 | Harassment per 1,000 users, report trust 1 minus 0 |
| H8.1 | Harm index, w_see_less 5 minus 0 |
| H9.1 | Engagement index, design 34 / most engaging design |
| H9.2 | Harm index, design 34 / most engaging design |
| H9.3 | Engagement index, design 34 / engagement ranking |
| H9.4 | Harm index, design 34 / engagement ranking |
| V1.1 | Polarisation change of the treated, real minus placebo, in SDs |
| V1.2 | Toxic share of the treated's impressions, relative change |
| V1.3 | The treated's time per day, relative change |
| V1.4 | Misinformation share of the treated's impressions, relative change |
| V1.5 (reported) | The treated's time per day, change in SDs (the field's unit) |
| V2.1 | Break group's affective polarisation change, break minus placebo, in SDs |
| V2.2 | Break group's informedness change, break minus placebo, in SDs, judged in direction |
| V2.3 | Break group's time per day in the 28 days after a break, relative change |
| V3.1 | The treated's time per day, relative change |
| V3.2 | The treated's engagement actions per day, relative change |
| V3.3 (limit) | Toxicity of the treated's own posts, relative change |
| V4.1 | Mean truth of human shares, share friction 0.3 against 0, relative change |
| V5.1 | The treated's daily impressions of the more partisan half of authors, ranked (placebo) / chronological (real) |
| V5.2 | The treated's impressions of the most partisan tenth over the middle fifth, ranked (placebo) / chronological (real) |
| V6.1 | Out-group share of in-network impressions over that of in-network candidates, pooled |
| V6.2 | Out-group share of likes over that of in-network impressions, pooled |
| V7.1 | Share of noted posts' human shares made before the note, pooled |
| V8.1 | Shares per impression of Outrage posts over the non-hostile styles, pooled |
| V9.1 | Elasticity of time spent to ad load, ads_share 0.5 against 1 |
| V10.1 | Misinformation share of the treated's impressions, relative change |
| V10.2 | The treated's engagement actions per day, relative change |
| V10.3 | Polarisation change of the treated, real minus placebo, in SDs |
| V10.4 | Informedness change of the treated, real minus placebo, in SDs, judged in direction |

Verdict counts on the 95% interval (pass, undecided, fail), required checks only:

| Condition | Facts, of 14 | Claims, of 17 | Out of sample, of 21 |
| --- | --- | --- | --- |
| Baseline: 2,000 people, 365 days | 13, 1, 0 | 17, 0, 0 | 15, 2, 4 |
| 1,000 people | 13, 1, 0 | 16, 1, 0 | 15, 2, 4 |
| 4,000 people | 13, 1, 0 | 17, 0, 0 | 16, 1, 4 |
| 180 days | not run | 16, 1, 0 | not run |
| 730 days | not run | 16, 1, 0 | not run |
| Adaptation off | 12, 0, 2 | 16, 1, 0 | 16, 0, 5 |
| Hostility's appeal 0 | 7, 1, 6 | 13, 0, 4 | 9, 6, 6 |
| Bots at a tenth | 10, 3, 1 | 15, 1, 1 | 15, 4, 2 |
| Habit 0 | 9, 2, 3 | 15, 0, 2 | 11, 4, 6 |
| Nobody leaves | 11, 1, 2 | 14, 1, 2 | 15, 1, 5 |
| Neutral order within a day (diagnostic) | 11, 2, 1 | 16, 0, 1 | 15, 2, 4 |

The out-of-sample column counts the later rules (V7 on lab #41's design, the informedness checks in direction), as the
battery prints them. The baseline's 13, 1, 0 for the facts: fact 1's Outrage difference is undecided on the band's upper
edge (0.576, interval 0.550 to 0.602, band to 0.6), as in milestone 5's record.

**What the out-of-sample battery is blind to.**

- With adaptation off (learning, imitation, contagion, learned intensity and evasion all at rate 0), 19 of the 21
  required checks keep their verdict. V1's toxic share goes from undecided to fail and V9 from undecided to pass.
- With nobody leaving, 20 of 21 keep their verdict. V9 fails at an elasticity of exactly 0: the ad load acts only
  through people leaving (`lifecycle.rs`, the annoyance window).
- The eight genuine passes as registered (4.2), by condition:

| Genuine pass | Adaptation off | Appeal 0 | Bots a tenth | Habit 0 | Nobody leaves | Neutral order |
| --- | --- | --- | --- | --- | --- | --- |
| V1 time | P | P | P | P | P | P |
| V1 misinformation | P | F | P | U | P | P |
| V2 later use | P | F | P | F | P | P |
| V3 engagement | P | U | U | P | P | P |
| V5 partisan half | P | P | P | U | P | P |
| V6 ranking ratio | P | F | P | U | P | P |
| V10 misinformation | P | P | U | P | P | U |
| V10 engagement | P | U | P | P | P | P |

So every genuine pass is blind to adaptation and to churn. Five move with hostility's appeal at 0, four with habit at 0
and two with bots at a tenth. The battery's passes depend on the appeal of hostility and on habit; they do not test
learning, imitation, the contagion, learned intensity, evasion or churn. V1's time passes under every condition: it
tests nothing the conditions vary.

**Size (1,000, 2,000 and 4,000 people).**

- A verdict differs for 5 of the 52 required checks: fact 1's Outrage difference (undecided at 2,000 on the band's edge,
  a pass at 1,000 and 4,000); fact 3's polarisation (undecided at 4,000: -0.049, interval -0.052 to -0.045,
  against 0.05); fact 6 (-0.002 at 1,000, interval -0.037 to +0.032, undecided; +0.060 at 2,000; +0.115 at 4,000); H8
  (+0.013 at 1,000, interval -0.020 to +0.046, undecided; +0.052; +0.087); and V9 (a pass at 4,000 only).
- 15 more keep their verdict while two of their intervals lie apart: F2.1, F2.2, F4.1, F5.1, F7.3, H1.2, H2.2, H6.1,
  H7.1 (-1.86, -2.73 and -3.73 per 1,000 users), V2.1, V2.2, V4.1, V6.2, V10.2 and V10.3.
- Every number of this document is therefore stated for 2,000 people. The browser build starts at 1,000 people
  (`crates/incentive-app/src/lab/mod.rs`, `default_population`), where fact 6 is about 0 and H8 is undecided. Counts
  that do not scale with the society are listed in section 9. The default is not changed in this round: that is the
  owner's decision (8.2).

**Horizon (180, 365 and 730 days; headline claims only).**

- A verdict differs for 2 of the 17 checks: H7 (undecided at 730 days: -0.26, interval -0.68 to +0.16; -3.10 at 180
  days) and H8 (undecided at 180 days: -0.003, interval -0.018 to +0.012; +0.033 at 730 days).
- 12 more keep their verdict while two of their intervals lie apart: H1.1 (-0.72, -0.82, -0.91), H1.2 (-0.31, -0.26,
  -0.12), H2.1, H2.2, H3.2, H4.1, H4.2 (1.00, 1.11, 1.30), H5.1 (1.21, 1.26, 1.38), H6.1 (1.45, 1.34, 1.11), H9.1, H9.3
  and H9.4.
- The facts and the out-of-sample checks were not run at other horizons.

**Mechanisms.** The verdicts that move among the 52 required checks:

| Condition | Verdicts that move, of 52 | Which, from and to |
| --- | --- | --- |
| Adaptation off | 6 | F1.1 U to P; F2.2 P to F; F3.3 P to F; H7.1 P to U; V1.2 U to F; V9.1 U to P |
| Hostility's appeal 0 | 22 | F1.1 U to F; F1.2 P to F; F2.1 P to F; F2.2 P to F; F3.3 P to F; F6.1 P to F; F7.2 P to U; H1.1 P to F; H2.1 P to F; H6.1 P to F; H9.2 P to F; V1.2 U to F; V1.4 P to F; V2.1 P to F; V2.3 P to F; V3.2 P to U; V5.2 F to U; V6.1 P to F; V6.2 F to P; V7.1 P to U; V10.2 P to U; V10.4 F to U |
| Bots at a tenth | 11 | F3.3 P to U; F5.1 P to U; F6.1 P to F; H7.1 P to U; H8.1 P to F; V1.1 P to U; V1.2 U to P; V3.2 P to U; V6.2 F to P; V10.1 P to U; V10.4 F to P |
| Habit 0 | 13 | F1.1 U to P; F2.1 P to F; F2.2 P to U; F3.3 P to F; F4.1 P to U; F6.1 P to F; H2.1 P to F; H6.1 P to F; V1.2 U to F; V1.4 P to U; V2.3 P to F; V5.1 P to U; V6.1 P to U |
| Nobody leaves | 8 | F1.1 U to P; F3.2 P to U; F5.1 P to F; F6.1 P to F; H1.2 P to U; H8.1 P to F; H9.1 P to F; V9.1 U to F |
| Neutral order within a day (diagnostic) | 5 | F3.4 P to U; F6.1 P to F; H8.1 P to F; V1.2 U to P; V10.1 P to U |

Hostility's appeal carries the most: with it at 0, 22 verdicts move, among them both checks of fact 1 and of fact 2,
H1's harm cut, H2's survey, H6 and H9's harm over Max. Habit carries 13 and the bots 11. The switch is not a clean cut:
with the appeal at 0 much else changes besides the term a check reads (4.3). H9, H8 and V1's reported row under the
conditions are read in 3.3 and 4.1, the facts in 3.1.

### 4.6 The order of posts within a day (lab #64)

The second code review (`exports/review-2026-11-29/code-review.md`, finding C1) found a defect in the dynamics, which
the main session confirmed in `ranking.rs` (`order`), `ranking/candidates.rs` (`newest_first`) and `posting.rs`
(`write_posts`). Posts of one day are ordered by post id, descending. People write in index order and then the bots, so
in every "newest first" the day's bot posts come first, then people with high indices. The chronological feed uses that
order, and so does the cap on in-network candidates of every ranked feed (the newest 48, or 80 on a chronological feed),
and the cap binds (79.8 of 80 candidates a feed). Model.md 6.2 and 6.8 said only that a post is created at the start of
its day; since this round they state the order as shipped and point to its limit in section 16. This is a defect of the
model as shipped. It is recorded here with its sizes and not fixed in this round: a fix changes the dynamics and needs
refits, a new atlas and the full chain (8.2, item 1).

**The diagnostic.** A build that is not shipped (`exports/recs6/c1-diag/`: `apply.sh`, `c1.patch`, `incentive-c1`; a
control build without the patch is byte for byte equal to this round's binary) gives every post a fixed pseudo-random
place within its day, the same for every viewer, in the chronological order and in the newest-first cut of in-network
candidates. The constants were not refitted, so each difference below mixes the removed order with a calibration made
under it. The diagnostic decides nothing in this round: no verdict, count or band of the shipped model changes because
of it. It says what to expect from a fix, not what will be found.

The bots' share of what V5's participants read, integrity preset, seeds 1 to 16 (`exports/analysis-r9/c1_bots.txt`; the
shipped runs are lab #51's `exports/analysis-r8/runs`):

| Order within a day | Chronological arm | Ranked arm (placebo) |
| --- | --- | --- |
| Shipped (post ids, descending) | 0.460 (0.434 to 0.486) | 0.404 (0.385 to 0.424) |
| Neutral (diagnostic) | 0.165 (0.154 to 0.176) | 0.275 (0.263 to 0.287) |
| Paired difference | -0.295 (-0.318 to -0.272) | -0.129 (-0.145 to -0.113) |

Bot impressions a viewer-day fall from 4.25 of 9.20 to 1.36 of 8.22 on the chronological arm, and from 4.03 of 9.93
to 2.65 of 9.63 on the ranked one. The order gives the bots nearly two thirds of their share of a chronological feed and
a third of their share of a ranked one, and it decides which feed shows more of them: the chronological one under the
shipped order, the ranked one under a neutral order.

The verdicts that move under the neutral order, 5 of the 52 required checks (`exports/robustness/r9-c10-neutral-order`):

| Check | Shipped order | Neutral order |
| --- | --- | --- |
| Fact 3, misinformation share, chronological over ranked (band from 1.05) | 1.82, pass | 1.07 (1.02 to 1.13), undecided |
| Fact 6, the break's wellbeing gain in SDs (band 0.02 to 0.25) | +0.060, pass | -0.038 (-0.067 to -0.009), FAIL |
| H8, harm index with the see-less weight at 5 minus 0 (band above 0) | +0.052, pass | -0.044 (-0.068 to -0.020), FAIL |
| V1, toxic share of the treated's impressions (band -0.35 to -0.02) | -0.004, undecided | -0.081 (-0.125 to -0.037), pass |
| V10, misinformation share (band -0.8 to -0.05) | -0.084, pass | -0.045 (-0.072 to -0.017), undecided |

Not moved: fact 1's Outrage difference (0.576 to 0.574), fact 3's time and toxic ratio (0.70 to 0.73), H1 to H7, all of
H9, V5's half (1.36 to 1.09, still a pass) and extremes (1.72 to 1.66, still a fail), V6's likes (0.58 to 0.62, still a
fail) and V1's time in SDs (-0.147, still outside the field's interval).

**Reading.** Three results that the public texts lean on rest on the order of ids within a day: the see-less backfire
(H8), the size of "more misinformation under a chronological feed" (fact 3, and V10's misinformation), and the sign of
fact 6 at the fitted value of time. V1's toxic share would pass under a neutral order. The coexistence claim, the
amplification of outrage and the cost of a calmer feed do not depend on it. After a fix and its refits, H8, fact 3's
misinformation, V1's toxic share and V10's misinformation are read again; V1 to V10 stay unread while anything is tuned
(8.2, item 1).

## 5. Stability (local)

### 5.1 Hold shares

100 worlds, every assumption jittered about +-25%, each world on seeds of its own, no degenerate world
(`exports/robustness/r8-local/summary.md`; M4 from `r7-local`). "Sign" is given for the check named.

| Item | Holds | M4 | Sign (check) | M4 sign |
| --- | --- | --- | --- | --- |
| Fact 1 amplification | 68% | 79% | 100% (both) | 100% |
| Fact 2 outrage learning | 98% | 97% | 100%, 100% (rise, learning) | 100%, 100% |
| Fact 3 chronological feed | 57% | 66% | 98% to 100% (all) | 100% |
| Fact 4 forwarding limits | 98% | 100% | 100% | 100% |
| Fact 5 harassment exit | 100% | 99% | 100% | 100% |
| Fact 6 deactivation | 46% | 45% | 61% | 60% |
| Fact 7 notifications off | 99% | 99% | 73% (wellbeing) | 73% |
| H1 calmer feed | 73% | 79% | 96% (engagement) | 93% |
| H2 survey misranks | 75% | 77% | 75% (survey) | 77% |
| H3 strict classifier | 100% | 100% | 100% | 100% |
| H4 trap solution | 100% | 100% | 99% (engagement) | 99% |
| H5 notifications | 98% | 99% | 89% (wellbeing) | 84% |
| H6 lead lasts | 95% | 93% | 95% | 93% |
| H7 report trust | 100% | 100% | 100% | 100% |
| H8 see-less backfire | 79% | 82% | 79% | 82% |
| V1 | 53% | 54% | 66% (toxic) | 72% |
| V2 | 99% | 98% | 100% (informedness, negative) | 100% |
| V3 | 0% | 0% | 99% (time) | 100% |
| V4 | 99% | 98% | 99% | 98% |
| V5 | 0% | 0% | 100% (extremes) | 100% |
| V6 | 3% | 1% | 89% (ranking), 100% (likes) | 83%, 100% |
| V7 | 100% | 100% | 100% (below 1) | 100% |
| V8 | 96% | 94% | 100% | 100% |
| V9 | 80% | 83% | 97% | 95% |
| V10 | 6% | 3% | 94% (informedness, positive) | 96% |

What moved (`exports/analysis-r8/world0.txt`, `compare.txt`). Fact 1 fell from 79% to 68%: lab #50 moved the default
from 0.547 to 0.576 on 16 seeds, near the upper bound of 0.6, and the local median from 0.518 to 0.541; 28 of the 32
failures lie within noise, all above the bound. Fact 3 fell from 66% to 57% through its polarisation check (68% to 62%;
the default 0.046 and the local median 0.046 against a bound of 0.05). H1 fell from 79% to 73% through its engagement
cost (the local median -0.259, M4 -0.232; 21 of 27 failures clear). H8 fell from 82% to 79%, its local median, +0.053,
beside the default's +0.052, 20 of 21 failures within noise. The other shares moved by 3 points or less. The local
medians lie near the default's 16-seed effects: fact 1 0.541 against 0.576, H8 +0.053 against +0.052, V7 0.822
against 0.813, V9 -0.022 against -0.020, V1's toxic share -2.5% against -0.35% (half a standard error of the 16-seed
mean).

Still below 80%: fact 6 (46%), on a knife edge (5.4); fact 3 (57%), its polarisation check failing in 38% of worlds, 21
of 38 failures clear; fact 1 (68%), within noise of its upper bound; H1 (73%) through its engagement cost; H2 (75%),
whose survey follows the survey's weights; H8 (79%); V1 (53%). Signs below 75%: fact 6 and fact 7's wellbeing effect sit
near zero or on a knife edge, and V1's toxic share near the band's edge.

### 5.2 A world's failure against seed noise

The failure classes of 2.6, from the summary, at item level, with the robust seed SD. "Seed share" is for the check
named, robust, with M4's after it.

| Item | Failing | Noise-compatible | Clear | Seed share (check), M4 | M4: failing, compatible, clear |
| --- | --- | --- | --- | --- | --- |
| Fact 1 amplification | 32 | 28 | 4 | 0.13, 0.12 (outrage) | 21, 21, 0 |
| Fact 2 outrage learning | 2 | 0 | 2 | 0.10, 0.12 (rise) | 3, 3, 0 |
| Fact 3 chronological feed | 43 | 21 | 22 | 0.08, 0.06 (polarisation) | 34, 16, 18 |
| Fact 6 deactivation | 54 | 26 | 28 | 0.05, 0.04 | 55, 22, 33 |
| H1 calmer feed | 27 | 6 | 21 | 0.01, 0.02 (engagement) | 21, 7, 14 |
| H2 survey misranks | 25 | 11 | 14 | 0.04, 0.06 (survey) | 23, 11, 12 |
| H6 lead lasts | 5 | 4 | 1 | 0.02, 0.02 | 7, 3, 4 |
| H8 see-less backfire | 21 | 20 | 1 | 0.23, 0.20 | 18, 16, 2 |
| V1 | 47 | 40 | 7 | 0.47, 0.54 (toxic) | 46, 35, 11 |
| V2 | 1 | 0 | 1 | 0.09, 0.08 (later use) | 2, 1, 1 |
| V3 | 100 | 2 | 98 | 0.79, 1.08 (time) | 100, 6, 94 |
| V5 | 100 | 11 | 89 | 0.35, 0.39 (extremes) | 100, 13, 87 |
| V6 | 97 | 7 | 90 | 0.05, 0.08 (likes) | 99, 12, 87 |
| V7 | 0 | 0 | 0 | 0.73, 0.64 | 0, 0, 0 |
| V8 | 4 | 3 | 1 | 0.20, 0.21 | 6, 5, 1 |
| V9 | 20 | 20 | 0 | 0.42, 0.43 | 17, 17, 0 |
| V10 | 94 | 35 | 59 | 0.53, 0.55 (informedness) | 97, 47, 50 |

Facts 4, 5 and 7, H3, H4, H5, H7 and V4 fail in 0 to 2 worlds each, all within noise; fact 2's two failures are clear.
Fact 1's failures are mostly within noise, as at M4, though 4 are now clear; H8's are almost all within noise. Seed
shares moved both ways (up for forwarding limits, 0.47 to 0.71, V4 0.55 to 0.78, V3's engagement 0.58 to 0.72; down for
V3's time, 1.08 to 0.79, and H3's toxic ratio, 0.32 to 0.14): each is a ratio of variances over 100 worlds and itself
noisy. A share near 1 (V3's time 0.79, its own toxicity 0.84, V7 0.73) means the +-25% worlds barely differ beyond seed
noise even on 8 seeds, so V3's local drivers cannot be read; across the plausible ranges V5's and V9's can, V3's only
partly (6.4).

### 5.3 Seeds per world and the robust seed SD

Lab #46 gave every world seeds of its own and the default world 16 (2.6); this round kept that design, so its default
column and medians compare with M4's directly. Lab #42 replaced the pooled seed SD by the robust one of 2.6: a check
whose ratio has a denominator near 0 in a few worlds carried an inflated pooled SD into every world. Recounted from
`checks.csv` (`exports/analysis-r8/classes.txt`), the robust SD reproduces the summary's classes, and the pooled SD
gives:

- **Local:** the pooled SD lies within 0.87 to 1.18 times the robust SD for every check but H3's toxic ratio (1.90, no
  failures) and V6's ranking ratio (2.37). The classes barely move: V5 11 against 18 noise-compatible of 100, V1 40
  against 42.
- **Plausible:** above 1.4 only H3's toxic ratio (1.75, no failures), V2's later use (1.52), V8 (1.85), V6's ranking
  ratio (1.96) and V5's extremes (2.61). V5's failures are 54 noise-compatible of 197 with the robust SD against 146
  with the pooled.
- **Revised ranges:** most checks lie above 1.3, H3's toxic ratio at 41.5, H6 11.6, V2's later use 10.4 and its
  affective polarisation 9.9, V5's extremes 8.5 and half 6.1, V8 3.4, H7 3.3. At item level:

| Item (revised ranges) | Failing | Compatible, robust SD | Compatible, pooled SD | M4: failing, robust, pooled |
| --- | --- | --- | --- | --- |
| H6 lead lasts | 65 | 26 | 65 | 67, 18, 67 |
| V3 | 180 | 17 | 54 | 165, 20, 63 |
| V1 | 174 | 90 | 131 | 172, 71, 118 |
| V2 | 161 | 20 | 82 | 163, 25, 88 |
| V5 | 142 | 42 | 94 | 141, 41, 102 |
| V8 | 47 | 12 | 24 | 50, 12, 26 |
| Fact 2 outrage learning | 154 | 8 | 27 | 161, 15, 25 |
| H2 survey misranks | 84 | 17 | 36 | 85, 19, 33 |
| H7 report trust | 85 | 77 | 84 | 66, 59, 65 |
| H8 see-less backfire | 103 | 56 | 59 | 106, 60, 69 |
| V10 | 184 | 30 | 48 | 186, 27, 58 |

Across the revised ranges the failures of H6, V2, V3, V5 and V8 are mostly clear with the robust SD, H7's and V1's
mostly within noise with either, H8's about half. The guard never fired. Worlds whose seeds agree exactly occur only
across the revised ranges: H3's toxic ratio (14 worlds, no toxic impression at the strict threshold on either seed;
M4 4), V7 (4) and V9 (2). Unclassed failures come only from worlds without a value: V5's extremes in 21 revised worlds,
V7 in 16 and V8 in 2. Because one SE serves every world, a world whose own seeds are far noisier than the typical
world's can be called clear when its own noise would cover the gap; with a median as the basis, that is the price of not
letting such worlds inflate everyone's SE.

### 5.4 What is robust and what hinges on the defaults

- **Robust to +-25%:** facts 2, 4, 5 and 7, H3, H4, H5 and H7 hold in 98% to 100% of worlds, their few failures within
  noise but fact 2's two; H6 in 95%. Fact 1 keeps its direction everywhere and its size in 68%, its failures mostly
  within noise above its upper bound. H1's harm cut holds in every world.
- **H8 holds in 79%:** 20 of its 21 failures lie within noise; the median world's effect, +0.053, lies at the default's
  +0.052.
- **Fact 3's polarisation null leans on the defaults:** it fails in 38% of worlds with little seed noise (seed
  share 0.08), while the time and exposure checks hold in 95% to 100%.
- **Fact 6 hinges on the defaults:** 46% hold, the 5% to 95% range of world effects -0.18 to 0.29 against a band of 0.02
  to 0.25. The `time_cost` calibration pins one combination of several assumptions on a knife edge.
- **H2 hinges on a measurement assumption:** the survey ranks the engagement ranking above Q&B in 75% of worlds; its
  drivers are the survey's weights (6.4). The wellbeing half holds in every world.
- **H1's engagement cost** holds in 73% (21 of 27 failures clear), a little less than at M4 since the default cost grew
  to 26%.
- **Out of sample:** V4 (99%), V7 under its post hoc design (100%), V8 (96%), V9 (80%) and V2 under the direction rule
  (99%) are stable; V1 holds in 53%, mostly within noise. The failures of V3, V5, V6 and V10 are robust (59 to 98 clear
  failures each).

## 6. Sensitivity (plausible and global)

### 6.1 Hold shares across the plausible ranges

200 worlds, none degenerate (`exports/robustness/r8-plausible/summary.md`). The plausible ranges stand for beliefs about
the assumptions (2.6), with the bot farms adaptive throughout. Beside each plausible share stand M4's and, from the
revised ranges (6.2), the share over the 188 non-degenerate worlds and over the 192 living platforms of lab #49.

| Item | Plausible | M4 | Revised, non-degenerate | Revised, living | Sign (check), plausible |
| --- | --- | --- | --- | --- | --- |
| Fact 1 | 62% | 70% | 43% | 40% | 100%, 99% |
| Fact 2 | 86% | 75% | 18% | 19% | 100%, 98% (learning) |
| Fact 3 | 28% | 30% | 2% | 1% | 100% (time) |
| Fact 4 | 97% | 98% | 92% | 91% | 100% |
| Fact 5 | 95% | 92% | 39% | 34% | 100% |
| Fact 6 | 30% | 32% | 12% | 9% | 65% |
| Fact 7 | 100% | 98% | 96% | 93% | 100% (time), 60% (wellbeing) |
| H1 | 61% | 66% | 31% | 29% | 100% (harm), 92% (engagement) |
| H2 | 70% | 68% | 55% | 52% | 70% (survey) |
| H3 | 100% | 100% | 93% | 90% | 100% |
| H4 | 100% | 100% | 92% | 85% | 100% (harm), 86% (engagement) |
| H5 | 96% | 93% | 90% | 91% | 100% (engagement), 75% (wellbeing) |
| H6 | 92% | 92% | 65% | 64% | 92% |
| H7 | 100% | 100% | 55% | 53% | 100% |
| H8 | 64% | 68% | 45% | 44% | 64% |
| V1 | 44% | 37% | 7% | 8% | 65% (toxic) |
| V2 | 85% | 85% | 14% | 14% | 94% (informedness, negative) |
| V3 | 0% | 0% | 4% | 5% | 99% (time) |
| V4 | 94% | 96% | 72% | 69% | 94% |
| V5 | 2% | 4% | 24% | 21% | 100% (extremes) |
| V6 | 8% | 10% | 5% | 4% | 86% (ranking), 100% (likes) |
| V7 | 100% | 100% | 81% | 73% | 100% (below 1) |
| V8 | 97% | 98% | 75% | 69% | 100% |
| V9 | 68% | 68% | 62% | 61% | 88% |
| V10 | 7% | 8% | 2% | 4% | 92% (informedness, positive) |

What holds across plausible worlds:

- **Holds almost everywhere (92% to 100%):** forwarding limits (fact 4, 97%; revised 92%), harassment exits (fact 5,
  95%; 39%), notifications off (fact 7, 100%; 96%), the strict classifier's trade-off (H3; 93%), the trap solution (H4;
  92%), notifications raising engagement (H5, 96%; 90%), the lead lasting (H6, 92%; 65%), report trust (H7; 55%); out of
  sample V4 (94%; 72%), V7 under its post hoc design (81%), V8 (97%; 75%). Q&B cuts harm by more than half in every
  plausible world (H1's harm check; 54% of the non-degenerate revised worlds, 92% in direction).
- **Holds in most worlds:** fact 2 (86%, up from 75%, its learning check from 80% to 93%; 18%), V2 under the direction
  rule (85%; 14%), H2's survey (70%; 55%), V9 (68%; 62%), H8 (64%, down from 68%; 45%), fact 1 (62%, down from 70%,
  direction 100%, failing above 0.6; 43%), H1 (61%: its engagement cost leaves the band where habit forms fast; 31%).
- **Hinges on the assumptions:** fact 3 (28%; 2%), through its polarisation check (40%; the exposure checks hold in 82%
  and 100%), fact 6 (30%; 12%) and V1 (44%, up from 37%; 7%), through its toxic share.
- **Fails robustly:** V3, V5, V6 and V10 hold in 0% to 8% of worlds (2% to 24% revised).

One standard error of a 200-world share is 3 to 4 points. Moved by more than that: fact 1 (8 points) and H1 (5) down,
fact 2 (11) and V1 (7) up; H8 fell by 4. Fact 1 follows its default toward the upper bound; fact 2's rise follows the
stronger contagion of lab #50 (PRCC of `exposure_contagion` +0.68 on the rise); H1's cost grew at the defaults (2.2).
H8's plausible median fell from +0.045 to +0.027 while its default fell from +0.081 to +0.052.

### 6.2 Hold shares across the revised ranges

240 worlds, 52 of them degenerate (M4: 52, 51 of them the same worlds), so 188 non-degenerate, and 192 living platforms
(`exports/robustness/r8-global/summary.md`; `exports/analysis-r8/living.txt`). Hold shares over all worlds, over the
non-degenerate ones and over the living platforms; "sign" for the main check over all worlds (a world without a value
counts as not sharing the sign).

| Item | All | Non-degen. | Living | M4 (all, non-degen.) | Sign | M4 sign |
| --- | --- | --- | --- | --- | --- | --- |
| Fact 1 | 42% | 43% | 40% | 45%, 46% | 100%, 71% | 100%, 73% |
| Fact 2 | 16% | 18% | 19% | 13%, 14% | 53%, 30% | 49%, 28% |
| Fact 3 | 1% | 2% | 1% | 3%, 3% | 98% (time) | 98% |
| Fact 4 | 88% | 92% | 91% | 88%, 91% | 100% | 100% |
| Fact 5 | 31% | 39% | 34% | 32%, 41% | 80% | 81% |
| Fact 6 | 12% | 12% | 9% | 11%, 11% | 86% | 86% |
| Fact 7 | 89% | 96% | 93% | 90%, 96% | 98% (time) | 98% |
| H1 | 25% | 31% | 29% | 26%, 33% | 90% (harm) | 91% |
| H2 | 54% | 55% | 52% | 52%, 55% | 60% (survey) | 59% |
| H3 | 88% | 93% | 90% | 96%, 98% | 100% | 100% |
| H4 | 82% | 92% | 85% | 80%, 90% | 83% (harm) | 82% |
| H5 | 91% | 90% | 91% | 89%, 88% | 100% (engagement) | 100% |
| H6 | 65% | 65% | 64% | 63%, 64% | 65% | 63% |
| H7 | 51% | 55% | 53% | 60%, 65% | 51% | 60% |
| H8 | 45% | 45% | 44% | 40%, 44% | 45% | 40% |
| V4 | 65% | 72% | 69% | 62%, 69% | 65% | 62% |
| V8 | 63% | 75% | 69% | 61%, 73% | 86% | 85% |
| V9 | 60% | 62% | 61% | 52%, 55% | 86% | 79% |
| V1 | 7% | 7% | 8% | 9%, 9% | 38% (toxic) | 37% |
| V2 | 12% | 14% | 14% | 11%, 13% | 45% (informedness, negative) | 45% |
| V3 | 6% | 4% | 5% | 12%, 12% | 71% (time) | 74% |
| V5 | 20% | 24% | 21% | 20%, 25% | 51% (extremes) | 51% |
| V6 | 4% | 5% | 4% | 4%, 4% | 70% (ranking), 99% (likes) | 67%, 98% |
| V7 | 65% | 81% | 73% | 63%, 80% | 72% (below 1) | 72% |
| V10 | 4% | 2% | 4% | 1%, 1% | 70% (informedness, positive) | 69% |

The revised ranges are ranges to explore, not beliefs: they include worlds where a mechanism is off or doubled, and
model.md section 15 names failing worlds inside them. Low hold shares there map where a mechanism operates; they do not
by themselves refute it, and a fifth of the worlds are emptied platforms (6.3). The living platforms' shares lie within
5 points of the non-degenerate ones for every item but V7 (73% against 81%), V8 (69% against 75%) and H4 (85% against
92%): the input condition removes only about half of the degenerate worlds (6.3), so it answers nearly the same
question. Most shares moved by 3 points or less against M4. Three moved more:

- **H3** fell from 98% to 93% of the non-degenerate worlds, and every new failure is a band artefact: in 14 worlds
  (M4 4) the strict classifier leaves no toxic impression at all on either seed, an effect of exactly 0, which the
  band's open lower edge counts as failing (2.5). The claim, that a strict classifier cuts toxicity, holds there more
  strongly than anywhere; with lab #50's milder Outrage more worlds reach zero.
- **H7** fell from 65% to 55%, wholly in the worlds whose bot farms do not brigade: it holds in 84% of the worlds with
  adaptive farms, as at M4, against 39% and 39% with the other strategies (M4 50% and 58%), where its median effect is
  about 0 (+0.02) and the sign is a coin toss; 77 of its 85 failures lie within noise.
- **V3** fell from 12% to 4% and **V9** rose from 55% to 62%; both lie near a band's edge in many worlds.

The bot strategy still splits four claims (`exports/analysis-r8/degenerate.txt`, `v5_bots.txt`, non-degenerate worlds):

| Claim | Holds, adaptive bots | Own-side | Shared pool | Median effect, adaptive against the others | M4, adaptive |
| --- | --- | --- | --- | --- | --- |
| H7 report trust | 84% (56 of 67) | 39% | 39% | -1.48 against +0.02 and +0.02 | 84% |
| H6 lead lasts | 69% | 61% | 66% | 1.54 against 1.14 and 1.25 | 67% |
| H1 calmer feed | 28% | 35% | 31% | engagement -0.35 against -0.12 and -0.21 | 27% |
| H8 see-less backfire | 57% | 31% | 44% | +0.006 against -0.006 and -0.007 | 51% |

Only adaptive farms brigade (model.md 3.5), so H7, which is about the reports they file, cannot hold in two thirds of
these worlds by construction. H8 holds more often with adaptive farms (57%, M4 51%), which brigade, but its median
effect is about 0 under each strategy and its rank regression explains little (adjusted R2 0.11).

- **Robust across the ranges:** forwarding limits (92% non-degenerate), notifications off (96%), the strict classifier's
  trade-off (H3, 93%, its failures a band artefact), the trap solution (H4, 92%), notifications raising engagement (H5's
  engagement check, 100%). Q&B cuts harm in 90% of worlds (92% of the non-degenerate), by "far more" (at least half) in
  54% of the non-degenerate ones; the engagement ranking shows more outrage than the chronological feed in every world.
- **Hinges on the ranges:** fact 2's rise has the default's sign in 53% of worlds and its learning check in 30%; fact
  3's polarisation check holds in 23% of non-degenerate worlds; fact 6 lies above its band in most (median 0.71 SD
  against a band of 0.02 to 0.25); H2, H6, H7 and H8 split about evenly, H7 by the bot strategy.
- **Out of sample:** no V finding that fails at the defaults holds in more than 24% of non-degenerate worlds. V2's
  informedness is negative in 45% of all worlds and 55% of the non-degenerate, and with adaptive bots its median is
  positive. V7 under its post hoc design holds in 81% of the non-degenerate worlds.

### 6.3 Degenerate worlds

52 of the 240 revised worlds (22%) are degenerate, none of the plausible and none of the local ones; 51 of them were
degenerate at M4 too. From `worlds.csv` (`exports/analysis-r8/degenerate.txt`), the degenerate share by fifth of each
assumption's revised range and its Spearman correlation with the degenerate flag (beyond 2 SE at 0.13 for 240 worlds),
for the assumptions beyond it:

| Assumption | Revised range | Spearman | Degenerate share by fifth, lowest to highest |
| --- | --- | --- | --- |
| `habit_gain` | 0 to 0.1125 | -0.30 | 50%, 21%, 17%, 8%, 12% |
| `churn_base` | 0 to 0.1 | +0.30 | 2%, 15%, 27%, 21%, 44% |
| `outrage_appeal` | 0 to 3 | -0.29 | 44%, 23%, 19%, 12%, 10% |
| `leave_threshold` | -0.1 to 0.1 | +0.25 | 6%, 10%, 27%, 33%, 31% |
| `arousal_appeal` | 0 to 2 | -0.20 | 38%, 25%, 19%, 15%, 12% |
| `reflective_quality_weight` | 0 to 2 | -0.16 | 33%, 21%, 27%, 12%, 15% |
| `time_cost` | 0 to 0.4 | +0.14 | 12%, 19%, 21%, 27%, 29% |
| `join_base` | 0 to 0.02 | -0.13 | 29%, 27%, 19%, 21%, 12% |

The ranges that mostly explore emptied platforms are the lowest fifth of `habit_gain` (0 to 0.0225, 24 of its 48 worlds
degenerate) and, jointly, slow habit with high churn: of the 56 worlds with `habit_gain` in its lowest two fifths and
`churn_base` above 0.04, 30 are degenerate (54%), against 4 of the 56 with the opposite. The top fifth of `churn_base`
(44%) and the lowest fifths of `outrage_appeal` (44%) and `arousal_appeal` (38%) come close: a platform that pulls
little and holds little empties. No world with `habit_gain` and `outrage_appeal` both in their upper three fifths is
degenerate (0 of 83). The bot strategy does not matter (17 of 84 adaptive, 18 of 69 own-side, 17 of 87 shared-pool), nor
do the moved tier ranges (Spearman +0.01 for the price and -0.02 for the uptake scale).

Lab #49's living platforms, the 192 worlds with `habit_gain` above 0.0225, still hold 28 degenerate worlds (15%), so the
rule removes 24 of the 52 and the shares over living platforms lie close to those over the non-degenerate worlds (6.2).
The rest of the emptying comes from high churn, a positive leave threshold and weak appeals, which an input condition on
one assumption does not catch.

### 6.4 Drivers of the key results

PRCC over the non-degenerate worlds, the strongest three by absolute value, all beyond 2 SE (plausible: 200 worlds,
SE 0.083; revised: 188 worlds, SE 0.087, and fewer where a check has no value in some worlds); R2 is the adjusted R2 of
the rank regression (2.6). M4's drivers are in its version of this section; where they changed, the text below says so.

Across the plausible ranges:

| Result | Top drivers (PRCC) | R2 |
| --- | --- | --- |
| Fact 1, outrage | `outrage_appeal` +0.87, `style_quality_gap` -0.56, `exposure_contagion` +0.50 | 0.85 |
| Fact 2, rise | `exposure_contagion` +0.68, `choice_temperature` -0.55, `learning_rate` -0.53 | 0.76 |
| Fact 2, learning | `learning_rate` -0.61, `exposure_contagion` +0.46, `imitation_rate` +0.43 | 0.68 |
| Fact 3, polarisation | `outrage_appeal` +0.92, `polarisation_rate` +0.87, `arousal_appeal` +0.79 | 0.93 |
| Fact 6 | `reflective_quality_weight` -0.84, `bot_share` +0.78, `style_quality_gap` -0.77 | 0.90 |
| H1, engagement | `habit_gain` -0.88, `outrage_appeal` -0.79, `stop_bias` -0.71 | 0.89 |
| H2, survey | `survey_impulsive_weight` +0.89, `survey_habit_weight` +0.80, `habit_gain` +0.47 | 0.85 |
| H6 | `habit_gain` +0.88, `outrage_appeal` +0.79, `stop_bias` +0.70 | 0.88 |
| H7 | `archetype_shares.troll` -0.63, `choice_temperature` -0.44, `evasion_rate` -0.43 | 0.58 |
| H8 | `outrage_appeal` -0.65, `bot_share` +0.62, `habit_gain` -0.60 | 0.76 |
| V1, toxic | `bot_share` +0.43, `bot_brigading` +0.33, `style_quality_gap` -0.26 | 0.38 |
| V2, informedness | `style_quality_gap` -0.80, `bot_share` +0.73, `outrage_appeal` +0.69 | 0.85 |
| V3, time | `stop_bias` -0.48, `bot_farm_floor` -0.23, `habit_gain` -0.20 | 0.34 |
| V5, extremes | `habit_gain` -0.48, `choice_temperature` -0.44, `stop_bias` +0.38 | 0.48 |
| V6, likes | `outrage_appeal` -0.85, `style_quality_gap` +0.73, `bot_share` -0.66 | 0.88 |
| V7 | `outrage_appeal` -0.68, `arousal_appeal` -0.31, `archetype_shares.troll` -0.29 | 0.60 |
| V9 | `reflective_quality_weight` +0.51, `leave_threshold` -0.42, `ad_annoyance` -0.41 | 0.54 |
| V10, informedness | `style_quality_gap` -0.47, `bot_share` +0.38, `outrage_appeal` +0.32 | 0.42 |

Across the revised ranges:

| Result | Top drivers (PRCC) | R2 |
| --- | --- | --- |
| Fact 1, outrage | `outrage_appeal` +0.85, `choice_temperature` -0.60, `arousal_appeal` +0.35 | 0.76 |
| Fact 2, rise | `learning_rate` -0.35, `exposure_contagion` +0.31, `arousal_appeal` -0.30 | 0.39 |
| Fact 2, learning | `learning_rate` -0.43, `outrage_appeal` -0.39, `bot_share` -0.31 | 0.48 |
| Fact 3, polarisation | `outrage_appeal` +0.74, `polarisation_rate` +0.72, `homophily` +0.32 | 0.71 |
| Fact 6 | `time_cost` +0.61, `reflective_quality_weight` -0.60, `outrage_appeal` +0.53 | 0.71 |
| H1, engagement | `social_proof` +0.50, `stop_bias` -0.41, `arousal_appeal` +0.38 | 0.44 |
| H2, survey | `survey_impulsive_weight` +0.49, `survey_habit_weight` +0.43, `social_proof` -0.37 | 0.51 |
| H6 | `social_proof` -0.50, `stop_bias` +0.41, `arousal_appeal` -0.38 | 0.44 |
| H7 | `evasion_decay` +0.34, `quality_signal_noise` +0.24, `harassment_exit` -0.21 | 0.44 |
| H8 | `choice_temperature` +0.34, `subscription_uptake` +0.26, `reflective_quality_weight` +0.19 | 0.11 |
| V2, informedness | `style_quality_gap` -0.62, `reflective_quality_weight` -0.42, `habit_gain` -0.36 | 0.70 |
| V3, time | `stop_bias` -0.41, `arousal_appeal` +0.29, `harassment_exit` +0.26 | 0.33 |
| V5, extremes | `habit_gain` -0.32, `choice_temperature` -0.22, `outrage_appeal` +0.19 (167 worlds) | 0.21 |
| V6, likes | `outrage_appeal` -0.85, `outgroup_like_cut` -0.57, `style_quality_gap` +0.56 | 0.83 |
| V7 | `outrage_appeal` -0.39, `bot_farm_floor` +0.34, `join_base` -0.33 (172 worlds) | 0.49 |
| V9 | `churn_base` -0.49, `ad_annoyance` -0.34, `arousal_appeal` +0.29 | 0.37 |
| V10, informedness | `arousal_appeal` +0.27, `habit_gain` +0.27, `bot_farm_floor` -0.26 | 0.25 |

H8's plausible drivers are M4's (`outrage_appeal` -0.66, `bot_share` +0.66, `habit_gain` -0.59 at M4): more bots make
the brigading backfire larger, and higher outrage appeal makes the toxic cut larger. Lab #54's account adds a term that
should matter: learned intensity sets the toxic cut's size, so faster learning should shrink H8. `intensity_rate` has
the expected sign, PRCC -0.11 across the plausible and -0.13 across the revised ranges, but neither lies beyond 2 SE:
across these ranges the cut's size is decided more by how hard outrage pulls than by how fast intensity is learned.
Across the revised ranges nothing explains H8. Fact 1 has a new third driver, the contagion (+0.50), stronger since
lab #50. V5's extremes across the plausible ranges follow habit and choice, not outrage appeal (+0.11, 4.3). V10's
informedness rests across the plausible ranges on the style quality gap and the bots, the same terms that decide how
much Informative content reaches people; across the revised ranges on nothing much. Fact 2's learning check keeps its
negative PRCC with `learning_rate` in both designs (-0.61 and -0.43): faster learning gives a smaller rise over the arm
without learning, which these runs do not explain; lab #61's sweep shows the same fall with and without the contagion,
and 3.1 gives a reading from the code. H8's revised second driver, the uptake scale, drew from a range rescaled this
round (2.6).

Over the 48 required checks with a PRCC, six assumptions take 82 of the 144 top-three places across the revised ranges:
`outrage_appeal` (20), `habit_gain` (16), `arousal_appeal` (15), `reflective_quality_weight` (13), `choice_temperature`
(10) and `stop_bias` or `style_quality_gap` (8); across the plausible ranges six take 94: `outrage_appeal` (25),
`habit_gain` (18), `bot_share` (16), `style_quality_gap` (13), `arousal_appeal` and `stop_bias` (11 each)
(`exports/analysis-r8/top3.txt`; M4: 82 and 98). The model's results rest mostly on how strongly hostility and arousal
pull, how habit forms, how many bots there are and how sharply people choose.

A typical check has 11 of the 53 assumptions beyond 2 SE across the plausible ranges (6 to 21) and 8 across the revised
ones (3 to 14), against 2.4 expected by chance alone. Most checks respond to several assumptions at once, and a few
beyond 2 SE in any one check could be chance.

### 6.5 Weak correlations

Required checks whose rank regression explains little across the revised ranges (adjusted R2 at or below 0.3): H8
(0.11), V2's later use (0.18), V1's toxic share (0.19), V5's extremes (0.21), forwarding limits (0.25), V10's
informedness (0.25) and H4's engagement (0.29), with the known limit, V3's own toxicity (0.28); across the plausible
ranges H3's toxic ratio (0.22) and V4 (0.29), with V3's own toxicity (0.03). Seed noise is a large part of their spread
where their seed shares are high (V4 0.53 and V3's own toxicity 0.76 across the plausible ranges; V1's toxic share 0.37
across the revised ones); elsewhere the effects respond to the bot strategy or to interactions an additive rank model
misses. Where PRCC and Spearman disagree, the assumption matters only once the others are held fixed (for example
`stop_bias` for H2's wellbeing check across the plausible ranges, PRCC +0.58 against Spearman +0.02).

### 6.6 The documented ranges (lab #31, not rerun)

Lab #31 ran 64 worlds on section 11's ranges as written before the revision (`exports/robustness/global-2-documented/`).
Its degenerate share was the revised run's of that time (20%), caused mostly by `leave_threshold` (-0.5 to 0.5), and the
polarisation checks failed more often, because those ranges reach 13 times the calibrated `polarisation_rate`. Milestone
2 replaced that contrast by the plausible ranges and gave `leave_threshold` a judgement range of -0.1 to 0.1.

### 6.7 H9 and a second sample of worlds (lab #59)

Lab #59 registered H9's test before any run of the claim across worlds: the headline battery on worlds that no earlier
run had drawn (`--sample-seed 2`; sample seed 1 drew the worlds of 5.1, 6.1 and 6.2), with the seed tiers of 5.3 (2
seeds a world, 4 for the noisy items and 8 for the noisiest) and the default world on 16 seeds: 100 jittered worlds,
200 on the plausible ranges and 240 on the revised ranges (`exports/robustness/r9-h-local`, `r9-h-plausible` and
`r9-h-global`, read by `exports/analysis-r9/scripts/worlds.py` into `worlds.txt`). The same runs give H1 to H8 a second
sample of worlds. No band or constant changed because of them. Degenerate worlds: 0, 0 and 55 (sample seed 1: 0, 0 and
52); the living platforms of lab #49 are 192 of the 240 revised worlds, 27 of them degenerate.

H9 holds in 96% of the jittered worlds and 86% of the plausible ones, and in 16% of the revised ones (19% of the 185
non-degenerate worlds, 21% of the 165 non-degenerate living platforms). Its checks over the non-degenerate worlds (in
band; sign, on the default world's side of 1; failures, within noise and clear; median with the 5% and 95% quantiles):

| Check | Jittered | Plausible | Revised |
| --- | --- | --- | --- |
| Engagement over the preset's, at least 0.75 | 96%, 96%, 4 (4, 0), 0.880 [0.756, 0.993] | 94%, 84%, 12 (7, 5), 0.897 [0.749, 1.090] | 96%, 26%, 7 (2, 5), 1.121 [0.832, 1.704] |
| Harm over the preset's, at most 0.5 | 100%, 100%, 0, 0.245 [0.149, 0.399] | 93%, 100%, 15 (5, 10), 0.262 [0.141, 0.544] | 22%, 96%, 144 (12, 132), 0.682 [0.212, 0.984] |
| Engagement over the engagement ranking's, at least 1 | 100%, 100%, 0, 1.400 [1.215, 1.729] | 98%, 98%, 3 (3, 0), 1.310 [1.083, 1.846] | 89%, 89%, 21 (15, 6), 1.221 [0.965, 2.598] |
| Harm over the engagement ranking's, at most 1 | 100%, 100%, 0, 0.305 [0.181, 0.490] | 100%, 100%, 0, 0.314 [0.147, 0.623] | 90%, 90%, 18 (12, 6), 0.793 [0.250, 1.038] |

- Across the revised ranges the check that fails is the size of the harm gap: design 34 has less harm than the preset
  in 96% of the non-degenerate worlds, but at most half of it in 22% (median ratio 0.68), and 132 of the 144
  failures are clear, not seed noise.
- In 74% of those worlds design 34 has more engagement than the preset (median 1.12): the preset is the most engaging
  design of the default world, not of every world.
- Against the engagement ranking design 34 keeps its lead on both counts in about nine revised worlds in ten
  (engagement 89%, harm 90%).
- So coexistence holds widely in direction: less harm than the preset, more engagement and less harm than the
  engagement ranking. "A fifth of the harm" is a result of the default world and the plausible ranges; across the
  revised ranges design 34's harm is typically about two thirds of the preset's.

H1 to H8 on the second sample, hold shares with sample seed 1 first (sections 5.1, 6.1 and 6.2; the revised columns
over the non-degenerate worlds):

| Claim | Jittered | Plausible | Revised | Revised, living platforms |
| --- | --- | --- | --- | --- |
| H1 | 73%, 75% | 61%, 60% | 31%, 38% | 33%, 37% |
| H2 | 75%, 71% | 70%, 68% | 55%, 46% | 54%, 47% |
| H3 | 100%, 100% | 100%, 100% | 93%, 96% | 92%, 96% |
| H4 | 100%, 100% | 100%, 100% | 92%, 96% | 93%, 96% |
| H5 | 98%, 100% | 96%, 96% | 90%, 87% | 90%, 87% |
| H6 | 95%, 96% | 92%, 96% | 65%, 69% | 65%, 72% |
| H7 | 100%, 100% | 100%, 100% | 55%, 55% | 55%, 55% |
| H8 | 79%, 74% | 64%, 61% | 45%, 52% | 44%, 50% |

The second sample agrees with the first within the noise of 100 to 240 worlds. The largest gaps are on the revised
ranges, H2 -9 points and H1 and H8 +7, about one to two standard errors of a difference between two samples of about
185 worlds.

## 7. Overall assessment

Milestone 6 rewrote this assessment from the record as it stands after the review (`exports/analysis-r9/notes.md`,
section 11). The version after milestone 5 led with 15 of 21 out-of-sample checks and 8 of 11 genuine tests, and it
sorted the results by their hold shares across sampled worlds alone. Those shares have not changed, since sections 5 and
6 are milestone 5's runs; they are quoted below as "plausible" and "revised" (the non-degenerate worlds). What is new is
the count as registered and the conditions under which each result holds. Every number is for 2,000 people and 365 days
unless it says otherwise. On the living platforms of lab #49 the shares of the results listed below as trusted, and of
H6 and H7, lie within 7 points of the revised ones.

Milestone 5's own summary stands as history. It changed the model (lab #50) and no out-of-sample verdict; it gave the
largest robust out-of-sample failure, V5's extremes, a cause, and replaced H8's inferred mechanism by a measured one; it
found no new genuine test and no source for the news share of reshares. Its robustness runs moved the jittered and
plausible shares of fact 1, H1 and H8 down and of fact 2 and V1 up, by amounts the model change accounts for.

**In sample** the lab fits what it was tuned on: every required fact holds on the seed means and every headline claim at
the defaults. On 16 seeds 13 of the 14 fact checks pass (fact 1's outrage check is undecided at its upper bound) and all
17 checks of H1 to H9, and the prevalence target under the integrity preset is met (0.0301 against 2.2% to 4.2%). Two of
the bands this fit is judged by have no field origin. Fact 1's band is the model's own guard: the model's engagement
ranking shows 9.2 times the Outrage of a chronological feed, where field audits find ratios of 1.0 to 1.8. Fact 3's
bound of 0.05 has no derivation; on the field's own design and unit the model reads -0.013 SD, inside the field's
interval (reported, with the rule fixed before the reading). Neither band changes in this round (3.1).

**Out of sample**, as registered, 13 of the 21 required checks pass, 2 are undecided and 6 fail; of the 14 genuine tests
8 pass, 1 is undecided and 5 fail. At first contact the counts were 11, 5 and 5 of 21, and 5, 5 and 4 of 14. Under the
later rules, which were made with the results known, they read 15, 2 and 4 of 21, and 8 of 11. Of the eight genuine
passes five were passes at first contact and three came after changes that followed the battery's own results; five have
a band that ends at or contains the no-effect value; and one, V1's time, fails in the field's own unit (-0.130 SD
against -0.050 to +0.004; it passes in the registered unit at -0.066, band -0.10 to 0.05). All eight are blind to
adaptation and to churn (4.2, 4.5).

**What the battery tests and what it does not.** Its passes depend on hostility's appeal and on habit. It does not test
learning, imitation, the contagion, learned intensity, evasion or churn: with the five rates of adaptation at 0, 19 of
the 21 required checks keep their verdict, and with nobody leaving 20 do. So the out-of-sample record speaks for the
model's exposure, time and habit mechanics, and it is silent on how people in the model come to write what they write.
That part rests on fact 2's in-sample fit alone: learning from likes alone still raises Outrage's share (38% of the
rise), the contagion alone gives 35%, and the rest is the two reinforcing each other (3.1). Fact 2 holds in 86% of
plausible and 18% of revised worlds.

**It can be trusted for** the direction of the first-order trade-offs it was built around, each with the conditions it
depends on:

- **An engagement ranking amplifies outrage and costs reflective value (fact 1).** It shows more outrage than the
  chronological feed in every sampled world of all three designs, and lower reflective value in 71% to 100%. The
  amplification does not depend on the order of posts within a day (0.576 against 0.574 under a neutral order), and it
  is there at every size, with adaptation off, with habit at 0, with bots at a tenth and with nobody leaving. It depends
  on hostility's appeal: with the appeal at 0 both checks fail. Its size is not a field size (above), and the default
  sits at the band's upper bound (62% plausible, 43% revised).
- **A calmer feed cuts harm by more than half, at a cost in engagement (H1).** The harm cut (-82%) does not depend on
  the order within a day; it holds at every size and horizon tried, with adaptation off, with habit at 0, with bots at a
  tenth and with nobody leaving, and in every local and plausible world (92% of revised worlds in direction). It fails
  with hostility's appeal at 0 (-34%). The cost (-26%) does not depend on the order within a day either. It depends on
  the horizon (-31% at 180 days, -12% at 730), it is undecided at the band's edge when nobody can leave (-34%), and
  across sampled worlds it turns on habit formation (61% plausible, 31% revised).
- **Coexistence, in direction (H9).** At the defaults design 34 keeps 84% of the preset's engagement at 21% of its harm,
  with 1.38 times the engagement ranking's engagement at a quarter of its harm. Against the four designs level at the
  top on fresh seeds it has about 84% of their engagement at 21% to 29% of their harm. All four verdicts hold under a
  neutral order within a day, at 1,000 and 4,000 people and with adaptation off. The qualifiers that belong beside the
  number every time: it is for one simulated year (76% at 180 days, 101% at 730); the lead over the engagement ranking
  is people staying (3% instead of 38% when nobody can leave, and then 72% of the preset's engagement, below H9's
  bound); the harm bound against the preset fails with hostility's appeal at 0 (0.52 against 0.5); and H9 is an
  in-sample claim whose bands were fixed with the default world's values known (3.3). On worlds no run had drawn it
  holds in 96% of jittered and 86% of plausible worlds, and in 19% of the non-degenerate revised ones (21% of the
  living platforms): there design 34 still has less harm than the preset in 96% of the worlds and beats the
  engagement ranking on both counts in about nine in ten, but its harm is at most half the preset's in 22% (median
  ratio 0.68), and in 74% it has more engagement than the preset. The direction holds widely; "a fifth of the harm"
  belongs to the default world and the plausible ranges (6.7).
- **A strict classifier trades toxicity for wrongful sanctions (H3), the trap solution cuts harm and keeps engagement
  (H4), and notifications raise engagement without raising wellbeing (H5).** All three keep their verdicts under every
  condition of 4.5 and 4.6, and they hold in 96% to 100% of plausible and 90% to 93% of revised worlds. Forwarding
  limits shrink cascades (fact 4; 97%, 92%) under every condition but habit at 0, where the check is undecided.
- **A chronological feed cuts time spent, and for people switched to it toxic exposure (fact 3).** The time and exposure
  checks hold in 82% to 100% of local and plausible worlds. The time check passes under every condition. The toxic ratio
  (0.70, against the field's 0.56) fails with adaptation off, with hostility's appeal at 0 and with habit at 0, is
  undecided with bots at a tenth, and does not move under a neutral order (0.73).

**It holds at the defaults and depends on a condition that is named here:**

- **The see-less backfire (H8).** It holds at the defaults at 2,000 people and a year: +0.052 on the harm index. It is
  undecided at 1,000 people and at 180 days, and it reverses (the penalty lowers the harm index) with bots at a tenth,
  with nobody leaving and under a neutral order of posts within a day. Its sign also depends on the harm index's scales.
  The direct measures stand beside it: toxic impressions fall to about a fifth, harassment, misinformation and
  polarisation rise, and people leave. Across sampled worlds it holds in 64% of plausible and 45% of revised worlds (44%
  of living platforms). H8 stays in `headline.rs` unchanged; whether it stays a headline claim after the order is fixed
  is the owner's decision (3.3, 8.2).
- **The break's wellbeing gain (fact 6).** Its value at the defaults is the fit of the value of time at 2,000 people. It
  is about 0 at 1,000 people and twice as large at 4,000, and its sign at the fitted value of time rests on the order
  within a day (-0.038 under a neutral order). It fails with the appeal at 0, with bots at a tenth, with habit at 0 and
  with nobody leaving, and it holds in 30% of plausible and 12% of revised worlds.
- **More misinformation under a chronological feed (fact 3), and less after removing reshares (V10).** The size of fact
  3's misinformation shift rests on the order within a day: 1.82 as shipped against 1.07 under a neutral order, where
  the check is undecided. V10's misinformation is undecided there too, and with bots at a tenth.
- **Report trust (H7).** It holds at 180 and 365 days and is undecided at 730 days, with adaptation off and with bots at
  a tenth. Across sampled worlds it holds wherever bot farms file reports (100% plausible; 55% revised, 84% with
  adaptive farms).
- **The engagement ranking's lead over a calmer feed lasts (H6).** It fails with hostility's appeal at 0 and with habit
  at 0, and it shrinks with the horizon (1.45, 1.34 and 1.11 at 180, 365 and 730 days); 92% plausible, 65% revised.
- **The survey's misranking (H2).** Its survey check fails with hostility's appeal at 0 and with habit at 0, and across
  sampled worlds it turns on the survey's assumed weights (70%, 55%).
- **Revenue.** Design 34 earns 2.66 times the preset's net revenue, but the preset pays 45% of revenue to creators, and
  design 34 pays nothing and sells a subscription. With the preset's payout at 0 the ratio is 1.32; with the
  subscription tier off design 34 earns 9.7 against the engagement ranking's 10.7 and the preset's 6.3; from ads
  alone 8.75 against 10.4 and 11.4 (3.3).

**It is uncertain about:** whether three months of a different feed leave polarisation unchanged, which passes on 16
seeds near its bound and is undecided at 4,000 people and with nobody leaving (fact 3; 28%, 2%); the size of the ad-load
response, which is undecided at the defaults and at 1,000 people, passes at 4,000 and acts only through people leaving
(V9; 68%, 62%); and the effect of fewer like-minded posts on the toxic share, which is undecided at the defaults and
would pass under a neutral order within a day (V1; 44%, 7%).

**It cannot be trusted for:**

- how people learn what to post, as a tested result: nothing in V1 to V10 tests learning, imitation or the contagion,
  and the one check aimed at what people write, V3's own toxicity, is a known limit that fails;
- numbers at another size than 2,000 people or another horizon than a year: five checks change their verdict with the
  size, among them fact 6 and H8, and the browser build starts at 1,000 people; the counts that do not scale with the
  society are listed in section 9;
- which design is "the most engaging": four designs are level at the top within 2%, the preset is one of them and third
  on fresh seeds, and two of the four do more harm than the engagement ranking and two do less. No rule picks one design
  for a headline number;
- the make-up of the realistic feed: under the integrity preset bots write 0.40 of what its readers see and Outrage
  posts are about 0.43 of its impressions, where the field reports 13.5% political and 3.2% uncivil content; this lies
  behind V5, V6 and fact 6 (4.3);
- anything that rests on the order of posts within a day, until the defect is fixed and the model refitted: H8, the size
  of fact 3's misinformation shift, V10's misinformation, the sign of fact 6, and the bots' share of a feed, which is
  mostly this order (0.46 chronological and 0.40 ranked as shipped, 0.17 and 0.28 without it; 4.6);
- informedness: a break lowers it, as in the field, but only its direction is judged, by a rule set after the result
  (V2); removing reshares raises it, against the field, in 94% of local and 92% of plausible worlds (V10; it holds in 7%
  of plausible and 2% of revised worlds), because reshares in the model carry less news than what replaces them, and no
  in-sample source for a fix is known;
- how reach is distributed across partisanship: the most partisan authors are amplified 1.72 times as much as the middle
  on the field's own design, in every local world (V5; 2% plausible, 24% revised). The cause is what they write: the
  ranking of in-network posts follows hostility's pull, and hostility's appeal grows with the viewer's partisanship, not
  the author's (4.3). Across the revised ranges the partisan half's amplification collapses where adaptive bots crowd
  people's posts out of ranked feeds on emptied platforms;
- cross-group liking (V6; 8%, 5%) and how hiding toxic posts changes what people write or how long they stay (V3; 0%,
  4%): the directions show, the sizes are a tenth to a hundredth of the field's;
- community notes, as a test: as registered V7 fails (1.000 on every seed); it passes under the field's notes design
  (100%, 81%), but that design was chosen after its result had been seen, and no independent notes check exists;
- the regretted share, which lies a factor of about 23 below its held-out band.

## 8. Recommendations

### 8.1 Round 4's recommendations and what happened to them

Milestone 5's update (round 4) ended in seven recommendations (the previous version of 8.2, in the git history). They
were drafted into a plan (`exports/plan-r9/plan.md`), which the adversarial review of 2026-11-29
(`exports/review-2026-11-29/review.md`, lab #56) judged not to hold. The owner asked for the plan to be adjusted, and
milestone 6 is the adjusted plan (the plan's last section). Item by item:

1. **The V5 model question, with its strength from an independent source.** Dropped. Its premise was wrong: it asked
   whether hostility's in-group appeal, "which grows with an author's partisanship", is steeper than in the field, and
   in the model the appeal grows with the viewer's partisanship (review finding F9). The question is restated in 4.3.
   Lab #51's pre-registration still binds: a strength set from V5's numbers, or chosen with them in view, makes V5's
   extremes post hoc.
2. **A tie rule for the pick of `max-engagement`.** Adopted in changed form: the tie rule became the engagement frontier
   (lab #60). No design is picked; the set of designs level at the top is stated with its range of harm (3.3).
3. **New genuine tests of notes and informedness.** Dropped: the notes machinery and the informedness reading. The model
   shows about 0.4 notes a day and no public claim depends on them (review finding F12). The battery still has no
   genuine test of notes or of what people know.
4. **The size of exposure effects on writing.** Still deferred (8.2, item 8).
5. **Seed counts for undecided checks, by a corrected rule.** Still deferred (8.2, item 8).
6. **Separate learning from contagion in fact 2.** Adopted in changed form (lab #61): fact 2 without the contagion, on
   16 seeds, with the rule fixed first, and a reading of why faster learning gives a smaller effect (3.1).
7. **Sources for the in-sample bounds the defaults sit on.** Adopted in changed form (lab #63): the bounds' sources.
   Neither has a field origin; the field's magnitudes for fact 1 and a like-for-like reading of fact 3 are recorded
   (3.1).

Added by the review and done in this round: the scorecard as registered (lab #57; 4.2), the conditions table
(lab #58; 4.5), H9 (lab #59; 3.3), V1's time in the field's unit (lab #62; 4.1) and the second code pass (lab #64; 4.6
and section 9).

### 8.2 New recommendations

In order of priority (`exports/analysis-r9/notes.md`, 11.2). A change tuned on a V check makes that check in-sample; V1
to V10 stay unread while anything is tuned.

1. **A model round that fixes the order within a day (C1).** The tie within a day is broken neutrally; then the refits
   in lab #40's order (the prevalence targets, the value of time against fact 6, the fixed point), a new atlas and the
   full chain. The diagnostic of 4.6 says what to expect, not what will be found. H8, fact 3's misinformation, V1's
   toxic share and V10's misinformation are re-read after it.
2. **In the same round, the hostile and bot volume under the integrity preset as an in-sample target with a field
   magnitude.** Milli et al.'s ratios (1.2 to 1.4) and Guess et al.'s shares for the Outrage share of impressions, and a
   stated share of impressions for the bots. Fact 1's band and fact 3's bound are then re-derived from the sources and
   declared as changes to in-sample facts. V5 and V6 test the result.
3. **Counts that scale with the society (C3: brigade targets first),** or 2,000 people stated as the model's size
   everywhere, with the browser's default decided by the owner.
4. **The harm index.** Wrongful sanctions without bot posts (C4), and the scales fixed by a stated rule, or the claims
   stated on the direct measures (review finding F10).
5. **A test of adaptation.** Nothing in V1 to V10 tests learning, imitation or the contagion. Either a field result on
   how authors' output follows reward or exposure, with a band fixed before the run, or fact 2 said to rest on its
   in-sample fit alone.
6. **H8's standing as a headline claim,** decided after item 1.
7. **Imitation's effective rate (C5), memory of seen items across days (C2) and the origin of an item reached by two
   routes (C6):** fixed in the model round or documented as limits. For this document that is done in section 9.
8. **Still deferred from round 4's list.** Exposure effects on writing: which channels between what people see and what
   they write the model lacks, with any new strength set on in-sample sources, not on V3 or V1. Seed counts for V9 and
   V1's toxic share: by the corrected rule, a margin of interest fixed in advance from the field, one run on a fresh
   seed block at the count that gives 80% power, and no further runs.

The owner's decisions that this round leaves open (`exports/analysis-r9/notes.md`, 11.4):

- the browser's default population (1,000 to 2,000), or counts that scale, with a refit;
- the model round of items 1 to 4 (refits, a new atlas, the full chain, about 9 hours of runs);
- design 34 as a named preset (H9 keeps its levers in the core, outside the preset list);
- fact 1's band and fact 3's bound (declared changes to in-sample facts);
- H8's standing as a headline claim.

### 8.3 Milestone 5's items and what they achieved (history)

This is 8.1 of the version after milestone 5, kept as the record of that round.

The plan (`exports/plan-r8/plan.md`) took up M4's items 1, 2, 3, 5, 6 and 8 as labs #51, #52, #53, #50, #54 and #55, and
deferred items 4 (exposure channels on writing, open-ended model work) and 7 (fact 2's learning against the contagion).
Its review dropped item 9.

1. **Settle the toxic-share target (lab #50, M4's item 5).** Done by the rule written at M4: 0.0428 on 16 seeds
   triggered one repeat of lab #40's profile step (Outrage 0.30 to 0.28), the refits in lab #40's order, a cycle-break
   rule when the fixed point alternated (`time_cost` 0.03), and V1's dose 0.27. Achieved: the target met on 16 seeds
   (0.0301), no third step; no out-of-sample verdict moved (4.1). Side effects: fact 1 reaches its upper bound, H1's
   engagement cost grows to 26%, H8 shrinks to +0.052, and `max-engagement` became front design 64, by 0.003 of
   engagement over v0.3's design 61, within seed noise, with more harm than the engagement ranking where design 61 has
   less (model.md 13.3, 13.7). Milestone 6 reads the last of these as a statement about one of four designs level at the
   top (3.3); "v0.3's design 61" is v0.3's record holder there, not front design 61 of the r8 atlas.
2. **Diagnose V5 (lab #51, M4's item 1).** Done, measurement only: impressions by author band split into direct,
   reshared and recommended, on 256 full-size runs. Achieved: a cause for both results (4.3). The extremes come mostly
   from the ranking of in-network posts through hostility's attention pull, recommendations second; the collapse is bots
   crowding human posts out of ranked feeds on emptied platforms. Not achieved: why the ranking prefers bot posts.
3. **New genuine tests of notes and informedness (lab #52, M4's item 2).** Done as a search under acceptance rules fixed
   first. Achieved: a recorded "no candidate passes" and two future options (they became round 4's recommendation
   3; 8.1). No check was added.
4. **A share propensity for news, source first (lab #53, M4's item 3).** Done as a source search. Achieved: no figure
   for the news share of reshares against original posts exists in Gonzalez-Bailon et al. (2024) or elsewhere found, so
   no proposal went to the owner and the model's share term stays; V10's informedness keeps its explained wrong sign.
5. **Learned intensity under the see-less penalty (lab #54, M4's item 6).** Done, measurement only. Achieved: H8's toxic
   cut is reach, not learned intensity, which sets only the cut's size (3.3); model.md 13.3 and the app restate it.
6. **Fact 3's polarisation bound (lab #55, M4's item 8).** Done, one search. Achieved: Guess et al. (2023)'s interval
   was not found (paywalled); its sibling papers report attitudes in SD units, so the bound of 0.05, a relative
   difference, stays without a stated source.
7. **Seed counts for undecided checks (M4's item 9), dropped.** The review found the draft's counts did not follow the
   rule (V9's from 48-seed numbers, V1's from the effect instead of the per-seed interval's centre), that
   `validate --seeds N` reuses the seen seeds 1 to N, and that a count whose half-width equals the gap decides only
   about half the time; a sound version needs a fresh seed block and power, some 3,000 seeds for V9 and 900 for V1's
   toxic share at M4's values, for verdicts on a band's edge whose substance is already known. The corrected rule became
   round 4's recommendation 5 (8.1), which is still deferred (8.2, item 8).

## 9. Limits of this validation

- **Loose mappings.** Several checks map a field measure onto a model analogue that is only roughly the same: clicks on
  hard news onto likes of in-network posts (V6), news knowledge onto informedness, whose spread is far smaller (V2, V10;
  judged in direction only), untrustworthy-source exposure onto posts with `truth` below 0.5 (V1, V10, fact 3), an
  accuracy prompt onto share friction (V4), politicians' and news sources' amplification onto authors ranked by a
  partisanship trait (V5), and reposts on X onto shares under the integrity preset with notes on and no penalty (V7).
  Since lab #40 the prevalence target reads a post whose toxicity exceeds 0.5 as one a classifier would label uncivil,
  one to one: the model's toxicity is harm to readers and targets, the field's label a classifier's incivility, and the
  same reading underlies V1's toxic share and fact 3's toxic switch check.
- **Field results from other settings.** Some bands come from studies of a whole phone or another product: Dekker et
  al.'s notifications switch-off was phone-wide (fact 7), Pandora's ad load elasticity comes from music streaming (V9).
  They are used here for one platform.
- **Dose mapping.** V1's and V3's doses were re-set at lab #50's constants on 8 seeds (-0.325 and 0.0689); on 16 seeds
  they read -0.311 and 0.0652, within their targets' noise. Under the engagement ranking the same settings give other
  doses (V3: 0.184 hidden), so the engagement column is not at the field's dose.
- **Spillover.** The feed experiments treat 20% of the regular users (V1, V3, V5, V10, fact 3), against a negligible
  share of a platform's users in the field studies. In the model the treated make up a fifth of the audience, so what
  they stop seeing, liking and sharing changes what everyone else sees and does, which feeds back to the treated; their
  change includes these knock-on effects, which the placebo run, with nobody treated, does not remove. V2's break also
  takes 20% of the regular users off the platform, and fact 6's break all of them.
- **SD scaling.** Effects in SDs depend on how heterogeneous the model's people are: informedness's SD is 0.024 at the
  defaults, so V2's and V10's sizes in SDs say little and only their signs are judged (lab #48). The polarisation checks
  of V1, V2 and V10 and facts 6 and 7 are also in SDs and carry the same caveat in milder form.
- **Unverified sources.** V10 rests on the abstract of Guess et al. (2023b) only, and V3 on a working paper
  (Beknazar-Yuzbashev et al., CAGE WP 741/2025, May 2026 draft); both judge directions with wide bands. V6's figures
  come from the authors' blog summary of Bakshy et al. (2015), not the paper (`exports/research-validation/notes.md`).
  Lab #41's account of Meta's demotion was read through search summaries only. Fact 3's polarisation bound and fact 1's
  band have no field origin (lab #63; 3.1): the band is the model's own guard, and the bound has no derivation. The
  interval of Guess et al. (2023) for polarisation is known only from a secondary compilation of the study's supplement,
  which could not be read.
- **Design changes after a result was seen.** Lab #33 moved V5 and fact 3's exposure checks onto the field's design
  after lab #31 had seen them fail, with the rule fixed before any run; their passes are less independent than a
  first-time pass. Lab #41 moved V7 onto the field's notes design after M2 had measured 0.842 without the penalty.
  Lab #48's direction rule for V2's and V10's informedness is a post hoc change: decided with both results known, it
  turned V2's failure into a pass and left V10 failing. V7 and both informedness checks are reported and excluded from
  the genuine tests, which are given both ways (4.2). Since milestone 6 the scorecard leads with the count as
  registered, in which V7 and both informedness checks fail (4.2).
- **Calibration on the reported seeds.** Since lab #50 `time_cost` is fitted to fact 6 on seeds 1 to 16, the default
  world's seeds, so fact 6's 16-seed pass is the fit. The other facts and claims on 16 seeds were not tuned on, but they
  share those seeds with the fit.
- **Comparisons across rounds.** Milestone 5's differences against M4 mix lab #50's model change with the moved ranges
  of the price, the uptake scale and the contagion (2.6); the worlds' positions and seeds are M4's, but with other
  constants the same seed gives another history, so shifts of a few points lie within the noise of the hold shares.
- **Seeds per world.** Per-world verdicts carry the noise of 2, 4 or 8 seeds, and with independent seeds the rank
  regressions of noisy checks explain little (5.2, 6.5). The failure classes use one robust SE per check: "clear" means
  beyond the typical world's seed noise, and a world with unusually noisy seeds can be called clear.
- **Coverage.** The checking habits, the interruption cost and `base_session_items` are never varied, and the bot
  strategy is held at adaptive across the plausible ranges, though four claims depend on it (6.2). Across the sampled
  worlds design and run settings (population size, run length, post lifetime) are not varied, and results depend on the
  run length (model.md 16); milestone 6 varied the size and the run length for the default world only (4.5). Lab #49's
  living-platform condition removes only half of the degenerate worlds (6.3). The documented ranges were not rerun, nor
  the checking habits world at the current constants.
- **The diagnostics.** Labs #51 and #54 made 288 full-size runs on a frozen build of lab #50's model with
  measurement-only metrics, every other daily column checked bit for bit (`exports/analysis-r8/notes.md`). Lab #51's 40
  worlds were drawn from M4's run and stratified on M4's outcome, so they explain the collapse but do not estimate its
  frequency (6.2 does); its `outrage_appeal` 0 counterfactual changes much besides the ranking's pull. Lab #48's reshare
  counts (M4's constants) and lab #47's decomposition at M2's constants were not repeated; lab #31's diagnostics of V2,
  V5 and V6 (`exports/validation-analysis/diag/`) and M2's fact 2 runs without the contagion are cited only as theirs;
  lab #61 repeated the measurement at the current constants (3.1). M2's V7 runs (`exports/analysis-r5/v7-*`) were made
  at M2's constants.
- **What the battery is blind to (lab #58).** No out-of-sample check tests learning, imitation, the contagion, learned
  intensity, evasion or churn: every genuine pass keeps its verdict with adaptation off and with nobody leaving (4.5).
  The passes depend on hostility's appeal and on habit. The one check aimed at what people write, V3's own toxicity, is
  a known limit that fails.
- **Bands at the no-effect value.** Five of the eight genuine passes have a band that ends at the no-effect value or
  contains it (V1 misinformation, V3 engagement, V5 half, V6 ranking, V1 time). They test a direction or a null, not a
  size (4.2).
- **First-contact counts.** The only blind contact was lab #31's first run: 11 of 21 checks and 5 of 14 genuine tests
  passed. Three of today's eight genuine passes came after changes that followed the battery's own results, and every
  check that left the count had failed as registered (4.2).
- **Reported rows.** V1's time in the field's unit was added with the result known and is declared post hoc; it fails
  where the registered row passes (4.1). V3's engagement check has a relative band beside a field result in SDs and
  cannot be converted.
- **Size.** Every number is for 2,000 people. Five checks change their verdict between 1,000, 2,000 and 4,000 people,
  among them fact 6 and H8, and 15 more keep it with intervals that lie apart (4.5). The value of time is fitted to fact
  6 at 2,000 people. The browser build starts at 1,000 people (`crates/incentive-app/src/lab/mod.rs`,
  `default_population`); the default is not changed in this round, which is the owner's decision. Counts that stay fixed
  while the society scales (code review, C3): brigade targets (20), blocks per pair (at most 32), 30 initial follows and
  10 for a joiner (chance mutual follows are about 500/U for U users), 50 impressions before a note, priors of 20
  impressions, like counts on a log scale, a payout threshold of 70 followers, and a review capacity below one at 1,000
  people. Which of them moves which result is not tested.
- **Horizon.** Every number is for 365 days. Two headline claims change their verdict between 180, 365 and 730 days (H7,
  H8) and 12 more checks keep it with intervals that lie apart, among them H9's engagement share (4.5). The facts and
  the V checks were not run at other horizons.
- **The conditions table.** Each condition is one switch on the default world on seeds 1 to 16, with doses not re-set
  and nothing refitted, so a column mixes the mechanism with a calibration made with it on. The review had run some of
  the conditions before they were registered (2.2). The sampled worlds of sections 5 and 6 were not rerun under any
  condition.
- **The order of posts within a day (code review, C1).** A defect of the model as shipped, not fixed in this round
  (4.6). H8, the size of fact 3's misinformation shift, V10's misinformation, the sign of fact 6 at the fitted value of
  time and the bots' share of every feed depend on it. Among people the same order favours high indices every day; index
  is independent of traits, so it biases no comparison by archetype or partisanship. The diagnostic's constants were not
  refitted, so its sizes are not those of a fixed model.
- **Other departures of the code from model.md (code review, C2 to C6).** C2: nothing remembers what a person saw on
  earlier days, so an item can be shown, liked, shared and believed again each day; model.md 6.1 says only that no item
  is shown twice in a day. C4, a matter of measurement: the harm index's wrongful sanctions count bot posts too (about
  30% of the false positives by the reviewer's arithmetic), while the cost reaches people only. C5: imitation picks one
  followed account at random and imitates only if it is a person with a higher reward, so the effective rate is at most
  about half of `imitation_rate`, and `reward_ema` is a 7-post mean, not a 7-day mean. C6: under which origin an item
  that reached a viewer by two routes counts depends on account ids, which touches the reshare counts of labs #48
  and #51. None of these is sized by a run. The slips that concern the document alone (C7) are corrected in model.md.
- **Levers that are inert at the defaults.** `interruption_cost` first: a visitor who raises it sees no change and may
  read that as robustness. Also `recheck_rate`, `notification_pull`, `extra_session_share`, `polarisation_backfire`,
  `subscription_elasticity`, `living_income` and the money term, `polish_gain` and `quality_signal_noise` under the
  engagement ranking, `demote_penalty`, `noted_penalty`, `report_trust`, and see-less marks at `w_see_less` 0.
- **The harm index's scales.** H8's sign depends on them: +0.048 as defined on lab #54's seeds, +0.019 (-0.023 to
  +0.060) with the toxic scale at 0.15 instead of 0.2, and -0.010 at 0.10 (3.3). The scales are not fixed by a stated
  rule, and the index's wrongful term counts bot posts (C4).
- **H9 is in sample.** Design 34 and the preset were found by search in the default world, and H9's bands were fixed
  with the default world's values and the review's 48 sampled worlds known. On worlds no run had drawn it holds in 96%
  of jittered and 86% of plausible worlds and in 19% of the non-degenerate revised ones, where the harm gap to the
  preset shrinks to a median ratio of 0.68 (6.7). "The most engaging design" in H9 is the
  preset, one of four designs level at the top (3.3). The app's check on 8 seeds in Compare runs seeds 9 to 16. The
  searches never ran on them, but the two designs the texts feature, the preset and design 34, were chosen among the
  searches' finds on full-size runs of exactly these seeds, so for those two the check is not independent. Seeds 17 to
  32 (the review) and 33 to 48 (lab #60) gave the same picture.
- **The integrity preset's feed.** Bots write 0.40 of what its readers see, and Outrage posts are about 0.43 of its
  impressions; the field reports 13.5% political and 3.2% uncivil content. Every V check and facts 3, 6 and 7 are judged
  on this feed (4.3).
