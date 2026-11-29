# Validation of the incentive lab model (lab #31, updated after milestone 5)

This document records how well the model of [model.md](model.md) reproduces empirical findings, and how stable and
sensitive its results are under noise on the world assumptions. Lab #31 wrote it on 2026-11-27; milestone 2 (labs #32
to #39, hub #25), milestone 3 (labs #40 to #45, hub #26), milestone 4 (labs #46 to #49, hub #27) and milestone 5 (labs
#50 to #55, hub #28) implemented the recommendations of its section 8 in turn. This update, of 2026-11-29, reports every
result again from runs of the release build after milestone 5 (binary `exports/robustness/bin/incentive-r8`, with its
SHA-256 beside it). Milestone 5 changed the model: lab #50 settled the toxic-share target on 16 seeds by the rule
written at milestone 4, which lowered Outrage's base toxicity from 0.30 to 0.28 and refitted the contagion, the fixed
point and V1's dose (2.2), and lab #31's range rule then rescaled the tier's two ranges to explore (2.6). Labs #51 and
#54 diagnosed V5 and H8 without changing the model; labs #52, #53 and #55 searched the literature. Milestone 4's value
stands beside the new one, marked "M4" (from `exports/validation-r7/` and `exports/robustness/r7-*`); earlier values are
in earlier versions of this file (git history) and in the history lines of 4.2.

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

The analysis ends in what milestone 5 achieved and new recommendations (section 8), and in the limits of this validation
(section 9).

## 2. Method

### 2.1 In-sample and out-of-sample

In-sample checks were used in tuning, so passing them shows the calibration: the seven stylized facts of sections 13.4
and 15 of model.md (14 required checks, no known limit), the calibration targets of 13.2, among them since lab #40 the
toxic share under the integrity preset, and the headline claims H1 to H8 (`crates/incentive-core/src/headline.rs`), the
exhibit claims of 13.3 written as band checks. The held-out regretted share of 13.4 was named before tuning and never
tuned on; it is reported with the in-sample results because it belongs to the calibration record.

Out-of-sample checks are the battery V1 to V10 (`crates/incentive-core/src/validation.rs`, run by `incentive validate`):
ten field findings with 21 required checks and one known limit, none used in calibration. Since lab #48 two of them,
V2's and V10's informedness checks, are judged in direction only (2.5). Sources and quotes are in
`exports/research-validation/notes.md` and `exports/research-2026-11-26/notes.md`; milestone 5's search for new checks
is in `exports/research-r8/notes.md`.

### 2.2 Pre-registration

Lab issue #31 fixed the out-of-sample checks and their bands from the literature before any run (its comment of
2026-11-26, 22:30). The bands are relative changes unless the field gives standard deviations. An amendment at 22:35,
also before any V run, moved every check onto the integrity preset (2.3). Milestones 2, 3 and 5 kept every band;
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

### 2.3 The integrity preset as the realistic feed

