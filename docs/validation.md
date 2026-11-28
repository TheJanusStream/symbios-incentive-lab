# Validation of the incentive lab model (lab #31, updated after milestone 4)

This document records how well the model of [model.md](model.md) reproduces empirical findings, and how stable and
sensitive its results are under noise on the world assumptions. Lab #31 wrote it on 2026-11-27; milestone 2 (labs #32
to #39, hub #25), milestone 3 (labs #40 to #45, hub #26) and milestone 4 (labs #46 to #49, hub #27) implemented the
recommendations of its section 8 in turn. This update, of 2026-11-28, reports every result again from runs of the
release build after milestone 4 (binary `exports/robustness/bin/incentive-r7`, with its SHA-256 beside it). Milestone 4
changed no model constant: it gave every robustness world seeds of its own (lab #46), took H8's backfire apart
(lab #47), judged V2's and V10's informedness in direction only and measured what reshares carry (lab #48), and fixed a
rule for living platforms (lab #49). Where it helps to judge what changed, milestone 3's value stands beside the new
one, marked "M3" (from `exports/validation-r6/` and `exports/robustness/r6-*`); earlier values are in earlier versions
of this file (git history) and in the history lines of 4.2. Every number names the file it comes from; the files sit
under the gitignored `exports/` folder and the commands of 2.8 regenerate them.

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

The analysis ends in what milestone 4 achieved and new recommendations (section 8), and in the limits of this validation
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
`exports/research-validation/notes.md` and `exports/research-2026-11-26/notes.md`.

### 2.2 Pre-registration

Lab issue #31 fixed the out-of-sample checks and their bands from the literature before any run (its comment of
2026-11-26, 22:30). The bands are relative changes unless the field gives standard deviations. An amendment at 22:35,
also before any V run, moved every check onto the integrity preset (2.3). Milestones 2 and 3 kept every band; milestone
4 changed two, after their results had been seen (below).

Each milestone fixed its in-sample targets before tuning, from sources other than the V checks'
(`exports/research-recs/notes.md`). Milestone 2: the misinformation share under the integrity preset, 2.5% (lab #32),
the note timing (lab #34), the causal relative risk of a hostile post after a fully hostile feed, 1.6 (lab #38), and the
plausible ranges (lab #35). Milestone 3 (lab #40, its comment of 2026-11-27, 20:50, before any tuning run): the toxic
share of impressions under the integrity preset at 3.2%, band 2.2% to 4.2%, the share of Facebook feeds that Guess et
al. (2023) estimated as uncivil, the in-sample study behind fact 3 (Nyhan et al.'s 3.15%, V1's source, was not used).
The mapping was fixed with it: a post whose toxicity exceeds 0.5 counts as uncivil, as a classifier's label would mark
it, one to one, without rescaling (a loose mapping, section 9). The rule changed only the base toxicity of the two
hostile styles (model.md 4.1) and chose the smallest shift that reached the band; it moved Outrage from 0.35 to 0.30.
The refits that followed ran in an order fixed on the issue: the contagion, the doses, the fixed point, then lab #44's
check of `polarisation_rate`. The V checks were not looked at while tuning; the doses were read from their dose lines
alone. Milestone 4 tuned nothing. Its plans were fixed on labs #46 to #49 (comments of 2026-11-28, 09:04) before any of
its runs: the seed blocks (lab #46), the decomposition of H8 (lab #47), the reshare counts (lab #48) and the
living-platform rule (lab #49).

Two checks need a dose, set as manipulation checks, not outcomes. V1's same-group down-ranking penalty is calibrated so
that the treated's same-group impression share falls by a third, as in the field (53.7% to 36.2%), and V3's hiding
threshold so that about 7% of the treated's impressions are hidden. Lab #40 re-set both at the new constants on
lab #31's grids (model.md 13.2's last block): V1's penalty moved from 0.28 to 0.26 (-0.327 on 8 seeds), and V3's
threshold stayed at 0.56 (0.0727). On 16 seeds they give -0.314 (95% interval -0.360 to -0.268) and 0.0689 (0.0641
to 0.0737) under the integrity preset, and -0.333 and 0.197 under the engagement ranking
(`exports/validation-r7/validation.md`, the same as M3's). V4's friction dose does not map onto the field's accuracy
prompt, so V4 judges direction only.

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
checks).

### 2.5 Verdict rules

At the defaults each V check runs on 16 seeds at full size (`N = 2,000`, 365 days; lab #43), the facts and the headline
claims on 8 (lab #40's runs) and, since lab #46, also on 16 as the default world of the robustness runs. The verdict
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
is 0.2218 for polarisation (V1, V10), 0.2350 for affective polarisation (V2), and 0.0240 and 0.0231 for informedness
(V2, V10) (`exports/validation-r7/validation.md`). The raw change is printed beside it.

The direction rule (lab #48, decided 2026-11-28, 09:04, before any rerun and after both results had been seen): V2's and
V10's informedness checks have the band "below 0, open below" on the SD effect, whose sign is the raw change's, and
their labels end "judged in direction"; the SD effect and the raw change stay reported. The reason: no field study gives
a raw change of informedness; the field reports standardised effects on knowledge indices across very different people,
while the model's informedness spreads by only 0.024 at the defaults, so an effect in the model's SDs does not map onto
the field's (4.3). Because the rule was set with both results known, neither check counts as a genuine test any more,
and the scorecard gives the genuine tests both under lab #31's bands and after this change (4.2).

In the robustness runs (2.6) a check holds in a world when its effect on the seed means lies inside its band, and a fact
or claim holds when all its required checks hold. "Sign" is the share of worlds whose effect lies on the default world's
side of its neutral value: 0 for a difference or a relative change, 1 for a ratio and for the ratios and shares that V6,
V7 and V8 read. Under the direction rule V2's informedness holds exactly when it has the default's sign, and V10's
exactly when it does not.

### 2.6 Noise designs, seeds, range rules and failure classes

All three designs vary 54 settings: 51 world assumptions of the catalogue plus the troll share, the bot share and
`bot_strategy`. Held at their defaults (lab #35): the checking habits (`recheck_rate`, `notification_pull`,
`extra_session_share`) and `interruption_cost`, off by the owner's decision (model.md, 6.1 and 13.2), and
`base_session_items`, which sets the time scale like them. Design and run settings never vary.

Seeds come in three tiers: 2 seeds at full size for all three batteries; 4 (`--seeds-noisy 4`) for facts 2 and 5, H5,
V1, V4 and V10, and H7 in the two global designs; and 8 (`--seeds-noisiest 8`, lab #43) for V3, V5 and V9. Since lab #46
sampled world w runs every item on its tier's seeds plus w x 1000 (world 3 on seeds 3001 and 3002, or 3001 to 3008),
paired across the item's variants, so no two worlds share a seed (`SEED_BLOCK` 1000; the test
`every_world_draws_its_own_seeds` checks 241 worlds). Until M3 every world used seeds 1 and 2 (or 1 to 4, 1 to 8), so
one seed set's luck could move all worlds alike (5.3). The default world, world 0, now runs every item and its baseline
on seeds 1 to 16 (`--reference-seeds 16`), so the summaries' "default" column is a many-seed effect; for the V checks it
equals `validate`'s on the same seeds, and on its first 8 seeds it reproduces lab #40's facts. Hold shares, signs,
failure classes and drivers come from the sampled worlds only.

- **Local (stability):** 100 worlds. Each assumption with a nonzero default is multiplied by U(0.75, 1.25) and clamped
  to its catalogue range; `leave_threshold` and `polarisation_backfire` (default 0) and `bot_strategy` keep their
  defaults, so 51 are jittered.
- **Plausible (belief):** 200 worlds on a Latin hypercube over lab #35's plausible ranges: default/1.5 to 1.5 x default
  for the 40 positive scales and the two population shares, default +- 0.15 (clamped to [0, 1]) for the 10 shares and
  weights, -0.05 to 0.05 for `leave_threshold`, and `bot_strategy` held at adaptive. The ranges follow the defaults that
  lab #40's fixed point moved (`time_cost` 0.035, the price 1.99, the uptake scale 0.097, `living_income` 0.025).
- **Global (exploration):** 240 worlds on a Latin hypercube over the revised ranges of model.md section 11, with
  `bot_strategy` drawn uniformly: 39 documented, 5 scaled, 4 default/3 and 2 population ranges by lab #31's rule, and
  three judgement ranges (`leave_threshold` -0.1 to 0.1, `exposure_contagion` 0 to 0.56, `outgroup_like_cut` 0 to 1).
  With the same sample seed as M2 and M3, the 240 assumption sets are theirs; only the seeds each world runs on changed.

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
when every failing required check does. The "seed share" is the squared SE over the variance of the worlds' effects:
with seeds of their own, the part of the worlds' spread that independent seed noise alone would make. With M3's shared
seeds part of that noise was common to all worlds, so M3's seed shares are not strictly comparable (5.2).

### 2.7 Degenerate worlds and living platforms

A world is degenerate when the default design's user share on its last day, averaged over the two seeds of its baseline
(since lab #46 the world's own), lies below 0.05: the platform has emptied, and most effects become ratios of near-zero
quantities. The summaries report hold shares over all worlds and over the non-degenerate ones; the second is an outcome
condition. Lab #49 fixed, before the r7 run, an input condition beside it: the revised-range hold shares over the worlds
whose `habit_gain` lies above the lowest fifth of its revised range (above 0.0225 of 0 to 0.1125), where M3 found half
of the worlds degenerate (6.3). They are called living platforms below and come from `worlds.csv` and `checks.csv`
(`exports/analysis-r7/scripts/living.py`).

### 2.8 Files and commands

| Material | Files |
| --- | --- |
| Validation at the defaults, 16 seeds | `exports/validation-r7/validation.md`, `validation.json`; doses in |
| | `exports/validation-r7.log` |
| Facts, H1 to H8 at the defaults, 8 seeds | `exports/recs3-fixpoint/final/facts/`, `final/headline/` (lab #40) |
| Facts, H1 to H8 at the defaults, 16 seeds | world 0 of `exports/robustness/r7-local/checks.csv` (lab #46) |
| Calibration report (model.md 13.3 to 13.6) | `exports/report-r6/report.md` |
| Local noise, 100 worlds | `exports/robustness/r7-local/` |
| Plausible ranges, 200 worlds | `exports/robustness/r7-plausible/` |
| Revised ranges, 240 worlds | `exports/robustness/r7-global/` |
| H8's components, reshare counts (labs #47, #48) | `exports/analysis-r7/notes.md`, `defaults.txt`, `worlds.txt`, |
| | `mechanism.txt`, `reshares.txt`, `runs/` |
| V9 on 48 seeds (added, 4.3) | `exports/analysis-r7/validate-v9-seeds48/` |
| This update's analysis | `exports/analysis-r7/*.txt`, from `exports/analysis-r7/scripts/` |
| M3's runs and analysis | `exports/validation-r6/`, `exports/robustness/r6-*/`, `exports/analysis-r6/` |

Each robustness folder holds `summary.md`, `summary.json`, `checks.csv` (with the per-seed effects), `worlds.csv` and
`worlds.json`. The analysis scripts in `exports/analysis-r7/scripts/` are `compare.py` (M3 against this round, every
check, with drivers), `tables.py` (compact tables), `classes.py` (robust against pooled classes), `world0.py` (the
default world against many seeds, and the medians of M3 and M4), `world0_intervals.py` (the facts and claims on 16
seeds), `degenerate.py` (degenerate worlds and bot strategies), `v5_bots.py` (effects by bot strategy), `top3.py`
(drivers) and `living.py` (lab #49); run them from the repository root with `python3 -I`, each writing the `.txt` of its
name. Labs #47's and #48's scripts are listed in `notes.md`. Every CLI run went through `taskset -c 0-7 nice -n 19
ionice -c 3` (`exports/robustness/r7-chain.sh` for the first four, with `BIN` the binary named above):

```text
$BIN validate --seeds 16 --out exports/validation-r7
$BIN robustness --mode local --worlds 100 --seeds 2 --seeds-noisy 4 --seeds-noisiest 8 --reference-seeds 16 \
  --sample-seed 1 --battery all --out exports/robustness/r7-local
$BIN robustness --mode global --ranges plausible --worlds 200 --seeds 2 --seeds-noisy 4 --seeds-noisiest 8 \
  --reference-seeds 16 --sample-seed 1 --battery all --out exports/robustness/r7-plausible
$BIN robustness --mode global --ranges revised --worlds 240 --seeds 2 --seeds-noisy 4 --seeds-noisiest 8 \
  --reference-seeds 16 --sample-seed 1 --battery all --out exports/robustness/r7-global
$BIN validate --seeds 48 --check V9 --out exports/analysis-r7/validate-v9-seeds48
```

The last run was added by this update, a diagnostic that does not replace V9's 16-seed verdict. The 8-seed facts and
headline claims are lab #40's runs (`incentive facts --seeds 8`; `incentive robustness --battery headline --worlds 0
--seeds 8`), and the report is `incentive report --seeds 1..8` (model.md 13.3). M3's commands are in its version of this
section (git history).

## 3. In-sample fit

### 3.1 Stylized facts

The facts at the fixed point after lab #40 (model.md 13.4): lab #40's 8 paired seeds
(`exports/recs3-fixpoint/final/facts/`), and beside them the same checks on seeds 1 to 16, the default world of this
round's robustness runs (`exports/analysis-r7/world0_intervals.txt`). No constant changed, so the 8-seed values are M3's
and the 16-seed column is the new measurement. Every interval passes but those marked U, undecided.

| Fact | Check | Band | 8 seeds (95% interval) | 16 seeds (95% interval) |
| --- | --- | --- | --- | --- |
| 1 | Outrage impressions, ER minus chronological | 0.15 to 0.6 | 0.540 (0.489 to 0.591) | 0.547 (0.517 to 0.577) |
| 1 | Reflective value per impression, chrono minus ER | 0.05 to 0.4 | 0.222 (0.191 to 0.253) | 0.228 (0.209 to 0.247) |
| 2 | Rise of the Outrage share of posts under ER | 0.01 to 0.15 | 0.091 (0.072 to 0.110) | 0.094 (0.083 to 0.106) |
| 2 | That rise minus the rise without learning | 0.01 to 0.15 | 0.051 (0.035 to 0.067) | 0.057 (0.047 to 0.067) |
| 3 | Time spent, chronological over ER | 0.4 to 0.9 | 0.598 (0.581 to 0.617) | 0.594 (0.584 to 0.604) |
| 3 | Polarisation difference at day 90 | below 0.05 | 0.044 (-0.051 to -0.037), U | 0.044 (-0.048 to -0.040) |
| 3 | Toxic share, switch, chrono over integrity | 0.5 to 0.9 | 0.685 (0.548 to 0.897) | 0.700 (0.643 to 0.802) |
| 3 | Misinformation share, switch, same | 1.05 to 3 | 1.797 (1.682 to 1.920) | 1.799 (1.735 to 1.867) |
| 4 | Largest cascades, depth cap 1 over none | 0.3 to 0.85 | 0.754 (0.715 to 0.797) | 0.771 (0.747 to 0.799) |
| 5 | Vulnerable who left, trolls 0.12 minus 0.03 | 0.03 to 0.3 | 0.094 (0.075 to 0.113) | 0.096 (0.080 to 0.112) |
| 6 | Break group's wellbeing, SDs | 0.02 to 0.25 | 0.059 (0.016 to 0.103), U | 0.047 (0.019 to 0.075), U |
| 7 | Time a day, off minus placebo, SDs | -0.4 to 0.1 | -0.162 (-0.179 to -0.146) | -0.168 (-0.177 to -0.158) |
| 7 | Sessions a day, off minus placebo, SDs | -0.4 to 0.1 | -0.319 (-0.345 to -0.292) | -0.325 (-0.337 to -0.313) |
| 7 | Wellbeing, off minus placebo, SDs | -0.15 to 0.15 | -0.002 (-0.005 to 0.001) | -0.002 (-0.004 to -0.001) |

All 14 required checks hold on the seed means. On 8 seeds 12 pass on their intervals and 2 are undecided; on 16 seeds 13
pass and only fact 6 is undecided. Fact 3's polarisation check, 0.006 from its bound, has an interval inside it on 16
seeds (0.040 to 0.048 in absolute value; the per-seed relative differences are all negative). Lab #40's milder Outrage
posts are removed and demoted less, so feeds hold more Outrage: fact 1's difference grew to 0.540 (0.547 on 16
seeds), 0.05 below its upper bound, and polarisation under the engagement ranking grows faster (lab #44; model.md 13.2's
last block). Fact 3's toxic switch check scatters across seeds (0.685 ± 0.209), since the toxic shares it divides are
small. Fact 6 and fact 7's use checks were tuned on (`time_cost` and the opening chance's notification factor), so
passing them shows the calibration; fact 6 is undecided by construction, its effect fixed at about 0.06 with a paired
spread of about 0.05.

Fact 2 is carried mostly by the exposure contagion of lab #38, not by learning from likes. M2 measured it
(`exports/brady-check/`, 8 seeds; model.md 13.4): with the contagion off the rise was 0.019 and the learning
check 0.015, against 0.062 and 0.023 with it. That check was not rerun after lab #40. The contagion raises the Outrage
share in both arms of the learning check, which confounds it (model.md 15), so the learning check's pass does not by
itself show learning from likes (recommendation 7 of 8.2).

### 3.2 Calibration targets and the held-out target

At the fixed point after lab #40 (model.md 13.2, its last block; `exports/recs3-fixpoint/`, 8 seeds, default design
unless named). No constant changed in milestone 4, so these are M3's values; M2's are in git history.

| Target | Now | Band | Verdict |
| --- | --- | --- | --- |
| Toxic share, integrity (lab #40) | 0.0433 (0.0322 to 0.0544) | 0.022 to 0.042 | above on mean |
| User share after 365 days | 0.511 (0.476 to 0.546; lowest seed 0.456) | 0.4 to 0.9 | holds |
| Toxic impression share | 0.131 (0.094 to 0.169) | 0.03 to 0.2 | holds |
| Outrage share of posts | rises by 0.091 (0.072 to 0.110), ends at 0.395 | rises, below 0.5 | holds |
| Harm cut at a moderate engagement cost | Q&B: harm -83%, engagement -24% | judgement | holds |
| Causal relative risk of hostile posts (lab #38) | 1.591 at 0.28 | 1.4 to 1.8 | fitted |
| Held-out regretted share | 0.0076 (0.0067 to 0.0086) | 0.20 to 0.42 | fails |

The toxic share under the integrity preset misses its target narrowly. Lab #40's rule chose Outrage 0.30
at 0.0418, 0.0002 inside the band's top; the refits that followed, which act on everything a person sees, moved it
to 0.0433, 0.0013 above it, with 3.2% inside the interval and one seed of eight (0.074) carrying most of the excess. The
pre-registered order does not repeat the profile's grid after the refits, so nothing was retuned; a supplementary run at
Outrage 0.29 gave 0.0427, also above, since the seeds' spread is wider than the band's last hundredth (model.md 13.2
and 16). Lab #47's runs of the integrity preset on the same 8 seeds reproduce the figure; the 16-seed measurement that
recommendation 5 of 8.2 asks for was not made. Two targets named for the default design, sessions per daily active (T3)
and the notification share of sessions (T1), are missed by the owner's decision and hold only in the checking habits
world, which was not rerun at these constants.

The held-out regretted share still fails on both its interval and its mean, two orders of magnitude below its band: with
one session a day the model has almost no compulsive use (model.md 13.4).

### 3.3 Headline claims

All 13 checks of H1 to H8 hold at the defaults on 8 seeds (`exports/recs3-fixpoint/final/headline/`; the report rows of
model.md 13.3 named) and pass on 16 (world 0 of the r7 runs). Effects follow the ratio convention; the intervals are of
the per-seed effects.

| Claim | Check | Band | 8 seeds (95% interval) | 16 seeds (95% interval) |
| --- | --- | --- | --- | --- |
| H1 | Harm index, Q&B against ER, rel. (row 20) | -1 to -0.5 | -0.827 (-0.855 to -0.788) | -0.821 (-0.836 to -0.797) |
| H1 | Engagement index, Q&B against ER, rel. | -0.33 to 0.33 | -0.237 (-0.256 to -0.217) | -0.235 (-0.244 to -0.224) |
| H2 | Survey satisfaction, ER minus Q&B | above 0 | +0.013 (+0.008 to +0.017) | +0.011 (+0.008 to +0.014) |
| H2 | Wellbeing of ever-users, ER minus Q&B | below 0 | -0.092 (-0.103 to -0.081) | -0.092 (-0.098 to -0.086) |
| H3 | Toxic impressions, threshold 0.3 / default (row 9) | 0 to 0.5 | 0.069 (0.045 to 0.104) | 0.071 (0.059 to 0.090) |
| H3 | False-positive actions, same | above 3 | 12.9 (12.5 to 13.4) | 12.9 (12.7 to 13.2) |
| H4 | Harm index, trap solution minus ER (row 1) | below 0 | -0.164 (-0.205 to -0.122) | -0.167 (-0.189 to -0.145) |
| H4 | Engagement index, trap solution over ER | above 0.9 | 1.119 (1.086 to 1.153) | 1.122 (1.104 to 1.142) |
| H5 | Engagement index, intensity 1 over 0.6 (row 31) | above 1 | 1.253 (1.239 to 1.268) | 1.262 (1.251 to 1.274) |
| H5 | Wellbeing of users, intensity 1 minus 0.6 | below 0.01 | -0.006 (-0.012 to -0.0003) | -0.009 (-0.014 to -0.004) |
| H6 | Engagement, last 95 days, ER over Q&B (row 13) | above 1 | 1.306 (1.272 to 1.339) | 1.301 (1.283 to 1.319) |
| H7 | Harassment per 1,000, trust 1 minus 0 (row 26) | below 0 | -2.45 (-3.19 to -1.72) | -2.62 (-3.10 to -2.15) |
| H8 | Harm index, `w_see_less` 5 minus 0 (row 6) | above 0 | +0.075 (+0.018 to +0.132) | +0.081 (+0.048 to +0.114) |

The narrowest margin is H8's: +0.081 on 16 seeds, one seed of 16 below 0, against M2's +0.197. Lab #47 took the drop
apart (`exports/analysis-r7/notes.md`, `defaults.txt`, 8 seeds, both binaries): each of the harm index's five capped
components of model.md 9.3 contributes its paired difference over 5. Now against M2: toxic share -0.081 (-0.113 to
-0.050) against +0.008; harassment +0.078 against +0.080; misinformation +0.027 against +0.027; polarisation +0.050
against +0.065; wrongful sanctions +0.002 against +0.018. The brigading backfire is M2's: the brigaded marks sink
people's popular posts, the feeds fill with Outrage, Clickbait and bots' posts, 0.22 of society leave, and harassment,
misinformation and polarisation add +0.154 to the index (M2 +0.172). The toxic component carries 73% of the drop (-0.089
of -0.122). At M2 the penalty did not lower the toxic share (0.209 to 0.217), and both arms sat on the component's cap
of 0.2 on half the days or more, so the toxic term counted nothing. Now it cuts the toxic share from 0.131 to 0.047
(people's toxic impressions from 0.119 to 0.002, bots' rise from 0.012 to 0.045), below the cap, so the cut counts in
full. It is not the Trolls (without them the cut is the same, 0.127 to 0.046); with `intensity_rate` 0 the engagement
ranking's toxic share falls from 0.190 to 0.036 (seeds 1 and 2), so at Outrage 0.30 most toxic posts need intensity that
authors learned from rewarded hostile posts, the reward the penalty takes from marked posts (an inference; no run
measured intensity). Model.md 13.3 and the app state the claim from this result. Section 6 shows how H8 hinges on the
assumptions. H1's engagement cost, 24%, lies inside its band; H2's survey difference has an interval starting at +0.008.

In sample the model fits what it was tuned on: every required fact holds on the seed means, every headline claim holds
at the defaults on 8 and 16 seeds, and every target named for the default design holds except T1 and T3, by decision.
The toxic share under the integrity preset lies 0.0013 above its band. The one prediction it was not tuned on, the
regretted share, still lies a factor of about 26 below its band.

## 4. Out-of-sample accuracy

### 4.1 The checks at the defaults

Integrity preset, 16 paired seeds, full size (`exports/validation-r7/validation.md` and `.json`); "rel." marks a
relative change, "U" undecided. Every effect, interval and dose is identical to M3's: no constant changed, the seeds are
the same, and lab #48's measurement-only counts left every daily column as it was (checked bit for bit on seeds 1 and 2,
`exports/recs4-tooling/bitcheck-*`). What changed is the rule for the two informedness checks; the M3 column gives M3's
verdict.

| Id | Check | Model (95% interval) | Band | Verdict | M3 |
| --- | --- | --- | --- | --- | --- |
| V1 | Polarisation, SDs | -0.064 (-0.075 to -0.053) | -0.12 to 0.12 | pass | pass |
| V1 | Toxic share, rel. | -0.016 (-0.043 to 0.013) | -0.35 to -0.02 | U | U |
| V1 | Time per day, rel. | -0.060 (-0.066 to -0.053) | -0.10 to 0.05 | pass | pass |
| V1 | Misinformation share, rel. | -0.132 (-0.151 to -0.113) | -0.5 to 0 | pass | pass |
| V2 | Affective polarisation, SDs | -0.054 (-0.061 to -0.048) | -0.14 to 0.02 | pass | pass |
| V2 | Informedness, SDs, sign only | -0.531 (-0.570 to -0.491) | below 0 (was -0.3 to -0.05) | pass (post hoc) | FAIL |
| V2 | Later use, rel. | -0.215 (-0.227 to -0.201) | -0.35 to -0.08 | pass | pass |
| V3 | Time per day, rel. | -0.0085 (-0.0130 to -0.0038) | -0.25 to -0.02 | FAIL | FAIL |
| V3 | Engagement per day, rel. | -0.020 (-0.025 to -0.014) | -0.30 to 0 | pass | pass |
| V3 | Own posts' toxicity, rel. (limit) | -0.002 (-0.007 to 0.003) | -0.45 to -0.10 | FAIL (limit) | FAIL |
| V4 | Truth of shares, rel. | +0.010 (0.005 to 0.016) | 0 to 0.25 | pass | pass |
| V5 | Partisan half's reach, ranked over chrono | 1.342 (1.275 to 1.433) | 1 to 5 | pass | pass |
| V5 | Extremes' amplification over the middle's | 1.852 (1.646 to 2.222) | below 1.1 | FAIL | FAIL |
| V6 | Out-group impressions over candidates | 0.943 (0.912 to 0.974) | 0.85 to 1 | pass | pass |
| V6 | Out-group likes over impressions | 0.605 (0.585 to 0.625) | 0.75 to 0.97 | FAIL | FAIL |
| V7 | Shares before the note | 0.812 (0.792 to 0.833) | 0.70 to 0.95 | pass (post hoc) | pass (post hoc) |
| V8 | Shares per impression, Outrage over others | 2.716 (2.650 to 2.782) | 1.3 to 3 | pass | pass |
| V9 | Elasticity of time to ad load | -0.009 (-0.022 to 0.004) | -0.15 to -0.01 | U | U |
| V10 | Misinformation share, rel. | -0.080 (-0.104 to -0.054) | -0.8 to -0.05 | pass | pass |
| V10 | Engagement per day, rel. | -0.035 (-0.046 to -0.023) | -0.5 to -0.01 | pass | pass |
| V10 | Polarisation, SDs | -0.030 (-0.037 to -0.024) | -0.1 to 0.1 | pass | pass |
| V10 | Informedness, SDs, sign only | +0.067 (0.040 to 0.093) | below 0 (was -0.5 to 0) | FAIL (post hoc) | FAIL |

The field values, the engagement ranking's effect with the verdict its interval would get (not judged; 16 seeds), and
the kind of test (4.2), in the same order; the sources are in `exports/validation-r7/validation.md`.

| Id | Check | Field | Engagement ranking | Kind |
| --- | --- | --- | --- | --- |
| V1 | Polarisation | null, within 0.12 SD | -0.077, pass | calibration |
| V1 | Toxic share | -11% | -0.044, undecided | test |
| V1 | Time per day | -0.02 SD, null | -0.100, undecided | test |
| V1 | Misinformation share | -28% | -0.064, pass | test |
| V2 | Affective polarisation | -0.06 SD, -0.031 SD | -0.090, pass | calibration |
| V2 | Informedness | -0.19 SD, -0.098 SD | -0.220, pass | post hoc (was test) |
| V2 | Later use | -23%, -15% | -0.261, pass | test |
| V3 | Time per day | -10% | -0.027, pass | test |
| V3 | Engagement per day | -0.056 SD | -0.050, pass | test |
| V3 | Own posts' toxicity | -30% | -0.024, fail | test (limit) |
| V4 | Truth of shares | +2.1% to +9% | +0.008, pass | assumed |
| V5 | Partisan half's reach | above 1 | 1.432, pass | test |
| V5 | Extremes' amplification | about 1 | 1.723, fail | test |
| V6 | Out-group impressions | 0.92 to 0.95 | 0.796, fail | test |
| V6 | Out-group likes | 0.83 to 0.94 | 0.443, fail | assumed |
| V7 | Shares before the note | about 0.85 | 0.894, pass | post hoc (was test) |
| V8 | Outrage shares | 1.35 to 2.8 | 2.424, pass | assumed |
| V9 | Ad load elasticity | -0.02 to -0.07 | -0.033, pass | assumed |
| V10 | Misinformation share | down | -0.084, pass | test |
| V10 | Engagement per day | down | -0.021, pass | test |
| V10 | Polarisation | null | -0.026, pass | calibration |
| V10 | Informedness | down | +0.084, fail | post hoc (was test) |

Of the 21 required checks 15 pass, 2 are undecided and 4 fail on their intervals under the direction rule; under
lab #31's bands the count is M3's, 14, 2 and 5. The one verdict that moved is V2's informedness, which has the field's
sign and passes once its size in the model's SDs is no longer judged; V10's informedness fails under both rules. 15
checks hold on the seed means (14 under lab #31's bands): both undecided checks lie just outside their bands on the mean
(V1's toxic share at -1.6% against -2%, V9 at -0.009 against -0.01). V9 on 48 seeds, a diagnostic added by this update,
reads -0.016 (-0.024 to -0.008), inside the band on its mean and still undecided (4.3). The known limit, V3's own
toxicity, still fails.

### 4.2 Scorecard

**Directions against magnitudes.** 17 required checks have a field direction; the other 4 are nulls or an upper bound
(V1 polarisation and time, V10 polarisation, V5's extremes). Judged on the 95% intervals:

| | Checks | Direction right | Direction wrong | Not established | Magnitude in band | M3 |
| --- | --- | --- | --- | --- | --- | --- |
| Directional | 17 | 14 | 1 (V10 inform.) | 2 (V1 toxic, V9) | 11; 12 under the direction rule | 14, 1, 2, 11 |
| Nulls and bound | 4 | - | - | - | 3 (V5 extremes fails) | 3 |

The direction is right for 14 of 17, as at M3; the magnitude for 11 of 17 under lab #31's bands, and for 12 under the
direction rule, which counts V2's informedness as in band because its size is no longer judged. Without the three post
hoc checks (V7 and the two informedness checks) the counts are 12 of 14 and 10 of 14. Where the direction is right but
the check fails, the model's effect is too small (V3 time, -0.85% against -10%) or too large (V6 likes, 0.61
against 0.83 to 0.94; and V2's informedness in SDs, -0.53 against -0.19, no longer judged). History: M3 had 14 passes, 2
undecided and 5 fails, the direction right for 14 of 17, the magnitude for 11, and 8 of 13 genuine tests passing; M2 12,
3 and 6, with 12, 9 and 7 of 13; lab #31 11, 5 and 5, with 11, 8 and 5 of 14.

**Mechanism by assumption against genuine tests.** "Kind" in 4.1 sorts the checks by what a pass can show:

- *Calibration-implied* (3: the polarisation nulls of V1, V2 and V10). `polarisation_rate` was cut so that fact 3's
  polarisation barely moves in three months (model.md 13.1, 13.4). All 3 pass.
- *Direction assumed* (4: V4, V6 likes, V8, V9). The direction is written into an equation (share friction scales
  impulsive shares, out-group likes are cut by `1 - outgroup_like_cut * outrage`, hostility raises shares, ads lower
  reflective utility). 2 pass, V6's likes fail and V9 is undecided.
- *Genuine tests*: the effect emerges from interactions no parameter was set for. Under lab #31's bands, the 13 of M3: 8
  pass (V1 time and misinformation, V2 later use, V3 engagement, V5 half, V6 ranking, V10 misinformation and
  engagement), 1 is undecided (V1 toxic) and 4 fail (V2 and V10 informedness, V3 time, V5 extremes), as at M3. After
  lab #48, without the two informedness checks, 11: 8 pass, 1 undecided (V1 toxic), 2 fail (V3 time, V5 extremes).
- *Post hoc* (3: V7, V2 informedness, V10 informedness). Each rule was chosen with its result known: V7's notes design
  after M2 had measured what it gives, the direction rule after both informedness results. V7 and V2's informedness
  pass, V10's fails. They are reported and not counted.

5 of the 7 calibration-implied or assumed checks pass, and 8 of the genuine tests: 8 of 13 under lab #31's bands, 8 of
11 after lab #48. The rise from 62% to 73% comes only from two failures leaving the count; no genuine test passed that
failed before. The genuine tests that pass are about time and engagement and the exposure shifts of feed experiments
(V5's half, V6's ranking ratio, V1's and V10's misinformation); none about what people write, how they like across
groups or what they know.

### 4.3 Findings

**Informedness: a break lowers it (V2) and removing reshares raises it (V10); both are now judged in direction only.**
The break lowers users' informedness, as in the field: raw -0.0127 (sd 0.0019 across seeds), 2% of its level. Divided by
the treated's spread at the start, 0.0240, the change reads -0.531 SD against the field's -0.19 and -0.098 SD; at
lab #31's spread of about 0.08 the same raw change would read about -0.16 SD, inside the old band. The field's SDs are
of a knowledge index across very different people, the model's of a narrow latent quantity, and no study reports a raw
change; so lab #48 judges both checks on their sign alone (2.5). It set the rule after both results were known, so
neither counts as a genuine test. Under it V2's informedness passes; removing reshares still raises informedness, raw
+0.0016 (sd 0.0012), +0.067 SD, against the field's decrease, so V10's fails, while the treated's misinformation share
falls by 8.0% (a pass). Across worlds V2's sign is the field's in 100% of local, 96% of plausible and 56% of the
non-degenerate revised worlds; across the revised ranges with adaptive bots its median is positive (+0.45 SD, against
-0.21 and -0.20 with the other strategies; `exports/analysis-r7/v5_bots.txt`). V10's sign is the wrong one in 96% of
local and 90% of plausible worlds. Under the engagement ranking V2's informedness is -0.220 SD and V10's +0.084.

What reshares carry (lab #48, measurement only; `exports/analysis-r7/notes.md` section 4, 8 seeds, counts pooled over
the summary window) explains V10's sign. Under the integrity preset reshares are 0.194 of impressions; 16.0% of reshare
impressions are Informative against 25.1% of the others (difference -0.090, -0.114 to -0.067), and 3.30% are false
against 2.18% (+0.011, +0.008 to +0.014); under the engagement ranking 1.75% against 4.68% Informative. At the belief
terms of model.md 7.2, 1,000 reshare impressions add about +0.019 to informedness and 1,000 others +0.035; of the
difference, -0.014 is the Informative gap and -0.002 the misinformation gap. Removing reshares replaces about a fifth of
the treated's impressions with items that carry more Informative posts and fewer false ones, so both terms raise
informedness whatever their strengths. V10 would take the field's sign only if reshares carried an Informative share
above about 0.26 under the integrity preset (now 0.16), more news than what replaces them. The account assumes the
replacing items look like the other impressions and ignores the 3.5% fewer impressions. The cause in the model: the
share chance (model.md 7.1) rests on arousal and in-group hostility through its impulsive term, and Informative posts
(arousal 0.25) share only through the reflective quality term, as Entertaining posts do. In the field reshares carried
political news. A fix needs a new strength, a share propensity for Informative or news posts, set on the news share of
reshared items against original posts from an in-sample source. None is known yet: the in-sample notes give political
content as 13.5% of feed items without splitting reshares (research-recs A1), and the full text of Gonzalez-Bailon et
al. (2024, A6) is the place to look; V10's own source stays out of bounds (recommendation 3 of 8.2).

**Hiding flagged posts barely moves time, and the treated's own toxicity hardly responds (V3).** Time falls by 0.85%
against the field's 10% (fail), at a dose of 0.0689 of the treated's impressions hidden. Per unit of dose the response
is -0.12 under the integrity preset and -0.14 under the engagement ranking, whose dose is 2.9 times larger (0.197) and
whose time effect passes (-2.7%). The failure is clear: the size is too small in every local and plausible world (0%
hold), 94 of 100 local and 192 of 199 plausible failures lie beyond seed noise, and the sign holds in 100%; the 5% to
95% range of local effects is -1.4% to -0.5%. With seeds of their own the local worlds' spread in V3's time is all seed
noise (seed share 1.08). The treated's own toxicity, the known limit, falls by 0.20% (-0.69% to +0.25%) against the
field's -30%, and by 2.4% under the engagement ranking at its larger dose; it takes the field's direction in 95% of
local and plausible worlds, more strongly where the exposure contagion is stronger (PRCC -0.51 across the revised
ranges, M3 -0.38). Hiding 7% of impressions changes the hostile share of a feed by a few points at most, which at the
contagion's in-sample strength moves the chance of a hostile post by a few percent at most. A field effect of -30%
implies channels the model lacks, such as replies drawn by what one sees; no run here separates them.

**Fewer like-minded posts barely move the toxic share (V1).** -1.6% (-4.3% to +1.3%) against the field's -11%, undecided
as at M3; the engagement ranking gives -4.4%, also undecided. V1 holds in 54% of local worlds, as at M3, and in 37% of
plausible ones (M3 48%), with the default's sign in 72% and 55%. M3 explained the local share by the shared seeds, on
which the default read -7.5%; with seeds of their own the local median is -2.5%, just past the band's edge of -2%, and
seed noise (seed share 0.54, 35 of 46 failures within noise) scatters the worlds to both sides. Across the plausible
ranges the median is -0.4%: the size the field found does not survive the belief ranges.

**The most partisan authors are still amplified more than the middle (V5).** On the holdback design the more partisan
half's amplification, ranked over chronological, is 1.342 (pass), and the most partisan tenth's over the middle fifth's
is 1.852 (1.646 to 2.222), against the field's no extra amplification. Without the impressions of posts removed or
demoted by the end of their life they are 1.364 and 1.927; the treated's impressions of all posts are 1.085 times as
many on the ranked feed. The failure is robust and mostly clear: 0% of local worlds hold (87 of 100 failures clear), 4%
of plausible ones, and the ratio lies above 1 in every plausible world. Lab #31 traced most of the extra amplification
to trending recommendations, which the chronological arm lacks; that diagnosis was not repeated. Across the revised
ranges the partisan half's ratio still collapses with adaptive bots: it lies below 0.5 in 39 of the 67 non-degenerate
worlds with adaptive farms (median 0.07; M3 38 of 67), more so where bots are many (Spearman with `bot_share` -0.54
among them), and never with the other strategies (medians 1.52 and 1.48; `exports/analysis-r7/v5_bots.txt`). These runs
do not explain it.

**People like out-group posts too rarely (V6); the ranking trims out-group exposure as in the field.** The out-group
share of in-network likes is 0.605 of its share of impressions, against 0.83 to 0.94 for clicks in Bakshy et al. It fell
with lab #40, which leaves more Outrage in feeds; the in-group appeal of hostility is the largest gap in lab #36's
decomposition of `P_like`. The global runs agree: `outrage_appeal` has PRCC -0.86 across the plausible and -0.85 across
the revised ranges, `outgroup_like_cut` -0.55 across the revised ranges. The failure is robust: 99 of 100 local worlds
fail the item, 87 of them clearly, and the likes check holds in 4% of local and 12% of plausible worlds. The ranking
ratio, 0.943 (0.912 to 0.974), passes; it holds in 80% of local and 66% of plausible worlds.

**Under the field's notes design most shares come before the note (V7), but that design was chosen after the result.**
M2 traced V7's 1.000 to the integrity preset's `noted_penalty` of 1.0, which drops a noted post below everything a
viewer reads, and measured 0.842 without it (`exports/analysis-r5/v7-*`). Lab #41 then decided, from documentation of
the field platform rather than from those numbers, that V7 is judged under the field's notes design: the integrity
preset with community notes on and `noted_penalty` 0. X does not demote noted posts: the University of Washington's
press release on Slaughter et al. (2025), of 2025-09-18, quotes Saveski: "From the public release of the algorithm, we
know that X does not explicitly deemphasize posts with notes attached, but that could change in the future." Meta, by
contrast, has demoted posts its fact-checkers rate false (read through search summaries only), so the integrity preset's
penalty stands for a fact-check demotion, a design choice (model.md 14.1). Under that design V7 is 0.812 (0.792
to 0.833), pooled over some 34 noted posts per seed, inside the band of 0.70 to 0.95; the old mean of daily shares
gives 0.845 and the engagement ranking 0.894. It holds in 100% of local and plausible worlds and 80% of the
non-degenerate revised ones (M3 99%, 96%, 72%), more outrage appeal giving more shares after notes (PRCC -0.73
plausible, -0.51 revised). Its gain over M3 is the seed blocks': on the shared seeds 1 and 2 the default read 0.757, now
the local median is 0.824.

**V9 is still undecided, and 16 seeds read it at the low end.** The ad-load elasticity is -0.009 (-0.022 to +0.004) on
16 seeds, its mean just outside the band. Its raw change is 64 time units with an SD of 177 across seeds: the model's
response to ad load is small and noisy. The local worlds, each on 8 seeds of its own, have a median of -0.022, 2.1
standard errors of the 16-seed mean beyond it, so this update ran V9 once on seeds 1 to 48: -0.016 (-0.024 to -0.008),
inside the band on its mean, still undecided, with the engagement ranking at -0.028. The verdict stays on the 16 seeds
that lab #43 fixed (recommendation 9 of 8.2). V9 holds in 83% of local worlds (M3 89%), all 17 failures within noise,
with the sign kept in 95%; across the plausible ranges in 68%, 63 of 64 failures within noise.

**What passes.** Fewer like-minded posts cut misinformation exposure (-13%) and time (-6.0%) within the field's bands;
after a break, use stays lower (-22% against -23% and -15%) and informedness falls (in direction, post hoc); removing
reshares cuts misinformation exposure (-8.0%) and engagement (-3.5%); ranking amplifies the more partisan half (1.34)
and trims out-group exposure a little (0.94); friction raises the truth of shares (+1.0%); Outrage is shared 2.7 times
as often per impression as the non-hostile styles. These are the model's time, engagement and exposure mechanics and its
built-in directions.

### 4.4 The engagement ranking as the feed

Judged on the engagement ranking instead, the battery gives 15 passes, 2 undecided and 4 fails under either rule, the
count the integrity preset now gives under the direction rule (14, 2 and 5 under lab #31's bands;
`exports/validation-r7/validation.md`). It does better on V3's time (-2.7%, pass) and V9 (-0.033, pass), and worse on
V1's time (-10.0%, undecided), V6's ranking ratio (0.796, below the band) and V6's likes (0.44); V5's extremes fail
under both (1.72), and V2's informedness passes under both (-0.220 SD, which also lay inside lab #31's band). Two of its
gains are not like for like: V3's dose is 2.9 times larger (per unit of dose -0.14 against -0.12), and V2's informedness
divides by an SD that the output does not print for this column. The checks where the integrity preset fits better (V1's
time, V6) are the ones about how a ranked feed with integrity measures differs from one without.

## 5. Stability (local)

### 5.1 Hold shares

100 worlds, every assumption jittered about +-25%, each world on seeds of its own, no degenerate world
(`exports/robustness/r7-local/summary.md`; M3 from `r6-local`, on shared seeds). "Sign" is given for the check named.

| Item | Holds | M3 | Sign (check) | M3 sign |
| --- | --- | --- | --- | --- |
| Fact 1 amplification | 79% | 63% | 100% (both) | 100% |
| Fact 2 outrage learning | 97% | 97% | 100%, 100% (rise, learning) | 100%, 100% |
| Fact 3 chronological feed | 66% | 50% | 100% (all) | 99% to 100% |
| Fact 4 forwarding limits | 100% | 100% | 100% | 100% |
| Fact 5 harassment exit | 99% | 99% | 100% | 100% |
| Fact 6 deactivation | 45% | 44% | 60% | 70% |
| Fact 7 notifications off | 99% | 99% | 73% (wellbeing) | 68% |
| H1 calmer feed | 79% | 80% | 93% (engagement) | 94% |
| H2 survey misranks | 77% | 73% | 77% (survey) | 73% |
| H3 strict classifier | 100% | 100% | 100% | 100% |
| H4 trap solution | 100% | 100% | 99% (engagement) | 99% |
| H5 notifications | 99% | 97% | 84% (wellbeing) | 81% |
| H6 lead lasts | 93% | 93% | 93% | 93% |
| H7 report trust | 100% | 100% | 100% | 100% |
| H8 see-less backfire | 82% | 75% | 82% | 75% |
| V1 | 54% | 54% | 72% (toxic) | 77% |
| V2 | 98% | 16% | 100% (informedness, negative) | 100% |
| V3 | 0% | 0% | 100% (time) | 100% |
| V4 | 98% | 99% | 98% | 99% |
| V5 | 0% | 0% | 100% (extremes) | 100% |
| V6 | 1% | 1% | 83% (ranking), 100% (likes) | 90%, 100% |
| V7 | 100% | 99% | 100% (below 1) | 100% |
| V8 | 94% | 92% | 100% | 100% |
| V9 | 83% | 89% | 95% | 97% |
| V10 | 3% | 2% | 96% (informedness, positive) | 98% |

What the seed blocks changed (lab #46; `exports/analysis-r7/world0.txt`). M3's 8.2 expected the shares of fact 1, H8, V1
and V9 to move, since on the shared seeds the default world read fact 1 at 0.596 (0.540 on 8 seeds), H8 at +0.033
(+0.075), V1's toxic share at -7.5% (-1.6% on 16 seeds) and V9 at -0.015 (-0.009). Fact 1 rose from 63% to 79% and H8
from 75% to 82%, V9 fell from 89% to 83%, and V1 stayed at 54%. The local medians now lie near the default's many-seed
effects: fact 1 0.518 (M3 0.580; the default 0.547 on 16 seeds), H8 +0.067 (+0.039; +0.081), V7 0.824 (0.760; 0.812).
V1's and V9's lie beyond the default's 16-seed mean (-2.5% against -1.6%, -0.022 against -0.009), by about 0.7 and 2.1
of its standard errors, which reads V9's default as noisy rather than the worlds as biased (4.3). Fact 3 rose from 50%
to 66% through its polarisation check (55% to 68%), which the shared seeds put at 0.0505, past its bound, and 16 seeds
put at 0.044. V2's rise is the direction rule's, not the seeds'.

Still below 80%: fact 6 (45%), on a knife edge (5.4); fact 3 (66%), its polarisation check failing in 32% of worlds, 18
of 34 failures clear; H1 (79%) through its engagement cost, 14 of 21 failures clear; H2 (77%), whose survey follows the
survey's weights; V1 (54%). Signs below 75%: fact 6 and fact 7's wellbeing effect sit near zero or on a knife edge, and
V1's toxic share near the band's edge.

### 5.2 A world's failure against seed noise

The failure classes of 2.6, from the summary, at item level, with the robust seed SD. "Seed share" is for the check
named, robust, with M3's on shared seeds after it.

| Item | Failing | Noise-compatible | Clear | Seed share (check), M3 | M3: failing, compatible, clear |
| --- | --- | --- | --- | --- | --- |
| Fact 1 amplification | 21 | 21 | 0 | 0.12, 0.10 (outrage) | 37, 21, 16 |
| Fact 2 outrage learning | 3 | 3 | 0 | 0.12, 0.27 (rise) | 3, 3, 0 |
| Fact 3 chronological feed | 34 | 16 | 18 | 0.06, 0.04 (polarisation) | 50, 16, 34 |
| Fact 6 deactivation | 55 | 22 | 33 | 0.04, 0.13 | 56, 39, 17 |
| H1 calmer feed | 21 | 7 | 14 | 0.02, 0.02 (engagement) | 20, 7, 13 |
| H2 survey misranks | 23 | 11 | 12 | 0.06, 0.03 (survey) | 27, 6, 21 |
| H6 lead lasts | 7 | 3 | 4 | 0.02, 0.02 | 7, 4, 3 |
| H8 see-less backfire | 18 | 16 | 2 | 0.20, 0.23 | 25, 20, 5 |
| V1 | 46 | 35 | 11 | 0.54, 0.64 (toxic) | 46, 43, 3 |
| V2 | 2 | 1 | 1 | 0.08, 0.04 (later use) | 84, 24, 60 |
| V3 | 100 | 6 | 94 | 1.08, 0.65 (time) | 100, 11, 89 |
| V5 | 100 | 13 | 87 | 0.39, 0.64 (extremes) | 100, 17, 83 |
| V6 | 99 | 12 | 87 | 0.08, 0.06 (likes) | 99, 11, 88 |
| V7 | 0 | 0 | 0 | 0.64, 0.62 | 1, 1, 0 |
| V8 | 6 | 5 | 1 | 0.21, 0.08 | 8, 4, 4 |
| V9 | 17 | 17 | 0 | 0.43, 0.40 | 11, 9, 2 |
| V10 | 97 | 47 | 50 | 0.55, 0.53 (informedness) | 98, 28, 70 |

Facts 4, 5 and 7, H3, H4, H5, H7 and V4 fail in 0 to 2 worlds each, all but one (V4) within noise. Fact 1's failures are
now all within noise (M3: 16 of 37 clear), H8's 16 of 18. Seed shares moved both ways (up for V3's time, V8, V1's
polarisation 0.15 to 0.33; down for fact 2's rise, forwarding limits 0.92 to 0.47, H7 0.66 to 0.37): each is a ratio of
variances over 100 worlds and itself noisy, and with shared seeds part of the seed noise moved every world alike, which
hid it from the worlds' spread or added to it depending on the check. A share near or above 1 (V3's time 1.08, its own
toxicity 1.03) means the +-25% worlds do not differ beyond seed noise even on 8 seeds, so V3's local drivers cannot be
read; across the plausible ranges V5's and V9's can, V3's only partly (6.4).

### 5.3 Seeds per world and the robust seed SD

Lab #46 resolved the limit that M3 found in its default world: on the seeds every world shared, world 0 read fact 1,
V1's toxic share and V7 1.3 to 2.2 standard errors from their many-seed values, and the local medians sat near those
shifted values, so a seed set's luck moved many worlds alike. With seeds of their own, each world's noise is
independent, and the default column is the 16-seed effect. Beyond the local shares of 5.1:

- **Plausible:** fact 1 rose from 63% to 70% (its median 0.567 to 0.528), H8 from 60% to 68% (+0.022 to +0.045), fact 3
  from 22% to 30%, V7 from 96% to 100%, V8 from 94% to 98%, and V1 fell from 48% to 37% (its median -1.9% to -0.4%);
  fact 5 fell from 98% to 92%, all 15 failures within noise. V2's rise from 21% to 85% is the direction rule's.
- **Revised ranges:** every share moved by 6 points or less except V2's (3% to 13% of the non-degenerate worlds, the
  rule's) and V7's (72% to 80%). There the worlds' spread dwarfs seed noise (seed shares mostly below 0.1), so the seeds
  matter little.
- **Rank regressions** of noisy checks explain less, since a common seed offset no longer helps the fit: across the
  plausible ranges V9's adjusted R2 fell from 0.68 to 0.50, V3's time from 0.41 to 0.35 (6.4).

Lab #42 replaced the pooled seed SD by the robust one of 2.6: a check whose ratio has a denominator near 0 in a few
worlds carried an inflated pooled SD into every world. Recounted from `checks.csv` (`exports/analysis-r7/classes.txt`),
the robust SD reproduces the summary's classes within one world, and the pooled SD gives:

- **Local:** the pooled SD lies within 0.90 to 1.19 times the robust SD for every check but V6's ranking ratio (2.12).
  The classes barely move: V5 13 against 19 noise-compatible of 100, V1 35 against 37.
- **Plausible:** above 1.4 only H3's toxic ratio (1.50, no failures), V2's later use (1.45), V5's extremes (1.98) and
  V6's ranking ratio (2.11). V5's failures are 54 noise-compatible of 192 with the robust SD against 120 with the
  pooled.
- **Revised ranges:** most checks lie above 1.3, H3's toxic ratio at 19.5, V2's affective polarisation 16.9, H6 16.7,
  V2's later use 15.8, V5's extremes 11.5 and half 9.1, H7 3.8. At item level:

| Item (revised ranges) | Failing | Compatible, robust SD | Compatible, pooled SD | M3: failing, robust, pooled |
| --- | --- | --- | --- | --- |
| H6 lead lasts | 67 | 18 | 67 | 68, 15, 68 |
| V3 | 165 | 20 | 63 | 170, 17, 141 |
| V1 | 172 | 71 | 118 | 172, 60, 108 |
| V2 | 163 | 25 | 88 | 183, 16, 54 |
| V5 | 141 | 41 | 102 | 137, 33, 104 |
| V8 | 50 | 12 | 26 | 47, 10, 24 |
| Fact 2 outrage learning | 161 | 15 | 25 | 161, 11, 29 |
| H2 survey misranks | 85 | 19 | 33 | 80, 16, 23 |
| H7 report trust | 66 | 59 | 65 | 74, 65, 71 |
| H8 see-less backfire | 106 | 60 | 69 | 105, 56, 69 |
| V10 | 186 | 27 | 58 | 187, 20, 35 |

Across the revised ranges the failures of H6, V1, V2, V3, V5 and V8 are mostly clear with the robust SD, H7's and H8's
mostly within noise with either. The guard never fired. Worlds whose seeds agree exactly occur only across the revised
ranges: H3's toxic ratio (4 worlds, no toxic impression at the strict threshold on either seed), V7 (3) and V9 (2).
Unclassed failures come only from worlds without a value: V5's extremes in 20 revised worlds, V7 in 16 and V8 in 3.
Because one SE serves every world, a world whose own seeds are far noisier than the typical world's can be called clear
when its own noise would cover the gap; with a median as the basis, that is the price of not letting such worlds inflate
everyone's SE.

### 5.4 What is robust and what hinges on the defaults

- **Robust to +-25%:** facts 2, 4, 5 and 7, H3, H4, H5 and H7 hold in 97% to 100% of worlds, their few failures within
  noise; H6 in 93%. Fact 1 keeps its direction everywhere and its size in 79%, its failures all within noise above its
  upper bound. H1's harm cut holds in every world.
- **H8 holds in 82%:** 16 of its 18 failures lie within noise; the median world's effect, +0.067, lies near the
  default's +0.081.
- **Fact 3's polarisation null leans on the defaults:** it fails in 32% of worlds with little seed noise (seed
  share 0.06), while the time and exposure checks hold in 97% to 100%.
- **Fact 6 hinges on the defaults:** 45% hold, the 5% to 95% range of world effects -0.17 to 0.33 against a band of 0.02
  to 0.25. The `time_cost` calibration pins one combination of several assumptions on a knife edge.
- **H2 hinges on a measurement assumption:** the survey ranks the engagement ranking above Q&B in 77% of worlds; its
  drivers are the survey's weights (6.4). The wellbeing half holds in every world.
- **H1's engagement cost** holds in 79% (14 of 21 failures clear).
- **Out of sample:** V4 (98%), V7 under its post hoc design (100%), V8 (94%), V9 (83%) and V2 under the direction rule
  (98%) are stable; V1 holds in 54%, mostly within noise. The failures of V3, V5, V6 and V10 are robust (50 to 94 clear
  failures each).

## 6. Sensitivity (plausible and global)

### 6.1 Hold shares across the plausible ranges

200 worlds, none degenerate (`exports/robustness/r7-plausible/summary.md`). The plausible ranges stand for beliefs about
the assumptions (2.6), with the bot farms adaptive throughout. Beside each plausible share stand M3's and, from the
revised ranges (6.2), the share over the 188 non-degenerate worlds and over the 192 living platforms of lab #49.

| Item | Plausible | M3 | Revised, non-degenerate | Revised, living | Sign (check), plausible |
| --- | --- | --- | --- | --- | --- |
| Fact 1 | 70% | 63% | 46% | 43% | 100%, 98% |
| Fact 2 | 75% | 78% | 14% | 15% | 99%, 94% (learning) |
| Fact 3 | 30% | 22% | 3% | 3% | 100% (time) |
| Fact 4 | 98% | 100% | 91% | 90% | 100% |
| Fact 5 | 92% | 98% | 41% | 36% | 100% |
| Fact 6 | 32% | 30% | 11% | 8% | 62% |
| Fact 7 | 98% | 97% | 96% | 95% | 100% (time), 66% (wellbeing) |
| H1 | 66% | 68% | 33% | 30% | 100% (harm), 92% (engagement) |
| H2 | 68% | 66% | 55% | 52% | 68% (survey) |
| H3 | 100% | 100% | 98% | 96% | 100% |
| H4 | 100% | 100% | 90% | 86% | 100% (harm), 89% (engagement) |
| H5 | 93% | 95% | 88% | 89% | 100% (engagement), 67% (wellbeing) |
| H6 | 92% | 90% | 64% | 62% | 92% |
| H7 | 100% | 100% | 65% | 59% | 100% |
| H8 | 68% | 60% | 44% | 42% | 68% |
| V1 | 37% | 48% | 9% | 9% | 55% (toxic) |
| V2 | 85% | 21% | 13% | 12% | 96% (informedness, negative) |
| V3 | 0% | 0% | 12% | 11% | 100% (time) |
| V4 | 96% | 94% | 69% | 66% | 96% |
| V5 | 4% | 4% | 25% | 22% | 100% (extremes) |
| V6 | 10% | 7% | 4% | 4% | 83% (ranking), 100% (likes) |
| V7 | 100% | 96% | 80% | 72% | 100% (below 1) |
| V8 | 98% | 94% | 73% | 67% | 100% |
| V9 | 68% | 67% | 55% | 54% | 90% |
| V10 | 8% | 7% | 1% | 1% | 90% (informedness, positive) |

What holds across plausible worlds:

- **Holds almost everywhere (92% to 100%):** forwarding limits (fact 4, 98%; revised 91%), harassment exits (fact 5,
  92%; 41%), notifications off (fact 7; 96%), the strict classifier's trade-off (H3; 98%), the trap solution (H4; 90%),
  notifications raising engagement (H5; 88%), the lead lasting (H6, 92%; 64%), report trust (H7; 65%); out of sample V4
  (69%), V7 under its post hoc design (80%), V8 (73%) and V2 under the direction rule (85%; 13%). Q&B cuts harm by more
  than half in every plausible world (H1's harm check; 55% of the non-degenerate revised worlds, 94% in direction).
- **Holds in most worlds:** fact 2 (75%; 14%), fact 1 (70%, direction 100%, failing above 0.6; 46%), H8 (68%, up from
  60%; 44%), H2's survey (68%; 55%), V9 (68%; 55%), H1 (66%: its engagement cost leaves the band where habit forms fast;
  33%).
- **Hinges on the assumptions:** fact 3 (30%; 3%), through its polarisation check (42%; the exposure checks hold in 83%
  and 100%), fact 6 (32%; 11%) and V1 (37%, down from 48%; 9%), through its toxic share.
- **Fails robustly:** V3, V5, V6 and V10 hold in 0% to 10% of worlds (1% to 25% revised).

### 6.2 Hold shares across the revised ranges

240 worlds, 52 of them degenerate (M3: 52, 51 of them the same worlds), so 188 non-degenerate, and 192 living platforms
(`exports/robustness/r7-global/summary.md`; `exports/analysis-r7/living.txt`). Hold shares over all worlds, over the
non-degenerate ones and over the living platforms; "sign" for the main check over all worlds (a world without a value
counts as not sharing the sign).

| Item | All | Non-degen. | Living | M3 (all, non-degen.) | Sign | M3 sign |
| --- | --- | --- | --- | --- | --- | --- |
| Fact 1 | 45% | 46% | 43% | 42%, 43% | 100%, 73% | 100%, 75% |
| Fact 2 | 13% | 14% | 15% | 13%, 14% | 49%, 28% | 50%, 30% |
| Fact 3 | 3% | 3% | 3% | 2%, 2% | 98% (time) | 98% |
| Fact 4 | 88% | 91% | 90% | 90%, 93% | 100% | 100% |
| Fact 5 | 32% | 41% | 36% | 34%, 43% | 81% | 80% |
| Fact 6 | 11% | 11% | 8% | 8%, 10% | 86% | 89% |
| Fact 7 | 90% | 96% | 95% | 88%, 92% | 98% (time) | 99% |
| H1 | 26% | 33% | 30% | 25%, 32% | 91% (harm) | 89% |
| H2 | 52% | 55% | 52% | 54%, 57% | 59% (survey) | 60% |
| H3 | 96% | 98% | 96% | 95%, 97% | 100% | 100% |
| H4 | 80% | 90% | 86% | 82%, 91% | 82% (harm) | 84% |
| H5 | 89% | 88% | 89% | 88%, 87% | 100% (engagement) | 100% |
| H6 | 63% | 64% | 62% | 63%, 64% | 63% | 63% |
| H7 | 60% | 65% | 59% | 57%, 61% | 60% | 57% |
| H8 | 40% | 44% | 42% | 43%, 44% | 40% | 43% |
| V4 | 62% | 69% | 66% | 66%, 75% | 62% | 66% |
| V8 | 61% | 73% | 67% | 62%, 75% | 85% | 87% |
| V9 | 52% | 55% | 54% | 57%, 59% | 79% | 82% |
| V1 | 9% | 9% | 9% | 10%, 9% | 37% (toxic) | 35% |
| V2 | 11% | 13% | 12% | 2%, 3% | 45% (informedness, negative) | 42% |
| V3 | 12% | 12% | 11% | 11%, 10% | 74% (time) | 72% |
| V5 | 20% | 25% | 22% | 22%, 27% | 51% (extremes) | 49% |
| V6 | 4% | 4% | 4% | 3%, 3% | 67% (ranking), 98% (likes) | 70%, 98% |
| V7 | 63% | 80% | 72% | 57%, 72% | 72% (below 1) | 72% |
| V10 | 1% | 1% | 1% | 1%, 1% | 69% (informedness, positive) | 74% |

The revised ranges are ranges to explore, not beliefs: they include worlds where a mechanism is off or doubled, and
model.md section 15 names failing worlds inside them. Low hold shares there map where a mechanism operates; they do not
by themselves refute it, and a fifth of the worlds are emptied platforms (6.3). The living platforms' shares lie within
5 points of the non-degenerate ones for every item but V7 (72% against 80%), V8 (67% against 73%) and H7 (59% against
65%): the input condition removes only about half of the degenerate worlds (6.3), so it answers nearly the same
question. The bot strategy still splits three claims (`exports/analysis-r7/degenerate.txt`, `v5_bots.txt`,
non-degenerate worlds):

| Claim | Holds, adaptive bots | Own-side | Shared pool | Median effect, adaptive against the others | M3, adaptive |
| --- | --- | --- | --- | --- | --- |
| H7 report trust | 84% (56 of 67) | 50% | 58% | -1.50 against +0.004 and -0.01 | 87% |
| H6 lead lasts | 67% | 58% | 66% | 1.52 against 1.08 and 1.21 | 70% |
| H1 calmer feed | 27% | 38% | 35% | engagement -0.34 against -0.08 and -0.16 | 24% |
| H8 see-less backfire | 51% | 44% | 37% | +0.005 against -0.002 and -0.004 | 49% |

Only adaptive farms brigade (model.md 3.5), so H7, which is about the reports they file, cannot hold in two thirds of
these worlds by construction. H8 depends little on the strategy: its median effect is about 0 under each, and its rank
regression explains little (adjusted R2 0.11).

- **Robust across the ranges:** forwarding limits (91% non-degenerate), notifications off (96%), the strict classifier's
  trade-off (H3, 98%), the trap solution (H4, 90%), notifications raising engagement (H5's engagement check, 100%). Q&B
  cuts harm in 91% of worlds (94% of the non-degenerate), by "far more" (at least half) in 55% of the non-degenerate
  ones; the engagement ranking shows more outrage than the chronological feed in every world.
- **Hinges on the ranges:** fact 2's rise has the default's sign in 49% of worlds and its learning check in 28%; fact
  3's polarisation check holds in 24% of non-degenerate worlds; fact 6 lies above its band in most (median 0.71 SD
  against a band of 0.02 to 0.25); H2, H6, H7 and H8 split about evenly, H7 by the bot strategy.
- **Out of sample:** no V finding that fails at the defaults holds in more than 25% of non-degenerate worlds. V2's
  informedness is negative in 45% of all worlds and 56% of the non-degenerate, and with adaptive bots its median is
  positive. V7 under its post hoc design holds in 80% of the non-degenerate worlds.

### 6.3 Degenerate worlds

52 of the 240 revised worlds (22%) are degenerate, none of the plausible and none of the local ones. The worlds' values
are M3's and 51 of the 52 were degenerate at M3 too; one changed places, since each world's emptying is now judged on
its own seeds. From `worlds.csv` (`exports/analysis-r7/degenerate.txt`), the degenerate share by fifth of each
assumption's revised range and its Spearman correlation with the degenerate flag (beyond 2 SE at 0.13 for 240 worlds),
for the assumptions beyond it:

| Assumption | Revised range | Spearman | Degenerate share by fifth, lowest to highest |
| --- | --- | --- | --- |
| `habit_gain` | 0 to 0.1125 | -0.31 | 50%, 23%, 15%, 8%, 12% |
| `churn_base` | 0 to 0.1 | +0.31 | 2%, 12%, 29%, 21%, 44% |
| `outrage_appeal` | 0 to 3 | -0.28 | 42%, 23%, 21%, 12%, 10% |
| `leave_threshold` | -0.1 to 0.1 | +0.25 | 6%, 10%, 27%, 35%, 29% |
| `arousal_appeal` | 0 to 2 | -0.19 | 38%, 25%, 17%, 15%, 15% |
| `time_cost` | 0 to 0.4 | +0.17 | 10%, 19%, 21%, 27%, 31% |
| `wrongful_sanction_cost` | 0 to 2 | +0.14 | 17%, 17%, 23%, 19%, 33% |
| `reflective_quality_weight` | 0 to 2 | -0.14 | 31%, 21%, 27%, 15%, 15% |

The ranges that mostly explore emptied platforms are the lowest fifth of `habit_gain` (0 to 0.0225, 24 of its 48 worlds
degenerate) and, jointly, slow habit with high churn: of the 56 worlds with `habit_gain` in its lowest two fifths and
`churn_base` above 0.04, 31 are degenerate (55%), against 3 of the 56 with the opposite. The top fifth of `churn_base`
(44%) and the lowest fifths of `outrage_appeal` (42%) and `arousal_appeal` (38%) come close: a platform that pulls
little and holds little empties. No world with `habit_gain` and `outrage_appeal` both in their upper three fifths is
degenerate (0 of 83). The bot strategy does not matter (17 of 84 adaptive, 19 of 69 own-side, 16 of 87 shared-pool).

Lab #49's living platforms, the 192 worlds with `habit_gain` above 0.0225, still hold 28 degenerate worlds (15%), so the
rule removes 24 of the 52 and the shares over living platforms lie close to those over the non-degenerate worlds (6.2).
The rest of the emptying comes from high churn, a positive leave threshold and weak appeals, which an input condition on
one assumption does not catch.

### 6.4 Drivers of the key results

PRCC over the non-degenerate worlds, the strongest three by absolute value, all beyond 2 SE unless marked (plausible:
200 worlds, SE 0.083; revised: 188 worlds, SE 0.087); R2 is the adjusted R2 of the rank regression (2.6). M3's drivers
are in its version of this section; where they changed, the text below says so.

Across the plausible ranges:

| Result | Top drivers (PRCC) | R2 |
| --- | --- | --- |
| Fact 1, outrage | `outrage_appeal` +0.89, `style_quality_gap` -0.57, `reflective_quality_weight` -0.47 | 0.87 |
| Fact 2, rise | `exposure_contagion` +0.61, `learning_rate` -0.51, `choice_temperature` -0.49 | 0.73 |
| Fact 2, learning | `learning_rate` -0.62, `bot_share` -0.43, `imitation_rate` +0.42 | 0.67 |
| Fact 3, polarisation | `outrage_appeal` +0.93, `polarisation_rate` +0.87, `arousal_appeal` +0.80 | 0.94 |
| Fact 6 | `reflective_quality_weight` -0.85, `bot_share` +0.80, `style_quality_gap` -0.77 | 0.91 |
| H1, engagement | `habit_gain` -0.87, `outrage_appeal` -0.77, `stop_bias` -0.67 | 0.87 |
| H2, survey | `survey_impulsive_weight` +0.88, `survey_habit_weight` +0.80, `habit_gain` +0.46 | 0.85 |
| H6 | `habit_gain` +0.87, `outrage_appeal` +0.77, `stop_bias` +0.67 | 0.87 |
| H7 | `archetype_shares.troll` -0.58, `evasion_rate` -0.43, `choice_temperature` -0.42 | 0.57 |
| H8 | `outrage_appeal` -0.66, `bot_share` +0.66, `habit_gain` -0.59 | 0.78 |
| V1, toxic | `bot_share` +0.43, `style_quality_gap` -0.35, `bot_brigading` +0.34 | 0.44 |
| V2, informedness | `style_quality_gap` -0.80, `bot_share` +0.76, `outrage_appeal` +0.64 | 0.86 |
| V3, time | `stop_bias` -0.51, `arousal_appeal` +0.27, `habit_gain` -0.22 | 0.35 |
| V5, extremes | `habit_gain` -0.45, `stop_bias` +0.39, `bot_share` +0.33 | 0.48 |
| V6, likes | `outrage_appeal` -0.86, `style_quality_gap` +0.71, `bot_share` -0.71 | 0.88 |
| V7 | `outrage_appeal` -0.73, `arousal_appeal` -0.32, `bot_share` +0.23 | 0.61 |
| V9 | `reflective_quality_weight` +0.52, `habit_gain` +0.38, `style_quality_gap` +0.33 | 0.50 |
| V10, informedness | `style_quality_gap` -0.50, `bot_share` +0.49, `choice_temperature` +0.35 | 0.50 |

Across the revised ranges:

| Result | Top drivers (PRCC) | R2 |
| --- | --- | --- |
| Fact 1, outrage | `outrage_appeal` +0.87, `choice_temperature` -0.59, `arousal_appeal` +0.38 | 0.79 |
| Fact 2, rise | `learning_rate` -0.37, `arousal_appeal` -0.30, `exposure_contagion` +0.30 | 0.40 |
| Fact 2, learning | `learning_rate` -0.45, `outrage_appeal` -0.44, `bot_share` -0.33 | 0.54 |
| Fact 3, polarisation | `outrage_appeal` +0.74, `polarisation_rate` +0.73, `homophily` +0.34 | 0.72 |
| Fact 6 | `time_cost` +0.60, `reflective_quality_weight` -0.59, `outrage_appeal` +0.53 | 0.70 |
| H1, engagement | `social_proof` +0.52, `stop_bias` -0.42, `arousal_appeal` +0.38 | 0.46 |
| H2, survey | `survey_impulsive_weight` +0.50, `survey_habit_weight` +0.41, `social_proof` -0.37 | 0.49 |
| H6 | `social_proof` -0.52, `stop_bias` +0.42, `arousal_appeal` -0.38 | 0.46 |
| H7 | `credulity_scale` -0.29, `evasion_decay` +0.24, `reputation_sensitivity` -0.16 (not beyond 2 SE) | 0.35 |
| H8 | `choice_temperature` +0.30, `reflective_quality_weight` +0.25, `subscription_uptake` +0.21 | 0.11 |
| V2, informedness | `style_quality_gap` -0.61, `reflective_quality_weight` -0.44, `habit_gain` -0.39 | 0.70 |
| V3, time | `stop_bias` -0.41, `bot_share` +0.26, `arousal_appeal` +0.23 | 0.26 |
| V5, extremes | `habit_gain` -0.38, `outrage_appeal` +0.33, `choice_temperature` -0.29 | 0.35 |
| V6, likes | `outrage_appeal` -0.85, `outgroup_like_cut` -0.55, `style_quality_gap` +0.55 | 0.83 |
| V7 | `outrage_appeal` -0.51, `habit_gain` -0.39, `bot_share` +0.32 | 0.47 |
| V9 | `churn_base` -0.46, `ad_annoyance` -0.44, `habit_gain` +0.35 | 0.36 |
| V10, informedness | `arousal_appeal` +0.26, `outrage_appeal` +0.25, `style_quality_gap` -0.23 | 0.23 |

H8's plausible drivers are M3's in a different order (`outrage_appeal` -0.73, `habit_gain` -0.63, `bot_share` +0.63 at
M3): more bots make the brigading backfire larger, and higher outrage appeal makes the toxic cut larger (lab #47's
plausible worlds: Spearman of the toxic cut with `outrage_appeal` -0.42). Across the revised ranges nothing explains it.
V10's informedness rests across the plausible ranges on the style quality gap and the bots, the same terms that decide
how much Informative content reaches people; across the revised ranges on nothing much. With independent seeds the rank
regressions of the noisiest checks explain less (V9 0.50, M3 0.68; V3's time 0.35, M3 0.41; 5.3), V5's extremes about as
much (0.48, M3 0.46). H2, H6 and fact 6 keep their drivers. Fact 2's learning check keeps its negative PRCC with
`learning_rate` in both designs (-0.62 and -0.45): faster learning gives a smaller rise over the arm without learning,
which these runs do not explain.

Over the 48 required checks with a PRCC, six assumptions take 82 of the 144 top-three places across the revised ranges:
`outrage_appeal` (21), `habit_gain` (15), `arousal_appeal` (13), `reflective_quality_weight` (12), `stop_bias` (11) and
`choice_temperature` or `churn_base` (10); across the plausible ranges six take 98: `outrage_appeal` (26), `habit_gain`
(21), `bot_share` (19), `style_quality_gap` (12), `reflective_quality_weight` and `stop_bias` (10 each)
(`exports/analysis-r7/top3.txt`; M3: 86 and 100). The model's results rest mostly on how strongly hostility and arousal
pull, how habit forms, how many bots there are and how sharply people choose.

A typical check has 12 of the 53 assumptions beyond 2 SE across the plausible ranges (4 to 22) and 8 across the revised
ones (2 to 17), against 2.4 expected by chance alone. Most checks respond to several assumptions at once, and a few
beyond 2 SE in any one check could be chance.

### 6.5 Weak correlations

Required checks whose rank regression explains little across the revised ranges (adjusted R2 at or below 0.3): H8
(0.11), V1's toxic share (0.14), forwarding limits (0.17), V10's engagement (0.18), V2's later use (0.21), V10's
polarisation (0.21), V10's informedness (0.23), V1's polarisation (0.25), V3's time (0.26) and H4's engagement (0.29),
with the known limit, V3's own toxicity (0.30); across the plausible ranges H3's toxic ratio (0.13) and V4 (0.24), with
V3's own toxicity (0.12). Seed noise is a large part of their spread where their seed shares are high (V4 0.54 and V3's
own toxicity 0.89 across the plausible ranges; V1's toxic share 0.20 across the revised ones); elsewhere the effects
respond to the bot strategy or to interactions an additive rank model misses. Where PRCC and Spearman disagree, the
assumption matters only once the others are held fixed (for example `stop_bias` for H2's wellbeing check across the
plausible ranges, PRCC +0.59 against Spearman +0.02).

### 6.6 The documented ranges (lab #31, not rerun)

Lab #31 ran 64 worlds on section 11's ranges as written before the revision (`exports/robustness/global-2-documented/`).
Its degenerate share was the revised run's of that time (20%), caused mostly by `leave_threshold` (-0.5 to 0.5), and the
polarisation checks failed more often, because those ranges reach 13 times the calibrated `polarisation_rate`. Milestone
2 replaced that contrast by the plausible ranges and gave `leave_threshold` a judgement range of -0.1 to 0.1.

## 7. Overall assessment

The lab fits what it was tuned on: every required fact holds on the seed means and every headline claim at the defaults,
on 8 seeds and on 16, where 13 of the 14 fact checks pass (fact 6 is undecided by construction); the default design's
toxic share lies inside its band, and the prevalence target under the integrity preset is met to within 0.0013. Out of
sample it gets 15 of 21 checks under the direction rule (14 under lab #31's bands, as at M3) and the direction of 14 of
17 directional findings; 8 of its genuine tests pass, of 13 under lab #31's bands and of 11 after lab #48. Milestone 4
changed no constant and no out-of-sample effect. It made the robustness runs independent across worlds, which raised the
shares of fact 1, fact 3 and H8 and lowered V1's across the plausible ranges; it explained the two results that had
moved or failed without explanation (H8's weakening, V10's sign); and it removed the scale question from V2 at the price
of two more post hoc checks, so the battery now has three checks whose rule followed their result.

**It can be trusted for** the direction of the first-order trade-offs it was built around, which survive small noise and
nearly all plausible worlds tried: an engagement ranking amplifies outrage and costs reflective value (fact 1: more
outrage in every world of all three designs, lower reflective value in 74% to 100%), a calmer feed cuts harm by more
than half (H1's harm check, 100% local and plausible, 94% of non-degenerate revised worlds in direction), a strict
classifier trades toxicity for wrongful sanctions (H3; 100% plausible, 98% revised), the trap solution cuts harm and
keeps engagement (H4; 100%, 90%), forwarding limits shrink cascades (fact 4; 98%, 91%), notifications raise engagement
without raising wellbeing (H5; 93%, 88%), and switching people from a ranked to a chronological feed cuts their time and
shifts their exposure from incivility toward misinformation, in the field's sizes (fact 3's time and exposure checks,
83% to 100% local and plausible; V1's and V10's misinformation checks). Report trust (H7; 100%, 65%) is robust wherever
bot farms file reports, and the engagement ranking's lead lasts in most plausible worlds (H6; 92%, 64%). These hold as
well on the living platforms (within 6 points of the non-degenerate shares).

**It is uncertain about:** the engagement cost of a calmer feed, which turns on habit formation (H1's engagement check;
66% plausible, 33% revised); the see-less backfire, which now holds in 68% of plausible, 44% of non-degenerate revised
and 42% of living worlds (H8), with a stated mechanism that nets a toxic cut against a brigading backfire; the survey's
misranking, which turns on the survey's assumed weights (H2; 68%, 55%); the share of outrage's rise that learning from
likes carries, now that the contagion carries most of it (fact 2; 75%, 14%); whether three months of a different feed
leave polarisation unchanged, which passes on 16 seeds but sits near its bound (fact 3; 30%, 3%); the size of the
break's wellbeing gain, a calibration identity on a knife edge (fact 6; 32%, 11%); and the size of the ad-load response,
undecided at the defaults (V9; 68%, 55%).

**It cannot be trusted for:**

- informedness: a break lowers it, as in the field, but only its direction is judged, by a rule set after the result
  (V2); removing reshares raises it, against the field, in 96% of local and 90% of plausible worlds (V10; it holds in 8%
  of plausible and 1% of revised worlds), because reshares in the model carry less news than what replaces them;
- how reach is distributed across partisanship: the most partisan authors are amplified 1.85 times as much as the middle
  on the field's own design, in every local world (V5; 4% plausible, 25% revised), and across the revised ranges the
  partisan half's amplification collapses with many adaptive bots, unexplained;
- cross-group liking (V6; 10%, 4%) and how hiding toxic posts changes what people write or how long they stay (V3; 0%,
  12%; V1's toxic share, 37%, 9%): the directions show, the sizes are a tenth to a hundredth of the field's;
- community notes, as a test: V7 passes under the field's notes design (100%, 80%), but that design was chosen after its
  result had been seen;
- the regretted share, which lies a factor of about 26 below its held-out band.

## 8. Recommendations

### 8.1 Milestone 4's four items and what they achieved

1. **Seeds per world (lab #46).** Done: sampled world w on its tiers' seeds plus w x 1000, the default world on seeds 1
   to 16 for every item, the summary and `settings.json` saying so. Achieved what M3 expected: the local medians moved
   to the default's many-seed effects (fact 1 0.518 against 0.547, H8 +0.067 against +0.081, V7 0.824 against 0.812),
   and the shares that the shared seeds had carried moved: fact 1 63% to 79% local and 63% to 70% plausible, H8 75% to
   82% and 60% to 68%, fact 3 50% to 66% and 22% to 30%, V9 89% to 83% locally; V1 stayed at 54% locally and fell from
   48% to 37% across the plausible ranges. Fact 1's local failures are all within noise. The revised shares barely moved
   (5.3). Side effects: honest seed shares, some near 1, and lower R2 for the noisiest checks.
2. **Why the see-less backfire weakened (lab #47).** Done: H8's harm difference split into the five capped components at
   the defaults (now and at M2) and in 32 plausible worlds. Achieved: a stated mechanism. The toxic component carries
   73% of the drop, since the penalty now cuts toxicity below the component's cap; the brigading backfire is unchanged;
   where H8 fails the backfire is weaker (0.08 of society driven off against 0.23). Restated in model.md 13.3 and the
   app's see-less discovery. The intensity channel is an inference (8.2, item 6).
3. **Informedness on a field scale (lab #48).** Done: V2's and V10's informedness judged in direction only, declared
   after both results had been seen; reshare counts measured without changing any daily column. Achieved: V2's
   informedness passes and V10's fails, both post hoc, so the genuine tests are 11 (8 pass); V10's sign is explained by
   reshares carrying 0.64 of the others' Informative share and 1.5 times their misinformation. Not achieved: a
   defensible size for either, and a fix for V10, which needs a strength without an in-sample source yet (8.2, item 3).
4. **Living platforms (lab #49).** Done: the rule fixed before the run, the shares in 6.1 and 6.2. Achieved: the living
   shares lie within 5 points of the non-degenerate ones for all but three items (V7, V8, H7); the condition removes
   only 24 of the 52 degenerate worlds, so the revised shares' mix of two questions was small, and the remaining
   emptying comes from churn, the leave threshold and weak appeals (6.3).

### 8.2 New recommendations

In order of priority. "Model" changes the dynamics, "tooling" the CLI or measurement, "documentation" model.md or the
exhibits. A change tuned on a V check makes that check in-sample; each item says how to avoid that. Items 1, 4, 5, 7 and
8 carry forward from M3's list (its items 4, 5, 6, 8 and 10), re-ranked; M3's items 1, 2, 3 and 9 are done (8.1).

1. **Diagnose V5 (tooling).** What: the in-network against recommended split of the treated's impressions that lab #31
   recommended, by partisanship decile, under both arms; and a diagnostic of the collapse of the partisan half's
   amplification with adaptive bots across the revised ranges (39 of 67 worlds below 0.5), for example the bots' share
   of the treated's impressions in those worlds. Why: V5's extremes fail in every local world, mostly clearly (87
   of 100), at 1.85 against the field's about 1, and now hold in 4% of plausible worlds; the collapse is unexplained. It
   is the largest robust out-of-sample failure without a stated cause. Expected effect: a cause for both, and a basis
   for item 4's kind of model question. Measurement only; V5 stays out of sample as long as no constant is set on it.
2. **New genuine tests of notes and of informedness (documentation, then tooling).** What: find field findings the model
   has not been run against, one on community notes (another measure or platform) and one on informedness with a scale
   that maps (a raw knowledge measure, or a within-person change), fix their bands and designs from documentation before
   any run, and add them as checks. Why: three checks now have rules chosen after their results (V7, V2's and V10's
   informedness, 4.2), so the battery has no genuine test of notes or of what people know, and the genuine tests that
   pass are all about time, engagement and exposure. Expected effect: genuine tests of the two areas again.
   Pre-registration keeps them out of sample.
3. **A share propensity for news, source first (documentation, then model).** What: find an in-sample source for the
   news share of reshared items against original posts (the full text of Gonzalez-Bailon et al. 2024, research-recs A6,
   or another study not in the V battery); if one exists, fix a rule for a new strength, a share propensity for
   Informative posts beside the quality term of model.md 7.1, before any run, set it, and re-set V1's and V3's doses as
   manipulation checks if exposure moves. Why: in the model reshares carry 0.64 of the others' Informative share, which
   explains V10's sign (4.3); in the field they carried political news. Expected effect: reshares that carry news as in
   the source; V10's informedness may change sign. It stays post hoc either way, and V10's numbers and Guess et al.
   (2023b) are not consulted while setting the strength.
4. **The size of exposure effects on writing (model; out-of-sample kept).** What: examine which channels between what
   people see and what they write the model lacks (replies drawn by hostile items, a dose that builds over days), with
   any new strength set on in-sample sources, not on V3 or V1. Why: the contagion at Cheng et al.'s strength gives V3's
   own toxicity the field's direction at a hundredth of its size, and V1's toxic share stays undecided and holds in 37%
   of plausible worlds (4.3). Expected effect: a channel whose strength is fixed elsewhere and then tested by V3; V3
   stays out of sample if its numbers are not consulted.
5. **Settle the toxic-share target (documentation; recalibration check).** What: measure the integrity preset's toxic
   share at the final constants on 16 seeds, under a rule fixed before the run: if the 16-seed mean stays above 4.2%,
   repeat lab #40's profile step once on its grid and run the refits again; otherwise record the target as met. Why: it
   lies 0.0013 above the band on 8 seeds, one seed carrying most of the excess (3.2). Expected effect: the target
   decided on enough seeds. In sample; V1's and V3's doses are re-set as manipulation checks if anything moves, and V
   results are not looked at.
6. **Measure learned intensity under the see-less penalty (tooling).** What: export the mean learned intensity of
   people's hostile posts per day (measurement only, every other column bit for bit unchanged) and rerun H8's arms at
   the defaults on 8 seeds. Why: lab #47's account of the toxic cut, that the penalty withholds the reward that builds
   intensity, is an inference from runs with `intensity_rate` 0 (3.3), and that cut now sits in every plausible world
   and decides where H8 holds. Expected effect: the channel confirmed or replaced in model.md 13.3. In sample; no V
   check is involved.
7. **Separate learning from contagion in fact 2 (tooling and documentation).** What: report fact 2's learning check also
   with the contagion held off in both arms, and find why faster learning gives a smaller learning effect (PRCC of
   `learning_rate` -0.62 and -0.45, 6.4). Why: the contagion carries most of the rise and confounds the learning check,
   whose pass (0.051) does not by itself show learning from likes (3.1). A change of the check's design is a declared
   change to an in-sample fact.
8. **Fact 3's polarisation bound (documentation).** What: record whether the bound of 0.05, a relative difference,
   matches what Guess et al. (2023) could rule out, from the study's reported interval and before any rerun. Why: the
   check passes on 16 seeds (0.040 to 0.048) but fails in 32% of local and 58% of plausible worlds with little seed
   noise, driven by `outrage_appeal` and `polarisation_rate` (6.4). Expected effect: a bound with a stated source. A
   change is a declared change to an in-sample fact; no constant is refitted.
9. **Seed counts for undecided checks, fixed before the run (tooling).** What: for a check undecided on 16 seeds, fix in
   advance one seed count from its 16-seed SD that would separate its mean from the nearer bound, run once and report
   that verdict beside the 16-seed one, with no further runs. Why: V9 reads -0.009 on 16 seeds and -0.016 on 48, still
   undecided (4.3); adding seeds until a verdict appears would be optional stopping. From the best current estimates the
   rule gives about 80 seeds for V9 (SD 0.027, a gap of 0.006 on 48 seeds) and about 600 for V1's toxic share (SD 0.053,
   a gap of 0.004 on 16). Expected effect: decided verdicts, or a recorded "too close to the bound". Fixing the count
   first keeps it a test.

## 9. Limits of this validation

- **Loose mappings.** Several checks map a field measure onto a model analogue that is only roughly the same: clicks on
  hard news onto likes of in-network posts (V6), news knowledge onto informedness, whose spread is far smaller (V2, V10;
  now judged in direction only), untrustworthy-source exposure onto posts with `truth` below 0.5 (V1, V10, fact 3), an
  accuracy prompt onto share friction (V4), politicians' and news sources' amplification onto authors ranked by a
  partisanship trait (V5), and reposts on X onto shares under the integrity preset with notes on and no penalty (V7).
  Since lab #40 the prevalence target reads a post whose toxicity exceeds 0.5 as one a classifier would label uncivil,
  one to one: the model's toxicity is harm to readers and targets, the field's label a classifier's incivility, and the
  same reading underlies V1's toxic share and fact 3's toxic switch check.
- **Field results from other settings.** Some bands come from studies of a whole phone or another product: Dekker et
  al.'s notifications switch-off was phone-wide (fact 7), Pandora's ad load elasticity comes from music streaming (V9).
  They are used here for one platform.
- **Dose mapping.** V1's and V3's doses were re-set at the current constants on 8 seeds (-0.327 and 0.0727); on 16 seeds
  they read -0.314 and 0.0689, within their targets' noise. Under the engagement ranking the same settings give other
  doses (V3: 0.197 hidden), so the engagement column is not at the field's dose.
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
  Lab #41's account of Meta's demotion was read through search summaries only.
- **Design changes after a result was seen.** Lab #33 moved V5 and fact 3's exposure checks onto the field's design
  after lab #31 had seen them fail, with the rule fixed before any run; their passes are less independent than a
  first-time pass. Lab #41 moved V7 onto the field's notes design after M2 had measured 0.842 without the penalty.
  Lab #48's direction rule for V2's and V10's informedness is a post hoc change: decided with both results known, it
  turned V2's failure into a pass and left V10 failing. V7 and both informedness checks are reported and excluded from
  the genuine tests, which are given both ways (4.2).
- **Seeds per world.** Since lab #46 every world runs on seeds of its own and the default world on 16, so M3's limit, a
  seed set's luck moving many worlds alike, is resolved. Per-world verdicts still carry the noise of 2, 4 or 8 seeds,
  and with independent seeds the rank regressions of noisy checks explain less (5.3). The failure classes use one robust
  SE per check: "clear" means beyond the typical world's seed noise, and a world with unusually noisy seeds can be
  called clear. Seed shares now count independent noise and compare with M3's only loosely (2.6).
- **Coverage.** The checking habits, the interruption cost and `base_session_items` are never varied, and the bot
  strategy is held at adaptive across the plausible ranges, though three claims depend on it (6.2). Design and run
  settings (population size, run length, post lifetime) are not varied, and results depend on the run length
  (model.md 16). Lab #49's living-platform condition removes only half of the degenerate worlds (6.3). The documented
  ranges were not rerun, nor the checking habits world at the current constants.
- **The diagnostics.** Labs #47 and #48 made 316 full-size runs at the current constants and M2's
  (`exports/analysis-r7/notes.md`); their intensity link is an inference and their reshare account assumes the replacing
  items look like the other impressions. This update added one run, V9 on seeds 1 to 48 at the defaults (2.8). M2's V7
  runs (`exports/analysis-r5/v7-*`) were made at M2's constants. Lab #31's diagnostics of V2, V5 and V6
  (`exports/validation-analysis/diag/`) and M2's fact 2 runs without the contagion were not repeated at the current
  defaults and are cited only as theirs.