The field studies ran on Facebook, Instagram and Twitter, whose ranked feeds carry integrity measures. The model's
stand-in is the integrity preset (model.md, 14.1): the engagement ranking with demotion instead of removal, a quality
signal, see-less feedback and demoted community notes. Facts 3, 6 and 7 already compare against it. Every V check is
judged under it; the same check under the plain engagement ranking is reported beside it as a sensitivity and not
judged. V7 is the one exception to the preset as it stands: it runs the preset with notes on and no ranking penalty for
noted posts, the field's notes design (lab #41), and its engagement-ranking twin likewise.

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
claims on 8 (lab #50's runs) and, since lab #46, also on 16 as the default world of the robustness runs. The verdict
judges the 95% t-interval of the per-seed effect: PASS when it lies inside the band, FAIL when it lies wholly outside,
UNDECIDED when it crosses a bound. Seed means are reported beside the intervals. A known limit is reported and not
required.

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
summaries report hold shares over all worlds and over the non-degenerate ones; the second is an outcome condition. Lab
#49 fixed an input condition beside it: the revised-range hold shares over the worlds whose `habit_gain` lies above the
lowest fifth of its revised range (above 0.0225 of 0 to 0.1125), where M3 found half of the worlds degenerate (6.3).
They are called living platforms below and come from `worlds.csv` and `checks.csv`
(`exports/analysis-r8/scripts/living.py`).

### 2.8 Files and commands

| Material | Files |
| --- | --- |
| Validation at the defaults, 16 seeds | `exports/validation-r8/validation.md`, `validation.json`; doses in |
| | `exports/validation-r8.log` |
| Facts, H1 to H8 at the defaults, 8 seeds | `exports/recs5/final/facts/`, `final/headline/` (lab #50) |
| Facts, H1 to H8 at the defaults, 16 seeds | world 0 of `exports/robustness/r8-local/checks.csv` |
| Calibration report (model.md 13.3 to 13.6) | `exports/report-r8/report.md` |
| Local noise, 100 worlds | `exports/robustness/r8-local/` |
| Plausible ranges, 200 worlds | `exports/robustness/r8-plausible/` |
| Revised ranges, 240 worlds | `exports/robustness/r8-global/` |
| V5's decomposition and collapse, learned intensity (labs #51, #54) | `exports/analysis-r8/notes.md`, `v5_defaults.txt`, |
| | `v5_worlds.txt`, `h8_intensity.txt`, `h8_path.txt`, `h8_intensity_ir0.txt`, `runs/` |
| Research for new checks, the news share, fact 3's bound (labs #52, #53, #55) | `exports/research-r8/notes.md` |
| This update's analysis | `exports/analysis-r8/*.txt`, from `exports/analysis-r8/scripts/` |
| M4's runs and analysis | `exports/validation-r7/`, `exports/robustness/r7-*/`, `exports/analysis-r7/` |

Each robustness folder holds `summary.md`, `summary.json`, `checks.csv` (with the per-seed effects), `worlds.csv` and
`worlds.json`. This update's scripts in `exports/analysis-r8/scripts/` are M4's, pointed at the r8 runs: `compare.py`
(M4 against this round, every check, with drivers), `tables.py` (compact tables), `classes.py` (robust against pooled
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

This update added no run. The 8-seed facts and headline claims are lab #50's runs (`incentive facts --seeds 8`;
`incentive robustness --battery headline --worlds 0 --seeds 8`), and the report is `incentive report --seeds 1..8`
(model.md 13.3). M4's commands, among them V9 on 48 seeds, are in its version of this section (git history).

## 3. In-sample fit

### 3.1 Stylized facts

The facts at lab #50's constants (model.md 13.4): lab #50's 8 paired seeds (`exports/recs5/final/facts/`), the same
checks on seeds 1 to 16, the default world of this round's robustness runs (`exports/analysis-r8/world0_intervals.txt`),
and M4's 16-seed effect. Every interval passes but those marked U, undecided.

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

Fact 2 is carried mostly by the exposure contagion of lab #38, not by learning from likes. M2 measured it
(`exports/brady-check/`, 8 seeds; model.md 13.4): with the contagion off the rise was 0.019 and the learning
check 0.015, against 0.062 and 0.023 with it. That check was not rerun after labs #40 and #50. The contagion raises the
Outrage share in both arms of the learning check, which confounds it (model.md 15), so the learning check's pass does
not by itself show learning from likes (8.2, item 6).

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
model.md 13.3 named) and pass on 16 (world 0 of the r8 runs). Effects follow the ratio convention; the intervals are of
the per-seed effects.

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

In sample the model fits what it was tuned on: every required fact holds on the seed means, every headline claim holds
at the defaults on 8 and 16 seeds, every target named for the default design holds except T1 and T3, by decision, and
the toxic share under the integrity preset now lies inside its band on 16 seeds. The one prediction it was not tuned on,
the regretted share, still lies a factor of about 23 below its band.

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

Of the 21 required checks 15 pass, 2 are undecided and 4 fail on their intervals under the direction rule, 14, 2 and 5
under lab #31's bands: M4's counts, check for check. No verdict moved under the integrity preset. 16 checks hold on the
seed means (M4 15): V9's mean moved inside its band (-0.020, against -0.009 at M4), while V1's toxic share moved further
from it (-0.35%, against -1.6%); both stay undecided. The known limit, V3's own toxicity, still fails.

### 4.2 Scorecard

**Directions against magnitudes.** 17 required checks have a field direction; the other 4 are nulls or an upper bound
(V1 polarisation and time, V10 polarisation, V5's extremes). Judged on the 95% intervals:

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

**Mechanism by assumption against genuine tests.** "Kind" in 4.1 sorts the checks by what a pass can show:

- *Calibration-implied* (3: the polarisation nulls of V1, V2 and V10). `polarisation_rate` was cut so that fact 3's
  polarisation barely moves in three months (model.md 13.1, 13.4). All 3 pass.
- *Direction assumed* (4: V4, V6 likes, V8, V9). The direction is written into an equation (share friction scales
  impulsive shares, out-group likes are cut by `1 - outgroup_like_cut * outrage`, hostility raises shares, ads lower
  reflective utility). 2 pass, V6's likes fail and V9 is undecided.
- *Genuine tests*: the effect emerges from interactions no parameter was set for. Under lab #31's bands 13: 8 pass (V1
  time and misinformation, V2 later use, V3 engagement, V5 half, V6 ranking, V10 misinformation and engagement), 1 is
  undecided (V1 toxic) and 4 fail (V2 and V10 informedness, V3 time, V5 extremes). After lab #48, without the two
  informedness checks, 11: 8 pass, 1 undecided (V1 toxic), 2 fail (V3 time, V5 extremes). Both counts are M4's.
- *Post hoc* (3: V7, V2 informedness, V10 informedness). Each rule was chosen with its result known: V7's notes design
  after M2 had measured what it gives, the direction rule after both informedness results. V7 and V2's informedness
  pass, V10's fails. They are reported and not counted.

5 of the 7 calibration-implied or assumed checks pass, and 8 of the genuine tests: 8 of 13 under lab #31's bands, 8 of
11 after lab #48. Milestone 5 added no genuine test: lab #52 searched for new checks of notes and informedness under
rules fixed before the search, and no candidate passed them (4.3). The genuine tests that pass are still about time and
engagement and the exposure shifts of feed experiments (V5's half, V6's ranking ratio, V1's and V10's misinformation);
none about what people write, how they like across groups or what they know. That lab #50's recalibration left every
verdict where it was is weak evidence of a kind: the out-of-sample results do not hang on the toxic target's last
hundredth.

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
ratio is 0.99, so the ranking's predicted engagement lifts the hostile posts the most partisan write (the in-group
appeal of model.md 7.1 grows with partisanship). The counterfactual changes much else, among it the bots' share of the
treated's impressions (0.46 to 0.09), so it shows that the amplification depends on outrage appeal, not that nothing
else contributes. Across worlds the failure is robust and mostly clear: 0% of local worlds hold (89 of 100 failures
clear), 2% of plausible ones (M4 4%), and the ratio lies above 1 in every plausible world. The plausible ranges keep
`outrage_appeal` between 0.8 and 1.8, far from the counterfactual's 0, and its PRCC with the extremes ratio there is
+0.11, not beyond 2 SE; the ratio's spread follows habit and choice instead (6.4).

Across the revised ranges the partisan half's ratio collapses with adaptive bots: below 0.5 in 38 of the 67
non-degenerate worlds with adaptive farms (median 0.18; M4 39 of 67), more so where bots are many (Spearman with
`bot_share` -0.52), and never with the other strategies (medians 1.52 and 1.43; `exports/analysis-r8/v5_bots.txt`). This
count re-estimates at lab #50's constants and ranges what lab #51's sample, drawn from M4's worlds, could not. Lab
#51's account, from 40 of M4's worlds rerun on the frozen binary: bots crowd human posts out of ranked feeds on
platforms the humans have mostly left. In the collapsed worlds 0.19 of society are users at the end, the in-network
inventory is 93% bot posts, the chronological feed still shows the treated about one human post a day by recency and the
ranked feed 0.01; the loss lies in the direct in-network slots. There the ratio measures the substitution of bots for
people, not an amplification of partisans. Why the ranking prefers bot posts is not isolated; the bots' boosts reaching
the counts the ranking reads are the likely reason (an inference). Lab #51's pre-registration stands: a model change
motivated by this diagnosis would make V5's extremes post hoc unless its strength came from an independent source (8.2,
item 1).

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
raw change was rejected as a yardstick built on a post hoc check. The search recorded two future options (8.2, item 3).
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
ranges; whether the model's small effect lies inside or outside the band is a question of seeds (8.2, item 5).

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
shown.

**V9 is still undecided, now with its mean inside the band.** The ad-load elasticity is -0.020 (-0.041 to +0.001) on 16
seeds (M4 -0.009, outside the band on its mean). Its raw change is 147 time units with an SD of 293 across seeds: the
model's response to ad load is small and noisy. The local worlds, each on 8 seeds of its own, have a median of -0.022,
now beside the default, which bears out M4's reading of its 16-seed value as noisy (M4's run on 48 seeds read -0.016,
not rerun). V9 holds in 80% of local worlds (M4 83%), all 20 failures within noise, with the sign kept in 97%; across
the plausible ranges in 68%, 61 of 64 failures within noise. The engagement ranking passes (-0.030).

**What passes.** Fewer like-minded posts cut misinformation exposure (-13%) and time (-6.6%) within the field's bands;
after a break, use stays lower (-22% against -23% and -15%) and informedness falls (in direction, post hoc); removing
reshares cuts misinformation exposure (-8.4%) and engagement (-3.0%); ranking amplifies the more partisan half (1.36)
and trims out-group exposure a little (0.94); friction raises the truth of shares (+0.9%); Outrage is shared 2.7 times
as often per impression as the non-hostile styles. These are the model's time, engagement and exposure mechanics and its
built-in directions.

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
Across the revised ranges nothing explains H8. Fact 1 has a new third driver, the contagion (+0.50), stronger since lab
#50. V5's extremes across the plausible ranges follow habit and choice, not outrage appeal (+0.11, 4.3). V10's
informedness rests across the plausible ranges on the style quality gap and the bots, the same terms that decide how
much Informative content reaches people; across the revised ranges on nothing much. Fact 2's learning check keeps its
negative PRCC with `learning_rate` in both designs (-0.61 and -0.43): faster learning gives a smaller rise over the arm
without learning, which these runs do not explain. H8's revised second driver, the uptake scale, drew from a range
rescaled this round (2.6).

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

## 7. Overall assessment

The lab fits what it was tuned on: every required fact holds on the seed means and every headline claim at the defaults,
on 8 seeds and on 16, where 13 of the 14 fact checks pass (fact 1's outrage check is undecided at its upper bound), and
the prevalence target under the integrity preset is now met on 16 seeds (0.0301 against 2.2% to 4.2%). Out of sample it
gets 15 of 21 checks under the direction rule (14 under lab #31's bands) and the direction of 14 of 17 directional
findings; 8 of its genuine tests pass, of 13 under lab #31's bands and of 11 after lab #48. Milestone 5 changed the
model (lab #50) and no out-of-sample verdict; it gave the largest robust out-of-sample failure, V5's extremes, a cause,
and replaced H8's inferred mechanism by a measured one; it found no new genuine test and no source for the news share of
reshares. Its robustness runs moved the jittered and plausible shares of fact 1, H1 and H8 down and of fact 2 and V1 up,
by amounts the model change accounts for.

**It can be trusted for** the direction of the first-order trade-offs it was built around, which survive small noise and
nearly all plausible worlds tried: an engagement ranking amplifies outrage and costs reflective value (fact 1: more
outrage in every world of all three designs, lower reflective value in 71% to 100%), a calmer feed cuts harm by more
than half (H1's harm check, 100% local and plausible, 92% of non-degenerate revised worlds in direction), a strict
classifier trades toxicity for wrongful sanctions (H3; 100% plausible, 93% revised, its revised failures a band
artefact), the trap solution cuts harm and keeps engagement (H4; 100%, 92%), forwarding limits shrink cascades (fact 4;
97%, 92%), notifications raise engagement without raising wellbeing (H5; 96%, 90%), and switching people from a ranked
to a chronological feed cuts their time and shifts their exposure from incivility toward misinformation, in the field's
sizes (fact 3's time and exposure checks, 82% to 100% local and plausible; V1's and V10's misinformation checks). Report
trust (H7; 100%, 55%) is robust wherever bot farms file reports (84% with adaptive farms), and the engagement ranking's
lead lasts in most plausible worlds (H6; 92%, 65%). These hold as well on the living platforms (within 7 points of the
non-degenerate shares).

**It is uncertain about:** the engagement cost of a calmer feed, which turns on habit formation (H1's engagement check;
61% plausible, 31% revised); the see-less backfire, which holds in 64% of plausible, 45% of non-degenerate revised and
44% of living worlds (H8), with a measured mechanism that nets a cut in reach for toxic authors against a brigading
backfire; the survey's misranking, which turns on the survey's assumed weights (H2; 70%, 55%); the share of outrage's
rise that learning from likes carries, now that the contagion carries most of it (fact 2; 86%, 18%); the size of the
amplification of outrage, whose default now sits at fact 1's upper bound (62%, 43%); whether three months of a different
feed leave polarisation unchanged, which passes on 16 seeds but sits near its bound (fact 3; 28%, 2%); the size of the
break's wellbeing gain, a calibration identity on a knife edge (fact 6; 30%, 12%); and the size of the ad-load response,
undecided at the defaults (V9; 68%, 62%).

**It cannot be trusted for:**

- informedness: a break lowers it, as in the field, but only its direction is judged, by a rule set after the result
  (V2); removing reshares raises it, against the field, in 94% of local and 92% of plausible worlds (V10; it holds in 7%
  of plausible and 2% of revised worlds), because reshares in the model carry less news than what replaces them, and no
  in-sample source for a fix is known;
- how reach is distributed across partisanship: the most partisan authors are amplified 1.72 times as much as the middle
  on the field's own design, in every local world (V5; 2% plausible, 24% revised), because the ranking of in-network
  posts follows hostility's pull, which grows with partisanship; across the revised ranges the partisan half's
  amplification collapses where adaptive bots crowd people's posts out of ranked feeds on emptied platforms;
- cross-group liking (V6; 8%, 5%) and how hiding toxic posts changes what people write or how long they stay (V3; 0%,
  4%; V1's toxic share, 44%, 7%): the directions show, the sizes are a tenth to a hundredth of the field's;
- community notes, as a test: V7 passes under the field's notes design (100%, 81%), but that design was chosen after its
  result had been seen, and no independent notes check exists yet;
- the regretted share, which lies a factor of about 23 below its held-out band.

## 8. Recommendations

### 8.1 Milestone 5's items and what they achieved

The plan (`exports/plan-r8/plan.md`) took up M4's items 1, 2, 3, 5, 6 and 8 as labs #51, #52, #53, #50, #54 and #55, and
deferred items 4 (exposure channels on writing, open-ended model work) and 7 (fact 2's learning against the contagion).
Its review dropped item 9.

1. **Settle the toxic-share target (lab #50, M4's item 5).** Done by the rule written at M4: 0.0428 on 16 seeds
   triggered one repeat of lab #40's profile step (Outrage 0.30 to 0.28), the refits in lab #40's order, a cycle-break
   rule when the fixed point alternated (`time_cost` 0.03), and V1's dose 0.27. Achieved: the target met on 16 seeds
   (0.0301), no third step; no out-of-sample verdict moved (4.1). Side effects: fact 1 reaches its upper bound, H1's
   engagement cost grows to 26%, H8 shrinks to +0.052, and `max-engagement` became front design 64, by 0.003 of
   engagement over v0.3's design 61, within seed noise, with more harm than the engagement ranking where design 61 has
   less (model.md 13.3, 13.7).
2. **Diagnose V5 (lab #51, M4's item 1).** Done, measurement only: impressions by author band split into direct,
   reshared and recommended, on 256 full-size runs. Achieved: a cause for both results (4.3). The extremes come mostly
   from the ranking of in-network posts through hostility's attention pull, recommendations second; the collapse is bots
   crowding human posts out of ranked feeds on emptied platforms. Not achieved: why the ranking prefers bot posts.
3. **New genuine tests of notes and informedness (lab #52, M4's item 2).** Done as a search under acceptance rules fixed
   first. Achieved: a recorded "no candidate passes" and two future options (8.2, item 3). No check was added.
4. **A share propensity for news, source first (lab #53, M4's item 3).** Done as a source search. Achieved: no figure
   for the news share of reshares against original posts exists in Gonzalez-Bailon et al. (2024) or elsewhere found, so
   no proposal went to the owner and the model's share term stays; V10's informedness keeps its explained wrong sign.
5. **Learned intensity under the see-less penalty (lab #54, M4's item 6).** Done, measurement only. Achieved: H8's toxic
   cut is reach, not learned intensity, which sets only the cut's size (3.3); model.md 13.3 and the app restate it.
6. **Fact 3's polarisation bound (lab #55, M4's item 8).** Done, one search. Achieved: Guess et al. (2023)'s interval
   was not found (paywalled); its sibling papers report attitudes in SD units, so the bound of 0.05, a relative
   difference, stays without a stated source.
7. **Seed counts for undecided checks (M4's item 9), dropped.** The review found the draft's counts did not follow the
   rule (V9's from 48-seed numbers, V1's from the effect instead of the per-seed interval's centre), that `validate
   --seeds N` reuses the seen seeds 1 to N, and that a count whose half-width equals the gap decides only about half the
   time; a sound version needs a fresh seed block and power, some 3,000 seeds for V9 and 900 for V1's toxic share at
   M4's values, for verdicts on a band's edge whose substance is already known. The corrected rule is 8.2's item 5.

### 8.2 New recommendations

In order of priority. "Model" changes the dynamics, "tooling" the CLI or measurement, "documentation" model.md or the
exhibits. A change tuned on a V check makes that check in-sample; each item says how to avoid that. Items 4 and 6 carry
forward from M4's list (its items 4 and 7), item 5 replaces its item 9; the others are new.

1. **Ask the V5 model question, with its strength from an independent source (documentation, then model).** What: write
   down whether the in-group appeal of hostility (model.md 7.1), which grows with an author's partisanship and drives
   the ranking's in-network amplification of the most partisan tenth (4.3), is steeper than people's engagement with
   hostile posts by partisanship in the field; look for a source that measures that engagement and is not V5's (Huszar
   et al. 2022) nor another check's; if one exists, fix a rule for the gradient's strength on it before any run. Beside
   it, measure why ranked feeds prefer bot posts on emptied platforms (the bots' boosts in the predicted engagement).
   Why: V5's extremes are the largest robust out-of-sample failure (0% local, 2% plausible), now with a stated cause.
   Expected effect: a mechanism grounded outside V5 and then tested by it. Lab #51's pre-registration binds: a strength
   set from V5's numbers, or chosen with them in view, makes V5's extremes post hoc.
2. **A tie rule for the full-front pick of `max-engagement`, fixed before the next atlas (documentation).** What: before
   the next atlas, extend 13.7's rule so that designs within seed noise of the most engaging one (their paired
   difference's 95% interval covering 0 on the confirmation seeds) count as tied, and fix how a tie is broken (for
   example the lowest harm index among the tied, or keeping the incumbent preset). Why: this round's rule picked front
   design 64 by 0.003 of engagement over v0.3's design 61 and front design 55, within seed noise, and the pick turned an
   exhibit around: Max now has more harm than the engagement ranking, while 61 and 55 have far less (8.1). Expected
   effect: a Max column that does not flip on noise. In sample; no V check is involved, and fixing the rule before the
   atlas keeps the pick from following the result.
3. **New genuine tests of notes and informedness, through the designs the research named (tooling, then
   documentation).** What: build the machinery lab #52 found missing, a placebo arm in which notes are decided but not
   shown and per-post impression counts before and after a note, then pre-register Slaughter et al. (2025)'s
   views-to-reposts drop ratio after a note (13.5% against 46.1%, about 0.29) with a band read in the full text; for
   informedness, an experiment kind matching Bergeron-Boutin et al. (2026)'s source removal once its supplement's scales
   are read; and V1's computed but unread informedness, judged only after its band and rule are fixed. Why: the battery
   has no genuine test of notes or of what people know (4.2), and the passing genuine tests are all about time,
   engagement and exposure. Expected effect: genuine tests of both areas. Pre-registration keeps them out of sample;
   V7's known result must not set the band (lab #52's rule 2).
4. **The size of exposure effects on writing (model; out-of-sample kept).** What: examine which channels between what
   people see and what they write the model lacks (replies drawn by hostile items, a dose that builds over days), with
   any new strength set on in-sample sources, not on V3 or V1. Why: the contagion at Cheng et al.'s strength gives V3's
   own toxicity the field's direction at a hundredth of its size, and V1's toxic share stays undecided and holds in 44%
   of plausible worlds (4.3). Expected effect: a channel whose strength is fixed elsewhere and then tested by V3; V3
   stays out of sample if its numbers are not consulted.
5. **Seed counts for undecided checks, by a corrected rule (tooling).** What: for a check undecided on 16 seeds, fix in
   advance a margin of interest d from the field (for example a fifth of the field effect's size), and run once, on a
   fresh seed block that no run has used, the count that gives 80% power to decide the verdict when the true per-seed
   mean lies d from the nearer bound; report that verdict beside the 16-seed one, or a recorded "within d of the bound",
   with no further runs. Why: the dropped version took its count from the observed gap, which is itself noise: from M4
   to this round V9's interval centre moved from -0.009 to -0.020 and V1's from -0.015 to -0.009, which moves such a
   count from about 2,400 to about 110 seeds for V9 and from about 900 to about 500 for V1's toxic share. Expected
   effect: decided verdicts for V9 and V1's toxic share at a cost fixed in advance. Fixing d, the count and the seeds
   first keeps it a test, and no constant changes.
6. **Separate learning from contagion in fact 2 (tooling and documentation).** What: report fact 2's learning check also
   with the contagion held off in both arms, and find why faster learning gives a smaller learning effect (PRCC of
   `learning_rate` -0.61 and -0.43, 6.4). Why: the contagion carries most of the rise and confounds the learning check,
   whose pass (0.071) does not by itself show learning from likes (3.1); lab #50's stronger contagion raised fact 2's
   plausible share, which is no evidence for learning. A change of the check's design is a declared change to an
   in-sample fact.
7. **Sources for the in-sample bounds the defaults sit on (documentation).** What: record where fact 1's upper bound
   of 0.6 comes from, and keep looking for Guess et al. (2023)'s interval for fact 3's bound of 0.05 (converted from SD
   units if need be), before any rerun. Why: lab #50 left fact 1's default at 0.576, undecided on 16 seeds and failing
   in 32% of jittered worlds, mostly within noise, and fact 3's polarisation check fails in 38% of jittered and 60% of
   plausible worlds; neither bound has a stated source (8.1). Expected effect: bounds whose source is known, so a check
   near its edge can be read. A change of a bound is a declared change to an in-sample fact; no constant is refitted.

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
  upper bound have no stated source (lab #55).
- **Design changes after a result was seen.** Lab #33 moved V5 and fact 3's exposure checks onto the field's design
  after lab #31 had seen them fail, with the rule fixed before any run; their passes are less independent than a
  first-time pass. Lab #41 moved V7 onto the field's notes design after M2 had measured 0.842 without the penalty.
  Lab #48's direction rule for V2's and V10's informedness is a post hoc change: decided with both results known, it
  turned V2's failure into a pass and left V10 failing. V7 and both informedness checks are reported and excluded from
  the genuine tests, which are given both ways (4.2).
- **Calibration on the reported seeds.** Since lab #50 `time_cost` is fitted to fact 6 on seeds 1 to 16, the default
  world's seeds, so fact 6's 16-seed pass is the fit. The other facts and claims on 16 seeds were not tuned on, but they
  share those seeds with the fit.
- **Comparisons across rounds.** This round's differences against M4 mix lab #50's model change with the moved ranges of
  the price, the uptake scale and the contagion (2.6); the worlds' positions and seeds are M4's, but with other
  constants the same seed gives another history, so shifts of a few points lie within the noise of the hold shares.
- **Seeds per world.** Per-world verdicts carry the noise of 2, 4 or 8 seeds, and with independent seeds the rank
  regressions of noisy checks explain little (5.2, 6.5). The failure classes use one robust SE per check: "clear" means
  beyond the typical world's seed noise, and a world with unusually noisy seeds can be called clear.
- **Coverage.** The checking habits, the interruption cost and `base_session_items` are never varied, and the bot
  strategy is held at adaptive across the plausible ranges, though four claims depend on it (6.2). Design and run
  settings (population size, run length, post lifetime) are not varied, and results depend on the run length
  (model.md 16). Lab #49's living-platform condition removes only half of the degenerate worlds (6.3). The documented
  ranges were not rerun, nor the checking habits world at the current constants.
- **The diagnostics.** Labs #51 and #54 made 288 full-size runs on a frozen build of lab #50's model with
  measurement-only metrics, every other daily column checked bit for bit (`exports/analysis-r8/notes.md`). Lab #51's 40
  worlds were drawn from M4's run and stratified on M4's outcome, so they explain the collapse but do not estimate its
  frequency (6.2 does); its `outrage_appeal` 0 counterfactual changes much besides the ranking's pull. Lab #48's reshare
  counts (M4's constants) and lab #47's decomposition at M2's constants were not repeated; lab #31's diagnostics of V2,
  V5 and V6 (`exports/validation-analysis/diag/`) and M2's fact 2 runs without the contagion are cited only as theirs.
  M2's V7 runs (`exports/analysis-r5/v7-*`) were made at M2's constants.
