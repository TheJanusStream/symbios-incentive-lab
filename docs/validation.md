# Validation of the incentive lab model (lab #31, updated after milestone 10)

This document records how well the model of [model.md](model.md) reproduces empirical findings, and how stable and
sensitive its results are under noise on the world assumptions. Lab #31 wrote it on 2026-11-27; milestone 2 (labs #32
to #39, hub #25), milestone 3 (labs #40 to #45, hub #26), milestone 4 (labs #46 to #49, hub #27), milestone 5 (labs #50
to #55, hub #28, round 4) and milestone 6 (labs #57 to #64, hub #30, round 5) implemented the recommendations of its
section 8 in turn, and each update reported every result again from that round's release build. Milestone 5 changed the
model: lab #50 settled the toxic-share target on 16 seeds, which lowered Outrage's base toxicity from 0.30 to 0.28 and
refitted the contagion, the fixed point and V1's dose, and lab #31's range rule rescaled the tier's two ranges to
explore (2.6). Milestone 6 followed an adversarial review of the lab (`exports/review-2026-11-29/review.md`, lab #56),
which found this document's own account of the record too favourable. It changed no dynamics; it restated the scorecard
as the checks were registered (4.2), added a table of the default world under fixed conditions (4.5), a ninth headline
claim, H9, for the coexistence result (3.3), a reported row for V1's time in the field's unit (4.1), and a second code
review, whose main finding, a defect in the order of posts within a day, it sized with a diagnostic build and did not
fix (4.6). Earlier values are in earlier versions of this file (git history) and in the history lines of 4.2.

Milestone 7 (round 6; labs #65 to #72, hub #31), of 2026-11-29 and 30, is a model round. It began with the owner's
decisions on round 5's open questions: the browser build starts with 2,000 people, at speed Max, playing as soon as the
page has loaded (lab #65); front design 34 of the r8 atlas became the named preset `coexistence`, "Coexistence design
found", H9's design (lab #66); H8 left the headline claims, so the battery is H1 to H7 and H9 (lab #67); and facts 1
and 3 were re-derived from the field (lab #68). The round then fixed the order of posts within a day exactly as round
5's diagnostic had done (lab #69), refitted in lab #40's order (lab #70: `exposure_contagion` 0.29 to 0.30, `time_cost`
0.03 to 0.07, `subscription_uptake` 0.1235 to 0.1475, V1's dose 0.27 to 0.24; price, `living_income`, opening factor and
Outrage's base toxicity unchanged), regenerated the atlas and the `max-engagement` preset (lab #71), and ran the full
chain at the final constants (lab #72): V1 to V10 read once, the conditions table again and all three robustness
batches. One declaration came after its value was known: fact 3's new polarisation check became a known limit (2.2).
Every number of this round comes from the binary `exports/robustness/bin/incentive-r10`, with its SHA-256 beside it
(2.8); the working notes are `exports/analysis-r10/notes.md`. Round 5's value stands beside the new one, marked
"round 5" or "r5". For the sampled worlds, which round 5 ran only for the headline claims on a second sample, round 4's
runs on the same worlds (`r8-*`) stand beside them, marked "round 4" or "r4". Where a passage kept as history says "this
round", it names the round it was written in.

Milestone 8 (round 7; labs #73 to #76, hub #33), of 2026-11-30, changed no simulated number; it added measurements and
recorded the owner's decisions on round 6's open questions (`exports/analysis-r11/notes.md`). Lab #73 measured fact 1's
size in the field's two designs, both passes, and made the whole-world ratio a reported row (2.2, 3.1); lab #74
measured the bots' share of the integrity preset's feed at round 6's constants (4.6, 9); lab #75 states harm claims
per component, under the owner's rule (3.3); lab #76 records the decisions on fact 3's polarisation and the users target
(3.1, 3.2) and section 8. Its controls passed: every facts check of round 6 has exactly the same per-seed values on
seeds 1 to 16, and the regenerated report (`exports/report-r11/report.md`) equals round 6's but for its new rows. Its
numbers come from the binary `exports/robustness/bin/incentive-r11`, with its SHA-256 beside it. Every other number in
this document is round 6's.

Milestone 9 (round 8; labs #77 to #80, hub #34), of 2026-11-30, changed no default and refitted nothing
(`exports/analysis-r12/notes.md`). Lab #77 made Outrage's level two world assumptions, neutral at their defaults:
people's taste for writing Outrage (`world.outrage_preference`, default 0) and Outrage's toxicity
(`world.outrage_toxicity`, default 0.28, the constant it replaces; model.md 4.1, 7.5, 11). Its control passed: at the
defaults all 18 facts rows reproduce round 7's per-seed values on seeds 1 to 16 exactly, and the report on seeds 1 to 8
is identical to round 7's. Lab #78 brought the Outrage level down to the field's in a diagnostic without refits and
read the facts and the headline claims once there (4.7): no headline verdict changes, five facts verdicts do. Lab #79
searched the literature for the bots' share of what people see and found no figure that counts (4.6, 9). Section 8
records what became of round 7's recommendations and gives the new list. Round 8's numbers come from the binary
`exports/robustness/bin/incentive-r12`, with its SHA-256 beside it, and are marked as the diagnostic's; every other
number is as the paragraph above says.

Milestone 10 (round 9; labs #81 to #83, hub #35), of 2026-11-30, is a measurement round: it fixed C4 (lab #81). The harm
index's fifth component, wrongful sanctions per 1,000 users, counted the classifier's false positives on every post, bot
posts included, while their cost reaches people only; it now counts those on people's posts (`people_false_positives`;
model.md 6.7, 9.3, 16), and `false_positives`, which H3 reads, stays every post's. Every harm number was measured again
(lab #82): the report, the headline claims at the defaults, under the nine conditions and in round 6's sampled worlds on
the same worlds and seeds, the frontier on seeds 33 to 48 and the full-size runs on seeds 9 to 16; the atlas's Pareto
front and Goodhart files were re-measured and its map searched again. Its controls passed: outside the three harm
metrics nothing moved, the facts reproduce round 8's per-seed values on seeds 1 to 16 (18 of 18 rows) and V1 to V10
round 6's (844 of 844 numbers), since neither reads the harm index (`exports/analysis-r13/notes.md`). No verdict at the
defaults or under the conditions changes; two comparisons of the report change theirs (rows 3 and 23, model.md 13.3),
and H9's harm check against the engagement ranking holds in 70% of the revised worlds instead of 89% (6.7). Round 9's
runs come from the binary `exports/robustness/bin/incentive-r13`, with its SHA-256 beside it. Every harm number of this
document is at the corrected index except in records marked as earlier (the history sections of 8, round 5's columns,
the diagnostic of 4.7); every other number is as the paragraphs above say.

The differences against earlier rounds do not come from new worlds or seeds. Every sampled world keeps round 4's
position in the hypercube and round 4's seeds (sample seed 1), but runs with the order of posts within a day fixed and
at lab #70's constants, and the plausible ranges of the refitted constants follow the defaults (2.6), so a difference
mixes the model change with the ranges. With other dynamics the same seed gives another history, so shifts of a few
points in a hold share lie within the noise of 100 to 240 worlds (about 3 to 5 points for one standard error). Facts 1
and 3 changed their checks (lab #68), so their item shares do not compare with round 4's. Every number names the file it
comes from; the files sit under the gitignored `exports/` folder and the commands of 2.8 regenerate them.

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

The analysis ends in an overall assessment with its conditions attached (section 7), in what happened to round 6's
recommendations and the new ones (section 8), and in the limits of this validation (section 9).

## 2. Method

### 2.1 In-sample and out-of-sample

In-sample checks were used in tuning, so passing them shows the calibration: the seven stylized facts of sections 13.4
and 15 of model.md (since lab #73 15 required checks, one known limit and two reported rows; from lab #68 13 required
checks, two known limits and one reported row; 14 required checks before), the calibration targets of 13.2, among them
since lab #40 the toxic share under the integrity preset, and the headline claims H1 to H7 and H9
(`crates/incentive-core/src/headline.rs`; 16 required checks), which are the exhibit claims of 13.3 and, since lab #59,
the coexistence claim of 13.7 written as band checks. Lab #67 retired H8 from the headline claims; the ids stay, and its
last record is kept as history (3.3). H9 is in sample in a stronger sense than the others: its design, since lab #66 the
preset `coexistence`, was found by search in the default world, and its bands were fixed with the default world's values
known (2.2, 3.3). The held-out regretted share of 13.4 was named before tuning and never tuned on; it is reported with
the in-sample results because it belongs to the calibration record.

Out-of-sample checks are the battery V1 to V10 (`crates/incentive-core/src/validation.rs`, run by `incentive validate`):
ten field findings, none used in calibration. Since milestone 6 the battery prints 23 checks: 21 required, one known
limit (V3's own toxicity) and one reported row that is not required (V1's time in the field's unit, lab #62; 2.5);
milestone 7 added no check out of sample. Since
lab #48 two of the required checks, V2's and V10's informedness checks, are judged in direction only (2.5). Sources and
quotes are in `exports/research-validation/notes.md` and `exports/research-2026-11-26/notes.md`; milestone 5's search
for new checks is in `exports/research-r8/notes.md`, and milestone 6's search for the sources of fact 1's band and fact
3's bound in `exports/research-r9/notes.md`, from which lab #68 re-derived both checks.

### 2.2 Pre-registration

Lab issue #31 fixed the out-of-sample checks and their bands from the literature before any run (its comment of
2026-11-26, 22:30). The bands are relative changes unless the field gives standard deviations. An amendment at 22:35,
also before any V run, moved every check onto the integrity preset (2.3). Milestones 2, 3, 5, 6, 7 and 8 kept every
band out of sample; milestone 4 changed two, after their results had been seen (below).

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
  dynamics is reported and not fixed in that round. Its size is read from a diagnostic build that is not shipped, with
  the constants not refitted (4.6).

Milestone 7 (rules on labs #65 to #72, fixed on 2026-11-29 between about 21:20 and 21:40 UTC, before any run of the
round) changed the model and refitted it; V1 to V10 were read once, at the end:

- **Lab #65, the browser defaults.** 2,000 people, speed Max, playing as soon as the page has loaded; the native app
  keeps its paused start at speed Five. No run decides it.
- **Lab #66, the coexistence preset.** The levers of front design 34 of the r8 atlas as the preset `coexistence`, named
  "Coexistence design found"; H9's design stays this one at a new atlas.
- **Lab #67, H8 retired.** The headline battery is H1 to H7 and H9, 16 required checks; the ids stay. H8's last record
  is kept as history, and the see-less penalty is reported as a finding at the final constants (3.3).
- **Lab #68, facts 1 and 3 from the field.** Fact 1's outrage check became two: (1a) a required check of direction, the
  same difference of Outrage impressions, engagement ranking minus chronological, with the band above 0; and (1b) a
  known limit, the ratio of the two, against the field's ratios of 1.0 to 1.8 (Milli et al. 1.19 to 1.41, Guess et al.
  1.78 on Facebook and about 1.0 on Instagram, Bouchaud et al. 1.49; 3.1). The reflective-value check is unchanged.
  Fact 3's polarisation check became the field's design and unit: the treated's polarisation change on the switch
  design's two arms, chronological minus placebo, in SDs, band -0.03 to +0.03 (Guess et al. 2023, Facebook, from a
  secondary compilation), required when fixed; the day-90 whole-platform comparison (bound 0.05, no derivation) is
  reported only. The rationale was fixed with the rule: the round does not recalibrate hostility, because with
  hostility's appeal at 0 fact 2's rise fails (4.5), so the field's size for fact 1 needs a change to the model's
  structure, an open decision for the owner.
- **Lab #69, the order of posts within a day.** Each post gets a fixed pseudo-random place within its day,
  `day_slot(post) = splitmix64(post)`, then the post id, the same for every viewer, in the chronological feed and in
  the newest-first cut of in-network candidates (one shared comparator): exactly round 5's diagnostic (lab #64, 4.6).
  The build of labs #65 to #68 reproduced every run of round 5's binary byte for byte; the order fix reproduces
  lab #64's diagnostic binary byte for byte on reduced runs (`exports/recs7/tooling/identity.log`).
- **Lab #70, the refits,** in lab #40's order on seeds 1 to 8 at full size (`exports/recs7`; model.md 13.2). The profile
  step: at round 5's constants on the fixed order the integrity preset's toxic share read 0.0412, inside 2.2% to 4.2%,
  so Outrage's base toxicity stays 0.28. The contagion against the causal relative risk of 1.6: 0.30 gives 1.610, so
  `exposure_contagion` moved from 0.29 to 0.30. The fixed point of fact 6, fact 7, R2, R1 and the creators' living
  share converged in four rounds without the cycle-break rule: `time_cost` 0.07, `subscription_uptake` 0.1475, price
  2.03, `living_income` 0.025 and the opening factor 0.15. The doses from their dose lines alone (below). The revised
  tier ranges are kept (0.1475 lies inside 0.021 to 0.253); the plausible ranges follow the defaults (2.6).
- **Lab #71, the atlas and `max-engagement`.** The atlas regenerated with the README's commands; `max-engagement`
  picked by hub #23's rule on seeds 9 to 16 at full size: the new atlas's front design 64, with the outgoing preset
  (front design 64 of the r8 atlas) second and not separable from it. The sets level at the top by lab #60's rule, and
  the frontier on seeds 33 to 48 again (3.3).
- **Lab #72, the chain and this document.** V1 to V10 on 16 seeds, read once after every constant and preset was
  fixed; lab #58's conditions table again; the three robustness batches on sample seed 1; the report on seeds 1 to 8.
  The issue registered this update: the scorecard as registered first, then the later rules; the facts with lab #68's
  checks; H8's retirement; what the order fix moved against round 5.

One declaration is post hoc. After the refits fact 3's new polarisation check read -0.0392 (-0.0510 to -0.0273) on
seeds 1 to 8 and -0.0393 (-0.0491 to -0.0296) on 16, undecided with its mean outside the band; before the order fix it
had read -0.0131 (lab #63). Asked with three options (a known limit; a new calibration target for `polarisation_rate`;
the check kept required with a failing test), the owner made it a known limit, declared on lab #68 after the value was
known. Fact 3's required checks are now its time check and its two exposure checks. After the chain, H9's check labels
were renamed from "design 34 / ..." to "coexistence design / ...", because front design 34 of the new atlas is another
design; the change is text only, and the chain's files keep the old labels.

Milestone 8 (rules on labs #73 to #76, fixed on 2026-11-30 before any build or run of the round, after the owner had
accepted hub #32's recommendations) tuned nothing and changed no constant, band or default:

- **Lab #73, fact 1 in the field's designs.** The whole-world ratio (fact 1's second check, 8.74 on seeds 1 to 16)
  became a reported row on design grounds, whatever the new checks would read, because no field study measured whole
  worlds. Two required checks were added, declared post hoc (the whole-world value was known, these were not), last
  in fact 1's list so that the other checks keep their numbers, band 1.0 to 1.8 each, the field's ratios (3.1):
  (1d) Milli et al.'s design, the Outrage share of the served feed over that of a shadow chronological feed of the
  same viewers on the same days in the engagement-ranking world, pooled over the summary window; (1e) Guess et al.'s
  design, fact 3's switch on the integrity preset, the treated's Outrage share ranked (placebo) over chronological
  (real) on the last day. The shadow feed is measurement only, behind a run setting that is off by default (model.md
  9.2). The outcome rule: a failure of either sends the choice of a structure to the owner before any model round;
  passes or undecided verdicts mean no structural change. The control, fixed with it: every existing facts check on
  seeds 1 to 16 must equal round 6's per-seed values (`exports/robustness/r10-c0-baseline/checks.csv`) exactly. One
  run decides, the facts battery on the default world (2.8).
- **Lab #74, the bots' share.** The bots' share of the treated's impressions in V5's two arms at round 6's constants,
  seeds 1 to 16, by round 5's method, both configurations written afresh from the current defaults; no band and no
  target in the round, the reading to the owner (4.6).
- **Lab #75, harm claims per component** (the owner's decision): a claim says that a design does less or more harm only
  when all five components of the harm index agree (toxic share, harassment per 1,000 users, misinformation share,
  polarisation growth, wrongful sanctions per 1,000 users); otherwise it names the components that move the other way.
  The index stays the app's meter; its scales are presentation choices, not measurements; no new scales. C4 waits for
  the next chain, because it moves every harm number (done in round 9, labs #81 to #83, 8.1). A measurement-only metric
  `wrongful_per_1000` and a report row for it; the report regenerated once on seeds 1 to 8, every other row to equal
  round 6's (a second control).
- **Lab #76, the documents** and the owner's decisions of 2026-11-30: fact 3's polarisation stays a known limit and
  the calibration target for `polarisation_rate` is dropped (3.1); the users target is accepted as registered and
  becomes a constraint with a margin on 16 seeds at the next fixed point (3.2).

Both controls passed: all 16 facts checks of round 6 have exactly the same per-seed values, only the whole-world row's
kind changed (`exports/analysis-r11/scripts/control_facts.py`); the report equals round 6's but for the new wrongful
rows and fact 1's rows, and the nine presets' summaries on seeds 1 to 8 print exactly as round 6's report (0
mismatches of 63). The builder's small run (300 people, 60 days, seeds 1 and 2) equals round 6's binary in all 196 old
columns. Two readings are disclosed (lab #73). First, the builder's first run of the old integration test (600
people, 120 days, seeds 1 to 4, so 30 ranked days before the switch) computed the new checks before the test was
trimmed and showed (1e) at 2.03 (sd 0.27); not the registered size, and nothing changed after it. Second, the report
read both new checks on seeds 1 to 8 after the registered verdicts had decided the outcome (3.1). The integration
test now judges fact 1's first three checks on its first two variants, as before lab #73.

Milestone 9 (rules on labs #77 to #79, fixed on 2026-11-30 before any build or run of the round, after the owner had
agreed to hub #33's recommendation) changed no default, band or check and refitted nothing:

- **Lab #77, the Outrage level as two world assumptions,** neutral at their defaults and held by the robustness runs
  (model.md 7.5, 11). The control, fixed with it: the facts on seeds 1 to 16 at the defaults equal round 7's per-seed
  values exactly (`exports/robustness/r11-facts`) and the report on seeds 1 to 8 equals round 7's; a difference stops
  the round. It passed (4.7).
- **Lab #78, the Outrage-level diagnostic.** Two anchors, a step that moves only the two new assumptions, one reading
  of the facts and of H1 to H7 and H9 on seeds 1 to 16 and of the nine presets on seeds 1 to 8, V1 to V10 unread. The
  outcome rule, deciding nothing by itself: if every check of H1 to H7 and H9 keeps its interval verdict, the texts say
  that the headline claims survive a field-anchored Outrage level in a diagnostic without refits and the absolute
  level stays a documented limit; if any headline check changes its verdict, a model round with the re-anchored level
  goes to the owner. The step was amended once on the issue, after the registered bisection had failed and before the
  scan and any reading of facts or claims (4.7).
- **Lab #79, the bots' share of exposure.** A search for a published share of what users of a mainstream platform see
  (impressions, exposures or timeline items) that automated or inauthentic accounts wrote, in a general feed; shares of
  accounts or posts count as context only. A figure that counts would go to the owner as a candidate in-sample target;
  none means no target (4.6).

Two checks need a dose, set as manipulation checks, not outcomes. V1's same-group down-ranking penalty is calibrated so
that the treated's same-group impression share falls by a third, as in the field (53.7% to 36.2%), and V3's hiding
threshold so that about 7% of the treated's impressions are hidden. Lab #70 re-set both at its constants on lab #31's
grids: V1's penalty moved from 0.27 to 0.24 (-0.3329 on 8 seeds, interval -0.3636 to -0.3025; at 0.27 the fixed order
gave -0.370), and V3's threshold stayed at 0.56 (0.0562, 0.0494 to 0.0631; the grid of 0.02 cannot come closer to
0.07). On 16 seeds they give -0.3075 (95% interval -0.351 to -0.263) and 0.0535 (0.050 to 0.057) under the integrity
preset, and -0.301 and 0.1875 under the engagement ranking (`exports/validation-r10/validation.md`; round 5 -0.311 and
0.0652). V4's friction dose does not map onto the field's accuracy prompt, so V4 judges direction only.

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
claims on 8 (lab #70's runs) and, since lab #46, also on 16 as the default world of the robustness runs. Round 6's
8-seed run of the headline claims was made before lab #71, so its H9 compares with the outgoing preset (3.3). The
verdict judges the 95% t-interval of the per-seed effect: PASS when it lies inside the band, FAIL when it lies wholly
outside, UNDECIDED when it crosses a bound. Seed means are reported beside the intervals. A known limit is reported and
not required; since lab #73 there are two, fact 3's polarisation in the field's design and V3's own toxicity (fact 1's
whole-world ratio was a third from lab #68 to lab #73). So is a reported row: a check printed with its band and its
verdict whose verdict enters no count. There are three. V1's time in SDs is a row of the battery (the code marks it
`reported_only`, beside `known_limit`) and is declared post hoc (lab #62). Fact 3's day-90 comparison of whole platforms
has been a reported row of the facts battery since lab #68; until then it was a required check. Fact 1's whole-world
ratio has been one since lab #73; it keeps its band for display, as the day-90 row keeps its tolerance. Lab #63's
reading of fact 3's polarisation on the switch design, a script at round 5's constants, became lab #68's check (3.1).

Ratio convention (lab #39), one for every check of the battery, the facts and the headline claims: a ratio, relative
change or elasticity effect is a ratio of seed means, the mean of one arm over the mean of the other on paired seeds.
Its 95% interval and its verdict are of the per-seed values (`a / b` on each seed), so the interval's centre, the mean
of the per-seed ratios, can differ from the effect; `validation.json` and `facts.json` keep both (`effect` and
`interval.mean`). Within one run, V6, V7 and V8 pool their counts over the summary window (a ratio of sums, not a mean
of daily ratios), and the feed experiments' shares and reach measures pool over the treated group and the experiment's
days. The old means of daily ratios are printed as other measures, not judged.

An effect in standard deviations divides by the "SD used", which `incentive validate` prints with it: the participants'
spread at the experiment's start, the mean over the seeds of the SD in the effect's first arm. At the defaults it
is 0.2194 for polarisation (V1, V10), 0.2316 for affective polarisation (V2), and 0.0228 and 0.0223 for informedness
(V2, V10) (`exports/validation-r10/validation.md`). The raw change is printed beside it.

The direction rule (lab #48, decided 2026-11-28, 09:04, before any rerun and after both results had been seen): V2's and
V10's informedness checks have the band "below 0, open below" on the SD effect, whose sign is the raw change's, and
their labels end "judged in direction"; the SD effect and the raw change stay reported. The reason: no field study gives
a raw change of informedness; the field reports standardised effects on knowledge indices across very different people,
while the model's informedness spreads by only about 0.02 at the defaults, so an effect in the model's SDs does not map
onto the field's (4.3). Because the rule was set with both results known, neither check counts as a genuine test any
more, and the scorecard gives the genuine tests both under lab #31's bands and after this change (4.2).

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
  lab #70 moved (`exports/robustness/r10-plausible/summary.md`): `time_cost` 0.0467 to 0.105 around 0.07,
  `exposure_contagion` 0.2 to 0.45 around 0.30 and the uptake scale 0.0983 to 0.2213 around 0.1475; the price stays
  1.353 to 3.045 around 2.03. Round 4's ranges were 0.02 to 0.045, 0.193 to 0.435 and 0.0823 to 0.1853.
- **Global (exploration):** 240 worlds on a Latin hypercube over the revised ranges of model.md section 11, with
  `bot_strategy` drawn uniformly: 39 documented, 5 scaled, 4 default/3 and 2 population ranges by lab #31's rule, and
  three judgement ranges (`leave_threshold` -0.1 to 0.1, `exposure_contagion` 0 to 0.58, `outgroup_like_cut` 0 to 1).
  Two documented ranges moved at milestone 5: the tier's price and uptake scale were written for hub #23's defaults
  (1.87 and 0.0585) and kept since; lab #50's uptake scale, 0.1235, left its range of 0.01 to 0.12, so lab #31's rule
  scaled both by the code default over hub #23's, to 1.086 to 4.342 and 0.02111 to 0.2533 (model.md 11). Lab #70 kept
  these revised tier ranges, since its uptake scale, 0.1475, lies inside them. The contagion's judgement range, set by
  lab #38's rule as off to twice the default, is 0 to 0.58 in round 6's runs as in round 4's (twice round 4's 0.29;
  lab #70's default is 0.30; `exports/robustness/r10-global/summary.md`).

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
(`exports/analysis-r10/scripts/living.py`, from round 4's script).

### 2.8 Files and commands

| Material | Files |
| --- | --- |
| Validation at the defaults, 16 seeds | `exports/validation-r10/validation.md`, `validation.json`; doses in |
| | `exports/validation-r10.log` |
| Facts, H1 to H7 and H9 at the defaults, 8 seeds (lab #70) | `exports/recs7/final/facts.txt`, `final/headline.txt`, and |
| | their folders; H9 there against the outgoing preset |
| Facts and claims at the defaults, 16 seeds | `exports/robustness/r10-c0-baseline/` |
| The refits, the identity checks, the integrity preset on 16 seeds (lab #70) | `exports/recs7/`, `recs7/tooling/identity.log`, |
| | `recs7/final-int16.txt` |
| The atlas, the presets, the full-size runs (lab #71) | `exports/atlas-r10/` |
| The engagement frontier on seeds 33 to 48 | `exports/analysis-r10/frontier/` |
| The see-less penalty at the final constants | `exports/analysis-r10/seeless/s1-8.txt` |
| Revenue at the final constants | `exports/analysis-r10/revenue/` |
| V7 as registered | `exports/analysis-r10/v7-as-registered.txt` |
| The claims at the integration test's size | `exports/analysis-r10/headline-test-size/` |
| Calibration report (model.md 13.3 to 13.6) | `exports/report-r10/report.md` |
| The default world under fixed conditions (lab #58 again) | `exports/robustness/r10-c0-baseline` to `r10-c9-noleave`; |
| | `exports/analysis-r10/conditions.txt`, `conditions.json`, `conditions-table.md` |
| Local noise, 100 worlds | `exports/robustness/r10-local/` |
| Plausible ranges, 200 worlds | `exports/robustness/r10-plausible/` |
| Revised ranges, 240 worlds | `exports/robustness/r10-global/` |
| Round 6's analysis of the worlds | `exports/analysis-r10/worlds.txt`, `w-*.txt`, from `exports/analysis-r10/scripts/` |
| Milestone 7's notes | `exports/analysis-r10/notes.md` |
| Round 7 (milestone 8): the facts on 16 seeds with fact 1's new checks (lab #73) | `exports/robustness/r11-facts/`, |
| | `exports/robustness/r11-runs.log`, binary `exports/robustness/bin/incentive-r11` |
| Round 7: the audit's shares, the bots' share, harm per component (labs #73 to #75) | `exports/analysis-r11/audit-er/`, |
| | `v5/`, `bots.txt`, `harm-components.txt`, `harm-coexistence-vs-max.txt`, `presets/`, `presets-components.txt` |
| Round 7's report, seeds 1 to 8 (lab #75) | `exports/report-r11/report.md` |
| Milestone 8's notes | `exports/analysis-r11/notes.md` |
| Round 8 (milestone 9): the control, the step and the scan (labs #77 and #78) | `exports/robustness/r12-control-facts/`, |
| | `exports/report-r12/`, `exports/analysis-r12/step.out`, `step.log`, `scan.out`, `scripts/`; binary `exports/robustness/bin/incentive-r12` |
| Round 8: the diagnostic's reading (lab #78) | `exports/robustness/r12-diag-facts/`, `r12-diag-headline/`, |
| | `exports/analysis-r12/presets-diag/`, `verdicts.txt`, `presets-levels.md`; commands in `exports/robustness/r12-runs.sh` |
| Round 8: the bots' share in the literature (lab #79) | `exports/analysis-r12/bots-literature.md` |
| Milestone 9's notes | `exports/analysis-r12/notes.md` |
| Round 9 (milestone 10): the controls of C4 (lab #81) | `exports/analysis-r13/builder-check/`, |
| | `exports/robustness/r13-control-facts/`, `exports/validation-r13/`; binary `exports/robustness/bin/incentive-r13` |
| Round 9: the atlas re-measured, the map searched again (lab #81) | `exports/analysis-r13/atlas-remeasure.log`, |
| | `atlas-map.log`, the re-binned old map in `atlas/` |
| Round 9's report and its changed rows, seeds 1 to 8 (lab #82) | `exports/report-r13/report.md`, |
| | `exports/analysis-r13/report-diff.md` |
| Round 9: the headline claims at the defaults and under the conditions | `exports/robustness/r13-c0-baseline` to |
| | `r13-c9-noleave`; `exports/analysis-r13/conditions.txt`, `headline8-r13.txt`, `presets/` |
| Round 9: the headline claims in the sampled worlds | `exports/robustness/r13-local/`, `r13-plausible/`, |
| | `r13-global/`; `exports/analysis-r13/batches-r13.txt`, `w-tables-r13.txt`, `w-classes-r13.txt`, `prcc-r13.txt`, `botsplit-r13.txt` |
| Round 9: frontier, seeds 9 to 16, harm per component, polish (lab #82) | `exports/analysis-r13/frontier/`, `full/`, |
| | `reduced/`, `revenue/`, `harm-r13.txt`, `pick-r13.txt`, `atlas916-r13.txt`, `polish1/`; scripts in `scripts/` |
| Round 9's commands | `exports/robustness/r13-runs.sh`, `exports/analysis-r13/run-seeds916.sh` |
| Milestone 10's notes | `exports/analysis-r13/notes.md` |
| Round 5 (milestone 6): runs, diagnostic, analysis | `exports/robustness/r9-*`, `exports/recs6/`, `exports/analysis-r9/` |
| Round 4 (milestone 5): runs and analysis | `exports/validation-r8/`, `exports/robustness/r8-*/`, `exports/analysis-r8/` |
| Research for new checks, fact 1's and fact 3's sources (labs #52, #53, #55, #63) | `exports/research-r8/notes.md`, |
| | `exports/research-r9/notes.md` |
| The review and the code review (labs #56, #64) | `exports/review-2026-11-29/review.md`, `code-review.md` |

Each robustness folder holds `summary.md`, `summary.json`, `checks.csv` (with the per-seed effects), `worlds.csv` and
`worlds.json`. Round 6's scripts in `exports/analysis-r10/scripts/` are round 4's and round 5's, pointed at the r10
runs: `worlds.py` (round 6 against round 4 on the same worlds, the headline also against round 5's second sample, and
the living platforms of lab #49; `worlds.txt`), `compare.py` (every check with its drivers, round 4 beside it;
`w-compare.txt`), `tables.py` (`w-tables.txt`), `classes.py` (robust against pooled classes; `w-classes.txt`),
`top3.py` (`w-top3.txt`), `living.py` (`w-living.txt`), `degenerate.py` (`w-degenerate.txt`), `conditions.py` and
`conditions_md.py` (the conditions table), `frontier.py` and `pick.py` (lab #71). Run them from the repository root with
`python3 -I`. Every CLI run of the chain went through `taskset -c 0-7 nice -n 19 ionice -c 3`
(`exports/robustness/r10-chain.sh`, with `BIN` the binary named above, built with `-p incentive-cli` from the final
tree; 2026-11-29 23:05 to 2026-11-30 08:58, every step exit 0, `exports/robustness/r10-chain.log`):

```text
$BIN validate --seeds 16 --out exports/validation-r10
$BIN robustness --mode local --worlds 0 --reference-seeds 16 --battery all --out exports/robustness/r10-c0-baseline
$BIN robustness --mode local --worlds 100 --seeds 2 --seeds-noisy 4 --seeds-noisiest 8 --reference-seeds 16 \
  --sample-seed 1 --battery all --out exports/robustness/r10-local
$BIN robustness --mode global --ranges plausible --worlds 200 --seeds 2 --seeds-noisy 4 --seeds-noisiest 8 \
  --reference-seeds 16 --sample-seed 1 --battery all --out exports/robustness/r10-plausible
$BIN robustness --mode global --ranges revised --worlds 240 --seeds 2 --seeds-noisy 4 --seeds-noisiest 8 \
  --reference-seeds 16 --sample-seed 1 --battery all --out exports/robustness/r10-global
```

Each condition adds its options to the baseline command and writes its own folder under `exports/robustness/`:

| Folder | Battery | Options added |
| --- | --- | --- |
| `r10-c0-baseline` | all | none |
| `r10-c1-n1000` | all | `--population 1000` |
| `r10-c2-n4000` | all | `--population 4000` |
| `r10-c3-d180` | headline | `--days 180` |
| `r10-c4-d730` | headline | `--days 730` |
| `r10-c5-noadapt` | all | `--set world.learning_rate=0 --set world.imitation_rate=0 --set world.exposure_contagion=0 --set world.intensity_rate=0 --set world.evasion_rate=0` |
| `r10-c6-noappeal` | all | `--set world.outrage_appeal=0` |
| `r10-c7-bots10` | all | `--set population.bot_share=0.005` |
| `r10-c8-nohabit` | all | `--set world.habit_gain=0` |
| `r10-c9-noleave` | all | `--set world.churn_base=0 --set world.harassment_exit=0 --set world.reputation_sensitivity=0` |

Round 7's registered run of fact 1's new checks was `$BIN robustness --mode local --worlds 0 --reference-seeds 16
--battery facts`, with `BIN` the round 7 binary named above (lab #73); its other runs are named in the notes. The
neutral-order column of round 5 has no successor: the neutral order is now the model. The 8-seed facts and headline
claims are lab #70's runs (`incentive facts --seeds 8`; `incentive robustness --battery headline --worlds 0 --seeds 8`),
and the report is `incentive report --seeds 1..8` (model.md 13.3), run at the end of the chain. The frontier and the
revenue runs are `incentive run` on the atlas configurations, the see-less runs `incentive compare`. Round 5's commands
(among them the diagnostic build `exports/recs6/c1-diag/`, not shipped) and round 4's are in their versions of this
section (git history).

## 3. In-sample fit

### 3.1 Stylized facts

The facts at lab #70's constants (model.md 13.4) with lab #68's checks and lab #73's: lab #70's 8 paired seeds
(`exports/recs7/final/facts.txt`), the same checks on seeds 1 to 16, the default world of round 6's conditions table
(`exports/analysis-r10/conditions.txt`), and round 5's 16-seed effect. Lab #73's two checks come from round 7's
registered run on seeds 1 to 16 (`exports/robustness/r11-facts`) and, on 8 seeds, from round 7's report
(`exports/report-r11/report.md`), read after the registered verdicts; round 7's control found every other check's
per-seed values unchanged. Every interval passes but those marked U,
undecided, or named a known limit or a reported row. Every row is for 2,000 people and 365 days; what the size and the
mechanisms do to the facts is at the end of this section.

| Fact | Check | Band | 8 seeds (95% interval) | 16 seeds (95% interval) | Round 5, 16 seeds |
| --- | --- | --- | --- | --- | --- |
| 1 | (1a) Outrage impressions, ER minus chronological | above 0 | 0.593 (0.547 to 0.638) | 0.593 (0.563 to 0.623) | 0.576, U on its old band 0.15 to 0.6 |
| 1 | (1b) Outrage impressions, ER over chronological, whole worlds (reported since lab #73; a known limit before) | 1.0 to 1.8, reported | 8.48 (7.67 to 9.78), outside | 8.74 (8.21 to 9.72), outside | 9.2 on 8 seeds, not a check |
| 1 | (1c) Reflective value per impression, chrono minus ER | 0.05 to 0.4 | 0.222 (0.192 to 0.252) | 0.221 (0.201 to 0.240) | 0.241 |
| 1 | (1d) Outrage share, served over the same viewers' chronological feed at the same moment (Milli et al.'s design, lab #73) | 1.0 to 1.8 | 1.439 (1.343 to 1.535), read after | 1.436 (1.387 to 1.486) | - |
| 1 | (1e) Outrage share of the switched group, ranked with integrity over chronological, last 90 days (Guess et al.'s design, lab #73) | 1.0 to 1.8 | 1.682 (1.556 to 1.853), U, read after | 1.668, per-seed ratios 1.680 (1.610 to 1.750) | - |
| 2 | Rise of the Outrage share of posts under ER | 0.01 to 0.15 | 0.144 (0.127 to 0.161), U | 0.141 (0.131 to 0.152), U | 0.110 |
| 2 | That rise minus the rise without learning | 0.01 to 0.15 | 0.104 (0.088 to 0.119) | 0.102 (0.091 to 0.112) | 0.072 |
| 3 | Time spent, chronological over ER | 0.4 to 0.9 | 0.566 (0.552 to 0.581) | 0.563 (0.555 to 0.572) | 0.583 |
| 3 | Polarisation, switch, chrono minus placebo, SDs (known limit, post hoc) | -0.03 to 0.03 | -0.039 (-0.051 to -0.027), U (limit) | -0.039 (-0.049 to -0.030), U (limit) | -0.013 (-0.023 to -0.003), reported |
| 3 | Polarisation difference at day 90 (reported) | below 0.05 | 0.044 (-0.051 to -0.036), U | 0.044 (-0.048 to -0.040) | 0.046, then required |
| 3 | Toxic share, switch, chrono over integrity | 0.5 to 0.9 | 0.771 (0.655 to 0.877) | 0.798 (0.732 to 0.879) | 0.699 |
| 3 | Misinformation share, switch, same | 1.05 to 3 | 1.091 (1.025 to 1.155), U | 1.085 (1.042 to 1.129), U | 1.825 |
| 4 | Largest cascades, depth cap 1 over none | 0.3 to 0.85 | 0.786 (0.761 to 0.812) | 0.785 (0.770 to 0.802) | 0.793 |
| 5 | Vulnerable who left, trolls 0.12 minus 0.03 | 0.03 to 0.3 | 0.107 (0.077 to 0.136) | 0.082 (0.059 to 0.104) | 0.097 |
| 6 | Break group's wellbeing, SDs | 0.02 to 0.25 | 0.069 (0.012 to 0.125), U | 0.062 (0.030 to 0.093) | 0.060 |
| 7 | Time a day, off minus placebo, SDs | -0.4 to 0.1 | -0.160 (-0.174 to -0.146) | -0.163 (-0.170 to -0.156) | -0.168 |
| 7 | Sessions a day, off minus placebo, SDs | -0.4 to 0.1 | -0.319 (-0.336 to -0.301) | -0.324 (-0.335 to -0.314) | -0.326 |
| 7 | Wellbeing, off minus placebo, SDs | -0.15 to 0.15 | -0.002 (-0.004 to 0.000) | -0.003 (-0.005 to -0.002) | -0.003 |

All 15 required checks hold on the seed means. On 8 seeds (the report's line) 11 pass on their intervals and 4 are
undecided: fact 2's rise (at its upper bound 0.15), fact 3's misinformation ratio (at its lower bound 1.05), fact 6 and
(1e); none fails. On 16 seeds 13 pass and 2 are undecided, the rise and the misinformation ratio; fact 6 and both new
checks pass, none fails (round 6, before lab #73: 11 and 2 of 13; round 5: 13 of 14 passed, fact 1's old outrage check
undecided on its upper bound). The known limit, fact 3's polarisation, is undecided on both, and the two reported rows
are fact 1's whole-world ratio and fact 3's day-90 comparison. The day-90 row is printed with its sign and judged on its
size, as before. What moved against round 5:

- **Fact 3's misinformation ratio fell from 1.82 to 1.09,** to the edge of its band. Round 5's diagnostic had predicted
  1.07 under the neutral order before the refits (4.6). So "more misinformation under a chronological feed" keeps its
  direction (above 1 on every interval) and loses most of its size: most of round 5's ratio was the order of posts
  within a day.
- **Fact 2 grew:** the rise from 0.110 to 0.141 and the learning check from 0.072 to 0.102, with the stronger contagion
  of lab #70 (0.30) and the fixed order. The rise now sits at the band's upper bound.
- **Fact 1's difference grew from 0.576 to 0.593.** It passes its new band of direction; its whole-world ratio, 8.74
  times the chronological feed's Outrage on 16 seeds, was round 6's known limit against the field's 1.0 to 1.8 and
  is a reported row since lab #73, whose checks in the field's designs pass (below).
- **Fact 3's polarisation in the field's design** read -0.0131 SD under the shipped order (lab #63) and reads -0.039
  after the order fix and the refits, its mean outside the band; it is a known limit by the owner's decision (2.2).
- **Fact 6 is the value of time's fit again** (`time_cost` 0.07, fitted on seeds 1 to 8 by lab #70's fixed point; 2.2),
  so its pass shows the calibration, not a test; fact 7's use checks were tuned on likewise. Round 5's diagnostic had
  shown fact 6 at -0.038 under the neutral order before refitting; the refit moved `time_cost` from 0.03 to 0.07 to
  bring it back.
- Fact 3's toxic switch check scatters across seeds (0.771, SD 0.133 on 8), since the toxic shares it divides are small.

**Fact 2: learning from likes gives about half of the rise, the contagion a bit over a quarter (lab #61's method,
repeated at round 6's constants).** Milestone 2 had measured fact 2 without the exposure contagion at its own constants
(`exports/brady-check/`, 8 seeds; model.md 13.4): a rise of 0.019 and a learning check of 0.015, against 0.062 and 0.023
with it, and earlier versions of this paragraph said from that that fact 2 is carried mostly by the contagion. Lab #61
measured it at round 5's constants on seeds 1 to 16, with the verdict rule and the text for each outcome fixed first
(`exports/analysis-r9/fact2/`): with the contagion at 0 both checks passed, and by the rule the text was that learning
from likes alone still raises Outrage's share. Round 6 repeated the measurement by the same method at the final
constants (`exports/analysis-r10/fact2/`; the runs with the contagion on are the default world, `r10-c0-baseline`). With
the contagion at 0 the rise is 0.0656 (0.0593 to 0.0719) and the learning check 0.0606 (0.0547 to 0.0665), both passes,
so the text stands. The four cells, round 5's in brackets:

| Rise of Outrage's share of posts, seeds 1 to 16 | Contagion on (0.30; round 5 0.29) | Contagion off |
| --- | --- | --- |
| Learning on (0.1) | 0.1413 (0.1104) | 0.0656 (0.0423) |
| Learning off | 0.0398 (0.0388) | 0.0050 (0.0024) |

The rise without the contagion is 46% of the rise with it (round 5: 38%), and the rise without learning 28% of it
(round 5: 35%). Learning alone adds 0.0606 over neither and the contagion alone 0.0348; both together add 0.1363, so
about 0.041, 29% of the rise, is the two reinforcing each other (round 5: 29%). The order fix and the refits shifted the
weight toward learning: it now gives about half of the rise on its own. The registered learning check keeps the
contagion on in both of its arms (model.md 15), so its 0.102 holds the reinforcement as well as learning's own part.
Round 6's conditions table also runs fact 2 with all five rates of adaptation at 0, the contagion included: the rise
falls from 0.141 to 0.014, still a pass, and the learning check is exactly 0 (4.5).

A faster learning rate gives a smaller effect, with the contagion and without it. Lab #61's sweep, on 8 seeds at round
5's constants, not repeated (in each cell the rise, then the learning effect):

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

**Fact 1's size against the field (labs #63, #68 and #73).** Until lab #68 the check was an absolute difference of the
Outrage share of impressions, engagement ranking minus chronological, with a band of 0.15 to 0.6 that has no field
origin: it was placed around the model's own worlds in round 1 (commit `e175edb`), and model.md 15 called the upper
bound a guard against "a feed taken over by outrage". The field, ranked against chronological, read verbatim in full
texts (`exports/research-r9/notes.md`):

| Source | Measure | Chronological | Ranked | Difference | Ratio |
| --- | --- | --- | --- | --- | --- |
| Milli et al. (arXiv v6, Table 23) | anger, all tweets | 18.4% | 26.0% | +7.6 points | 1.41 |
| Milli et al. (Table 24) | anger, political tweets | 52.2% | 62.3% | +10.2 points | 1.19 |
| Milli et al. (Table 15) | out-group animosity, all tweets | 0.085 | 0.116 | +0.031 | 1.36 |
| Milli et al. (Table 27) | out-group animosity, political tweets | 36.7% | 44.1% | +7.3 points | 1.20 |
| Guess et al. 2023, Facebook | uncivil content | 1.8% | 3.2% | +1.4 points | 1.78 |
| Guess et al. 2023, Instagram | uncivil content | 1.6% | 1.6% | none | about 1.0 |
| Bouchaud et al. 2023 | toxic tweets | about 2.2% | about 3.3% | +1.1 points | 1.49 |

Every field difference lies below the old band's lower bound (the largest is 0.102), and the field ratios run from 1.0
to 1.8. Lab #68 turned this into two checks (2.2): the direction of the difference is required (band above 0; 0.593 on
16 seeds, a pass), and the ratio was a known limit against the field's ratios, where the model's engagement ranking
shows 8.74 times the Outrage of its chronological feed (8.21 to 9.72; the default design's Outrage share of
impressions is 0.679 on seeds 1 to 8, `exports/recs7/fp/final-er`). The ratio fails under every condition of 4.5; it is
lowest with hostility's appeal at 0 (3.00) and with adaptation off (4.22). Fact 3's toxic check (0.5 to 0.9) does
match a field figure, Guess et al.'s 1.8 / 3.2 = 0.56. Two caveats on the comparison: the field's rankers carry
integrity measures, and the field's chronological pool was itself written under engagement incentives.

Every field source holds the content fixed: Milli et al. compare the same users' ranked and chronological timelines at
the same moment, Guess et al. switch a small group for three months, Bouchaud et al. audit the same accounts. The
model's ratio compares two whole worlds after half a year of adaptation in each. So lab #73 measured the size in the
field's two designs before any change to the model's structure (2.2), on seeds 1 to 16 (`exports/robustness/r11-facts`):
(1d) Milli et al.'s design reads 1.436 (1.387 to 1.486), a pass, beside Milli et al.'s 1.41 (anger), 1.36 (out-group
animosity), 1.19 and 1.20 (political tweets); (1e) Guess et al.'s design reads 1.668 as the ratio of the means, per-seed
ratios 1.680 (1.610 to 1.750), a pass, beside Guess et al.'s 1.78 (uncivil content on Facebook) and about 1.0
(Instagram). Both pass, so by lab #73's rule no structural change follows: fact 1's size agrees with the field when it
is measured as the field measured it. On 8 seeds the report reads 1.439 (1.343 to 1.535) and 1.682 (1.556 to 1.853), the
second undecided there; it read them after the registered verdicts. The whole-world ratio, 8.74 on 16 seeds and 8.48 on
8, is the model's statement about two whole worlds after half a year of adaptation, which no field study measured; it is
a reported row, not a check and not a known limit. The match holds at the model's own Outrage level. At the field's
level, in round 8's diagnostic without refits (4.7), both checks overshoot and fail on seeds 1 to 16: 2.151 (2.097 to
2.205) in Milli et al.'s design and 2.181 (2.082 to 2.279) in Guess et al.'s, because with Outrage scarcer the
engagement ranking concentrates it more. Without refits the model matches the field's ratio or its level, not both.

Why the two differ, a descriptive reading after the verdict (the engagement ranking with the audit on, seeds 1 to 16,
`exports/analysis-r11/audit-er`, script `exports/analysis-r11/scripts/audit_shares.py`; its per-seed ratios equal the
check's exactly): in the engagement-ranking world the served feed's Outrage share is 0.675 (0.643 to 0.708) and the
same viewers' chronological feed shows 0.474 (0.437 to 0.512), the shadow feed always as long as what they saw; a
chronological world's feed shows 0.080 (report, seeds 1 to 8). So of the whole-world 8.74 the ranking's own reordering
gives about 1.44 and the two worlds' different pools about six-fold: what authors write (fact 2's rise), who stays and
who follows whom. Most of the whole-world ratio is the worlds drifting apart, not the ranking. The absolute level stays
a limit: a chronological feed in the engagement-ranking world shows 0.47 Outrage where Milli et al.'s chronological
timelines show 18.4% anger and 8.5% out-group animosity, and the integrity preset's feed shows 0.38 Outrage impressions
against the field's 13.5% political and 3.2% uncivil content (section 9). The ratios match at the model's level; the
levels do not. Brought down to the field's level in a diagnostic without refits (lab #78; 4.7), every headline check
keeps its verdict while fact 1's two field-design ratios overshoot (2.15 and 2.18), so the absolute level stays a
documented limit (8.2, item 1).

**Fact 3's polarisation in the field's design and unit is a known limit (labs #63 and #68, declared post hoc).** The old
bound of 0.05, a relative difference between whole platforms over days 80 to 90, has no derivation; it is now a
reported row (0.044 on 16 seeds, inside it). Guess et al. (2023) give their estimates in SDs, were powered for d = 0.032
and found no significant effect (main text, read in full); a secondary compilation of their supplement gives about 0
within ±0.03 SD on Facebook and ±0.02 SD on Instagram. The model has the study's own design, lab #33's switch (V5's two
arms). Lab #63 read it under the shipped order, at round 5's constants, with its rule fixed before the value was read:
-0.0131 SD (-0.0230 to -0.0033), a pass, reported (`exports/analysis-r9/fact3_polarisation.txt`). Lab #68 made that
reading the required check. After the order fix and the refits it reads -0.039 on 8 and on 16 seeds (-0.0393, -0.0491
to -0.0296), undecided with its mean outside the band, and -0.0480 at the integration test's size (2,000 people, 365
days, seeds 1 to 4). The owner then made it a known limit (2.2). Under the conditions of 4.5 it fails at 1,000 and
4,000 people, with adaptation off (-0.066) and with hostility's appeal at 0 (+0.057), passes with bots at a tenth
(-0.003) and is undecided with habit at 0 and with nobody leaving. So treated people's polarisation falls a little
faster on a chronological feed than the field allows, by about 0.04 SD in three months, and the sign is the field's
null only within its noise. On 2026-11-30 the owner kept it a known limit and dropped the alternative, a calibration
target for `polarisation_rate` (lab #76). The reasons: the field's result is a null, which bounds the rate from above
only; the rate also drives society's drift (0.421 to 0.557 over a year under the default design, 3.2), one of the harm
index's components and discourse quality; and the miss changes with the conditions and vanishes with bots at a tenth
(-0.003), so the bots' share (lab #74; 4.6, 9) is the lead.

**The facts under the conditions (lab #58 again).** The table of 4.5 runs round 6's 13 required checks on seeds 1 to 16
at 1,000 and 4,000 people and with five mechanisms off; lab #73's two checks ran on the default world alone. Two change
their verdict with the size: fact 2's rise (undecided at 1,000 and 2,000 people, a pass at 4,000: 0.126) and fact 3's
misinformation ratio (undecided, undecided, a pass at 4,000: 1.09). Fact 6 no longer does (0.056 at 1,000 people, 0.062
at 2,000, 0.079 at 4,000, all passes; round 5: -0.002, +0.060 and +0.115). Three more keep their verdict while two of
their intervals lie apart: fact 2's learning check, fact 3's time check and fact 5. With a mechanism off, hostility's
appeal at 0 fails five of the 13 checks (fact 1's reflective value, both checks of fact 2, fact 3's toxic ratio and
fact 6), habit at 0 three (fact 2's rise, fact 3's toxic and misinformation ratios), adaptation off two (fact 2's
learning check and fact 3's toxic ratio), bots at a tenth one (fact 6) and nobody leaving two (fact 5 and fact 6). Fact
6 fails under three conditions (appeal 0 -0.254, bots at a tenth -0.333, nobody leaves -0.070) and is undecided with
habit at 0 (+0.013); round 5 had four failures. Its sign still rests on the defaults.

### 3.2 Calibration targets and the held-out target

At lab #70's constants (model.md 13.2; `exports/recs7/`, 8 seeds, default design unless named), with round 5's values,
which were those of lab #50's fixed point (round 5 changed no constant). The intervals of the toxic share, the toxic
impression share and the regretted share were computed from the runs' summaries
(`exports/analysis-r10/targets-intervals.txt`); the user share is read on day 365, as model.md 13.2 does, from the daily
files of `exports/recs7/fp/final-er` (notes, section 5).

| Target | Now | Band | Verdict | Round 5 |
| --- | --- | --- | --- | --- |
| Toxic share, integrity, 16 seeds | 0.0394 (0.0312 to 0.0475) | 0.022 to 0.042 | holds on the mean; the interval reaches above | 0.0301 |
| User share on day 365 | 0.439 (0.400 to 0.478; two of eight seeds below 0.40, lowest 0.385) | 0.4 to 0.9 | holds on the mean, at its edge | 0.520 (lowest seed 0.476) |
| Toxic impression share | 0.128 (0.097 to 0.160) | 0.03 to 0.2 | holds | 0.107 |
| Outrage share of posts | rises by 0.144 (0.127 to 0.161), 0.451 over the summary window | rises, below 0.5 | holds | +0.110, 0.420 |
| Harm cut at a moderate engagement cost | Q&B: harm index -87% (round 9, at the corrected index), engagement -23% | judgement | holds | -83%, -26% |
| Causal relative risk of hostile posts (lab #38) | 1.610 at 0.30 | 1.4 to 1.8 | fitted | 1.608 at 0.29 |
| Held-out regretted share | 0.0084 (0.0075 to 0.0093) | 0.20 to 0.42 | fails | 0.0087 |

The toxic share under the integrity preset meets its target after the order fix. At round 5's constants the fixed order
gave 0.0412 on seeds 1 to 8 (Outrage 0.0408, Attack 0.0004), inside the band, so lab #70's profile step left Outrage's
base toxicity at 0.28. After the refits it reads 0.0394 (SD 0.0153) on 16 seeds, inside the band on its mean, while its
interval (0.031 to 0.048) reaches above the upper bound: Outrage 0.0389 and Attack 0.0005; bots 0.0038 and people
0.0356. The seeds still scatter widely (0.023 to 0.076). Under the same preset Outrage posts are 0.380 of impressions
and its users 0.598 of society. The default design's user share on day 365 fell from 0.520 to 0.439, at the edge of its
band, with two of eight seeds below 0.40 (seeds 0.385, 0.399, 0.417, 0.463, 0.525, 0.480, 0.417 and 0.424); its mean
over the summary window fell from 0.548 to 0.477. The higher value of time drives more people off. The owner accepted
the target as registered on 2026-11-30 (lab #76): 0.439 on the mean of seeds 1 to 8 on day 365, inside 0.4 to 0.9. At
the next fixed point it becomes a constraint with a margin, judged on 16 seeds (8.2, item 1). It and fact 6 pull
`time_cost` in opposite directions: fact 6's fit raised it from 0.03 to 0.07 in round 6, and the user share fell from
0.520 to 0.439. Lab #44's check of
saturation: society's polarisation under the default design is 0.421 at day 0, 0.442 at day 90, 0.483 at day 180 and
0.557 at day 364, and the users' mean stays at or below 0.637 on every day of every seed, so `polarisation_rate` stays.
Two targets named for the default design, sessions per daily active (T3) and the notification share of sessions (T1),
are missed by the owner's decision and hold only in the checking habits world, which was not rerun at these constants.
R1 (2.032), R2 (0.05003) and the creators' living share were refitted by the fixed point (model.md 13.2) and are not
tests.

The held-out regretted share still fails on both its interval and its mean, two orders of magnitude below its band: with
one session a day the model has almost no compulsive use (model.md 13.4).

### 3.3 Headline claims

All 16 checks of H1 to H7 and H9 hold at the defaults on 8 seeds and pass on 16 (`exports/robustness/r10-c0-baseline/`;
the harm rows from round 9's rerun at the corrected index, `r13-c0-baseline/`, `exports/analysis-r13/conditions.txt`).
The 8-seed column's harm rows and H9's four rows are round 9's preset runs on seeds 1 to 8 at the corrected index,
against the current `max-engagement` (`exports/analysis-r13/presets`, computed as the battery computes them,
`exports/analysis-r13/headline8-r13.txt`; H4's harm row is the report's row 1); its other rows are round 6's run
(`exports/recs7/final/headline/`; the report rows of model.md 13.3 named), with intervals computed from the per-seed
effects (`exports/analysis-r10/headline8-intervals.txt`). The 16-seed run compares the coexistence design with the new
`max-engagement` (front design 64 of the new atlas), and round 5's column with the outgoing preset (front design 64 of
the r8 atlas, the `max-engagement` of round 5); round 5's column predates C4 and was not re-measured. Effects follow the
ratio convention; the intervals are of the per-seed effects. Every row is for 2,000 people and 365 days. By lab #58's
definitions (2.5) no claim changes its verdict with the size, and H6 and H7 change it with the horizon; twelve more
checks keep their verdict across the sizes, and twelve across the horizons, with intervals that lie apart (the readings
follow the table, the lists are in 4.5).

| Claim | Check | Band | 8 seeds (95% interval) | 16 seeds (95% interval) | Round 5, 16 |
| --- | --- | --- | --- | --- | --- |
| H1 | Harm index, Q&B against ER, rel. (row 20) | -1 to -0.5 | -0.868 (-0.894 to -0.834) | -0.861 (-0.878 to -0.836) | -0.823 |
| H1 | Engagement index, Q&B against ER, rel. | -0.33 to 0.33 | -0.228 (-0.245 to -0.209) | -0.222 (-0.232 to -0.210) | -0.257 |
| H2 | Survey satisfaction, ER minus Q&B | above 0 | +0.009 (+0.005 to +0.014) | +0.009 (+0.006 to +0.012) | +0.011 |
| H2 | Wellbeing of ever-users, ER minus Q&B | below 0 | -0.099 (-0.110 to -0.088) | -0.098 (-0.104 to -0.092) | -0.098 |
| H3 | Toxic impressions, threshold 0.3 / default (row 9) | 0 to 0.5 | 0.063 (0.039 to 0.091) | 0.069 (0.056 to 0.085) | 0.078 |
| H3 | False-positive actions, same | above 3 | 13.3 (12.9 to 13.8) | 13.5 (13.1 to 14.0) | 13.6 |
| H4 | Harm index, trap solution minus ER (row 1) | below 0 | -0.173 (-0.213 to -0.133) | -0.174 (-0.196 to -0.153) | -0.154 |
| H4 | Engagement index, trap solution over ER | above 0.9 | 1.154 (1.117 to 1.194) | 1.160 (1.136 to 1.185) | 1.113 |
| H5 | Engagement index, intensity 1 over 0.6 (row 31) | above 1 | 1.282 (1.271 to 1.294) | 1.291 (1.282 to 1.300) | 1.262 |
| H5 | Wellbeing of users, intensity 1 minus 0.6 | below 0.01 | -0.017 (-0.025 to -0.010) | -0.015 (-0.019 to -0.011) | -0.010 |
| H6 | Engagement, last 95 days, ER over Q&B (row 13) | above 1 | 1.287 (1.257 to 1.317) | 1.276 (1.257 to 1.295) | 1.340 |
| H7 | Harassment per 1,000, trust 1 minus 0 (row 26) | below 0 | -2.23 (-3.10 to -1.36) | -2.42 (-3.05 to -1.80) | -2.73 |
| H9 | Engagement index, coexistence design over Max (13.7) | above 0.75 | 0.833 (0.812 to 0.854) | 0.835 (0.821 to 0.849) | 0.838 |
| H9 | Harm index, coexistence design over Max | below 0.5 | 0.154 (0.138 to 0.169) | 0.155 (0.144 to 0.165) | 0.208 |
| H9 | Engagement index, coexistence design over ER | above 1 | 1.446 (1.407 to 1.486) | 1.470 (1.443 to 1.500) | 1.379 |
| H9 | Harm index, coexistence design over ER | below 1 | 0.206 (0.191 to 0.224) | 0.207 (0.194 to 0.221) | 0.252 |

By component (lab #75, the owner's rule of 2.2; seeds 1 to 8, paired, at the corrected index,
`exports/analysis-r13/harm-r13.txt`, every verdict as in round 7's `exports/analysis-r11/presets-components.txt`) H1's
Quality and bridging lowers four of the five harms and leaves harassment where it was (3.38 against 3.89 per 1,000
users, level), so H1 is a claim about the harm index, which it cuts by 87%; H9's per-component reading follows its
paragraph below. H3's trade-off is itself a statement about components, and H4's is about the index.

The order fix and the refits moved no claim's verdict. The narrowest margins are H2's survey difference (+0.009, its
interval starting at +0.006 on 16 seeds) and H1's engagement cost, which fell from 26% to 22%. At the integration test's
size (600 people, 120 days, seeds 1 to 4; `exports/analysis-r10/headline-test-size/`) H2 to H6 hold on every seed; H1's
cut in the harm index is -0.498 on seed 4, just outside its band's end at -0.5 (mean -0.582; measured before C4 and not
repeated); H7 reads -2.20, -3.75,
-1.46 and +0.80; and H9's engagement check 0.800, 0.761, 0.862 and 0.739 (mean 0.788), its other checks holding on every
seed. The tests judge the means, and their set stays as registered.

**H8, retired by lab #67: its last record (round 5, history).** Its harm numbers, round 5's and lab #54's, predate C4
(bot posts counted among wrongful sanctions) and were not re-measured. H8 claimed that the see-less penalty backfires:
the harm index with `w_see_less` 5 minus 0, band above 0, report row 6. Round 5's 8-seed value was +0.045 (+0.007 to
+0.084), its 16-seed value +0.052 (+0.028 to +0.076), two seeds of 16 below 0 (M4 +0.081). Its parts at lab #50's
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
difference is +0.119 (+0.090 to +0.148) instead of +0.045. Model.md 13.3 stated the claim from this result.

**H8 under round 5's conditions (labs #58 and #64).** The backfire held at the defaults for 2,000 people and one year.
Under the conditions and the diagnostic of round 5, on seeds 1 to 16:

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
lowers the harm index. It was undecided at 1,000 people, the size at which the browser build then started, and at 180
days. Its sign also depends on the harm index's scales (review finding F10; lab #54's runs, seeds 1 to 8,
`exports/analysis-r9/h8_weights.txt`). The index rebuilt from its components reads +0.048 (+0.009 to +0.087) on those
seeds, beside the recorded +0.045. With the toxic scale at 0.15 instead of 0.2 it reads +0.019 (-0.023 to +0.060), and
at 0.10, -0.010; with the harassment scale at 40 instead of 20, +0.006 (-0.029 to +0.041); with the polarisation scale
at 0.4, +0.031; with the misinformation scale at 0.05, +0.118; without the toxic term, +0.168. The direct measures stand
beside the index and do not hang on its scales: under the penalty toxic impressions fall from 0.107 to 0.020, about a
fifth, while harassment rises from 3.6 to 11.9 per 1,000, misinformation from 0.026 to 0.065 and polarisation from 0.533
to 0.567; the user share falls from 0.55 to 0.35, and the wellbeing of ever-users by 0.049. Lab #67 then retired H8 from
the headline claims, and lab #69 fixed the order.

**The see-less penalty at the final constants (a finding, not a claim).** `incentive compare`, the default design with
`w_see_less` 5 against 0, seeds 1 to 8, full size (`exports/analysis-r10/seeless/s1-8.txt`; the harm index's row is
the report's row 6 at the corrected index, round 9, `exports/report-r13/report.md`):

| Measure | See-less 0 | See-less 5 | Difference (95%) |
| --- | --- | --- | --- |
| Harm index | 0.3328 | 0.2767 | -0.056 (-0.097 to -0.015) |
| Toxic impressions | 0.1283 | 0.0337 | -0.095 (-0.128 to -0.061) |
| Harassment per 1,000 users | 3.89 | 7.62 | +3.73 (+2.67 to +4.78) |
| Misinformation impressions | 0.0240 | 0.0519 | +0.028 (+0.018 to +0.037) |
| Polarisation of society | 0.5371 | 0.5306 | -0.007 (-0.027 to +0.014) |
| Users in society | 0.4771 | 0.3691 | -0.108 (-0.150 to -0.066) |
| Wellbeing of all who used it | 0.5444 | 0.5349 | -0.009 (-0.025 to +0.006) |
| Engagement index | 0.1633 | 0.1318 | -0.032 (-0.035 to -0.028) |

The backfire is gone: with the order fixed, the penalty lowers the harm index by about a sixth, because it cuts toxic
impressions to about a quarter. Harassment about doubles, misinformation more than doubles, about a fifth of the users
leave and engagement falls by a fifth. Whether that is less harm depends on the harm index's weights (round 5's runs
above showed the sign turning on the toxic scale). Round 5's diagnostic had predicted the sign: -0.044 under the
neutral order before the refits. The report's row 6 (`w_see_less` 5 alone, bots brigading) shows the same harm and
toxic rows and 0.807 times the engagement (`exports/report-r10/report.md`). On top of a reply weight of 0 (seeds 1 to
8, paired; `exports/analysis-r10/seeless-on-reply0`) the penalty cuts engagement from 0.1882 to 0.1472 (-0.041, -0.046
to -0.036) and toxic impressions from 0.097 to 0.029 without cutting the harm index (+0.005, -0.017 to +0.026, measured
before C4 and not repeated), while
the users in society fall from 0.586 to 0.420.

**H7 and the horizon.** H7 holds at 180 days (-3.11) and at 365 (-2.42) and is undecided at 730 days: -0.034 (-0.158 to
+0.091). Its effect grows with the society, -1.63, -2.42 and -3.70 per 1,000 users at 1,000, 2,000 and 4,000 people, the
same verdict with intervals apart. It is undecided with adaptation off (+0.013) and, unlike round 5, passes with bots at
a tenth (-0.099, -0.183 to -0.015). H6 has become horizon-dependent too: 1.43 at 180 days, 1.28 at 365 and 0.995 (0.953
to 1.037), undecided, at 730 (4.5).

**H9, coexistence (labs #59 and #66).** H9 writes the claim of model.md 13.7 as four band checks on three designs: the
engagement ranking; the `max-engagement` preset ("Max", "the preset"), since lab #71 front design 64 of the new atlas;
and the coexistence preset (lab #66; "the coexistence design"), whose levers are those of front design 34 of the r8
atlas. The four bands: the coexistence design's engagement index over Max's above 0.75; its harm index over Max's below
0.5; its engagement index over the engagement ranking's above 1; its harm index over the engagement ranking's below 1.
Its status is in sample: the coexistence design was found by search in the default world, and the bands were fixed with
the default world's values and the review's 48 sampled worlds known (2.2). At the defaults, on seeds 1 to 16, the four
values are 0.835 (0.821 to 0.849), 0.155 (0.144 to 0.165), 1.470 (1.443 to 1.500) and 0.207 (0.194 to 0.221), and all
four pass: the coexistence design keeps 83% of the new preset's engagement at 16% of its harm index, with 1.47 times the
engagement ranking's engagement at a fifth of its harm index. By component (lab #75; seeds 33 to 48, which chose
nothing, at the corrected index, `exports/analysis-r13/harm-r13.txt`): against the engagement ranking
it is lower on all five components (toxic share 0.0199 against 0.1202, harassment 2.21 against 4.07, misinformation
0.0112 against 0.0245, polarisation 0.435 against 0.537, wrongful sanctions 0.95 against 3.60 per 1,000 users), so its
lower harm holds under any weights or scales; against Max it is lower on four (toxic share 0.111 of Max's, harassment
0.235, misinformation 0.793, polarisation 0.707), with about seven times Max's small number of wrongful sanctions (0.95
against 0.14 per 1,000 users; Max's feed removes almost nothing). H9's check of the index is unchanged; by arithmetic on
these means its band against Max would fail only if the wrongful scale were cut about nineteen-fold (from 20 to about
1.07 per 1,000 users) or if most of the weight lay on misinformation. Under the conditions of 4.5 (E engagement index, H
harm index, ER the engagement ranking; round 5's verdicts in the last column):

| Condition | E / Max | H / Max | E / ER | H / ER | Verdicts | Round 5 |
| --- | --- | --- | --- | --- | --- | --- |
| Baseline | 0.835 | 0.155 | 1.470 | 0.207 | all pass | all pass |
| 1,000 people | 0.841 | 0.182 | 1.491 | 0.254 | all pass | all pass |
| 4,000 people | 0.832 | 0.146 | 1.459 | 0.206 | all pass | all pass |
| 180 days | 0.760 (0.752 to 0.769) | 0.170 | 1.180 | 0.248 | all pass | all pass |
| 730 days | 1.007 | 0.144 | 2.180 | 0.157 | all pass | all pass |
| Adaptation off | 0.950 | 0.421 | 1.349 | 0.459 | all pass | all pass |
| Hostility's appeal 0 | 1.033 | 0.400 (0.372 to 0.446) | 1.746 | 0.326 | all pass | harm over Max FAIL |
| Bots at a tenth | 0.809 | 0.145 | 1.363 | 0.215 | all pass | all pass |
| Habit 0 | 1.402 | 0.206 | 1.848 | 0.306 | all pass | all pass |
| Nobody leaves | 0.684 (0.676 to 0.693) | 0.135 | 1.014 (1.002 to 1.026) | 0.207 | engagement over Max FAIL | same |

The harm side now holds under every condition, with hostility's appeal off too (0.400, where round 5 failed at 0.524,
before C4).
The engagement share runs from 0.68 to 1.40: it grows with the horizon (0.76, 0.83 and 1.01 at 180, 365 and 730 days)
and falls to 0.68 when nobody can leave, where the coexistence design's lead over the engagement ranking shrinks from
47% to 1%. That lead is people staying, as in round 5. Three qualifiers belong beside H9's numbers every time: they are
for one simulated year (76% of the preset's engagement at 180 days, 101% at 730); the lead over the engagement ranking
is people staying (1% instead of 47% when nobody can leave, and then 68% of the preset's engagement, below H9's
bound); and H9 is an in-sample claim whose bands were fixed with the default world's values known. Across sampled worlds
(6.7): it holds in 90% of jittered and 90% of plausible worlds, and in 22% of the non-degenerate revised ones, where
the coexistence design still has a lower harm index than the preset in 99% of the worlds but at most half of it in
26%; the sampled worlds were not read by component.

**The designs level at the top (labs #60 and #71).** "The most engaging design" is one of several. By lab #60's rule,
on seeds 9 to 16 at full size, the 1% set is the new front design 64 alone; the 2% set adds the outgoing preset; the
5% set holds eleven designs (front designs 64, 56, 62, 61, 59, 57, 63, 60, 51 and 49 of the new atlas and the outgoing
preset). The new front design 64 reached an engagement index of 0.2851 there, 1.79 times the engagement ranking's, with
a harm index of 0.4404 (+0.109, +0.079 to +0.139, against the engagement ranking); the outgoing preset was second at
0.2798 (-0.0053, -0.0117 to +0.0011: not separable), harm 0.4040. On seeds 33 to 48, which chose nothing (2,000 people,
365 days; `exports/analysis-r10/frontier/`; the harm columns from round 9's rerun at the corrected index,
`exports/analysis-r13/frontier/`):

| Design | Engagement index | Harm index | Harm minus the engagement ranking's | Net revenue | User share |
| --- | --- | --- | --- | --- | --- |
| Engagement ranking | 0.1590 (0.1561 to 0.1618) | 0.3283 (0.3037 to 0.3530) | | 11.6 | 0.47 |
| New preset (front design 64) | 0.2806 (0.2762 to 0.2849) | 0.4590 (0.4376 to 0.4805) | +0.131 (+0.108 to +0.154) | 5.2 | 0.58 |
| Outgoing preset (r8 front design 64) | 0.2740 (0.2696 to 0.2783) | 0.4080 (0.3901 to 0.4258) | +0.080 (+0.058 to +0.102) | 7.0 | 0.57 |
| Front design 56 (5% set) | 0.2735 | 0.2794 | -0.049 (-0.070 to -0.028) | 6.9 | 0.65 |
| Front design 62 (5% set) | 0.2718 | 0.3486 | +0.020 (-0.0003 to +0.041) | 5.1 | 0.58 |
| Front design 61 (5% set) | 0.2718 | 0.3317 | +0.003 (-0.022 to +0.029) | 5.6 | 0.61 |
| Front design 59 (5% set) | 0.2719 | 0.3067 | -0.022 (-0.045 to +0.002) | 6.7 | 0.63 |
| Front design 57 (5% set) | 0.2700 | 0.2734 | -0.055 (-0.077 to -0.033) | 6.9 | 0.66 |
| Front design 63 (5% set) | 0.2691 | 0.3657 | +0.037 (+0.015 to +0.060) | 4.5 | 0.56 |
| Front design 60 (5% set) | 0.2673 | 0.3675 | +0.039 (+0.019 to +0.060) | 4.8 | 0.57 |
| Front design 51 (5% set) | 0.2719 | 0.2360 | -0.092 (-0.116 to -0.069) | 7.6 | 0.67 |
| Front design 49 (5% set) | 0.2685 | 0.3004 | -0.028 (-0.050 to -0.006) | 5.6 | 0.64 |
| Coexistence preset | 0.2374 (0.2346 to 0.2402) | 0.0736 (0.0654 to 0.0818) | -0.255 (-0.275 to -0.235) | 21.6 | 0.74 |

- Both members of the 2% set, the two presets, have a higher harm index than the engagement ranking; by the index, four
  of the 5% set lie above it, four below and three level, front design 59 having moved from below to level with C4
  (round 5's 2% set, four designs at that atlas, had two of each). By component (lab #75; round 9's
  `exports/analysis-r13/harm-r13.txt`, paired per seed with 95% intervals, level when the interval contains 0) none of
  the eleven is lower than the engagement ranking on every component, so by the owner's rule none does less (or more)
  harm than it; each is mixed. All eleven lower misinformation; nine lower the toxic share (Max raises it, the outgoing
  preset is level); ten raise society's polarisation (front design 51 is level on it and raises harassment instead);
  every one raises at least one harm. In detail: Max (front design 64) is lower on misinformation and wrongful sanctions
  and higher on toxicity, harassment and polarisation; the outgoing preset lower on misinformation and wrongful
  sanctions, higher on harassment and polarisation, level on toxicity; front designs 49, 56, 57, 59 and 61 lower on
  toxicity, harassment and misinformation, higher on polarisation and wrongful sanctions (C4 moved 56 and 57's wrongful
  sanctions from level to higher); 60, 62 and 63 lower on toxicity, misinformation and wrongful sanctions, higher on
  harassment and polarisation; 51 lower on toxicity, misinformation and wrongful sanctions, higher on harassment, level
  on polarisation.
- The coexistence preset has 84.6% of the set's highest engagement; its harm index is 16.0% of the 2% set's highest and
  18.0% of its lowest (31% of the 5% set's lowest). The per-seed ratios: over the new preset, engagement 0.847 (0.831 to
  0.862) and harm 0.160 (0.144 to 0.176); over the outgoing preset 0.867 and 0.180; over the engagement ranking 1.493
  and 0.224 (ratios of the means).
- On seeds 9 to 16 it reads 0.2384 and 0.0686, over the new preset 0.836 and 0.156, over the engagement ranking 1.495
  and 0.207. No front design of the new atlas has at least its engagement and at most its harm index; the most engaging
  new front design with a harm index below 0.10 is the new atlas's front design 34 (0.2256, 0.069), another design than
  H9's.
- The text by lab #60's rule: the coexistence design has about 85% of the engagement of the designs level at the top, at
  16% to 18% of the harm index of the 2% set, after one simulated year, and its lead over the engagement ranking is
  people staying. No rule picks one design for a headline number; the preset is the new front design 64, named as one
  member of the set. (A first run of the outgoing preset on seeds 33 to 48 used round 4's v0.3 design 61 by mistake; it
  is kept as `frontier/v03-61` and was replaced.)

**Revenue (review finding F6, repeated at the final constants).** Seeds 9 to 16, full size (`exports/analysis-r10/
revenue/`, the runs at the defaults in `exports/atlas-r10/full/`), net revenue a day:

| Design | Net revenue | Ads | Tier | Paid to creators | Tier off (`subscription_uptake` 0) |
| --- | --- | --- | --- | --- | --- |
| Engagement ranking | 11.67 | 9.29 | 2.38 | 0 | 9.60 |
| New preset (front design 64) | 5.67 (of 11.34) | 7.41 | 3.93 | 5.67 (`payout_share` 0.5) | 3.83 (of 7.66) |
| Coexistence preset | 21.85 | 8.09 | 13.76 (63%) | 0 | 9.32 |

The coexistence preset earns 3.85 times the preset's net revenue (round 5: 2.66 against the outgoing preset). The preset
pays half its revenue to creators; with its `payout_share` at 0 it earns 13.40 (engagement 0.275, harm 0.363, users
0.650), and the coexistence preset 1.63 times as much (per-seed ratio 1.64, 1.52 to 1.77; round 5: 1.32). With the tier
off the coexistence preset earns 9.32 against the engagement ranking's 9.60 (paired difference -0.28, -0.55 to -0.01)
and the preset's 3.83 (round 5: 9.7 against 10.7 and 6.3); its engagement (0.239) and harm (0.072) barely move. From
ads alone, at the defaults, the three earn 9.29, 7.41 and 8.09 (round 5: 10.4, 11.4 and 8.75); the coexistence preset
minus the engagement ranking is -1.20 (-1.43 to -0.97). So it earns the most of the three mostly through its
subscription tier, 63% of its net revenue, as in round 5. Without the tier it earns a little less than the engagement
ranking, and from ads alone less than the engagement ranking but, unlike round 5, more than the most engaging design
found.

In sample the model fits what it was tuned on: every required fact holds on the seed means, every headline claim holds
at the defaults on 8 and 16 seeds, every target named for the default design holds except T1 and T3, by decision (the
user share on day 365 on its mean only, at its edge), and the toxic share under the integrity preset lies inside its
band on its 16-seed mean. The fit is a statement about 2,000 people and 365 days: fact 2's rise and fact 3's
misinformation ratio change their verdict with the size, H6 and H7 with the horizon (4.5). One fact carries a known
limit against the field, fact 3's polarisation in the field's design; fact 1's size agrees with the field in the
field's designs, and its whole-world ratio is a reported row (3.1). The one prediction it was not tuned
on, the regretted share, still lies a factor of about 24 below its band.

## 4. Out-of-sample accuracy

### 4.1 The checks at the defaults

Integrity preset, 16 paired seeds, full size (`exports/validation-r10/validation.md` and `.json`), read once after every
constant and preset of the round was fixed (lab #72); "rel." marks a relative change, "U" undecided. The round 5 column
gives round 5's effect and verdict on the same seeds; the differences come from the order fix and lab #70's refits,
with V1's dose moved from 0.27 to 0.24, though with other dynamics the same seeds give other histories, so a difference
inside the intervals is noise.

| Id | Check | Model (95% interval) | Band | Verdict | Round 5 |
| --- | --- | --- | --- | --- | --- |
| V1 | Polarisation, SDs | -0.059 (-0.070 to -0.048) | -0.12 to 0.12 | pass | -0.059, pass |
| V1 | Toxic share, rel. | -0.039 (-0.081 to 0.014) | -0.35 to -0.02 | U | -0.004, U |
| V1 | Time per day, rel. | -0.055 (-0.063 to -0.046) | -0.10 to 0.05 | pass | -0.066, pass |
| V1 | Time per day, SDs (reported, not required) | -0.108 (-0.126 to -0.089) | -0.050 to 0.004 | FAIL (reported) | -0.130, FAIL |
| V1 | Misinformation share, rel. | -0.106 (-0.135 to -0.073) | -0.5 to 0 | pass | -0.135, pass |
| V2 | Affective polarisation, SDs | -0.049 (-0.056 to -0.043) | -0.14 to 0.02 | pass | -0.061, pass |
| V2 | Informedness, SDs, sign only | -0.571 (-0.616 to -0.527) | below 0 (was -0.3 to -0.05) | pass (post hoc) | -0.503, pass |
| V2 | Later use, rel. | -0.202 (-0.213 to -0.189) | -0.35 to -0.08 | pass | -0.219, pass |
| V3 | Time per day, rel. | -0.0101 (-0.0162 to -0.0043) | -0.25 to -0.02 | FAIL | -0.0095, FAIL |
| V3 | Engagement per day, rel. | -0.015 (-0.023 to -0.008) | -0.30 to 0 | pass | -0.020, pass |
| V3 | Own posts' toxicity, rel. (limit) | -0.003 (-0.011 to 0.004) | -0.45 to -0.10 | FAIL (limit) | -0.003, FAIL |
| V4 | Truth of shares, rel. | +0.0046 (-0.0006 to 0.0097) | 0 to 0.25 | U | +0.009, pass |
| V5 | Partisan half's reach, ranked over chrono | 1.076 (1.042 to 1.110) | 1 to 5 | pass | 1.356, pass |
| V5 | Extremes' amplification over the middle's | 1.606 (1.451 to 1.759) | below 1.1 | FAIL | 1.723, FAIL |
| V6 | Out-group impressions over candidates | 0.913 (0.887 to 0.940) | 0.85 to 1 | pass | 0.940, pass |
| V6 | Out-group likes over impressions | 0.616 (0.592 to 0.641) | 0.75 to 0.97 | FAIL | 0.582, FAIL |
| V7 | Shares before the note | 0.831 (0.806 to 0.856) | 0.70 to 0.95 | pass (post hoc) | 0.813, pass |
| V8 | Shares per impression, Outrage over others | 2.672 (2.602 to 2.742) | 1.3 to 3 | pass | 2.705, pass |
| V9 | Elasticity of time to ad load | -0.016 (-0.035 to 0.002) | -0.15 to -0.01 | U | -0.020, U |
| V10 | Misinformation share, rel. | -0.052 (-0.065 to -0.037) | -0.8 to -0.05 | U | -0.084, pass |
| V10 | Engagement per day, rel. | -0.038 (-0.048 to -0.028) | -0.5 to -0.01 | pass | -0.030, pass |
| V10 | Polarisation, SDs | -0.023 (-0.028 to -0.018) | -0.1 to 0.1 | pass | -0.026, pass |
| V10 | Informedness, SDs, sign only | +0.038 (0.015 to 0.061) | below 0 (was -0.5 to 0) | FAIL (post hoc) | +0.056, FAIL |

The field values, the engagement ranking's effect with the verdict its interval gets (not judged; 16 seeds; round 5's
verdict in brackets where it differs), and the kind of test (4.2), in the same order; the sources are in
`exports/validation-r10/validation.md`. The engagement ranking's verdicts were read off its intervals in that file.

| Id | Check | Field | Engagement ranking | Kind |
| --- | --- | --- | --- | --- |
| V1 | Polarisation | null, within 0.12 SD | -0.067, pass | calibration |
| V1 | Toxic share | -11% | -0.008, undecided (pass) | test |
| V1 | Time per day | -0.02 SD, null | -0.098, undecided | test |
| V1 | Misinformation share | -28% | -0.017, undecided (pass) | test |
| V2 | Affective polarisation | -0.06 SD, -0.031 SD | -0.101, pass | calibration |
| V2 | Informedness | -0.19 SD, -0.098 SD | -0.197, pass | post hoc (was test) |
| V2 | Later use | -23%, -15% | -0.262, pass | test |
| V3 | Time per day | -10% | -0.021, undecided (pass) | test |
| V3 | Engagement per day | -0.056 SD | -0.031, pass | test |
| V3 | Own posts' toxicity | -30% | -0.017, fail | test (limit) |
| V4 | Truth of shares | +2.1% to +9% | +0.006, pass | assumed |
| V5 | Partisan half's reach | above 1 | 1.203, pass | test |
| V5 | Extremes' amplification | about 1 | 1.617, fail | test |
| V6 | Out-group impressions | 0.92 to 0.95 | 0.759, fail | test |
| V6 | Out-group likes | 0.83 to 0.94 | 0.389, fail | assumed |
| V7 | Shares before the note | about 0.85 | 0.913, pass | post hoc (was test) |
| V8 | Outrage shares | 1.35 to 2.8 | 2.308, pass | assumed |
| V9 | Ad load elasticity | -0.02 to -0.07 | -0.034, pass | assumed |
| V10 | Misinformation share | down | -0.073, undecided (pass) | test |
| V10 | Engagement per day | down | -0.012, undecided | test |
| V10 | Polarisation | null | -0.015, pass | calibration |
| V10 | Informedness | down | +0.058, fail | post hoc (was test) |

The battery prints 23 rows: the 21 required checks, the known limit and the reported row. Of the 21 required checks 13
pass, 4 are undecided and 4 fail on their intervals under the later rules (V7 on lab #41's design, the informedness
checks in direction); 12, 4 and 5 with lab #31's bands for the informedness checks (V2's -0.571 lies wholly outside
-0.30 to -0.05, V10's +0.038 wholly outside -0.5 to 0); and 11, 4 and 6 as registered, with V7 under the preset as it
stands (4.2). Round 5's counts were 15, 2 and 4; 14, 2 and 5; and 13, 2 and 6. 17 checks hold on the seed means (round
5: 16): the four undecided all have their mean inside the band. Two verdicts moved from round 5, both from pass to
undecided: V4 (+0.0046, its interval starting at -0.0006) and V10's misinformation (-0.052, against a bound of -0.05).
V1's toxic share moved toward its band (-0.4% to -3.9%) and stays undecided. V5's half fell from 1.36 to 1.08 and still
passes. The known limit, V3's own toxicity, still fails. Section 4.6 sets these moves against round 5's diagnostic.

**V1's time in the field's unit (lab #62; reported, not required, declared post hoc).** Lab #31 registered V1's time as
a relative change with the band -0.10 to 0.05, while the field result is in SDs: -0.02 SD with a 95% interval of -0.050
to +0.004. The reported row divides the treated's change by the sample SD across the treated of each one's mean daily
time in the week before the experiment (the metric `feed_experiment_dwell_sd`). It reads -0.108 SD (-0.126 to -0.089)
against the field's interval: a FAIL (round 5: -0.130). The registered row still passes at -0.055. So V1's time passes
in the registered unit and fails in the field's own. Under the conditions of 4.5 the row reads between -0.104 and -0.127
SD, except with hostility's appeal at 0 (-0.027) and with habit at 0 (-0.067), where it is undecided. V3's engagement
check has a field result in SDs beside a relative band too; it cannot be converted, because the field's index of nine
measures has no counterpart in the model, and it is a test of direction.

### 4.2 Scorecard

Milestone 6 rewrote this section by lab #57's counting rule (2.5), and lab #72 registered the same order for this
update: the counts as registered lead, and the later rules follow as what they are, changes made with the results known.
Versions before milestone 6 led with the counts under the later rules.

**The count as registered.** Out of sample, 11 of the 21 required checks pass, 4 are undecided and 6 fail (round 5: 13,
2 and 6). Of the 14 genuine tests (defined below) 7 pass, 2 are undecided and 5 fail (round 5: 8, 1 and 5). At first
contact, lab #31's first run on 8 seeds, the counts were 11, 5 and 5 of 21, and 5, 5 and 4 of the 14 genuine tests (the
first-contact column is history; it was checked at milestone 6 against lab #31's registration comment of 2026-11-26,
22:30 UTC, its first-run comment of 23:27 UTC and this file as it stood at lab #31, M2, M3 and M4, commits `7ddb60a`,
`48f0c17`, `7f8d32a` and `dad7256`). "Kind" is explained below.

| Check | Kind | First contact, 8 seeds | As registered, round 6, 16 seeds | Under the later rules |
| --- | --- | --- | --- | --- |
| V1 polarisation | calibration | pass | pass | pass |
| V1 toxic share | test | undecided | undecided | undecided |
| V1 time | test | pass | pass (relative band; the field is in SDs, lab #62) | pass |
| V1 misinformation | test | pass | pass (band ends at 0) | pass |
| V2 polarisation | calibration | pass | pass | pass |
| V2 informedness | test | FAIL (+0.096 SD, wrong sign) | FAIL (-0.571 SD, band -0.30 to -0.05) | pass, lab #48 |
| V2 later use | test | pass | pass | pass |
| V3 time | test | undecided | FAIL | FAIL |
| V3 engagement | test | pass | pass (band ends at 0) | pass |
| V4 truth of shares | assumed | pass | undecided (+0.0046; round 5 pass) | undecided |
| V5 partisan half | test | undecided (0.959, registered design) | pass (1.076, lab #33's design) | pass |
| V5 extremes | test | FAIL (2.25) | FAIL (1.61) | FAIL |
| V6 ranking ratio | test | undecided (0.982) | pass (0.913; pass since M3; band ends at 1) | pass |
| V6 likes | assumed | FAIL | FAIL | FAIL |
| V7 shares before the note | test | FAIL (1.000) | FAIL (1.000 on every seed) | pass (0.831), lab #41 |
| V8 Outrage shares | assumed | pass | pass | pass |
| V9 ad load | assumed | pass | undecided | undecided |
| V10 misinformation | test | undecided (-0.064) | undecided (-0.052; a pass from M2, after lab #32, to round 5) | undecided |
| V10 engagement | test | pass | pass | pass |
| V10 polarisation | calibration | pass | pass | pass |
| V10 informedness | test | FAIL (+0.038 SD) | FAIL (+0.038 SD) | FAIL |

The counts (pass, undecided, fail):

| Count | First contact, 8 seeds | As registered, round 6 | As registered, round 5 | Under the later rules, round 6 (round 5) |
| --- | --- | --- | --- | --- |
| The 21 required checks | 11, 5, 5 | 11, 4, 6 | 13, 2, 6 | 13, 4, 4 (15, 2, 4) |
| The genuine tests | 5, 5, 4 of 14 | 7, 2, 5 of 14 | 8, 1, 5 of 14 | 7, 2, 2 of 11 (8, 1, 2), after three checks leave the count |

Every check that left the count had failed as registered; no pass was ever re-examined. V7 as registered still reads
1.0000 on every one of seeds 1 to 16 at round 6's constants (`exports/analysis-r10/v7-as-registered.txt`; the toxic
share 0.0394 and misinformation share 0.0205 in the same run match the preset's).

**What a pass can show.** "Kind" sorts the checks by what a pass can show:

- *Calibration-implied* (3: the polarisation nulls of V1, V2 and V10). `polarisation_rate` was cut so that fact 3's
  polarisation barely moves in three months (model.md 13.1, 13.4). All 3 pass.
- *Direction assumed* (4: V4, V6 likes, V8, V9). The direction is written into an equation (share friction scales
  impulsive shares, out-group likes are cut by `1 - outgroup_like_cut * outrage`, hostility raises shares, ads lower
  reflective utility). V8 passes, V4 and V9 are undecided and V6's likes fail (round 5: 2 pass, 1 undecided, 1 fail).
- *Genuine tests* (14 as registered): the effect emerges from interactions no parameter was set for. 7 pass (V1 time and
  misinformation, V2 later use, V3 engagement, V5 half, V6 ranking, V10 engagement), 2 are undecided (V1 toxic, V10
  misinformation) and 5 fail (V2 and V10 informedness, V3 time, V5 extremes, V7).
- *The later rules* take three of the 14 out of the count, each with its result known: V7 (lab #41's notes design,
  chosen after M2 had measured what it gives) and the two informedness checks (lab #48's direction rule, set after both
  results). Under them V7 and V2's informedness pass and V10's fails; they are reported and not counted, which leaves 11
  genuine tests: 7 pass, 2 are undecided (V1 toxic, V10 misinformation) and 2 fail (V3 time, V5 extremes).

**The seven genuine passes.** What each of them is worth, by its history, by its band and by the conditions of 4.5:

| Genuine pass | At first contact | Band ends at or contains the no-effect value | Verdict moves with |
| --- | --- | --- | --- |
| V1 time | pass | yes (-0.10 to 0.05) | no condition; the row in the field's unit fails (4.1) |
| V1 misinformation | pass | yes (-0.5 to 0) | appeal 0 (fail, +0.076) |
| V2 later use | pass | no (-0.35 to -0.08) | appeal 0 (fail, -0.023), habit 0 (fail, +0.141) |
| V3 engagement | pass | yes (-0.30 to 0) | appeal 0 (undecided), habit 0 (undecided) |
| V5 partisan half | undecided (0.959); a pass on lab #33's design | yes (1 to 5) | 4,000 people (undecided, 1.032), adaptation off (undecided, 1.023), appeal 0 (undecided, 1.002), habit 0 (fail, 0.823) |
| V6 ranking ratio | undecided (0.982); a pass since M3 | yes (0.85 to 1) | appeal 0 (fail, 1.110), habit 0 (fail, 1.035) |
| V10 engagement | pass | no (-0.5 to -0.01) | appeal 0 (undecided), habit 0 (undecided) |

- Five were passes at first contact: V1 time, V1 misinformation, V2 later use, V3 engagement and V10 engagement.
- Two became passes after a change that followed the battery's own results: V5's half (the design of lab #33) and V6's
  ranking ratio (undecided at lab #31 and M2, a pass since M3). The third of round 5, V10's misinformation (a pass since
  lab #32 recalibrated misinformation prevalence), is undecided after the order fix.
- Five have a band that ends at the no-effect value or contains it, so they test a direction or a null: V1
  misinformation, V3 engagement, V5 half, V6 ranking and V1 time.
- One, V1's time, was registered in a relative band beside a field result in SDs, and fails in the field's own unit
  (4.1).
- Six of the seven keep their verdict with adaptation off (V5's half does not) and all seven with nobody leaving and
  with bots at a tenth. Six move with hostility's appeal at 0 and five with habit at 0. V1's time passes under every
  condition: it tests nothing the conditions vary.

So the battery's passes depend on the appeal of hostility and on habit. Apart from V5's half, they do not test
learning, imitation, the contagion, learned intensity, evasion or churn (4.5).

**Under the later rules: directions against magnitudes.** It counts V7 on lab #41's design and the informedness checks
under lab #48's rule. 17 required checks have a field direction; the other 4 are nulls or an upper bound (V1
polarisation and time, V10 polarisation, V5's extremes). Judged on the 95% intervals:

| | Checks | Direction right | Direction wrong | Not established | Magnitude in band | Round 5 |
| --- | --- | --- | --- | --- | --- | --- |
| Directional | 17 | 13 | 1 (V10 inform.) | 3 (V1 toxic, V4, V9) | 9; 10 under the direction rule | 14, 1, 2, 11 (12) |
| Nulls and bound | 4 | - | - | - | 3 (V5 extremes fails) | 3 |

The direction is right for 13 of 17 (round 5: 14; V4's interval now reaches below 0); the magnitude for 9 of 17 under
lab #31's bands, and for 10 under the direction rule, which counts V2's informedness as in band because its size is no
longer judged (round 5: 11 and 12). Without the three post hoc checks (V7 and the two informedness checks) the counts
are 11 of 14 and 8 of 14 (round 5: 12 and 10). Where the direction is right but the check fails or is undecided, the
model's effect is too small (V3 time, -1.0% against -10%; V10's misinformation, -5.2% at a bound of -5%) or too large
(V6 likes, 0.62 against 0.83 to 0.94; and V2's informedness in SDs, -0.57 against -0.19, no longer judged). History:
round 5 had 15 passes, 2 undecided and 4 fails under the direction rule (14, 2 and 5 under lab #31's bands; 13, 2 and 6
as registered), 8 of 11 genuine tests passing (8, 1 and 5 of 14 as registered); M4 15, 2 and 4 (14, 2 and 5), 8 of 11;
M3 14, 2 and 5, with the direction right for 14 of 17 and 8 of 13 genuine tests; M2 12, 3 and 6, with 12, 9 and 7 of
13; lab #31 11, 5 and 5, with 11, 8 and 5 of 14.

Five of the seven genuine passes have a band that ends at the no-effect value or contains it (the table above); for
them "in band" says a direction or a null, not a size.

4 of the 7 calibration-implied or assumed checks pass (round 5: 5). Milestones 5 to 7 added no genuine test: lab #52
searched for new checks of notes and informedness under rules fixed before the search, and no candidate passed them
(4.3); milestone 6 added a reported row, and milestone 7 no check out of sample. The genuine tests that pass are about
time and engagement and the exposure shifts of feed experiments (V5's half, V6's ranking ratio, V1's misinformation);
none is about what people write, how they like across groups or what they know. The model round moved two verdicts out
of sample, both from pass to undecided near a band's edge (V4, V10's misinformation); 4.6 sets them against round 5's
diagnostic.

### 4.3 Findings

**The most partisan authors are still amplified more than the middle (V5), with a stated cause.** On the holdback design
the more partisan half's amplification, ranked over chronological, is 1.076 (1.042 to 1.110; pass; round 5 1.356), and
the most partisan tenth's over the middle fifth's is 1.606 (1.451 to 1.759; round 5 1.723), against the field's no extra
amplification. Without the impressions of posts removed or demoted by the end of their life they are 1.097 and 1.672;
the treated's impressions of all posts are 1.175 times as many on the ranked feed (round 5: 1.379, 1.786 and 1.079).
Round 5's diagnostic had predicted the fall (1.09): under the shipped order the day's bot posts filled the top of the
chronological arm (4.6). Lab #51 split the treated's impressions by source (`exports/analysis-r8/notes.md`, 16 seeds, at
round 4's constants under the shipped order; not rerun). Most of the tenth's amplification comes from the ranking of
in-network posts: its direct in-network impressions are 1.61 times as many on the ranked feed, the middle fifth's 0.96
times, so ranking the in-network posts alone, with no recommendation and no reshare counted, already gives an extremes
ratio of 1.55. Of the tenth's excess over 1, direct in-network posts carry 53%, reshares 20% and recommendations 27%;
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
mostly clear: 0% of local worlds hold (97 of 100 failures clear), 0% of plausible ones (round 4 2%; the extremes in band
in 1%), and the ratio lies above 1 in every plausible world. The plausible ranges keep `outrage_appeal` between 0.8 and
1.8, far from the counterfactual's 0; its PRCC with the extremes ratio there is now -0.30, beyond 2 SE but with the
opposite sign to the counterfactual's lesson, behind habit (-0.55) and arousal's appeal (-0.39) (6.4). Under the
conditions of 4.5 the extremes fail under every condition, now with hostility's appeal at 0 too (1.33; round 5
undecided). The half is undecided at 4,000 people (1.03), with adaptation off (1.02) and with hostility's appeal at 0
(1.00), and fails with habit at 0 (0.82). In the jittered worlds the half lies in its band in 79% (round 4 99%; median
1.068).

Across the revised ranges the partisan half's ratio collapsed with adaptive bots in round 4: below 0.5 in 38 of the 67
non-degenerate worlds with adaptive farms (median 0.18), more so where bots are many (Spearman with `bot_share` -0.52),
and never with the other strategies (`exports/analysis-r8/v5_bots.txt`; not recomputed for round 6). In round 6, V5
holds in 3% of the non-degenerate worlds with adaptive farms against 40% with own-side and 29% with shared-pool farms
(`exports/analysis-r10/w-degenerate.txt`), and its half's top driver across the plausible ranges is `bot_share` (-0.77).
Lab #51's account, from 40 of M4's worlds rerun on the frozen binary: bots crowd human posts out of ranked feeds on
platforms the humans have mostly left. In the collapsed worlds 0.19 of society are users at the end, the in-network
inventory is 93% bot posts, the chronological feed still shows the treated about one human post a day by recency and the
ranked feed 0.01; the loss lies in the direct in-network slots. There the ratio measures the substitution of bots for
people, not an amplification of partisans. Why the ranking prefers bot posts is not isolated; the bots' boosts reaching
the counts the ranking reads are the likely reason (an inference). Lab #64 found a cause that was not known then: in
every newest-first cut the day's bot posts came first (4.6). Lab #69 fixed that order; the collapse was not measured
again at round 6's constants, though the strategy split above shows the adaptive farms still decide V5 across the
revised ranges. Lab #51's pre-registration stands: a model change motivated by this diagnosis would make V5's extremes
post hoc unless its strength came from an independent source (8.6, item 1).

**Informedness: a break lowers it (V2) and removing reshares raises it (V10); both are judged in direction only.** The
break lowers users' informedness, as in the field: raw -0.0131 (sd 0.0027 across seeds). Divided by the treated's spread
at the start, 0.0228, the change reads -0.571 SD against the field's -0.19 and -0.098 SD (round 5: -0.503); at lab #31's
spread of about 0.08 the same raw change would read about -0.16 SD, inside the old band. The field's SDs are of a
knowledge index across very different people, the model's of a narrow latent quantity, and no study reports a raw
change; so lab #48 judges both checks on their sign alone (2.5), a rule set after both results were known. Under it V2's
informedness passes; removing reshares still raises informedness, raw +0.0009 (sd 0.0009), +0.038 SD, against the
field's decrease, so V10's fails, while the treated's misinformation share falls by 5.2%, undecided on the band's bound
of 5% (round 5: -8.4%, a pass; 4.6). Across worlds V2's sign is the field's in 100% of local, 96% of plausible and 61%
of the non-degenerate revised worlds (round 4: 100%, 94% and 55%). V10's sign is the wrong one in 91% of local and 82%
of plausible worlds (round 4: 94% and 92%). Under the engagement ranking V2's informedness is -0.197 SD and V10's
+0.058.

Lab #48's reshare counts (M4's constants under the shipped order, `exports/analysis-r7/notes.md`, not rerun) explain
V10's sign: under the integrity preset reshares carried 16.0% Informative impressions against 25.1% for the other items,
and more false ones (3.30% against 2.18%), so removing them gives the treated items with more news and less
misinformation, and both belief terms raise informedness. The share chance (model.md 7.1) rests on arousal and in-group
hostility, and Informative posts share only through the quality term. A fix would need a share propensity for news set
on an in-sample source; lab #53 searched for one and found none. Gonzalez-Bailon et al. (2024) hold only posts reshared
at least once, so they give no comparison of reshared items with original posts, and their closest figure (about 20% to
25% of large reshare trees classed as political) mixes units and shares a project and period with V10's source
(`exports/research-r8/notes.md`). No proposal went to the owner and the share term stays as it is.

No new test of informedness or of notes was found (lab #52). Nyhan et al. (2023)'s knowledge outcomes are nulls in SD
units and fail the scale rule; Bergeron-Boutin et al. (2026) fail the scale and design rules; a ratio rule against V2's
raw change was rejected as a yardstick built on a post hoc check. The search recorded two future options (8.6, item 3).
V1's runs compute the treated's informedness, which no one has read; a check on it must fix its band before it is
opened.

**Hiding flagged posts barely moves time, and the treated's own toxicity hardly responds (V3).** Time falls by 1.01%
against the field's 10% (fail; round 5 0.95%), at a dose of 0.0535 of the treated's impressions hidden. The engagement
ranking, whose dose is 3.5 times larger (0.1875), gives -2.1% (-2.6% to -1.6%), undecided on the band's bound of -2%
(round 5: -2.6%, a pass). The failure is clear: the size is too small in every local and plausible world (0% hold), 96
of 100 local and 191 of 200 plausible failures lie beyond seed noise, and the sign holds in 99% of both; the 5% to 95%
range of local effects is -1.4% to -0.2%. With seeds of their own the local worlds' spread in V3's time is mostly seed
noise (seed share 0.76). Across the revised ranges it holds in 5% of the non-degenerate worlds (round 4 4%). The
treated's own toxicity, the known limit, falls by 0.33% (-1.09% to +0.35%) against the field's -30%, and by 1.7% under
the engagement ranking at its larger dose; it takes the field's direction in 86% of local and 90% of plausible worlds,
more strongly where the exposure contagion is stronger (PRCC -0.52 across the revised ranges). Hiding 7% of
impressions changes the hostile share of a feed by a few points at most, which at the contagion's in-sample strength
moves the chance of a hostile post by a few percent at most. A field effect of -30% implies channels the model lacks,
such as replies drawn by what one sees; no run here separates them.

**Fewer like-minded posts barely move the toxic share (V1).** -3.9% (-8.1% to +1.4%) against the field's -11%, undecided
as in round 5 (-0.4%), its mean now inside the band. The engagement ranking gives -0.8% (-3.8% to +1.8%), undecided
(round 5: -4.4%, a pass). V1 holds in 67% of local worlds (round 4 53%) and 55% of plausible ones (round 4 44%), with
the default's sign in 77% and 72%; the local median is -4.4% and the plausible median -2.9%, both inside the band's edge
of -2%, and seed noise (seed share 0.67 locally, 28 of 33 failures within noise) scatters the worlds to both sides. The
size the field found survives neither the jitter nor the belief ranges; whether the model's small effect lies inside or
outside the band is a question of seeds (8.2, item 5). Under the conditions of 4.5 the check passes with bots at a tenth
(-10.2%) and with nobody leaving (-6.1%) and fails with hostility's appeal at 0 (+4.6%). Round 5's diagnostic had
predicted a pass under the neutral order before the refits (-8.1%); after them it stays undecided (4.6).

**People like out-group posts too rarely (V6); the ranking trims out-group exposure as in the field.** The out-group
share of in-network likes is 0.616 of its share of impressions (round 5 0.582), against 0.83 to 0.94 for clicks in
Bakshy et al.; the in-group appeal of hostility is the largest gap in lab #36's decomposition of `P_like`. The global
runs agree: `outrage_appeal` has PRCC -0.84 across the plausible and -0.86 across the revised ranges. The failure is
robust: 92 of 100 local worlds fail the item, 84 of them clearly, and the likes check holds in 10% of local and 16% of
plausible worlds (round 4: 4% and 10%). The ranking ratio, 0.913 (0.887 to 0.940), passes; it holds in 77% of local and
60% of plausible worlds (round 4: 81% and 65%).

**Under the field's notes design most shares come before the note (V7), but that design was chosen after the result.**
M2 traced V7's 1.000 to the integrity preset's `noted_penalty` of 1.0, which drops a noted post below everything a
viewer reads, and measured 0.842 without it (`exports/analysis-r5/v7-*`). Lab #41 then decided, from documentation of
the field platform rather than from those numbers, that V7 is judged under the field's notes design: the integrity
preset with community notes on and `noted_penalty` 0, since X does not demote noted posts (the University of
Washington's press release on Slaughter et al. 2025, of 2025-09-18, quoting Saveski). Meta, by contrast, has demoted
posts its fact-checkers rate false (read through search summaries only), so the integrity preset's penalty stands for a
fact-check demotion, a design choice (model.md 14.1). Under that design V7 is 0.831 (0.806 to 0.856), inside the band of
0.70 to 0.95 (round 5 0.813); the old mean of daily shares gives 0.872 and the engagement ranking 0.913. It holds in
100% of local, 98% of plausible and 83% of the non-degenerate revised worlds (75% of living platforms), more outrage
appeal giving more shares after notes (PRCC -0.53 plausible, -0.39 revised). Lab #52 found no independent notes test:
Chuai et al. (2024)'s roll-out result can be worked out from V7 and the model's halved share chance after a note, and
Slaughter et al.'s views would need per-post impression counts before and after a note and a placebo arm with notes
decided but not shown. As registered, under the preset as it stands, V7 still reads 1.000 on every one of 16 seeds at
round 6's constants (4.2).

**V9 is still undecided, its mean inside the band.** The ad-load elasticity is -0.016 (-0.035 to +0.002) on 16 seeds
(round 5 -0.020). Its raw change is 111 time units with an SD of 235 across seeds: the model's response to ad load is
small and noisy. The local worlds, each on 8 seeds of its own, have a median of -0.026. V9 holds in 87% of local worlds
(round 4 80%), all 13 failures within noise, with the sign kept in 96%; across the plausible ranges in 70%, 55 of 59
failures within noise. It fails with nobody leaving (an elasticity of 0: the ad load acts only through people leaving)
and passes with adaptation off and with habit at 0 (4.5). The engagement ranking passes (-0.034).

**The integrity preset's feed against the field (review finding F8).** Every V check and facts 3, 6 and 7 are judged
under the integrity preset as the realistic feed (2.3). Under the shipped order of round 5 bots wrote 0.40 of what V5's
participants read on the ranked feed and 0.46 on the chronological one (seeds 1 to 16,
`exports/analysis-r9/c1_bots.txt`), from 71 bot accounts beside 2,000 people. Round 5's diagnostic, the order lab #69
shipped, at round 5's constants, gave 0.275 and 0.165 (4.6); the share was not measured again at round 6's constants.
Outrage posts are 0.380 of the preset's impressions at round 6's constants (16 seeds, `exports/recs7/final-int16.txt`;
round 4's lab #50 block: about 0.43). The field reports political content at 13.5% of Facebook feeds and uncivil content
at 3.2% (`exports/research-recs/notes.md`). This feed lies behind V5, V6 and fact 6.

**What passes.** Fewer like-minded posts cut misinformation exposure (-11%) and time (-5.5%) within the field's bands;
after a break, use stays lower (-20% against -23% and -15%) and informedness falls (in direction, post hoc); removing
reshares cuts engagement (-3.8%), and misinformation exposure by 5.2%, at the band's edge; ranking amplifies the more
partisan half (1.08) and trims out-group exposure a little (0.91); Outrage is shared 2.7 times as often per impression
as the non-hostile styles. Friction's effect on the truth of shares (+0.5%) is undecided. These are the model's time,
engagement and exposure mechanics and its built-in directions. As registered, V1's time passes in a relative band and
fails in the field's SDs (4.1); five of the seven genuine passes test a direction or a null, and only one of them, V5's
half, moves with adaptation off (4.2).

### 4.4 The engagement ranking as the feed

Judged on the engagement ranking instead, the battery gives 11 passes, 6 undecided and 4 fails under either rule for the
informedness checks (`exports/validation-r10/validation.md`; counted from the verdicts its intervals get in 4.1),
against 15, 2 and 4 in round 5. Four verdicts moved from pass to undecided: V1's toxic share (-0.8%), V1's
misinformation (-1.7%, its interval reaching above 0), V3's time (-2.1%, at the band's bound) and V10's misinformation
(-7.3%). It does better than the integrity preset on V9 (-0.034, a pass), and worse on V1's time (-9.8%, undecided),
V1's toxic share and misinformation, V6's ranking ratio (0.759, below the band), V6's likes (0.39) and V10's engagement
(-1.2%, undecided); V5's extremes fail under both (1.62), and V2's informedness passes under both (-0.197 SD, which
also lies inside the band of lab #31). V3's dose is 3.5 times the integrity preset's (0.1875 against 0.0535), so its V3
is not like for like. The checks where the integrity preset fits better (V1's time and misinformation, V6) are the
ones about how a ranked feed with integrity measures differs from one without.

### 4.5 The default world under fixed conditions (lab #58)

The default world, every item of all three batteries, on seeds 1 to 16, under one fixed condition at a time, run again
at round 6's constants (`exports/robustness/r10-c0-baseline` to `r10-c9-noleave`; every cell with its interval is in
`exports/analysis-r10/conditions.txt`). The four harm checks (H1.1, H4.1, H9.2 and H9.4) are round 9's, the headline
battery rerun at the corrected index (`exports/robustness/r13-c0-baseline` to `r13-c9-noleave`,
`exports/analysis-r13/conditions.txt`): no verdict changed, their flags are round 6's, and so are the battery's counts
per condition. The baseline is 2,000 people and 365 days. The sizes are 1,000 and 4,000 people.
The horizons are 180 and 730 days, run for the headline claims only. The mechanisms off are adaptation (the rates of
learning, imitation, contagion, learned intensity and evasion at 0), hostility's appeal (`outrage_appeal` 0), bots at a
tenth, habit (`habit_gain` 0) and nobody leaving (`churn_base`, `harassment_exit` and `reputation_sensitivity` 0). Round
5's last column, the diagnostic's neutral order within a day, has no successor: since lab #69 that order is the model,
and section 4.6 compares round 6 with round 5. Doses were not re-set and no constant was refitted for a condition. Each
cell gives the effect on the seed means and the verdict on the 95% interval: P pass, U undecided, F fail. The
definitions of blind, size-dependent and horizon-dependent are in 2.5, the commands in 2.8. The chain's files label H9's
checks "design 34"; the short names below use the renamed labels.

Stylized facts (F3.2 is a known limit, F3.5 a reported row and F1.2, a known limit in these runs, a reported row since
lab #73; none of them is required; F3.5 is printed with its sign and judged on its size). Lab #73's two checks, F1.4
and F1.5, ran on the default world alone (3.1), not under these conditions:

| Check | Band | 2,000, 365 d | 1,000 | 4,000 | no adaptation | no appeal | bots a tenth | no habit | nobody leaves |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| F1.1 | 0 or more | +0.593 P | +0.558 P | +0.595 P | +0.349 P | +0.119 P | +0.592 P | +0.343 P | +0.546 P |
| F1.2 (reported) | 1 to 1.8 | +8.74 F | +8.11 F | +9.42 F | +4.22 F | +3.00 F | +9.46 F | +5.94 F | +8.63 F |
| F1.3 | 0.05 to 0.4 | +0.221 P | +0.197 P | +0.224 P | +0.098 P | -0.062 F | +0.199 P | +0.128 P | +0.180 P |
| F2.1 | 0.01 to 0.15 | +0.141 U | +0.142 U | +0.126 P | +0.014 P | -0.031 F | +0.145 U | -0.010 F | +0.086 P |
| F2.2 | 0.01 to 0.15 | +0.102 P | +0.107 P | +0.080 P | +0.000 F | -0.005 F | +0.123 P | +0.007 U | +0.077 P |
| F3.1 | 0.4 to 0.9 | +0.563 P | +0.572 P | +0.554 P | +0.589 P | +0.787 P | +0.558 P | +0.879 P | +0.615 P |
| F3.2 (limit) | -0.03 to 0.03 | -0.039 U | -0.042 F | -0.044 F | -0.066 F | +0.057 F | -0.003 P | -0.023 U | -0.034 U |
| F3.3 | 0.5 to 0.9 | +0.798 P | +0.754 P | +0.841 P | +1.29 F | +1.23 F | +0.810 U | +1.02 F | +0.718 P |
| F3.4 | 1.05 to 3 | +1.09 U | +1.06 U | +1.09 P | +1.15 P | +0.986 U | +1.09 U | +0.914 F | +1.03 U |
| F3.5 (reported) | within 0.05 | -0.044 P | -0.040 P | -0.048 U | -0.025 P | -0.001 P | -0.041 P | -0.022 P | -0.047 U |
| F4.1 | 0.3 to 0.85 | +0.785 P | +0.779 P | +0.768 P | +0.662 P | +0.828 P | +0.760 P | +0.858 U | +0.757 P |
| F5.1 | 0.03 to 0.3 | +0.082 P | +0.060 P | +0.108 P | +0.044 U | +0.087 P | +0.040 U | +0.077 P | +0.000 F |
| F6.1 | 0.02 to 0.25 | +0.062 P | +0.056 P | +0.079 P | +0.160 P | -0.254 F | -0.333 F | +0.013 U | -0.070 F |
| F7.1 | -0.4 to 0.1 | -0.163 P | -0.165 P | -0.166 P | -0.172 P | -0.267 P | -0.205 P | -0.239 P | -0.178 P |
| F7.2 | -0.4 to 0.1 | -0.324 P | -0.319 P | -0.326 P | -0.327 P | -0.387 U | -0.368 P | -0.368 P | -0.341 P |
| F7.3 | -0.15 to 0.15 | -0.003 P | -0.002 P | -0.003 P | -0.003 P | -0.009 P | -0.008 P | -0.002 P | -0.005 P |

Headline claims (H8 retired by lab #67):

| Check | Band | 2,000, 365 d | 1,000 | 4,000 | 180 d | 730 d | no adaptation | no appeal | bots a tenth | no habit | nobody leaves |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| H1.1 | -1 to -0.5 | -0.861 P | -0.871 P | -0.830 P | -0.743 P | -0.945 P | -0.761 P | -0.352 F | -0.919 P | -0.679 P | -0.851 P |
| H1.2 | -0.33 to 0.33 | -0.222 P | -0.237 P | -0.203 P | -0.301 P | -0.027 P | -0.258 P | +0.163 P | -0.233 P | +0.435 F | -0.338 U |
| H2.1 | 0 or more | +0.009 P | +0.013 P | +0.006 P | +0.015 P | +0.016 P | +0.016 P | -0.013 F | +0.012 P | -0.011 F | -0.000 U |
| H2.2 | at most 0 | -0.098 P | -0.088 P | -0.100 P | -0.088 P | -0.077 P | -0.054 P | -0.023 P | -0.088 P | -0.040 P | -0.120 P |
| H3.1 | 0 to 0.5 | +0.069 P | +0.081 P | +0.064 P | +0.062 P | +0.067 P | +0.001 P | +0.048 P | +0.002 P | +0.088 P | +0.073 P |
| H3.2 | 3 or more | +13.5 P | +14.2 P | +12.9 P | +15.8 P | +14.0 P | +26.3 P | +28.8 P | +7.60 P | +26.5 P | +11.3 P |
| H4.1 | at most 0 | -0.174 P | -0.160 P | -0.162 P | -0.114 P | -0.221 P | -0.033 P | -0.033 P | -0.147 P | -0.059 P | -0.141 P |
| H4.2 | 0.9 or more | +1.16 P | +1.15 P | +1.15 P | +1.01 P | +1.39 P | +1.05 P | +1.19 P | +1.12 P | +1.32 P | +0.930 P |
| H5.1 | 1 or more | +1.29 P | +1.28 P | +1.30 P | +1.22 P | +1.46 P | +1.24 P | +1.16 P | +1.25 P | +1.05 P | +1.18 P |
| H5.2 | at most 0.01 | -0.015 P | -0.011 P | -0.013 P | -0.014 P | -0.006 P | -0.000 P | +0.005 P | -0.016 P | -0.001 P | -0.009 P |
| H6.1 | 1 or more | +1.28 P | +1.30 P | +1.25 P | +1.43 P | +0.995 U | +1.35 P | +0.854 F | +1.30 P | +0.685 F | +1.51 P |
| H7.1 | at most 0 | -2.42 P | -1.63 P | -3.70 P | -3.11 P | -0.034 U | +0.013 U | -2.55 P | -0.099 P | -2.14 P | -2.09 P |
| H9.1 | 0.75 or more | +0.834 P | +0.841 P | +0.832 P | +0.760 P | +1.01 P | +0.950 P | +1.03 P | +0.809 P | +1.40 P | +0.684 F |
| H9.2 | at most 0.5 | +0.155 P | +0.182 P | +0.146 P | +0.170 P | +0.144 P | +0.421 P | +0.400 P | +0.145 P | +0.206 P | +0.135 P |
| H9.3 | 1 or more | +1.47 P | +1.49 P | +1.46 P | +1.18 P | +2.18 P | +1.35 P | +1.75 P | +1.36 P | +1.85 P | +1.01 P |
| H9.4 | at most 1 | +0.207 P | +0.254 P | +0.206 P | +0.248 P | +0.157 P | +0.459 P | +0.326 P | +0.215 P | +0.306 P | +0.207 P |

Out-of-sample checks (V1.5 is the reported row and V3.3 the known limit; neither is required):

| Check | Band | 2,000, 365 d | 1,000 | 4,000 | no adaptation | no appeal | bots a tenth | no habit | nobody leaves |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| V1.1 | -0.12 to 0.12 | -0.059 P | -0.055 P | -0.067 P | -0.054 P | -0.059 P | -0.106 P | -0.032 P | -0.075 P |
| V1.2 | -0.35 to -0.02 | -0.039 U | -0.039 U | -0.028 U | -0.005 U | +0.046 F | -0.102 P | +0.033 U | -0.061 P |
| V1.3 | -0.1 to 0.05 | -0.055 P | -0.060 P | -0.061 P | -0.051 P | -0.009 P | -0.054 P | -0.027 P | -0.054 P |
| V1.4 | -0.5 to 0 | -0.106 P | -0.117 P | -0.124 P | -0.118 P | +0.076 F | -0.111 P | -0.043 P | -0.103 P |
| V1.5 (reported) | -0.05 to 0.004 | -0.108 F | -0.118 F | -0.121 F | -0.104 F | -0.027 U | -0.127 F | -0.067 U | -0.115 F |
| V2.1 | -0.14 to 0.02 | -0.049 P | -0.046 P | -0.053 P | -0.065 P | +0.031 F | -0.007 P | -0.025 P | -0.034 P |
| V2.2 | at most 0 | -0.571 P | -0.584 P | -0.554 P | -0.637 P | -0.775 P | -0.857 P | -0.497 P | -0.704 P |
| V2.3 | -0.35 to -0.08 | -0.202 P | -0.205 P | -0.213 P | -0.212 P | -0.023 F | -0.142 P | +0.141 F | -0.214 P |
| V3.1 | -0.25 to -0.02 | -0.010 F | -0.009 F | -0.009 F | -0.007 F | -0.001 F | -0.004 F | +0.001 F | -0.007 F |
| V3.2 | -0.3 to 0 | -0.015 P | -0.017 P | -0.018 P | -0.013 P | +0.004 U | -0.011 P | -0.002 U | -0.015 P |
| V3.3 (limit) | -0.45 to -0.1 | -0.003 F | -0.001 F | -0.006 F | -0.000 F | -0.000 F | -0.010 F | +0.001 F | -0.007 F |
| V4.1 | 0 to 0.25 | +0.005 U | +0.013 P | +0.010 P | +0.012 P | +0.009 P | +0.016 P | +0.007 P | +0.014 P |
| V5.1 | 1 to 5 | +1.08 P | +1.11 P | +1.03 U | +1.02 U | +1.00 U | +1.17 P | +0.823 F | +1.09 P |
| V5.2 | at most 1.1 | +1.61 F | +1.62 F | +1.58 F | +1.77 F | +1.33 F | +1.47 F | +1.40 F | +1.68 F |
| V6.1 | 0.85 to 1 | +0.913 P | +0.915 P | +0.909 P | +0.922 P | +1.11 F | +0.945 P | +1.03 F | +0.924 P |
| V6.2 | 0.75 to 0.97 | +0.616 F | +0.608 F | +0.617 F | +0.591 F | +0.921 P | +0.794 P | +0.703 F | +0.673 F |
| V7.1 | 0.7 to 0.95 | +0.831 P | +0.838 P | +0.833 P | +0.807 P | +0.919 U | +0.824 P | +0.905 P | +0.845 P |
| V8.1 | 1.3 to 3 | +2.67 P | +2.66 P | +2.73 P | +2.66 P | +1.94 P | +2.59 P | +2.11 P | +2.66 P |
| V9.1 | -0.15 to -0.01 | -0.016 U | -0.027 U | -0.024 U | -0.031 P | -0.027 U | -0.012 U | -0.068 P | -0.000 F |
| V10.1 | -0.8 to -0.05 | -0.052 U | -0.081 U | -0.053 U | -0.075 P | -0.119 P | -0.116 P | -0.145 P | -0.045 U |
| V10.2 | -0.5 to -0.01 | -0.038 P | -0.025 P | -0.052 P | -0.048 P | -0.004 U | -0.032 P | -0.018 U | -0.039 P |
| V10.3 | -0.1 to 0.1 | -0.023 P | -0.016 P | -0.026 P | -0.034 P | -0.006 P | -0.009 P | -0.020 P | -0.014 P |
| V10.4 | at most 0 | +0.038 F | +0.070 F | +0.041 F | +0.089 F | -0.003 U | -0.037 P | +0.055 F | -0.010 U |

The short names:

| Name | Check |
| --- | --- |
| F1.1 | More outrage impressions than chronological |
| F1.2 (reported) | Outrage impressions, engagement ranking / chronological, whole worlds (a known limit until lab #73) |
| F1.3 | Lower reflective value per impression than chronological |
| F1.4 | Outrage share, served / shadow chronological feed of the same users (Milli et al.'s design; lab #73, not in the table) |
| F1.5 | Outrage share of the treated, ranked with integrity / chronological (Guess et al.'s design; lab #73, not in the table) |
| F2.1 | Outrage share of posts rises under the engagement ranking |
| F2.2 | It rises more than without learning |
| F3.1 | Time spent under chronological / engagement ranking |
| F3.2 (limit) | Polarisation change of the treated, chronological minus placebo, in SDs (the field's design and unit) |
| F3.3 | Toxic share of the treated's impressions, last 90 days, chronological / ranked with integrity |
| F3.4 | Misinformation share of the treated's impressions, last 90 days, chronological / ranked with integrity |
| F3.5 (reported) | Relative difference in polarisation around day 90 |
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
| H9.1 | Engagement index, coexistence design / most engaging design |
| H9.2 | Harm index, coexistence design / most engaging design |
| H9.3 | Engagement index, coexistence design / engagement ranking |
| H9.4 | Harm index, coexistence design / engagement ranking |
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

Verdict counts on the 95% interval (pass, undecided, fail), required checks only: 13 facts, 16 claims and 21 checks out
of sample, 50 in all. Round 5's counts stand in brackets, of its own totals (14 facts, 17 claims, 21; 52 in all):

| Condition | Facts, of 13 | Claims, of 16 | Out of sample, of 21 |
| --- | --- | --- | --- |
| Baseline: 2,000 people, 365 days | 11, 2, 0 (13, 1, 0) | 16, 0, 0 (17, 0, 0) | 13, 4, 4 (15, 2, 4) |
| 1,000 people | 11, 2, 0 (13, 1, 0) | 16, 0, 0 (16, 1, 0) | 14, 3, 4 (15, 2, 4) |
| 4,000 people | 13, 0, 0 (13, 1, 0) | 16, 0, 0 (17, 0, 0) | 13, 4, 4 (16, 1, 4) |
| 180 days | not run | 16, 0, 0 (16, 1, 0) | not run |
| 730 days | not run | 14, 2, 0 (16, 1, 0) | not run |
| Adaptation off | 10, 1, 2 (12, 0, 2) | 15, 1, 0 (16, 1, 0) | 15, 2, 4 (16, 0, 5) |
| Hostility's appeal 0 | 6, 2, 5 (7, 1, 6) | 13, 0, 3 (13, 0, 4) | 8, 6, 7 (9, 6, 6) |
| Bots at a tenth | 8, 4, 1 (10, 3, 1) | 16, 0, 0 (15, 1, 1) | 18, 1, 2 (15, 4, 2) |
| Habit 0 | 7, 3, 3 (9, 2, 3) | 13, 0, 3 (15, 0, 2) | 11, 3, 7 (11, 4, 6) |
| Nobody leaves | 10, 1, 2 (11, 1, 2) | 13, 2, 1 (14, 1, 2) | 15, 2, 4 (15, 1, 5) |

The out-of-sample column counts the later rules (V7 on lab #41's design, the informedness checks in direction), as the
battery prints them. The baseline's 11, 2, 0 for the facts: fact 2's rise (0.141, interval 0.131 to 0.152, band to
0.15) and fact 3's misinformation ratio (1.09, interval 1.04 to 1.13, band from 1.05) are undecided on their bands'
edges.

**What the out-of-sample battery is blind to.**

- With adaptation off (learning, imitation, contagion, learned intensity and evasion all at rate 0), 17 of the 21
  required checks keep their verdict (round 5: 19). V4, V9 and V10's misinformation go from undecided to pass, and V5's
  half from pass to undecided.
- With nobody leaving, 17 of 21 keep their verdict (round 5: 20). V1's toxic share and V4 go from undecided to pass,
  V10's informedness from fail to undecided, and V9 fails at an elasticity of exactly 0: the ad load acts only through
  people leaving (`lifecycle.rs`, the annoyance window).
- The seven genuine passes as registered (4.2), by condition:

| Genuine pass | 1,000 people | 4,000 people | Adaptation off | Appeal 0 | Bots a tenth | Habit 0 | Nobody leaves |
| --- | --- | --- | --- | --- | --- | --- | --- |
| V1 time | P | P | P | P | P | P | P |
| V1 misinformation | P | P | P | F | P | P | P |
| V2 later use | P | P | P | F | P | F | P |
| V3 engagement | P | P | P | U | P | U | P |
| V5 partisan half | P | U | U | U | P | F | P |
| V6 ranking ratio | P | P | P | F | P | F | P |
| V10 engagement | P | P | P | U | P | U | P |

So six of the seven genuine passes are blind to adaptation, and all seven to churn and to the bots' number. Six move
with hostility's appeal at 0 and five with habit at 0. The battery's passes depend on the appeal of hostility and on
habit; apart from V5's half they do not test learning, imitation, the contagion, learned intensity, evasion or churn.
V1's time passes under every condition: it tests nothing the conditions vary. The four checks the order fix left
undecided at the defaults (V1's toxic share, V4, V9 and V10's misinformation) pass under several conditions each.

**Size (1,000, 2,000 and 4,000 people).**

- A verdict differs for 4 of the 50 required checks: fact 2's rise (undecided at 1,000 and 2,000 people, a pass at
  4,000: 0.126), fact 3's misinformation ratio (undecided, undecided, a pass at 4,000: 1.09), V4 (undecided at 2,000
  only: 0.013 and 0.010 at 1,000 and 4,000) and V5's half (undecided at 4,000: 1.03). Round 5's five (fact 1's old
  outrage check, fact 3's day-90 check, fact 6, H8 and V9) are gone: fact 6 now passes at all three sizes (0.056,
  0.062, 0.079).
- 12 more keep their verdict while two of their intervals lie apart: F2.2, F3.1, F5.1, H1.1, H1.2, H2.2, H3.2, H6.1,
  H7.1 (-1.63, -2.42 and -3.70 per 1,000 users), H9.4, V10.2 and V10.3.
- Every number of this document is stated for 2,000 people, which is now also the browser build's start (lab #65;
  `crates/incentive-app/src/lab/mod.rs`, `default_population`). Counts that do not scale with the society are listed
  in section 9.

**Horizon (180, 365 and 730 days; headline claims only).**

- A verdict differs for 2 of the 16 checks: H6 (undecided at 730 days: 0.995, interval 0.953 to 1.037; 1.43 at 180
  days) and H7 (undecided at 730 days: -0.034, interval -0.158 to +0.091; -3.11 at 180 days). Round 5's pair was H7 and
  H8.
- 12 more keep their verdict while two of their intervals lie apart: H1.1 (-0.74, -0.86, -0.94), H1.2 (-0.30, -0.22,
  -0.03), H2.1, H2.2, H3.2, H4.1, H4.2 (1.01, 1.16, 1.39), H5.1 (1.22, 1.29, 1.46), H9.1 (0.76, 0.83, 1.01), H9.2, H9.3
  and H9.4.
- The facts and the out-of-sample checks were not run at other horizons.

**Mechanisms.** The verdicts that move among the 50 required checks (round 5, of 52: adaptation off 6, appeal 0 22,
bots at a tenth 11, habit 0 13, nobody leaves 8):

| Condition | Verdicts that move, of 50 | Which, from and to |
| --- | --- | --- |
| Adaptation off | 10 | F2.1 U to P; F2.2 P to F; F3.3 P to F; F3.4 U to P; F5.1 P to U; H7.1 P to U; V4.1 U to P; V5.1 P to U; V9.1 U to P; V10.1 U to P |
| Hostility's appeal 0 | 22 | F1.3 P to F; F2.1 U to F; F2.2 P to F; F3.3 P to F; F6.1 P to F; F7.2 P to U; H1.1 P to F; H2.1 P to F; H6.1 P to F; V1.2 U to F; V1.4 P to F; V2.1 P to F; V2.3 P to F; V3.2 P to U; V4.1 U to P; V5.1 P to U; V6.1 P to F; V6.2 F to P; V7.1 P to U; V10.1 U to P; V10.2 P to U; V10.4 F to U |
| Bots at a tenth | 8 | F3.3 P to U; F5.1 P to U; F6.1 P to F; V1.2 U to P; V4.1 U to P; V6.2 F to P; V10.1 U to P; V10.4 F to P |
| Habit 0 | 17 | F2.1 U to F; F2.2 P to U; F3.3 P to F; F3.4 U to F; F4.1 P to U; F6.1 P to U; H1.2 P to F; H2.1 P to F; H6.1 P to F; V2.3 P to F; V3.2 P to U; V4.1 U to P; V5.1 P to F; V6.1 P to F; V9.1 U to P; V10.1 U to P; V10.2 P to U |
| Nobody leaves | 10 | F2.1 U to P; F5.1 P to F; F6.1 P to F; H1.2 P to U; H2.1 P to U; H9.1 P to F; V1.2 U to P; V4.1 U to P; V9.1 U to F; V10.4 F to U |

Hostility's appeal carries the most, as in round 5: with it at 0, 22 verdicts move, among them fact 1's reflective
value, both checks of fact 2, H1's cut in the harm index, H2's survey and H6; H9's harm index over Max no longer fails
there (0.400). Habit
carries 17 and moves H1's engagement cost, which turns positive without habit (+0.435, a fail). Fact 2's rise depends on
the contagion (0.014 with adaptation off). H9 needs people to be able to leave (nobody leaves: 0.684 of the most
engaging design's engagement, a fail, and 1.014 of the engagement ranking's). Bots at a tenth no longer move any claim
(round 5: H7 and H8). Fact 6 fails under three conditions and is undecided under a fourth (3.1). The switch is not a
clean cut: with the appeal at 0 much else changes besides the term a check reads (4.3). H9 and V1's reported row under
the conditions are read in 3.3 and 4.1, the facts in 3.1.

### 4.6 The order of posts within a day (labs #64 and #69)

**The defect and its fix.** Round 5's second code review (`exports/review-2026-11-29/code-review.md`, finding C1) found
that posts of one day were ordered by post id, descending. People wrote in index order and then the bots, so in every
"newest first" the day's bot posts came first, then people with high indices. The chronological feed used that order,
and so did the cap on in-network candidates of every ranked feed (the newest 48, or 80 on a chronological feed), and the
cap binds (79.8 of 80 candidates a feed). Round 5 sized it with a diagnostic build that was not shipped
(`exports/recs6/c1-diag/`), with the constants not refitted, and said it showed what to expect from a fix, not what
would be found. Lab #69 shipped exactly that diagnostic: every post gets a fixed pseudo-random place within its day,
`day_slot(post) = splitmix64(post)`, then the post id, the same for every viewer, in the chronological feed and in the
newest-first cut of in-network candidates (`ranking.rs`, `ranking/candidates.rs`, one comparator
`ranking::newest_first`). Its build reproduces the diagnostic binary byte for byte on reduced runs
(`exports/recs7/tooling/identity.log`). Then came the refits (2.2) and the chain, so round 6's values mix the fixed
order with a calibration made under it, which is what round 5's diagnostic lacked.

The bots' share of what V5's participants read, integrity preset, seeds 1 to 16, from round 5 (`exports/analysis-r9/
c1_bots.txt`) and, at round 6's constants, from round 7 (lab #74; `exports/analysis-r11/v5`, script
`exports/analysis-r11/scripts/bots_r11.py`, output `exports/analysis-r11/bots.txt`; both configurations written from
the current defaults):

| Order within a day | Chronological arm | Ranked arm (placebo) |
| --- | --- | --- |
| Shipped until round 5 (post ids, descending) | 0.460 (0.434 to 0.486) | 0.404 (0.385 to 0.424) |
| Neutral (round 5's diagnostic, now the model) | 0.165 (0.154 to 0.176) | 0.275 (0.263 to 0.287) |
| Paired difference | -0.295 (-0.318 to -0.272) | -0.129 (-0.145 to -0.113) |
| Neutral, at round 6's constants (round 7, lab #74) | 0.176 (0.162 to 0.189) | 0.292 (0.274 to 0.309) |

The old order gave the bots nearly two thirds of their share of a chronological feed and a third of their share of a
ranked one, and it decided which feed showed more of them: the chronological one under the old order, the ranked one
under the neutral order. At round 6's constants a viewer-day of the switched group holds 1.44 bot items of 8.17 on the
chronological arm (direct 1.05, reshared 0.39, recommended 0) and 2.81 of 9.60 on the ranked arm (direct 1.42, reshared
0.91, recommended 0.49); ranked minus chronological, paired, +0.116 (+0.107 to +0.126). So the order fix cut the share
and the refits moved it little. Bots are `population.bot_share` 0.05 of the accounts and post once a day each. Lab #74
set no band and no target: an in-sample target needs a field figure for the share of what people see that bots wrote.
Round 8 searched for one under lab #79's rule (`exports/analysis-r12/bots-literature.md`; 5 searches, 12 candidate
figures): no figure counts. No study, platform or audit found publishes the share of impressions, exposures or timeline
items that bots, spam or fake accounts wrote in a general feed of real users, so there is no target, and the model's
0.292 ranked and 0.176 chronological stay documented as model outputs. What the search found counts accounts or posts,
not exposure: the platforms' own account shares (Twitter's 10-K for 2021, false or spam accounts fewer than 5% of
monetisable daily users; Meta 2019, about 5% of monthly active accounts fake), studies' account shares (Pfeffer et al.,
arXiv 2301.11429, nearly 20% of 40 million active accounts on one day of Twitter in 2022 scored as likely bots; Ng and
Carley, arXiv 2501.00855, about 20% across seven event datasets) and post shares (Pew 2018, 66% of tweeted links to
popular sites from suspected bots; Luceri et al., the 2018 midterm debate, 2% of accounts wrote about 31% of tweets).
The model's 5% of accounts matches the platforms' figures and lies below the academic 20%. Two leads stay unread (a
refused fetch, and a figure cited only in a survey).

**What the fix moved against round 5, and what the diagnostic had predicted.** Seeds 1 to 16, full size; "predicted"
is round 5's diagnostic, the neutral order at round 5's constants (`exports/robustness/r9-c10-neutral-order`, recomputed
the same way); "found" is round 6 at its final constants (3.1, 3.3, 4.1). The see-less row's harm numbers predate C4
and were not re-measured; at the corrected index the 8-seed difference is -0.056 (3.3):

| Check | Round 5, old order | Predicted (neutral, round 5's constants) | Found, round 6 |
| --- | --- | --- | --- |
| Fact 3, misinformation share, chronological over ranked (band from 1.05) | 1.82, pass | 1.07 (1.02 to 1.13), undecided | 1.09 (1.04 to 1.13), undecided |
| Fact 6, the break's wellbeing gain in SDs (band 0.02 to 0.25) | +0.060, pass | -0.038 (-0.067 to -0.009), FAIL | +0.062, pass, with `time_cost` refitted to it |
| See-less weight 5 minus 0, harm index (H8, band above 0) | +0.052, pass | -0.044 (-0.068 to -0.020), FAIL | -0.052 (-0.095 to -0.010) on 8 seeds; H8 retired |
| V1, toxic share (band -0.35 to -0.02) | -0.004, undecided | -0.081, pass | -0.039 (-0.081 to 0.014), undecided |
| V10, misinformation share (band -0.8 to -0.05) | -0.084, pass | -0.045, undecided | -0.052 (-0.065 to -0.037), undecided |
| V4, truth of shares (band 0 to 0.25) | +0.009, pass | +0.010, pass | +0.0046 (-0.0006 to 0.0097), undecided |
| V5, partisan half (band 1 to 5) | 1.356, pass | 1.089, pass | 1.076, pass |
| V5, extremes (band below 1.1) | 1.723, FAIL | 1.655, FAIL | 1.606, FAIL |
| V6, likes (band 0.75 to 0.97) | 0.582, FAIL | 0.622, FAIL | 0.616, FAIL |
| V1, time in SDs (reported) | -0.130, FAIL | -0.147, FAIL | -0.108, FAIL |
| Fact 1, Outrage difference | 0.576 | 0.574 | 0.593 |
| Fact 3, toxic ratio | 0.699 | 0.732 | 0.798 |
| H9, four checks | all pass | all pass | all pass |

- **As predicted:** V10's misinformation became undecided (-0.045 predicted, -0.052 found); fact 3's misinformation
  ratio fell to its band's edge (1.07 predicted, 1.09 found); V5's half fell to 1.08 (1.09 predicted) and still passes;
  V5's extremes and V6's likes moved as predicted and still fail; the see-less penalty lowers the harm index (-0.044
  predicted, -0.052 found), so the backfire that H8 claimed was the old order.
- **Not as predicted:** V1's toxic share was predicted to pass (-0.081) and stays undecided after the refits, with V1's
  dose refitted from 0.27 to 0.24 (at 0.27 the fixed order gave a dose of -0.370 against the target of -0.33). Fact 6
  was predicted to fail and passes, because lab #70 refitted the value of time to it (0.03 to 0.07). V4 was not
  predicted to move (+0.010 under the diagnostic): its move comes with the refits or with seed noise. Its per-seed
  spread doubled (SD 0.0097 against 0.0049), and it passes under every condition of 4.5, at 1,000 and 4,000 people
  too: the undecided verdict of the default world reads as noise around a small positive effect.
- **Not moved:** fact 1's amplification, fact 3's time check, H1 to H7, all of H9, V5's extremes and V6's likes keep
  their verdicts. Fact 3's polarisation in the field's design moved from -0.013 to -0.039 SD and became a known limit
  (3.1); the diagnostic had not read it.

**Reading.** Round 5 named three results that the public texts leaned on and that rested on the old order: the see-less
backfire, the size of "more misinformation under a chronological feed" (fact 3 and V10's misinformation) and the sign
of fact 6 at the fitted value of time. With the order fixed, the backfire is gone (H8 retired; the penalty lowers the
harm index while harassment, misinformation and departures rise, 3.3), the misinformation shift keeps its direction and
loses most of its size, and fact 6 holds again only through a refitted value of time. The coexistence claim, the
amplification of outrage and the cost of a calmer feed did not depend on the order, as round 5 had said.

### 4.7 The Outrage level (lab #78)

**The question,** registered on lab #78 before any build or run (2.2): do the headline claims depend on the absolute
Outrage level? In the engagement-ranking world the same viewers' shadow chronological feed shows 0.474 Outrage (lab #73;
3.1) against Milli et al.'s 18.4% anger in chronological timelines, while the toxic share is anchored in sample through
Outrage's toxicity of 0.28 (3.2). The levers are lab #77's two world assumptions (model.md 7.5, 11):
`world.outrage_preference`, added to every archetype's intrinsic value of writing Outrage, and `world.outrage_toxicity`,
Outrage's base toxicity, for people's and bots' posts alike. At their defaults, 0 and 0.28, they reproduce round 7
exactly: all 18 facts rows on seeds 1 to 16 have round 7's per-seed values (`exports/robustness/r12-control-facts`
against `r11-facts`), the report on seeds 1 to 8 is identical to round 7's (`exports/report-r12` against `report-r11`, 0
lines differ; `exports/analysis-r12/scripts/control.py`), and the builder's small run (300 people, 60 days) gives daily
files byte-identical to round 7's binary (`exports/analysis-r12/builder-check`).

**The anchors,** fixed before any run, each the mean of seeds 1 to 8 at 2,000 people and 365 days: (a) the Outrage
share of the engagement-ranking world's shadow chronological feed (lab #73's audit), pooled over the summary window:
0.184 within 0.01, Milli et al.'s 18.4% anger in chronological timelines (Table 23, all tweets); (b) the integrity
preset's toxic share over the summary window: its value at the defaults, measured first, 0.04194, within 5% (0.00210).
At the defaults (a) reads 0.4773.

**The registered step did not converge** (`exports/analysis-r12/step.out`, `step.log`). It was a bisection on the taste
for (a) with the toxicity fixed, then on the toxicity for (b) with the taste fixed, repeated until both held, at most
four cycles. A taste of -0.375 meets (a) (0.1840), but at that taste the integrity toxic share reached only 0.0202 at
toxicity 1.0, and at toxicity 1.0 the shadow Outrage collapsed to 0.0083: very toxic Outrage is removed by the
integrity preset's classifier and abandoned by authors. Later cycles ran to a degenerate pair (taste 0, toxicity 1.0:
a world almost without Outrage), where no reading was taken. The toxic share is not monotone in the toxicity (at taste
0: 0.0419 at 0.28, 0.0272 at 1.0), so the bisection could miss a crossing.

**The amendment,** registered on lab #78 before the scan and before any reading of facts or claims: for each toxicity
on a grid (0.28, 0.35, 0.42, 0.50, 0.60, 0.75 and 0.90) the taste is bisected over -1 to 1, the catalogue's range, to
meet (a), and (b) is read at that pair; a crossing between grid points is refined by bisection on the toxicity along
the curve; if no point reached (b), that the two anchors cannot hold at once would be the step's result, and the
reading would wait for the owner. The curve (`exports/analysis-r12/scripts/scan.py`, `scan.out`):

| Toxicity | Taste fitted to (a) | Integrity toxic share (b) |
| --- | --- | --- |
| 0.28 | -0.375 | 0.0131 |
| 0.315 (refined) | -0.3125 | 0.0360 |
| 0.3237 (refined) | -0.3125 | 0.0437 |
| 0.3325 (refined) | -0.25 | 0.0544 |
| 0.35 | -0.25 | 0.0762 |
| 0.42 | -0.094 | 0.1511 |
| 0.50 | +0.063 | 0.1523 |
| 0.60 | +0.313 | 0.1171 |
| 0.75 | +0.625 | 0.1134 |
| 0.90 | +1.0, (a) not met (shadow 0.102) | 0.1957 |

**The step's result:** `world.outrage_preference` -0.3125 and `world.outrage_toxicity` 0.3237; (a) reads 0.1753 and
(b) 0.04366. The toxic share is steep in the toxicity near the anchor (0.036 at 0.315, 0.054 at 0.3325). Nothing else
moved: no refit of the value of time, the contagion, the uptake, the price or the living income; the presets, the atlas
and every band stay as they are.

**The reading,** taken once at that pair (`exports/robustness/r12-runs.sh diagnostic`): the facts and the headline
claims on seeds 1 to 16 (`exports/robustness/r12-diag-facts`, `r12-diag-headline`) against the default world's values
(`r10-c0-baseline`, `r11-facts`), with verdicts by the 95% t intervals of the per-seed values
(`exports/analysis-r12/scripts/verdicts.py`, `verdicts.txt`); V1 to V10 stay unread. Its harm numbers (the H1, H4 and
H9 harm rows of the table below and the presets table's harm column) were measured before C4 (bot posts counted among
wrongful sanctions) and were not repeated. Every check of H1 to H7 and H9 passes at both levels:

| Check | Default | Re-anchored |
| --- | --- | --- |
| H1 harm index, Q&B vs ER, relative | -0.834 | -0.669 |
| H1 engagement index, relative | -0.221 | -0.185 |
| H2 survey, ER minus Q&B | +0.0086 | +0.0076 |
| H2 wellbeing of ever-users, ER minus Q&B | -0.098 | -0.050 |
| H3 toxic, threshold 0.3 / default | 0.071 | 0.033 |
| H3 false positives, threshold 0.3 / default | 13.5 | 16.7 |
| H4 harm index, trap solution minus ER | -0.178 | -0.136 |
| H4 engagement index, trap solution / ER | 1.161 | 1.088 |
| H5 engagement, intensity 1 / 0.6 | 1.291 | 1.211 |
| H5 wellbeing, intensity 1 minus 0.6 (band below 0.01) | -0.015 | +0.003 (-0.0005 to 0.0064) |
| H6 engagement, last 95 days, ER / Q&B | 1.276 | 1.227 |
| H7 harassment, report trust 1 minus 0 | -2.42 | -4.33 |
| H9 engagement, coexistence / Max | 0.835 | 0.944 |
| H9 harm index, coexistence / Max | 0.160 | 0.281 |
| H9 engagement, coexistence / ER | 1.471 | 1.397 |
| H9 harm index, coexistence / ER | 0.207 | 0.247 |

**The outcome by lab #78's rule:** no headline verdict changes, so the headline claims survive a field-anchored Outrage
level in a diagnostic without refits, and the absolute level stays a documented limit; the rule calls for no model
round. H5's wellbeing check comes closest to its bound (upper end 0.0064 against 0.01). Since nothing was refitted,
every difference mixes the lower level with a calibration made at the higher one.

**Facts: five verdicts change** (default to re-anchored, seeds 1 to 16):

- Fact 1 in Milli et al.'s design (1d): 1.436 (1.387 to 1.486), pass, to 2.151 (2.097 to 2.205), fail.
- Fact 1 in Guess et al.'s design (1e), per-seed ratios: 1.680 (1.610 to 1.750), pass, to 2.181 (2.082 to 2.279),
  fail.
- Fact 3's polarisation (known limit): -0.039, undecided, to -0.072 (-0.088 to -0.056), fail.
- Fact 6, the break's wellbeing gain: 0.062 (0.030 to 0.093), pass, to 0.046 (0.009 to 0.083), undecided.
- Fact 2's rise: 0.141 (0.131 to 0.152), undecided, to 0.049 (0.043 to 0.055), pass; its learning check stays a pass
  (0.102 to 0.017).

Unchanged verdicts: fact 1's direction (0.593 to 0.341) and reflective value (0.221 to 0.105); fact 3's time, toxic and
misinformation checks (the misinformation ratio stays undecided); facts 4, 5 and 7. The whole-world ratio (reported),
as the mean of the per-seed ratios, rises from 8.96 to 24.2.

**Reading.** With Outrage scarcer, the engagement ranking concentrates it more, so the ratio that matched the field at
the model's own level overshoots at the field's level. The model matches the field's level or the field's ratio, not
both, without refits: a model round that re-anchored the level would also have to weaken the ranking's pull toward
Outrage (hostility's appeal, which fact 2's rise depends on; at the re-anchored level fact 2 passes with room) and refit
the value of time for fact 6. That is a refinement of realism; the headline does not depend on it (8.2, item 1).

**The levels.** The nine presets on seeds 1 to 8 at both levels (`exports/analysis-r12/presets-diag` against
`exports/analysis-r11/presets`; `exports/analysis-r12/scripts/presets_levels.py`, `presets-levels.md`), default to
re-anchored; Outrage impressions and posts are shares, harassment is per 1,000 users and users are the share of society:

| Preset | Outrage impressions | Outrage posts | Attack posts | Toxic | Harassment | Users | Engagement | Harm index |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| ER | 0.679 -> 0.375 | 0.451 -> 0.153 | 0.016 -> 0.029 | 0.128 -> 0.088 | 3.89 -> 6.00 | 0.477 -> 0.565 | 0.163 -> 0.152 | 0.345 -> 0.228 |
| Chrono | 0.080 -> 0.014 | 0.182 -> 0.053 | 0.014 -> 0.021 | 0.009 -> 0.003 | 3.17 -> 4.68 | 0.470 -> 0.476 | 0.097 -> 0.094 | 0.072 -> 0.075 |
| Q&B | 0.016 -> 0.013 | 0.172 -> 0.061 | 0.017 -> 0.026 | 0.0004 -> 0.0016 | 3.38 -> 5.34 | 0.628 -> 0.616 | 0.126 -> 0.124 | 0.053 -> 0.072 |
| Calm | 0.194 -> 0.096 | 0.196 -> 0.062 | 0.011 -> 0.017 | 0.022 -> 0.017 | 1.13 -> 2.43 | 0.547 -> 0.547 | 0.108 -> 0.101 | 0.261 -> 0.243 |
| Sub | 0.012 -> 0.013 | 0.159 -> 0.058 | 0.015 -> 0.024 | 0.0004 -> 0.0017 | 2.81 -> 4.92 | 0.648 -> 0.635 | 0.125 -> 0.122 | 0.046 -> 0.068 |
| Paid | 0.841 -> 0.402 | 0.574 -> 0.172 | 0.016 -> 0.027 | 0.177 -> 0.114 | 3.98 -> 6.00 | 0.383 -> 0.537 | 0.154 -> 0.147 | 0.459 -> 0.260 |
| Integrity | 0.383 -> 0.289 | 0.321 -> 0.120 | 0.025 -> 0.047 | 0.042 -> 0.044 | 9.05 -> 14.91 | 0.598 -> 0.581 | 0.157 -> 0.143 | 0.314 -> 0.309 |
| Max | 0.753 -> 0.277 | 0.499 -> 0.137 | 0.020 -> 0.032 | 0.171 -> 0.061 | 8.63 -> 11.85 | 0.596 -> 0.686 | 0.283 -> 0.225 | 0.445 -> 0.206 |
| Coexist | 0.246 -> 0.111 | 0.294 -> 0.083 | 0.010 -> 0.013 | 0.019 -> 0.017 | 1.96 -> 2.78 | 0.747 -> 0.746 | 0.236 -> 0.210 | 0.071 -> 0.057 |

- The engagement ranking's Outrage share of posts falls from 0.451 to 0.153, near the field's 18% anger; the integrity
  feed still shows 0.289 Outrage impressions against the field's 13.5% political and 3.2% uncivil content.
- More people stay on the hostile designs (ER 0.477 to 0.565, Max 0.596 to 0.686); the coexistence preset stays at
  0.746, so its lead in users narrows but stays (H9 against ER 1.397).
- **A side effect of the lever:** harassment rises in every preset, because the taste lowers only the Outrage style, so
  hostile authors (trolls above all) shift to Attack posts, which roughly double (ER 0.016 to 0.029, integrity 0.025 to
  0.047). A model round would have to treat Outrage and Attack together (8.2, item 1).

## 5. Stability (local)

### 5.1 Hold shares

100 worlds, every assumption jittered about +-25%, each world on seeds of its own, no degenerate world
(`exports/robustness/r10-local/summary.md`; round 4 from `r8-local`, the same worlds and seeds; round 5's second sample
of worlds, `r9-h-local`, for the headline claims; `exports/analysis-r10/worlds.txt`, `w-compare.txt`). Round 9's rerun
of the headline claims at the corrected harm index on the same worlds and seeds (`exports/robustness/r13-local`) moved
no hold or sign share. "Sign" is given for the check named. Facts 1 and 3 changed their checks (lab #68), so their
shares do not compare with round 4's.

| Item | Holds | Round 4 | Round 5, sample 2 | Sign (check) | Round 4 sign |
| --- | --- | --- | --- | --- | --- |
| Fact 1 amplification | 99% | 68% | - | 100% (both required) | 100% |
| Fact 2 outrage learning | 87% | 98% | - | 100%, 100% (rise, learning) | 100%, 100% |
| Fact 3 chronological feed | 44% | 57% | - | 100% (time), 98% (toxic), 68% (misinformation) | 100% (all) |
| Fact 4 forwarding limits | 100% | 98% | - | 100% | 100% |
| Fact 5 harassment exit | 94% | 100% | - | 100% | 100% |
| Fact 6 deactivation | 50% | 46% | - | 64% | 61% |
| Fact 7 notifications off | 98% | 99% | - | 70% (wellbeing) | 73% |
| H1 calmer feed | 79% | 73% | 75% | 90% (engagement) | 96% |
| H2 survey misranks | 70% | 75% | 71% | 70% (survey) | 75% |
| H3 strict classifier | 100% | 100% | 100% | 100% | 100% |
| H4 trap solution | 100% | 100% | 100% | 99% (engagement) | 99% |
| H5 notifications | 100% | 98% | 100% | 93% (wellbeing) | 89% |
| H6 lead lasts | 90% | 95% | 96% | 90% | 95% |
| H7 report trust | 100% | 100% | 100% | 100% | 100% |
| H9 coexistence | 90% | - | 96% | 92% (engagement over Max) | - |
| V1 | 67% | 53% | - | 77% (toxic) | 66% |
| V2 | 93% | 99% | - | 100% (informedness, negative) | 100% |
| V3 | 0% | 0% | - | 99% (time) | 99% |
| V4 | 100% | 99% | - | 100% | 99% |
| V5 | 0% | 0% | - | 100% (extremes) | 100% |
| V6 | 8% | 3% | - | 91% (ranking), 100% (likes) | 89%, 100% |
| V7 | 100% | 100% | - | 100% (below 1) | 100% |
| V8 | 97% | 96% | - | 100% | 100% |
| V9 | 87% | 80% | - | 96% | 97% |
| V10 | 8% | 6% | - | 91% (informedness, positive) | 94% |

H8, retired, held in 79% of these worlds in round 4 and 74% in round 5's second sample. What moved:

- **Fact 1** holds in 99%: its required checks are now the direction of the outrage difference (in band in 100%,
  median 0.548 against the default's 0.593) and the reflective value (99%). Its whole-world ratio, a known limit in
  these runs and a reported row since lab #73, fails in every world (median 9.0); lab #73's two checks were not run
  across worlds.
- **Fact 2** fell from 98% to 87% through its rise, whose default (0.141) sits near the upper bound of 0.15; 9 of its 13
  failures lie within noise (local median 0.119, round 4 0.093).
- **Fact 3** fell from 57% to 44%, now through its misinformation ratio: in band in 56% (round 4 100%) and above 1 in
  68%, local median 1.074 against round 4's 1.757. Its toxic ratio lies in band in 85% (95%). Its known limit, the
  polarisation in the field's design, lies in band in 34% (median -0.040), and the reported day-90 row in 63%.
- **H1** rose from 73% to 79% through its engagement cost (local median -0.226, round 4 -0.259); 19 of its 21 failures
  are clear. **H6** fell from 95% to 90%, 7 of 10 failures clear. **H9** holds in 90% (round 5's second sample 96%); 9
  of its 10 failures lie within noise, all on the engagement check (median 0.852).
- **V1** rose from 53% to 67% with its toxic share (in band in 67%, median -4.4% against round 4's -2.5%). **V5's** half
  lies in band in 79% (round 4 99%; median 1.068). **V10's** misinformation lies in band in 74% (round 4 96%). V2 fell
  from 99% to 93% through its later use (93% in band).

The local medians lie near the default's 16-seed effects: fact 1's difference 0.548 against 0.593, V7 0.851 against
0.831, V9 -0.026 against -0.016, V1's toxic share -4.4% against -3.9%. Still below 80%: fact 6 (50%), on a knife edge
(5.4); fact 3 (44%), through its misinformation ratio; H1 (79%) through its engagement cost; H2 (70%), whose survey
follows the survey's weights; V1 (67%). Signs below 75%: fact 6 and fact 7's wellbeing effect sit near zero or on a
knife edge, fact 3's misinformation ratio lies near 1, and H2's survey difference near 0.

### 5.2 A world's failure against seed noise

The failure classes of 2.6, from the summary, at item level, with the robust seed SD. "Seed share" is for the check
named, robust, with round 4's after it (`exports/analysis-r10/w-tables.txt`, `w-compare.txt`).

| Item | Failing | Noise-compatible | Clear | Seed share (check), round 4 | Round 4: failing, compatible, clear |
| --- | --- | --- | --- | --- | --- |
| Fact 1 amplification | 1 | 1 | 0 | 0.11, 0.13 (outrage difference) | 32, 28, 4 |
| Fact 2 outrage learning | 13 | 9 | 4 | 0.08, 0.10 (rise) | 2, 0, 2 |
| Fact 3 chronological feed | 56 | 40 | 16 | 0.30, 0.21 (misinformation) | 43, 21, 22 |
| Fact 5 harassment exit | 6 | 6 | 0 | 0.41, 0.49 | 0, 0, 0 |
| Fact 6 deactivation | 50 | 15 | 35 | 0.04, 0.05 | 54, 26, 28 |
| H1 calmer feed | 21 | 2 | 19 | 0.01, 0.01 (engagement) | 27, 6, 21 |
| H2 survey misranks | 30 | 14 | 16 | 0.06, 0.04 (survey) | 25, 11, 14 |
| H6 lead lasts | 10 | 3 | 7 | 0.01, 0.02 | 5, 4, 1 |
| H9 coexistence | 10 | 9 | 1 | 0.05 (engagement over Max) | - |
| V1 | 33 | 28 | 5 | 0.67, 0.47 (toxic) | 47, 40, 7 |
| V2 | 7 | 6 | 1 | 0.13, 0.09 (later use) | 1, 0, 1 |
| V3 | 100 | 4 | 96 | 0.76, 0.79 (time) | 100, 2, 98 |
| V5 | 100 | 3 | 97 | 0.25, 0.35 (extremes) | 100, 11, 89 |
| V6 | 92 | 8 | 84 | 0.04, 0.05 (likes) | 97, 7, 90 |
| V7 | 0 | 0 | 0 | 0.64, 0.73 | 0, 0, 0 |
| V8 | 3 | 2 | 1 | 0.23, 0.20 | 4, 3, 1 |
| V9 | 13 | 13 | 0 | 0.41, 0.42 | 20, 20, 0 |
| V10 | 92 | 55 | 37 | 0.58, 0.53 (informedness) | 94, 35, 59 |

Facts 4 and 7, H3, H4, H5, H7 and V4 fail in 0 to 2 worlds each, all within noise. Fact 2's failures are now mostly
within noise, fact 5's six all are, and H9's almost all. Seed shares moved both ways; each is a ratio of variances over
100 worlds and itself noisy. A share near 1 (V3's time 0.76, its own toxicity 0.86, V4 0.83) means the +-25% worlds
barely differ beyond seed noise even on 4 or 8 seeds, so V3's local drivers cannot be read; across the plausible ranges
V5's and V9's can, V3's only partly (6.4).

### 5.3 Seeds per world and the robust seed SD

Lab #46 gave every world seeds of its own and the default world 16 (2.6); round 6 kept that design and round 4's worlds
and seeds, so its default column and medians compare with round 4's directly. Lab #42 replaced the pooled seed SD by the
robust one of 2.6: a check whose ratio has a denominator near 0 in a few worlds carried an inflated pooled SD into every
world. Recounted from `checks.csv` (`exports/analysis-r10/w-classes.txt`; the headline claims from round 9's rerun at
the corrected harm index, `exports/analysis-r13/w-classes-r13.txt`), the robust SD reproduces the summary's, and the
pooled SD gives:

- **Local:** the pooled SD lies within 0.89 to 1.39 times the robust SD for every check but H3's toxic ratio (1.42, no
  failures) and V6's ranking ratio (2.01). The classes barely move: V5 3 against 4 noise-compatible of 100, V1's toxic
  share 28 against 29, V6's ranking ratio 16 against 22.
- **Plausible:** above 1.4 only H1's engagement cost (1.44), H3's toxic ratio (2.73, no failures), H5's engagement
  (1.46, no failures), H9's engagement over the engagement ranking's (1.56, no failures), V2's later use (1.54), V5's
  extremes (1.72), V6's ranking ratio (2.11) and V9 (1.41). V5's failures are 35 noise-compatible of 199 with the
  robust SD against 69 with the pooled.
- **Revised ranges:** 44 of the 55 checks lie above 1.3; H3's toxic ratio at 25.9, H6 14.8, V2's affective
  polarisation 14.7 and its later use 13.6, V5's extremes 7.4, V8 7.0, H1's engagement 6.1, H9's engagement over the
  engagement ranking's 5.4 and over Max's 4.2, V1's toxic share 3.8, H7 3.5 and V9 3.3. At item level:

| Item (revised ranges) | Failing | Compatible, robust SD | Compatible, pooled SD | Round 4: failing, robust, pooled |
| --- | --- | --- | --- | --- |
| H6 lead lasts | 65 | 26 | 65 | 65, 26, 65 |
| V3 | 180 | 18 | 57 | 180, 17, 54 |
| V2 | 160 | 32 | 98 | 161, 20, 82 |
| V5 | 146 | 39 | 91 | 142, 42, 94 |
| V8 | 42 | 5 | 22 | 47, 12, 24 |
| Fact 2 outrage learning | 149 | 26 | 39 | 154, 8, 27 |
| H2 survey misranks | 86 | 17 | 43 | 84, 17, 36 |
| H7 report trust | 91 | 82 | 90 | 85, 77, 84 |
| H9 coexistence | 147 | 8 | 17 | - |
| V10 | 187 | 44 | 74 | 184, 30, 48 |

V1 is left out: the recount counts its reported row as if it were required. Across the revised ranges the failures of
H6, V2, V3, V5, V8 and H9 are mostly clear with the robust SD, H7's mostly within noise with either. The guard never
fired. Worlds whose seeds agree exactly occur only across the revised ranges: H3's toxic ratio (13 worlds, no toxic
impression at the strict threshold on either seed; round 4 14) and V9 (1). Unclassed failures come only from worlds
without a value: V7 in 16 worlds and V8 in 3 by the summary (the recount gives 15 for V5's extremes and for V8). Because
one SE serves every world, a world whose own seeds are far noisier than the typical world's can be called clear when
its own noise would cover the gap; with a median as the basis, that is the price of not letting such worlds inflate
everyone's SE.

### 5.4 What is robust and what hinges on the defaults

- **Robust to +-25%:** facts 1, 4 and 7, H3, H4, H5 and H7 hold in 98% to 100% of worlds, their few failures within
  noise; fact 5 in 94%, all failures within noise. Fact 1 keeps its direction everywhere. H1's cut in the harm index
  holds in every world.
- **H9 holds in 90%:** 9 of its 10 failures lie within noise, on the engagement check; the harm checks hold everywhere.
- **Fact 2 holds in 87%:** its rise sits near the band's upper bound at the defaults, and most failures lie within
  noise.
- **Fact 3 leans on the defaults** through its misinformation ratio, now near 1 (in band in 56%), while the time check
  holds in 100% and the toxic ratio in 85%.
- **Fact 6 hinges on the defaults:** 50% hold, the 5% to 95% range of world effects -0.17 to 0.35 against a band of
  0.02 to 0.25. The `time_cost` calibration pins one combination of several assumptions on a knife edge.
- **H2 hinges on a measurement assumption:** the survey ranks the engagement ranking above Q&B in 70% of worlds; its
  drivers are the survey's weights (6.4). The wellbeing half holds in every world.
- **H1's engagement cost** holds in 79% (19 of 21 failures clear).
- **Out of sample:** V4 (100%), V7 under its post hoc design (100%), V8 (97%), V2 under the direction rule (93%) and V9
  (87%) are stable; V1 holds in 67%, mostly within noise. The failures of V3, V5, V6 and V10 are robust (37 to 97 clear
  failures each).

## 6. Sensitivity (plausible and global)

### 6.1 Hold shares across the plausible ranges

200 worlds, none degenerate (`exports/robustness/r10-plausible/summary.md`; round 4's `r8-plausible` on the same worlds;
round 5's second sample `r9-h-plausible` for the headline claims). The headline claims' shares are round 9's, the
headline battery rerun on the same worlds and seeds at the corrected harm index (`exports/robustness/r13-plausible` and
`r13-global`, `exports/analysis-r13/batches-r13.txt`); round 4's and round 5's predate C4. The plausible ranges stand
for beliefs about the assumptions (2.6), with the bot farms adaptive throughout. Beside each plausible share stand round
4's, round 5's where it ran, and, from the revised ranges (6.2), the share over the 189 non-degenerate worlds and over
the 192 living platforms of lab #49.

| Item | Plausible | Round 4 | Round 5, sample 2 | Revised, non-degenerate | Revised, living | Sign (check), plausible |
| --- | --- | --- | --- | --- | --- | --- |
| Fact 1 | 94% | 62% | - | 60% | 58% | 100% (direction), 97% (reflective) |
| Fact 2 | 81% | 86% | - | 21% | 20% | 99%, 99% (learning) |
| Fact 3 | 34% | 28% | - | 3% | 3% | 100% (time), 86% (misinformation) |
| Fact 4 | 98% | 97% | - | 94% | 95% | 100% |
| Fact 5 | 93% | 95% | - | 42% | 37% | 100% |
| Fact 6 | 30% | 30% | - | 12% | 10% | 62% |
| Fact 7 | 98% | 100% | - | 95% | 93% | 100% (time), 68% (wellbeing) |
| H1 | 64% | 61% | 60% | 33% | 30% | 100% (harm), 90% (engagement) |
| H2 | 66% | 70% | 68% | 54% | 52% | 66% (survey) |
| H3 | 100% | 100% | 100% | 93% | 91% | 100% |
| H4 | 100% | 100% | 100% | 91% | 85% | 100% (harm), 92% (engagement) |
| H5 | 97% | 96% | 96% | 88% | 89% | 100% (engagement), 81% (wellbeing) |
| H6 | 90% | 92% | 96% | 66% | 65% | 90% |
| H7 | 100% | 100% | 100% | 52% | 55% | 100% |
| H9 | 90% | - | 86% | 22% | 21% | 84% (engagement over Max), 100% (harm over Max) |
| V1 | 55% | 44% | - | 20% | 18% | 72% (toxic) |
| V2 | 84% | 85% | - | 15% | 14% | 96% (informedness, negative) |
| V3 | 0% | 0% | - | 5% | 7% | 99% (time) |
| V4 | 93% | 94% | - | 72% | 72% | 93% |
| V5 | 0% | 2% | - | 23% | 21% | 100% (extremes) |
| V6 | 12% | 8% | - | 4% | 4% | 88% (ranking), 100% (likes) |
| V7 | 98% | 100% | - | 83% | 75% | 100% (below 1) |
| V8 | 98% | 97% | - | 78% | 73% | 100% |
| V9 | 70% | 68% | - | 62% | 57% | 89% |
| V10 | 10% | 7% | - | 1% | 2% | 82% (informedness, positive) |

H8, retired, held in 64% of plausible worlds in round 4 and 61% in round 5's second sample. What holds across plausible
worlds:

- **Holds almost everywhere (90% to 100%):** the engagement ranking's outrage amplification and reflective cost (fact 1,
  94%; revised 60%), forwarding limits (fact 4, 98%; 94%), harassment exits (fact 5, 93%; 42%), notifications off (fact
  7, 98%; 95%), the strict classifier's trade-off (H3; 93%), the trap solution (H4; 91%), notifications raising
  engagement (H5, 97%; 88%), the lead lasting (H6, 90%; 66%), report trust (H7; 52%), coexistence (H9, 90%; 22%); out of
  sample V4 (93%; 72%), V7 under its post hoc design (98%; 83%), V8 (98%; 78%). Q&B cuts the harm index by more than
  half in every plausible world (H1's harm check; 61% of the non-degenerate revised worlds, 96% in direction).
- **Holds in most worlds:** V2 under the direction rule (84%; 15%), fact 2 (81%, down from 86%; 21%), V9 (70%; 62%),
  H2's survey (66%; 54%), H1 (64%: its engagement cost leaves the band where habit forms fast; 33%), V1 (55%, up from
  44%; 20%).
- **Hinges on the assumptions:** fact 3 (34%; 3%), through its toxic ratio (in band in 54%) and its misinformation
  ratio (78%, round 4 100%), and fact 6 (30%; 12%).
- **Fails robustly:** V3, V5, V6 and V10 hold in 0% to 12% of worlds (1% to 23% revised).

One standard error of a 200-world share is 3 to 4 points. Fact 1's rise from 62% to 94% is its change of checks
(lab #68), not a model effect. Moved by more than one standard error otherwise: V1 up by 11 points (its toxic share in
band in 56%, round 4 46%), fact 2 down by 5 (its rise's top drivers are now `choice_temperature`, -0.59, and the
contagion, +0.57), V6 up by 4; against round 5's second sample, H6 down by 6 and H9 up by 4.

### 6.2 Hold shares across the revised ranges

240 worlds, 51 of them degenerate (round 4: 52; all 51 were degenerate in round 4 too,
`exports/analysis-r10/degenerate-overlap.txt`), so 189 non-degenerate, and 192 living platforms
(`exports/robustness/r10-global/summary.md`; `exports/analysis-r10/worlds.txt`, `w-living.txt`, `w-compare.txt`; the
headline claims from round 9's rerun at the corrected harm index on the same worlds and seeds,
`exports/robustness/r13-global`, `exports/analysis-r13/batches-r13.txt`, `botsplit-r13.txt`). Hold
shares over all worlds, over the non-degenerate ones and over the living platforms; "sign" for the main check over all
worlds (a world without a value counts as not sharing the sign).

| Item | All | Non-degen. | Living | Round 4 (all, non-degen.) | Sign | Round 4 sign |
| --- | --- | --- | --- | --- | --- | --- |
| Fact 1 | 59% | 60% | 58% | 42%, 43% | 99% (direction), 70% (reflective) | 100%, 71% |
| Fact 2 | 18% | 21% | 20% | 16%, 18% | 60%, 40% | 53%, 30% |
| Fact 3 | 3% | 3% | 3% | 1%, 2% | 98% (time) | 98% |
| Fact 4 | 91% | 94% | 95% | 88%, 92% | 100% | 100% |
| Fact 5 | 33% | 42% | 37% | 31%, 39% | 79% | 80% |
| Fact 6 | 13% | 12% | 10% | 12%, 12% | 84% | 86% |
| Fact 7 | 89% | 95% | 93% | 89%, 96% | 98% (time) | 98% |
| H1 | 27% | 33% | 30% | 25%, 31% | 93% (harm) | 90% |
| H2 | 53% | 54% | 52% | 54%, 55% | 61% (survey) | 60% |
| H3 | 90% | 93% | 91% | 88%, 93% | 100% | 100% |
| H4 | 81% | 91% | 85% | 82%, 92% | 83% (harm) | 83% |
| H5 | 90% | 88% | 89% | 91%, 90% | 100% (engagement) | 100% |
| H6 | 66% | 66% | 65% | 65%, 65% | 66% | 65% |
| H7 | 53% | 52% | 55% | 51%, 55% | 53% | 51% |
| H9 | 20% | 22% | 21% | -; round 5's second sample 16%, 19% | 97% (harm over Max) | - |
| V4 | 67% | 72% | 72% | 65%, 72% | 67% | 65% |
| V8 | 66% | 78% | 73% | 63%, 75% | 85% | 86% |
| V9 | 58% | 62% | 57% | 60%, 62% | 81% | 86% |
| V1 | 18% | 20% | 18% | 7%, 7% | 47% (toxic) | 38% |
| V2 | 12% | 15% | 14% | 12%, 14% | 49% (informedness, negative) | 45% |
| V3 | 6% | 5% | 7% | 6%, 4% | 70% (time) | 71% |
| V5 | 18% | 23% | 21% | 20%, 24% | 55% (extremes) | 51% |
| V6 | 3% | 4% | 4% | 4%, 5% | 70% (ranking), 98% (likes) | 70%, 99% |
| V7 | 66% | 83% | 75% | 65%, 81% | 73% (below 1) | 72% |
| V10 | 1% | 1% | 2% | 4%, 2% | 65% (informedness, positive) | 70% |

The revised ranges are ranges to explore, not beliefs: they include worlds where a mechanism is off or doubled, and
model.md section 15 names failing worlds inside them. Low hold shares there map where a mechanism operates; they do not
by themselves refute it, and a fifth of the worlds are emptied platforms (6.3). The living platforms' shares lie within
5 points of the non-degenerate ones for every item but V7 (75% against 83%) and H4 (85% against 91%): the input
condition removes only about half of the degenerate worlds (6.3), so it answers nearly the same question. H8, retired,
held in 45% of the non-degenerate worlds in round 4 and 52% in round 5's second sample. Most shares moved by 3 points or
less against round 4. Moved more:

- **Fact 1** rose from 43% to 60% of the non-degenerate worlds: its required check is now a direction (in band in 99%),
  and its whole-world ratio (a known limit in these runs, a reported row since lab #73) lies in the field's 1.0 to 1.8
  in 15% of all worlds (median 3.2).
- **V1** rose from 7% to 20%, with its toxic share (in band in 34% of the non-degenerate worlds, round 4 23%).
- **H3** holds in 93% as in round 4; its 13 failures are a band artefact: the strict classifier leaves no toxic
  impression at all on either seed, an effect of exactly 0, which the band's open lower edge counts as failing (2.5).

The bot strategy still splits claims (`exports/analysis-r10/w-degenerate.txt`, non-degenerate worlds; H1 and H9 from
round 9's `exports/analysis-r13/botsplit-r13.txt`):

| Claim | Holds, adaptive bots | Own-side | Shared pool | Round 4, adaptive |
| --- | --- | --- | --- | --- |
| H7 report trust | 84% (56 of 67) | 25% | 41% | 84% |
| H6 lead lasts | 69% | 60% | 67% | 69% |
| H1 calmer feed | 28% | 40% | 33% | 28% |
| H9 coexistence | 24% | 25% | 19% | - |
| V5 | 3% | 40% | 29% | - |

Only adaptive farms brigade (model.md 3.5), so H7, which is about the reports they file, cannot hold in two thirds of
these worlds by construction; its median effect is -1.48 with adaptive farms against +0.05 and +0.03 with the others.
V5 holds almost only where the farms are not adaptive (4.3).

- **Robust across the ranges:** forwarding limits (94% non-degenerate), notifications off (95%), the strict classifier's
  trade-off (H3, 93%, its failures a band artefact), the trap solution (H4, 91%), notifications raising engagement (H5's
  engagement check, 100%). Q&B cuts the harm index in 93% of worlds (96% of the non-degenerate), by "far more" (at least
  half) in 61% of the non-degenerate ones; the engagement ranking shows more outrage than the chronological feed in 99%
  of worlds.
- **Hinges on the ranges:** fact 2's rise has the default's sign in 60% of worlds and its learning check in 40%; fact
  3's misinformation ratio lies in band in 85% of non-degenerate worlds but its toxic ratio in 10%; fact 6 lies above
  its band in most (median 0.59 SD against a band of 0.02 to 0.25); H2, H6 and H7 split about evenly, H7 by the bot
  strategy; H9 holds in 22%, mostly by the size of its gap in the harm index (6.7).
- **Out of sample:** no V finding that fails at the defaults holds in more than 23% of non-degenerate worlds. V2's
  informedness is negative in 49% of all worlds and 61% of the non-degenerate. V7 under its post hoc design holds in
  83% of the non-degenerate worlds.

### 6.3 Degenerate worlds

51 of the 240 revised worlds (21%) are degenerate, none of the plausible and none of the local ones; all 51 were
degenerate in round 4 too (round 4: 52). From `worlds.csv` (`exports/analysis-r10/w-degenerate.txt`), the degenerate
share by fifth of each assumption's revised range and its Spearman correlation with the degenerate flag (beyond 2 SE at
0.13 for 240 worlds), for the assumptions beyond it:

| Assumption | Revised range | Spearman | Degenerate share by fifth, lowest to highest |
| --- | --- | --- | --- |
| `habit_gain` | 0 to 0.1125 | -0.32 | 50%, 21%, 17%, 8%, 10% |
| `churn_base` | 0 to 0.1 | +0.30 | 2%, 15%, 27%, 19%, 44% |
| `outrage_appeal` | 0 to 3 | -0.28 | 44%, 21%, 19%, 12%, 10% |
| `leave_threshold` | -0.1 to 0.1 | +0.25 | 6%, 10%, 27%, 31%, 31% |
| `arousal_appeal` | 0 to 2 | -0.19 | 35%, 25%, 19%, 15%, 12% |
| `reflective_quality_weight` | 0 to 2 | -0.17 | 33%, 21%, 27%, 12%, 12% |
| `join_base` | 0 to 0.02 | -0.13 | 29%, 27%, 17%, 21%, 12% |
| `time_cost` | 0 to 0.4 | +0.13 | 12%, 19%, 21%, 27%, 27% |

The picture is round 4's. The ranges that mostly explore emptied platforms are the lowest fifth of `habit_gain` (0 to
0.0225, 24 of its 48 worlds degenerate) and, jointly, slow habit with high churn: of the 56 worlds with `habit_gain` in
its lowest two fifths and `churn_base` in its upper three, 30 are degenerate (54%), against 4 of the 56 with the
opposite. The top fifth of `churn_base` (44%) and the lowest fifths of `outrage_appeal` (44%) and `arousal_appeal` (35%)
come close: a platform that pulls little and holds little empties. No world with `habit_gain` and `outrage_appeal` both
in their upper three fifths is degenerate (0 of 83). The bot strategy does not matter (17 of 84 adaptive, 17 of 69
own-side, 17 of 87 shared-pool), nor do the tier ranges (Spearman -0.00 for the price and -0.02 for the uptake scale).

Lab #49's living platforms, the 192 worlds with `habit_gain` above 0.0225, still hold 27 degenerate worlds (14%), so the
rule removes 24 of the 51 and the shares over living platforms lie close to those over the non-degenerate worlds (6.2).
The rest of the emptying comes from high churn, a positive leave threshold and weak appeals, which an input condition on
one assumption does not catch.

### 6.4 Drivers of the key results

PRCC over the non-degenerate worlds, the strongest three by absolute value, all beyond 2 SE (plausible: 200 worlds,
SE 0.083; revised: 189 worlds, SE 0.087, and fewer where a check has no value in some worlds); R2 is the adjusted R2 of
the rank regression (2.6). From `exports/analysis-r10/w-compare.txt`, H9's harm over Max from round 9's rerun at the
corrected harm index (`exports/analysis-r13/prcc-r13.txt`); round 4's drivers are in its version of this section, and
where they changed, the text below says so.

Across the plausible ranges:

| Result | Top drivers (PRCC) | R2 |
| --- | --- | --- |
| Fact 1, outrage difference | `outrage_appeal` +0.87, `style_quality_gap` -0.61, `exposure_contagion` +0.50 | 0.86 |
| Fact 1, whole-world ratio (known limit then, reported since lab #73) | `choice_temperature` -0.90, `outrage_appeal` +0.44, `learning_rate` -0.38 | 0.84 |
| Fact 2, rise | `choice_temperature` -0.59, `exposure_contagion` +0.57, `reflective_quality_weight` -0.50 | 0.75 |
| Fact 2, learning | `learning_rate` -0.54, `choice_temperature` -0.43, `style_quality_gap` -0.41 | 0.62 |
| Fact 3, misinformation | `outrage_appeal` +0.57, `habit_gain` +0.55, `choice_temperature` +0.47 | 0.54 |
| Fact 3, polarisation (known limit) | `style_quality_gap` +0.68, `stop_bias` -0.58, `habit_gain` +0.57 | 0.75 |
| Fact 6 | `reflective_quality_weight` -0.88, `style_quality_gap` -0.80, `bot_share` +0.70 | 0.90 |
| H1, engagement | `habit_gain` -0.89, `outrage_appeal` -0.78, `stop_bias` -0.70 | 0.88 |
| H2, survey | `survey_impulsive_weight` +0.89, `survey_habit_weight` +0.80, `habit_gain` +0.47 | 0.86 |
| H6 | `habit_gain` +0.89, `outrage_appeal` +0.77, `stop_bias` +0.70 | 0.88 |
| H7 | `archetype_shares.troll` -0.64, `choice_temperature` -0.54, `evasion_rate` -0.48 | 0.66 |
| H9, engagement over Max | `habit_gain` -0.78, `reflective_quality_weight` -0.54, `stop_bias` -0.54 | 0.72 |
| H9, harm over Max | `outrage_appeal` +0.61, `reflective_quality_weight` -0.34, `homophily` +0.32 | 0.52 |
| V1, toxic | `choice_temperature` +0.39, `bot_share` +0.34, `stop_bias` +0.32 | 0.40 |
| V2, informedness | `style_quality_gap` -0.79, `reflective_quality_weight` -0.63, `bot_share` +0.61 | 0.83 |
| V3, time | `stop_bias` -0.49, `ad_annoyance` +0.23, `comparison_cost` +0.23 | 0.30 |
| V5, half | `bot_share` -0.77, `habit_gain` +0.55, `learning_rate` +0.49 | 0.73 |
| V5, extremes | `habit_gain` -0.55, `arousal_appeal` -0.39, `outrage_appeal` -0.30 | 0.48 |
| V6, likes | `outrage_appeal` -0.84, `style_quality_gap` +0.73, `reflective_quality_weight` +0.70 | 0.87 |
| V7 | `outrage_appeal` -0.53, `evasion_cost` -0.33, `arousal_appeal` -0.25 | 0.44 |
| V9 | `reflective_quality_weight` +0.63, `style_quality_gap` +0.53, `arousal_appeal` +0.39 | 0.65 |
| V10, misinformation | `bot_share` +0.46, `outrage_appeal` +0.46, `bot_brigading` +0.36 | 0.50 |
| V10, informedness | `style_quality_gap` -0.49, `outrage_appeal` +0.32, `choice_temperature` +0.32 | 0.49 |

Across the revised ranges:

| Result | Top drivers (PRCC) | R2 |
| --- | --- | --- |
| Fact 1, outrage difference | `outrage_appeal` +0.84, `choice_temperature` -0.58, `evasion_cost` -0.36 | 0.76 |
| Fact 1, whole-world ratio (known limit then, reported since lab #73) | `choice_temperature` -0.72, `outrage_appeal` +0.52, `arousal_appeal` +0.35 | 0.63 |
| Fact 2, rise | `learning_rate` -0.34, `arousal_appeal` -0.28, `habit_gain` -0.25 | 0.36 |
| Fact 2, learning | `learning_rate` -0.49, `exposure_contagion` -0.29, `imitation_rate` +0.25 | 0.45 |
| Fact 3, misinformation | `choice_temperature` +0.64, `outrage_appeal` +0.42, `habit_gain` +0.37 | 0.58 |
| Fact 3, polarisation (known limit) | `style_quality_gap` +0.38, `stop_bias` -0.35, `habit_gain` +0.27 | 0.44 |
| Fact 6 | `reflective_quality_weight` -0.70, `time_cost` +0.67, `outrage_appeal` +0.51 | 0.76 |
| H1, engagement | `social_proof` +0.51, `stop_bias` -0.40, `arousal_appeal` +0.36 | 0.44 |
| H2, survey | `survey_impulsive_weight` +0.49, `survey_habit_weight` +0.41, `social_proof` -0.36 | 0.49 |
| H6 | `social_proof` -0.51, `stop_bias` +0.39, `arousal_appeal` -0.36 | 0.44 |
| H7 | `ad_annoyance` +0.26, `harassment_exit` -0.24, `credulity_scale` -0.23 | 0.38 |
| H9, engagement over Max | `choice_temperature` +0.48, `stop_bias` -0.29, `harassment_exit` +0.27 | 0.40 |
| H9, harm over Max | `outrage_appeal` +0.55, `reflective_quality_weight` -0.47, `style_quality_gap` -0.35 | 0.53 |
| V1, toxic | `outgroup_like_cut` +0.25, `choice_temperature` +0.23, `deterrence` +0.20 | 0.06 |
| V2, informedness | `style_quality_gap` -0.66, `reflective_quality_weight` -0.51, `habit_gain` -0.45 | 0.73 |
| V3, time | `stop_bias` -0.49, `arousal_appeal` +0.19, `deterrence` -0.18 | 0.25 |
| V5, half | `stop_bias` +0.36, `bot_share` -0.23, `in_group_outrage_cost` +0.21 | 0.58 |
| V5, extremes | `stop_bias` +0.32, `habit_gain` -0.29, `churn_base` -0.25 (174 worlds) | 0.30 |
| V6, likes | `outrage_appeal` -0.86, `style_quality_gap` +0.63, `reflective_quality_weight` +0.57 | 0.85 |
| V7 | `outrage_appeal` -0.39, `habit_gain` -0.37, `choice_temperature` -0.32 (173 worlds) | 0.44 |
| V9 | `churn_base` -0.45, `ad_annoyance` -0.40, `style_quality_gap` +0.28 | 0.35 |
| V10, misinformation | `bot_farm_floor` +0.25, `reflective_quality_weight` -0.22, `leave_threshold` +0.19 | 0.23 |
| V10, informedness | `outrage_appeal` +0.36, `habit_gain` +0.26, `leave_threshold` -0.24 | 0.29 |

What changed against round 4. Fact 2's rise is now led by how sharply people choose (`choice_temperature` -0.59) beside
the contagion (+0.57, round 4 +0.68 in first place). V5's extremes across the plausible ranges now have `outrage_appeal`
beyond 2 SE, -0.30 (round 4 +0.11, not beyond), behind habit and arousal's appeal; V5's half follows the bots' number
(-0.77). Fact 6 across the revised ranges follows the value of time (+0.67) about as strongly as reflective quality, now
that `time_cost` sits at 0.07. Fact 2's learning check keeps its negative PRCC with `learning_rate` in both designs
(-0.54 and -0.49): faster learning gives a smaller rise over the arm without learning, which lab #61's sweep showed with
and without the contagion (3.1). H9's harm over Max grows with hostility's appeal in both designs (+0.61, +0.55): where
outrage pulls harder, the coexistence design's harm gap to the most engaging design shrinks. Its engagement over Max
falls with faster habit across the plausible ranges (-0.78). V10's informedness rests across the plausible ranges on the
style quality gap, the same term that decides how much Informative content reaches people; across the revised ranges on
nothing much. V1's toxic share is explained by almost nothing across the revised ranges (R2 0.06).

Over the 52 checks with a PRCC (the 50 required checks and the two reported rows), six assumptions take 107 of the 156
top-three places across the plausible ranges: `outrage_appeal` (28), `habit_gain` (21), `reflective_quality_weight`
(17), `style_quality_gap` (16), `choice_temperature` (14) and `stop_bias` (11); across the revised ranges six take 93:
`outrage_appeal` (23), `habit_gain` (20), `stop_bias` (15), `arousal_appeal` (13), `choice_temperature` (11) and
`reflective_quality_weight` (11) (`exports/analysis-r10/w-top3.txt`, the four harm checks from round 9's
`prcc-r13.txt`; round 4, over 48 checks: 94 of 144 and 82 of 144).
The model's results rest mostly on how strongly hostility and arousal pull, how habit forms, how much reflective
quality is worth and how sharply people choose; `bot_share` fell from 16 places to 9 across the plausible ranges.

A typical check has 12 of the 53 assumptions beyond 2 SE across the plausible ranges (4 to 22) and 8 across the revised
ones (3 to 16), against 2.4 expected by chance alone. Most checks respond to several assumptions at once, and a few
beyond 2 SE in any one check could be chance.

### 6.5 Weak correlations

Required checks whose rank regression explains little across the revised ranges (adjusted R2 at or below 0.3; from
`exports/analysis-r10/w-compare.txt`): V1's toxic share (0.06), V2's later use (0.14), V10's misinformation (0.23), V3's
time (0.25), V10's polarisation (0.27), V3's engagement (0.28), V10's informedness (0.29), V5's extremes and H4's
engagement (0.30); across the plausible ranges H3's toxic ratio (0.15), V4 (0.15), V3's engagement (0.29) and V3's time
(0.30), with the known limit, V3's own toxicity (0.12). Seed noise is a large part of their spread where their seed
shares are high (V3's time 0.57, its engagement 0.52, its own toxicity 0.85 and V4 0.43 across the plausible ranges;
V1's toxic share 0.42 across the revised ones); elsewhere the effects respond to the bot strategy or to interactions an
additive rank model misses. Where PRCC and Spearman disagree, the assumption matters only once the others are held fixed
(round 4's example: `stop_bias` for H2's wellbeing check across the plausible ranges, PRCC +0.58 against Spearman
+0.02).

### 6.6 The documented ranges (lab #31, not rerun)

Lab #31 ran 64 worlds on section 11's ranges as written before the revision (`exports/robustness/global-2-documented/`).
Its degenerate share was the revised run's of that time (20%), caused mostly by `leave_threshold` (-0.5 to 0.5), and the
polarisation checks failed more often, because those ranges reach 13 times the calibrated `polarisation_rate`. Milestone
2 replaced that contrast by the plausible ranges and gave `leave_threshold` a judgement range of -0.1 to 0.1.

### 6.7 H9 and a second sample of worlds (lab #59)

**Round 6, sample seed 1.** Round 6 ran H9 with every battery on round 4's worlds (sample seed 1; 5.1, 6.1, 6.2), the
coexistence preset against the new `max-engagement` and the engagement ranking; round 9 reran the headline battery on
the same worlds and seeds at the corrected harm index (`exports/robustness/r13-local`, `r13-plausible`, `r13-global`),
and the shares below are round 9's. Degenerate worlds: 0, 0 and 51. H9 holds in 90% of the jittered worlds and 90% of
the plausible ones, and in 20% of the revised ones (22% of the 189 non-degenerate worlds, 22% of the 165
non-degenerate living platforms). Its checks over the non-degenerate worlds (in band; sign, on the default world's side
of 1; failures, within noise and clear; median with the 5% and 95% quantiles; `exports/analysis-r13/w-tables-r13.txt`,
`batches-r13.txt`; the engagement checks are unchanged from `exports/analysis-r10/w-tables.txt`):

| Check | Jittered | Plausible | Revised |
| --- | --- | --- | --- |
| Engagement over the preset's, at least 0.75 | 90%, 92%, 10 (9, 1), 0.852 [0.736, 1.027] | 96%, 84%, 9 (5, 4), 0.893 [0.754, 1.127] | 95%, 31%, 9 (3, 6), 1.108 [0.778, 1.801] |
| Harm over the preset's, at most 0.5 | 100%, 100%, 0, 0.184 [0.119, 0.405] | 94%, 100%, 13 (8, 5), 0.214 [0.119, 0.521] | 26%, 99%, 139 (3, 136), 0.689 [0.139, 0.920] |
| Engagement over the engagement ranking's, at least 1 | 100%, 100%, 0, 1.467 [1.234, 2.043] | 100%, 100%, 0, 1.348 [1.111, 2.287] | 86%, 86%, 26 (22, 4), 1.231 [0.950, 3.307] |
| Harm over the engagement ranking's, at most 1 | 100%, 100%, 0, 0.230 [0.136, 0.491] | 100%, 100%, 0, 0.276 [0.137, 0.596] | 82%, 82%, 34 (13, 21), 0.848 [0.176, 1.107] |

- Across the revised ranges the check that fails is still the size of the gap in the harm index: the coexistence
  design has a lower harm index than the preset in 99% of the non-degenerate worlds, but at most half of it in 26%
  (median ratio 0.69, still about 0.7), and 136 of the 139 failures are clear, not seed noise (round 5's second sample:
  96%, 22% and 0.68).
- In 69% of those worlds the coexistence design has more engagement than the preset (median 1.11; round 5: 74%): the
  preset is the most engaging design of the default world, not of every world.
- Against the engagement ranking the coexistence design keeps its lead in engagement in 86% of the non-degenerate
  revised worlds and on the harm index in 82%, no longer about nine in ten on both counts (before C4 86% and 92%; round
  5: 89% and 90%). C4 moved this check most (`exports/analysis-r13/scripts/h9_check4.py`): of the 189 non-degenerate
  worlds 18 leave the band and none enters it; all 18 lay between 0.84 and 0.99 before and lie between 1.00 and 1.18
  after. The change of the ratio correlates with `choice_temperature` (Spearman +0.50, the assumption that already
  drives the check most) and `bot_share` (+0.42): where the coexistence design's advantage was thin and bots were many,
  the wrongly sanctioned bot posts had raised the engagement ranking's index more. Median 0.825 to 0.848, 95th
  percentile 1.037 to 1.107; failures 16 (7 within noise, 9 clear) to 34 (13, 21). The claim's hold share barely moves,
  because its binding check is the harm over Max, which improves.
- Over all 240 revised worlds, degenerate ones included, the shares are 97% (a lower harm index than the preset), 24%
  (at most half), 88% and 70% (`exports/robustness/r13-global/summary.md`; before C4 85%, 22%, 88% and 89%).
- So the reading of round 5 stands at round 6's constants against the new preset: coexistence holds widely in
  direction, and "a fifth of the harm index" (now a sixth at the defaults) is a result of the default world and the
  plausible ranges; across the revised ranges the coexistence design's harm index is typically about 0.7 of the
  preset's. The sampled worlds were not read by component (3.3 has the default world's components). In the
  jittered and plausible worlds H9's failures are mostly on the engagement check and mostly within noise; its harm
  index over Max grows with hostility's appeal and its engagement share falls with faster habit (6.4).

**Round 5, sample seed 2 (history).** Its harm numbers predate C4 (bot posts counted among wrongful sanctions) and were
not re-measured. Lab #59 registered H9's test before any run of the claim across worlds: the
headline battery on worlds that no earlier run had drawn (`--sample-seed 2`; sample seed 1 drew the worlds of 5.1, 6.1
and 6.2), with the seed tiers of 5.3 (2 seeds a world, 4 for the noisy items and 8 for the noisiest) and the default
world on 16 seeds: 100 jittered worlds, 200 on the plausible ranges and 240 on the revised ranges
(`exports/robustness/r9-h-local`, `r9-h-plausible` and `r9-h-global`, read by `exports/analysis-r9/scripts/worlds.py`
into `worlds.txt`). The same runs give H1 to H8 a second sample of worlds. No band or constant changed because of them.
Degenerate worlds: 0, 0 and 55 (sample seed 1: 0, 0 and 52); the living platforms of lab #49 are 192 of the 240 revised
worlds, 27 of them degenerate.

In round 5, H9 (then against the outgoing preset, "design 34" for the coexistence design) held in 96% of the jittered
worlds and 86% of the plausible ones, and in 16% of the revised ones (19% of the 185 non-degenerate worlds, 21% of the
165 non-degenerate living platforms). Its checks in round 5 over the non-degenerate worlds (in band; sign, on the
default world's side of 1; failures, within noise and clear; median with the 5% and 95% quantiles):

| Check | Jittered | Plausible | Revised |
| --- | --- | --- | --- |
| Engagement over the preset's, at least 0.75 | 96%, 96%, 4 (4, 0), 0.880 [0.756, 0.993] | 94%, 84%, 12 (7, 5), 0.897 [0.749, 1.090] | 96%, 26%, 7 (2, 5), 1.121 [0.832, 1.704] |
| Harm over the preset's, at most 0.5 | 100%, 100%, 0, 0.245 [0.149, 0.399] | 93%, 100%, 15 (5, 10), 0.262 [0.141, 0.544] | 22%, 96%, 144 (12, 132), 0.682 [0.212, 0.984] |
| Engagement over the engagement ranking's, at least 1 | 100%, 100%, 0, 1.400 [1.215, 1.729] | 98%, 98%, 3 (3, 0), 1.310 [1.083, 1.846] | 89%, 89%, 21 (15, 6), 1.221 [0.965, 2.598] |
| Harm over the engagement ranking's, at most 1 | 100%, 100%, 0, 0.305 [0.181, 0.490] | 100%, 100%, 0, 0.314 [0.147, 0.623] | 90%, 90%, 18 (12, 6), 0.793 [0.250, 1.038] |

- In round 5, across the revised ranges the check that failed was the size of the harm gap: design 34 has less harm than
  the preset in 96% of the non-degenerate worlds, but at most half of it in 22% (median ratio 0.68), and 132 of the 144
  failures are clear, not seed noise.
- In 74% of those worlds design 34 has more engagement than the preset (median 1.12): the preset is the most engaging
  design of the default world, not of every world.
- Against the engagement ranking design 34 keeps its lead on both counts in about nine revised worlds in ten
  (engagement 89%, harm 90%).
- So coexistence holds widely in direction: less harm than the preset, more engagement and less harm than the
  engagement ranking. "A fifth of the harm" is a result of the default world and the plausible ranges; across the
  revised ranges design 34's harm is typically about two thirds of the preset's.

H1 to H8 on round 5's second sample (history), hold shares with round 4's sample seed 1 first (the revised columns over
the non-degenerate worlds); round 6's shares on sample seed 1 are in 5.1, 6.1 and 6.2:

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

Milestone 6 rewrote this assessment from the record as it stood after the review; milestone 7 updated it after a model
round (`exports/analysis-r10/notes.md`), milestone 8 after round 7's measurements and the owner's decisions
(`exports/analysis-r11/notes.md`), milestone 9 after round 8's diagnostic (`exports/analysis-r12/notes.md`), and
milestone 10 after round 9's correction of the harm index (`exports/analysis-r13/notes.md`). It
keeps the order lab #57 set: the count as registered first, then the conditions under which each result holds, then
the hold shares across sampled worlds, quoted as "plausible" and "revised" (the non-degenerate worlds). Every number
is for 2,000 people, now also the browser build's start, and 365 days unless it says otherwise. On the living
platforms of lab #49 the shares of the results listed below as trusted lie within 6 points of the revised ones.

Round 6 in one paragraph. The owner's decisions retired H8, made the coexistence design a preset, set the browser's
start at 2,000 people and re-derived facts 1 and 3 from the field. The model round fixed the order of posts within a day
that round 5 had sized, refitted (the value of time more than doubled, to 0.07) and regenerated the atlas. Of the three
results that round 5 found resting on the old order, the see-less backfire is gone, the misinformation shift of a
chronological feed keeps its direction and loses most of its size, and fact 6 holds again through the refitted value of
time. Out of sample two verdicts fell from pass to undecided near a band's edge, and none rose.

Round 7 in one paragraph. It changed no simulated number. Fact 1's size, measured in the field's two designs, agrees
with the field (1.436 in Milli et al.'s, 1.668 in Guess et al.'s, both passes on 16 seeds), so no structural change
follows; the whole-world ratio of 8.74 is a reported row, about 1.44 from the ranking and about six-fold from the two
worlds' different pools. Harm claims are now made per component: the coexistence design is lower than the engagement
ranking on all five, and every design of the 5% set is mixed. The bots wrote 0.292 of the switched group's ranked feed
and 0.176 of its chronological one at round 6's constants. The owner kept fact 3's polarisation a known limit and
accepted the users target.

Round 8 in one paragraph. It changed no default and refitted nothing. Outrage's level became two world assumptions,
neutral at their defaults, and a diagnostic brought it down to the field's (the engagement-ranking world's shadow
chronological feed from 0.477 to 0.175 Outrage, against Milli et al.'s 18.4% anger) with the integrity preset's toxic
share held at its value. There every check of H1 to H7 and H9 keeps its verdict on 16 seeds: the headline claims
survive a field-anchored Outrage level in a diagnostic without refits. Five facts verdicts change; fact 1's two
field-design ratios overshoot (2.15 and 2.18), so the model matches the field's ratio or its level, not both, without
refits. Lowering only Outrage shifts hostile authors to Attack posts. A literature search found no field figure for
the bots' share of what people see (4.6, 4.7).

Round 9 in one paragraph. It fixed C4: the harm index's wrongful sanctions now count people's posts only, and every
harm number was measured again; nothing else moved, and the facts and V1 to V10, which do not read the harm index,
reproduce exactly. Every verdict at the defaults and under the conditions stands. Two comparisons of the report change
theirs (the stricter classifier at 0.55 now lowers the harm index measurably, and calm by design's index without
polarisation now lies below the engagement ranking's), front designs 56 and 57 now have more wrongful sanctions than
the engagement ranking, and across the revised ranges H9's harm check against the engagement ranking holds in 70% of
the worlds instead of 89% (6.7; model.md 13.3, 13.7, 16).

**In sample** the lab fits what it was tuned on: every required fact holds on the seed means and every headline claim at
the defaults. On 16 seeds 13 of the 15 fact checks pass (fact 2's rise and fact 3's misinformation ratio are undecided
on their bands' edges) and all 16 checks of H1 to H7 and H9, and the prevalence target under the integrity preset is met
on its mean (0.0394 against 2.2% to 4.2%; interval 0.031 to 0.048), as is the default design's user share on day 365, at
its edge (0.439 against 0.4; accepted as registered by the owner). Fact 1's size agrees with the field in the field's
designs (1.44 and 1.67 against the field's 1.0 to 1.8); the ratio of two whole worlds, 8.74, is a reported row, which
no field study measured, and the absolute Outrage level of the model's feeds stays far above the field's. Brought down
to the field's level in a diagnostic without refits, every headline check keeps its verdict, while fact 1's two
field-design ratios overshoot (2.15 and 2.18; 4.7). One fact
carries a known limit against the field: treated people's polarisation on a chronological feed falls by about 0.04 SD
in three months, outside the field's interval of ±0.03 (fact 3, declared a known limit after its value was known and
kept so by the owner). Learning from likes alone now gives about half of fact
2's rise, the contagion alone a bit over a quarter (3.1).

**Out of sample**, as registered, 11 of the 21 required checks pass, 4 are undecided and 6 fail; of the 14 genuine
tests 7 pass, 2 are undecided and 5 fail (round 5: 13, 2 and 6; 8, 1 and 5). At first contact the counts were 11, 5
and 5 of 21, and 5, 5 and 4 of 14. Under the later rules, which were made with the results known, they read 13, 4 and 4
of 21, and 7, 2 and 2 of 11 (round 5: 15, 2 and 4; 8, 1 and 2). The two verdicts that moved are V4 and V10's
misinformation, both now undecided; V10's move and its size were predicted by round 5's diagnostic, V4's was not and
reads as seed noise around a small positive effect (4.6). Of the seven genuine passes five were passes at first contact
and two came after changes that followed the battery's own results; five have a band that ends at or contains the
no-effect value; and one, V1's time, fails in the field's own unit (-0.108 SD against -0.050 to +0.004; it passes in
the registered unit at -0.055, band -0.10 to 0.05) (4.2, 4.5).

**What the battery tests and what it does not.** Its passes depend on hostility's appeal and on habit. With the five
rates of adaptation at 0, 17 of the 21 required checks keep their verdict, and with nobody leaving 17 do; of the seven
genuine passes, only V5's half moves with adaptation off, and none with nobody leaving. So the out-of-sample record
speaks for the model's exposure, time and habit mechanics, and it is nearly silent on how people in the model come to
write what they write. That part rests on fact 2's in-sample fit: learning from likes alone gives 46% of the rise, the
contagion alone 28%, the two reinforcing each other 29% (3.1). Fact 2 holds in 81% of plausible and 21% of revised
worlds.

**It can be trusted for** the direction of the first-order trade-offs it was built around, each with the conditions it
depends on:

- **An engagement ranking amplifies outrage and costs reflective value (fact 1).** It shows more outrage than the
  chronological feed in every jittered and plausible world and 99% of revised ones, and lower reflective value in 70%
  to 100%. The amplification does not depend on the order of posts within a day (0.576 under the old order, 0.593 after
  the fix), and it is there at every size and with every mechanism off; with hostility's appeal at 0 it shrinks to
  0.119 and the reflective cost fails. Its size in the field's designs lies inside the field's 1.0 to 1.8 at the
  model's own Outrage level (1.44 and 1.67 on 16 seeds, default world only) and overshoots at the field's level (2.15
  and 2.18, 4.7); the whole-world 8.74 is mostly the two worlds drifting apart (3.1).
- **A calmer feed cuts the harm index by more than half, at a cost in engagement (H1).** By component it lowers four
  of the five harms and leaves harassment level (3.3). The index's cut (-86%) holds at every size
  and horizon tried, with adaptation off, with habit at 0, with bots at a tenth and with nobody leaving, and in every
  local and plausible world (96% of revised worlds in direction). It fails with hostility's appeal at 0 (-35%). The
  cost (-22%) depends on the horizon (-30% at 180 days, -3% at 730), it is undecided at the band's edge when nobody can
  leave (-34%), it turns positive, past the band, without habit (+0.435), and across sampled worlds it turns on habit
  formation (64% plausible, 33% revised).
- **Coexistence, in direction (H9).** At the defaults the coexistence preset keeps 83% of the new `max-engagement`
  preset's engagement at 16% of its harm index, with 1.47 times the engagement ranking's engagement at a fifth of its
  harm index. By component it is lower than the engagement ranking on all five and lower than Max on four, with about
  seven times Max's small number of wrongful sanctions (seeds 33 to 48; 3.3). Against the designs level at the top on
  fresh seeds it has about 85% of their engagement at 16% to 18% of the harm index of the 2% set, both of whose members
  have a higher harm index than the engagement ranking and are mixed by component. All four verdicts hold at 1,000 and
  4,000 people, at 180 and 730 days, with adaptation off, with hostility's appeal at 0 (where round 5 failed) and with
  habit at 0. The qualifiers that belong beside the number every time: it is for one simulated year (76% at 180 days,
  101% at 730); the lead over the engagement ranking is people staying (1% instead of 47% when nobody can leave, and
  then 68% of the preset's engagement, below H9's bound); and H9 is an in-sample claim whose bands were fixed with the
  default world's values known (3.3). Across sampled worlds it holds in 90% of jittered and 90% of plausible worlds, and
  in 22% of the non-degenerate revised ones: there the coexistence design still has a lower harm index than the preset
  in 99% of the worlds and keeps its lead over the engagement ranking in engagement in 86% and on the harm index in
  82%, but its harm index is at most half the preset's in 26% (median ratio 0.69), and in 69% it has more engagement
  than the preset (6.7).
- **A strict classifier trades toxicity for wrongful sanctions (H3), the trap solution cuts the harm index and keeps
  engagement (H4), and notifications raise engagement without raising wellbeing (H5).** All three keep their verdicts
  under every condition of 4.5, and they hold in 97% to 100% of plausible and 88% to 93% of revised worlds. Forwarding
  limits shrink cascades (fact 4; 98%, 94%) under every condition but habit at 0, where the check is undecided.
- **A chronological feed cuts time spent, and for people switched to it toxic exposure (fact 3).** The time check
  passes under every condition and holds in every jittered world and 92% of plausible ones. The toxic ratio (0.80,
  against the field's 0.56) fails with adaptation off, with hostility's appeal at 0 and with habit at 0, is undecided
  with bots at a tenth, and holds in 85% of jittered and 54% of plausible worlds.

**It holds at the defaults and depends on a condition that is named here:**

- **More misinformation under a chronological feed (fact 3), and less after removing reshares (V10).** Both keep their
  direction and lost most of their size with the order fix: fact 3's ratio fell from 1.82 to 1.09, undecided on its
  lower bound (a pass at 4,000 people and with adaptation off), and V10's misinformation from -8.4% to -5.2%, undecided
  on its bound (a pass with adaptation off, hostility's appeal at 0, bots at a tenth and habit at 0).
- **The break's wellbeing gain (fact 6).** Its value at the defaults is the fit of the value of time, now 0.07, on seeds
  1 to 8. It passes at 1,000, 2,000 and 4,000 people, fails with hostility's appeal at 0, with bots at a tenth and with
  nobody leaving, is undecided with habit at 0, and holds in 30% of plausible and 12% of revised worlds.
- **Report trust (H7).** It holds at 180 and 365 days, is undecided at 730 days and with adaptation off, and now passes
  with bots at a tenth. Across sampled worlds it holds wherever bot farms file reports (100% plausible; 52% revised, 84%
  with adaptive farms).
- **The engagement ranking's lead over a calmer feed lasts (H6).** It fails with hostility's appeal at 0 and with habit
  at 0, and it shrinks with the horizon to undecided at 730 days (1.43, 1.28 and 0.995 at 180, 365 and 730 days); 90%
  plausible, 66% revised.
- **The survey's misranking (H2).** Its survey check fails with hostility's appeal at 0 and with habit at 0, is
  undecided when nobody leaves, and across sampled worlds it turns on the survey's assumed weights (66%, 54%).
- **Revenue.** The coexistence preset earns 3.85 times the preset's net revenue, but the preset pays half its revenue to
  creators, and the coexistence preset pays nothing and sells a subscription, which brings 63% of its net revenue. With
  the preset's payout at 0 the ratio is 1.63; with the subscription tier off the coexistence preset earns 9.32 against
  the engagement ranking's 9.60 and the preset's 3.83; from ads alone 8.09 against 9.29 and 7.41 (3.3).

**It is uncertain about:** the effect of fewer like-minded posts on the toxic share, which is undecided at the defaults
with its mean inside the band, passes with bots at a tenth and with nobody leaving, and was predicted to pass after the
fix (V1; 55% plausible, 20% revised); the size of the ad-load response, which is undecided at the defaults and at 1,000
and 4,000 people and acts only through people leaving (V9; 70%, 62%); and the truth of shares under friction, undecided
at the defaults only (V4; 93%, 72%).

**It cannot be trusted for:**

- how people learn what to post, as a tested result: nothing in V1 to V10 tests learning, imitation or the contagion,
  and the one check aimed at what people write, V3's own toxicity, is a known limit that fails;
- the absolute level of Outrage in feeds: a chronological feed in the engagement-ranking world shows 0.47 Outrage
  where Milli et al.'s chronological timelines show 18.4% anger and 8.5% out-group animosity; the ratios match the
  field, the levels do not (3.1), and the ratio of two whole worlds (8.74) is the model's own statement, which no field
  study measured. The headline claims survive the field's level in a diagnostic without refits, but there fact 1's
  field-design ratios overshoot (2.15 and 2.18) and lowering only Outrage shifts hostile authors to Attack posts: the
  model matches the field's ratio or its level, not both, without refits (4.7);
- polarisation under a chronological feed below the field's resolution: the model's -0.04 SD lies outside the field's
  ±0.03 (fact 3's known limit, declared post hoc);
- numbers at another size than 2,000 people or another horizon than a year: four checks change their verdict with the
  size and two claims with the horizon; the counts that do not scale with the society are listed in section 9;
- which design is "the most engaging": two presets are level at the top within 2% and eleven designs within 5%, none
  of which is lower than the engagement ranking on every harm: all eleven lower misinformation, ten raise
  polarisation, and every one raises at least one harm (3.3). No rule picks one design for a headline number;
- the make-up of the realistic feed: under the integrity preset Outrage posts are 0.380 of impressions, where the field
  reports 13.5% political and 3.2% uncivil content; bots wrote 0.292 of the switched group's ranked feed and 0.176 of
  its chronological one at round 6's constants (lab #74; 0.40 to 0.46 under the old order), from 0.05 of the accounts,
  and a literature search found no field figure for that share of exposure, only shares of accounts and posts
  (lab #79; 4.6);
- the see-less penalty as a net effect: it lowers the harm index by about a sixth because it cuts toxic impressions to
  a quarter, while harassment doubles, misinformation more than doubles and a fifth of the users leave, so whether it is
  less harm depends on the harm index's weights (3.3);
- informedness: a break lowers it, as in the field, but only its direction is judged, by a rule set after the result
  (V2); removing reshares raises it, against the field, in 91% of local and 82% of plausible worlds (V10; it holds in
  10% of plausible and 1% of revised worlds), because reshares in the model carried less news than what replaces them
  (lab #48, not rerun), and no in-sample source for a fix is known;
- how reach is distributed across partisanship: the most partisan authors are amplified 1.61 times as much as the middle
  on the field's own design, in every local world (V5; 0% plausible, 23% revised). The cause found by lab #51 is what
  they write: the ranking of in-network posts follows hostility's pull, and hostility's appeal grows with the viewer's
  partisanship, not the author's (4.3). Across the revised ranges V5 holds almost only where bot farms are not adaptive;
- cross-group liking (V6; 12%, 4%) and how hiding toxic posts changes what people write or how long they stay (V3; 0%,
  5%): the directions show, the sizes are a tenth to a hundredth of the field's;
- community notes, as a test: as registered V7 fails (1.000 on every seed); it passes under the field's notes design
  (98%, 83%), but that design was chosen after its result had been seen, and no independent notes check exists;
- the regretted share, which lies a factor of about 24 below its held-out band.

## 8. Recommendations

### 8.1 Round 8's recommendations and what happened to them

Milestone 9's update (round 8) ended in six recommendations (the previous version of 8.2, in the git history). The owner
started round 9 on 2026-11-30 with item 1, as a measurement round, and milestone 10 carried it out as labs #81 to #83
(`exports/analysis-r13/notes.md`). Item by item:

1. **C4 as a measurement round.** Done in round 9 (labs #81 to #83): the harm index's wrongful sanctions count people's
   posts only, and every harm number was regenerated (model.md 6.7, 9.3, 16). Every verdict on the default world and
   under the conditions stands; two report rows (3 and 23) and one per-component pair (front designs 56 and 57) change,
   and H9's harm check against the engagement ranking holds in 70% instead of 89% of the revised worlds (6.7).
2. **The Outrage level as a model round of realism.** Not done, the owner's decision (8.2, item 1).
3. **A test of adaptation.** Not done (8.2, item 2).
4. **Counts that scale with the society (C3).** Not done (8.2, item 3).
5. **C5, C2 and C6.** Not fixed; documented as limits in section 9 (8.2, item 4).
6. **Still deferred.** Exposure effects on writing and seed counts for the undecided checks (8.2, item 5).

### 8.2 New recommendations

In order of priority. A change tuned on a V check makes that check in-sample; V1 to V10 stay unread while anything is
tuned.

1. **The Outrage level, as a model round of realism, not of the headline** (4.7). Re-anchor Outrage and Attack
   together, since lowering Outrage alone shifts hostile authors to Attack posts; weaken hostility's appeal until fact
   1's field-design ratios fit at the field's level; refit the value of time (fact 6); the users target as a
   constraint with a margin, judged on 16 seeds (3.2). The owner's decision, with no urgency from the claims: every
   headline check keeps its verdict at the field's level without refits.
2. **A test of adaptation.** Nothing in V1 to V10 tests learning, imitation or the contagion. Either a field result on
   how authors' output follows reward or exposure, with a band fixed before the run, or fact 2 said to rest on its
   in-sample fit alone.
3. **Counts that scale with the society (C3: brigade targets first),** now that 2,000 people is the size everywhere.
4. **C5, C2 and C6,** fixed in a later model round or kept as documented limits (section 9).
5. **Still deferred.** Exposure effects on writing: which channels between what people see and what they write the
   model lacks, with any new strength set on in-sample sources, not on V3 or V1. Seed counts for the undecided checks
   (now fact 2's rise and fact 3's misinformation ratio on 16 seeds, and V1's toxic share, V4, V9 and V10's
   misinformation): by the corrected rule, a margin of interest fixed in advance from the field, one run on a fresh
   seed block at the count that gives 80% power, and no further runs.
6. **Optional: H9's harm checks by component across the sampled worlds.** The batches store each check's effect, not
   the components, so they cannot do it yet; with the components stored, the 18 revised worlds where the coexistence
   design no longer has a lower harm index than the engagement ranking (6.7) could be read by lab #75's rule.

The owner's decision that this round leaves open: the outrage-level model round (item 1).

### 8.3 Round 7's recommendations and what happened to them (history)

This is 8.1 of the version after milestone 9, kept as the record of that round; its references to 8.2 mean round 8's
list, whose outcomes are in 8.1 above. This section and the ones after it keep their numbers as measured then; their
harm numbers predate C4 (bot posts counted among wrongful sanctions) and were not re-measured.

Milestone 8's update (round 7) ended in eight recommendations and two open decisions for the owner (the previous
version of 8.2, in the git history). The owner agreed on 2026-11-30 to hub #33's recommendation, and milestone 9 took up
items 2 and 3 as labs #77 to #79 (`exports/analysis-r12/notes.md`). Item by item:

1. **C4 and the next chain.** Still open (8.2, item 1).
2. **The bots' share.** No target. Lab #79 searched the literature and found no field figure for the share of what
   people see that bots wrote, only shares of accounts and posts, so the model's 0.292 ranked and 0.176 chronological
   stay documented as model outputs (4.6), and the item leaves the list.
3. **The absolute Outrage level.** Tested by a diagnostic without refits (labs #77 and #78; 4.7): with the level
   re-anchored to the field, every check of H1 to H7 and H9 keeps its verdict on 16 seeds, so the headline survives.
   Five facts verdicts change, among them fact 1's two field-design ratios, which overshoot (2.15 and 2.18); the level
   stays a documented limit, and a model round of realism is the owner's decision (8.2, item 2).
4. **A test of adaptation.** Not done (8.2, item 3).
5. **Counts that scale with the society (C3).** Not done (8.2, item 4).
6. **C5, C2 and C6.** Not fixed; documented as limits in section 9 (8.2, item 5).
7. **Still deferred.** Exposure effects on writing and seed counts for the undecided checks (8.2, item 6).
8. **The users target as a constraint with a margin.** Unchanged, since no fixed point ran; it is now a constraint of
   the outrage-level round (8.2, item 2).

The two open decisions: an in-sample target for the bots' share (none, for want of a field figure, lab #79) and the
structure behind the absolute Outrage level (the headline does not depend on it; a model round of realism, without
urgency from the claims, 8.2, item 2).

### 8.4 Round 6's recommendations and what happened to them (history)

This is 8.1 of the version after milestone 8, kept as the record of that round; its references to 8.2 mean round 7's
list, whose outcomes are in 8.3 above.

Milestone 7's update (round 6) ended in eight recommendations and three open decisions for the owner (the previous
version of 8.2, in the git history). The owner accepted hub #32's recommendations on 2026-11-30, and milestone 8 took
up items 1, 3 and 4 as labs #73 to #75 and recorded the decisions as lab #76 (`exports/analysis-r11/notes.md`). Item by
item:

1. **Fact 1's size, by a change to the model's structure.** Not needed. Lab #73 first measured the size in the field's
   own designs, with its rule fixed before any build or run: Milli et al.'s design reads 1.436 (1.387 to 1.486) and
   Guess et al.'s 1.668 (per-seed ratios 1.610 to 1.750) on seeds 1 to 16, both passes against 1.0 to 1.8, so by the
   rule no structural change follows. The whole-world ratio (8.74) became a reported row; most of it is the two
   worlds' different pools (3.1). The absolute Outrage level stays a limit (8.2, item 3).
2. **Fact 3's polarisation in the field's design.** Decided by the owner on 2026-11-30 (lab #76): it stays a known
   limit, and the calibration target for `polarisation_rate` is dropped, because the field's null bounds the rate from
   above only, the rate also drives society's drift, a harm component and discourse quality, and the miss vanishes
   with bots at a tenth, so the bots' share is the lead (3.1).
3. **The bots' share of the integrity preset's feed.** Measured (lab #74): 0.292 (0.274 to 0.309) of the switched
   group's ranked feed and 0.176 (0.162 to 0.189) of its chronological one at round 6's constants (4.6). No band and no
   target in the round; an in-sample target needs a field figure for the share of exposure from bots (8.2, item 2).
4. **The harm index.** Decided by the owner (lab #75): claims of less or more harm are made per component, the index
   stays the app's meter, its scales are presentation choices, not measurements, and no new scales are set (3.3;
   model.md 9.3). A measurement-only metric of wrongful sanctions per 1,000 users and a report row for it were added.
   C4 waits for the next chain, because it moves every harm number (8.2, item 1).
5. **A test of adaptation.** Not done (8.2, item 4).
6. **Counts that scale with the society (C3).** Not done (8.2, item 5).
7. **C5, C2 and C6.** Not fixed; documented as limits in section 9 (8.2, item 6).
8. **Still deferred.** Exposure effects on writing and seed counts for the undecided checks (8.2, item 7).

The three open decisions: the structural change behind fact 1's size (not needed: both checks in the field's designs
pass, lab #73); fact 3's known limit against a calibration target (a known limit, the target dropped); the harm index's
scales (presentation choices, claims per component, lab #75). Also decided on 2026-11-30: the users target is accepted
as registered (0.439 on the mean of seeds 1 to 8 on day 365, inside 0.4 to 0.9) and becomes a constraint with a margin
on 16 seeds at the next fixed point (3.2; 8.2, item 8).

### 8.5 Round 5's recommendations and what happened to them (history)

This is 8.1 of the version after milestone 7, kept as the record of that round.

Milestone 6's update (round 5) ended in eight recommendations and five open decisions for the owner (the previous
version of 8.2, in the git history). The owner decided the five on 2026-11-29, and milestone 7 took up item 1 with
parts of items 2, 3 and 6 as labs #65 to #72. Item by item:

1. **A model round that fixes the order within a day (C1).** Done (labs #69 to #72): the tie within a day is broken by
   a fixed pseudo-random place per post, exactly round 5's diagnostic; then the refits in lab #40's order, a new atlas
   and the full chain, with V1 to V10 unread until the end. H8, fact 3's misinformation, V1's toxic share and V10's
   misinformation were re-read (4.6): the backfire is gone, the misinformation shifts kept their direction and lost
   most of their size, V1's toxic share stays undecided.
2. **The hostile and bot volume under the integrity preset as an in-sample target with a field magnitude.** Not done
   as a target. Lab #68 re-derived fact 1 and fact 3 from the field instead: fact 1's direction is required and its
   size a known limit against the field's ratios; fact 3's polarisation is checked in the field's design and unit, a
   known limit after the refits (3.1). The round did not recalibrate hostility, because with hostility's appeal at 0
   fact 2's rise fails: the field's size needs a change to the model's structure, an open decision for the owner. No
   target for the bots' share was set, and the share was not measured at round 6's constants.
3. **Counts that scale with the society, or 2,000 people stated everywhere.** The second, by the owner's decision: the
   browser build starts with 2,000 people (lab #65). The counts that do not scale stay as listed in section 9.
4. **The harm index (C4 and the scales).** Not done. The see-less penalty, no longer a claim, is reported with its
   direct measures beside the index (3.3).
5. **A test of adaptation.** Not done. Fact 2's split between learning and the contagion was measured again at the
   final constants (3.1), and fact 2 rests on its in-sample fit.
6. **H8's standing as a headline claim.** Decided before the round: H8 is retired (lab #67); its record is kept as
   history (3.3).
7. **Imitation's effective rate (C5), memory of seen items across days (C2) and the origin of an item reached by two
   routes (C6).** Not fixed; documented as limits in section 9.
8. **Still deferred from round 4's list.** Exposure effects on writing, and seed counts for undecided checks by the
   corrected rule.

The five open decisions: the browser's default population (2,000, lab #65); the model round (done, labs #69 to #72);
design 34 as a named preset (`coexistence`, lab #66); fact 1's band and fact 3's bound (re-derived, lab #68, with fact
3's new check a known limit by the owner's later decision); H8's standing (retired, lab #67).

### 8.6 Round 4's recommendations and what happened to them (history)

This is 8.1 of the version after milestone 6, kept as the record of that round; its references to 8.2 mean round 5's
list, whose outcomes are in 8.5 above.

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

Added by the review and done in that round: the scorecard as registered (lab #57; 4.2), the conditions table
(lab #58; 4.5), H9 (lab #59; 3.3), V1's time in the field's unit (lab #62; 4.1) and the second code pass (lab #64; 4.6
and section 9).

### 8.7 Milestone 5's items and what they achieved (history)

This is 8.1 of the version after milestone 5, kept as the record of that round; its references to 8.1 and 8.2 mean
the sections of that time.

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
   3; 8.6). No check was added.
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
   round 4's recommendation 5 (8.6), which is still deferred (8.2, item 8).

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
- **Dose mapping.** V1's and V3's doses were re-set at lab #70's constants on 8 seeds (V1's penalty 0.24, -0.3329;
  V3's threshold 0.56, 0.0562, the grid's nearest to 0.07); on 16 seeds they read -0.3075 and 0.0535, within their
  targets' noise. Under the engagement ranking the same settings give other doses (V3: 0.1875 hidden), so the
  engagement column is not at the field's dose.
- **Spillover.** The feed experiments treat 20% of the regular users (V1, V3, V5, V10, fact 3), against a negligible
  share of a platform's users in the field studies. In the model the treated make up a fifth of the audience, so what
  they stop seeing, liking and sharing changes what everyone else sees and does, which feeds back to the treated; their
  change includes these knock-on effects, which the placebo run, with nobody treated, does not remove. V2's break also
  takes 20% of the regular users off the platform, and fact 6's break all of them.
- **SD scaling.** Effects in SDs depend on how heterogeneous the model's people are: informedness's SD is about 0.023 at
  the defaults (0.0228 and 0.0223), so V2's and V10's sizes in SDs say little and only their signs are judged (lab #48).
  The polarisation checks of V1, V2 and V10, fact 3's polarisation in the field's design and facts 6 and 7 are also in
  SDs and carry the same caveat in milder form.
- **Unverified sources.** V10 rests on the abstract of Guess et al. (2023b) only, and V3 on a working paper
  (Beknazar-Yuzbashev et al., CAGE WP 741/2025, May 2026 draft); both judge directions with wide bands. V6's figures
  come from the authors' blog summary of Bakshy et al. (2015), not the paper (`exports/research-validation/notes.md`).
  Lab #41's account of Meta's demotion was read through search summaries only. The band of fact 3's polarisation in the
  field's design, -0.03 to +0.03, comes from a secondary compilation of Guess et al. (2023)'s supplement, which could
  not be read (lab #63). Fact 1's field ratios were read verbatim in full texts (3.1).
- **Design changes after a result was seen.** Lab #33 moved V5 and fact 3's exposure checks onto the field's design
  after lab #31 had seen them fail, with the rule fixed before any run; their passes are less independent than a
  first-time pass. Lab #41 moved V7 onto the field's notes design after M2 had measured 0.842 without the penalty.
  Lab #48's direction rule for V2's and V10's informedness is a post hoc change: decided with both results known, it
  turned V2's failure into a pass and left V10 failing. V7 and both informedness checks are reported and excluded from
  the genuine tests, which are given both ways (4.2). Since milestone 6 the scorecard leads with the count as
  registered, in which V7 and both informedness checks fail (4.2). Since milestone 7 fact 3's polarisation in the
  field's design is a known limit, declared by the owner after its value was known (2.2); lab #68's re-derivation of
  facts 1 and 3 was fixed before the round's runs, but with round 5's values of both known. Lab #73's two checks of
  fact 1 are declared post hoc: their rule was fixed before any run, with the whole-world value known (2.2).
- **Calibration on the reported seeds.** Lab #70 fitted `time_cost` to fact 6 on seeds 1 to 8, the first half of the
  default world's seeds, so fact 6's pass at the defaults is largely the fit. The other facts and claims on 16 seeds
  were not tuned on, but they share those seeds with the fit.
- **Comparisons across rounds.** Round 6's differences against round 5 mix the order fix with lab #70's refits; its
  differences against round 4's sampled worlds also mix in the moved plausible ranges of the refitted constants (2.6).
  The worlds' positions and seeds are round 4's, but with other dynamics the same seed gives another history, so shifts
  of a few points lie within the noise of the hold shares. Facts 1 and 3 changed their checks, so their item shares do
  not compare at all, and H9's "most engaging design" is another design than in round 5.
- **Seeds per world.** Per-world verdicts carry the noise of 2, 4 or 8 seeds, and with independent seeds the rank
  regressions of noisy checks explain little (5.2, 6.5). The failure classes use one robust SE per check: "clear" means
  beyond the typical world's seed noise, and a world with unusually noisy seeds can be called clear.
- **Coverage.** The checking habits, the interruption cost and `base_session_items` are never varied, and the bot
  strategy is held at adaptive across the plausible ranges, though several claims depend on it (6.2). Across the sampled
  worlds design and run settings (population size, run length, post lifetime) are not varied, and results depend on the
  run length (model.md 16); milestones 6 and 7 varied the size and the run length for the default world only (4.5).
  Lab #49's living-platform condition removes only half of the degenerate worlds (6.3). The documented ranges were not
  rerun, nor the checking habits world at the current constants. The two Outrage-level assumptions of lab #77 are held
  at their defaults in every mode too, their ranges unset until a model round (model.md 11).
- **The diagnostics.** Labs #51 and #54 made 288 full-size runs on a frozen build of lab #50's model with
  measurement-only metrics, every other daily column checked bit for bit (`exports/analysis-r8/notes.md`); they were
  not repeated after the order fix. Lab #51's 40 worlds were drawn from M4's run and stratified on M4's outcome, so
  they explain the collapse but do not estimate its frequency; its `outrage_appeal` 0 counterfactual changes much
  besides the ranking's pull. Lab #48's reshare counts (M4's constants) and lab #47's decomposition at M2's constants
  were not repeated; lab #31's diagnostics of V2, V5 and V6 (`exports/validation-analysis/diag/`) and M2's fact 2 runs
  without the contagion are cited only as theirs. Lab #61's split of fact 2 was repeated at the final constants, its
  sweep of the learning rate was not (3.1). M2's V7 runs (`exports/analysis-r5/v7-*`) were made at M2's constants.
- **What the battery is blind to (lab #58).** No out-of-sample check tests learning, imitation, the contagion, learned
  intensity, evasion or churn: six of the seven genuine passes keep their verdict with adaptation off (V5's half does
  not) and all seven with nobody leaving (4.5). The passes depend on hostility's appeal and on habit. The one check
  aimed at what people write, V3's own toxicity, is a known limit that fails.
- **Bands at the no-effect value.** Five of the seven genuine passes have a band that ends at the no-effect value or
  contains it (V1 misinformation, V3 engagement, V5 half, V6 ranking, V1 time). They test a direction or a null, not a
  size (4.2).
- **First-contact counts.** The only blind contact was lab #31's first run: 11 of 21 checks and 5 of 14 genuine tests
  passed. Two of today's seven genuine passes came after changes that followed the battery's own results, and every
  check that left the count had failed as registered (4.2). Round 6's reading of V1 to V10 was the first after its
  model change, made once, with nothing tuned on it.
- **Reported rows.** V1's time in the field's unit was added with the result known and is declared post hoc; it fails
  where the registered row passes (4.1). Fact 3's day-90 comparison, a required check until lab #68, is now a reported
  row, and so is fact 1's whole-world ratio, a known limit until lab #73. V3's engagement check has a relative band
  beside a field result in SDs and cannot be converted.
- **Size.** Every number is for 2,000 people, since lab #65 also the browser build's start. Four checks change their
  verdict between 1,000, 2,000 and 4,000 people (fact 2's rise, fact 3's misinformation ratio, V4 and V5's half), and 12
  more keep it with intervals that lie apart (4.5). The value of time is fitted to fact 6 at 2,000 people. Counts that
  stay fixed while the society scales (code review, C3): brigade targets (20), blocks per pair (at most 32), 30 initial
  follows and 10 for a joiner (chance mutual follows are about 500/U for U users), 50 impressions before a note, priors
  of 20 impressions, like counts on a log scale, a payout threshold of 70 followers, and a review capacity below one at
  1,000 people. Which of them moves which result is not tested.
- **Horizon.** Every number is for 365 days. Two headline claims change their verdict between 180, 365 and 730 days (H6,
  H7) and 12 more checks keep it with intervals that lie apart, among them H9's engagement share (4.5). The facts and
  the V checks were not run at other horizons.
- **The conditions table.** Each condition is one switch on the default world on seeds 1 to 16, with doses not re-set
  and nothing refitted, so a column mixes the mechanism with a calibration made with it on. The review had run some of
  the conditions before they were registered (2.2). The sampled worlds of sections 5 and 6 were not rerun under any
  condition.
- **The order of posts within a day (code review, C1).** Fixed in round 6 (lab #69), exactly as round 5's diagnostic.
  Round 5's sizes of the old order's effects were made at round 5's constants without refits; round 6's comparison (4.6)
  mixes the fix with the refits. The bots' share of a feed under the fixed order was measured by round 5's diagnostic
  and, at round 6's constants, by lab #74 (4.6). Records made before round 6 under the old order (labs #48, #51 and #54,
  the sweep of lab #61) were not repeated.
- **Other departures of the code from model.md (code review, C2 to C6).** C2: nothing remembers what a person saw on
  earlier days, so an item can be shown, liked, shared and believed again each day; model.md 6.1 says only that no item
  is shown twice in a day. C4, a matter of measurement, is resolved: since round 9 (labs #81 to #83) the harm index's
  wrongful sanctions count people's posts only, since their cost reaches people only; measured, bots' posts were 26% of
  the default design's false positives (0.260, 0.243 to 0.276; the reviewer's arithmetic said about 30%) and from 10%
  (`max-engagement`) to 63% (calm by design) across the presets. Every harm number was regenerated, and C4 moved two
  verdicts of the report (rows 3 and 23), one per-component verdict pair (front designs 56 and 57), front design 59's
  harm index against the engagement ranking on seeds 33 to 48 (below to level), the integrity preset's against it on
  seeds 1 to 8 (level to lower, and without polarisation higher to level) and H9's harm check against the engagement
  ranking across the revised ranges (89% to 70%; model.md 16). C5: imitation picks one followed account at random and
  imitates only if it is a person with a higher reward, so the effective rate is at most about half of
  `imitation_rate`, and `reward_ema` is a 7-post mean, not a 7-day mean. C6: under which origin an item that reached a
  viewer by two routes counts depends on account ids, which touches the reshare counts of labs #48 and #51. None of
  these is sized by a run. The slips that concern the document alone (C7) are corrected in model.md.
- **Levers that are inert at the defaults.** `interruption_cost` first: a visitor who raises it sees no change and may
  read that as robustness. Also `recheck_rate`, `notification_pull`, `extra_session_share`, `polarisation_backfire`,
  `subscription_elasticity`, `living_income` and the money term, `polish_gain` and `quality_signal_noise` under the
  engagement ranking, `demote_penalty`, `noted_penalty`, `report_trust`, and see-less marks at `w_see_less` 0.
- **The harm index's scales.** The see-less penalty's sign on the index depends on them: in round 5, under the old
  order, the backfire of +0.048 turned to +0.019 (-0.023 to +0.060) with the toxic scale at 0.15 instead of 0.2 and to
  -0.010 at 0.10 (3.3); at round 6's constants the penalty lowers the index by 0.056, at the corrected index of
  round 9, while harassment and misinformation more than double. Since lab #75 the scales are presentation choices,
  not measurements (model.md 9.3), and a design is said to do less or more harm only when all five components agree
  (3.3).
- **H9 is in sample.** The coexistence design and the presets were found by search in the default world, and H9's bands
  were fixed with the default world's values and the review's 48 sampled worlds known. Across sampled worlds it holds in
  90% of jittered and 90% of plausible worlds and in 22% of the non-degenerate revised ones, where the gap in the harm
  index to the preset shrinks to a median ratio of 0.69 (6.7). By component, on seeds 33 to 48, the design is lower than
  the preset on four components and has about seven times its small number of wrongful sanctions (3.3). "The most
  engaging design" in H9 is the new `max-engagement` preset, one of two designs level at the top within 2% (3.3). The
  app's check on 8 seeds in Compare runs seeds 9 to 16. The searches never ran on them, but the presets were chosen
  among the searches' finds on full-size runs of exactly these seeds, so for them the check is not independent. Seeds 17
  to 32 (the review, round 5) and 33 to 48 (labs #60 and #71) gave the same picture.
- **The integrity preset's feed.** Outrage posts are 0.380 of its impressions at round 6's constants, and 0.289 at the
  field-anchored level of round 8's diagnostic (4.7); the field reports 13.5% political and 3.2% uncivil content. Bots
  wrote 0.40 of what its readers saw under the old order, and at round 6's constants 0.292 (0.274 to 0.309) of the
  switched group's ranked feed and 0.176 (0.162 to 0.189) of its chronological one (lab #74, seeds 1 to 16; round 5's
  diagnostic 0.275 and 0.165), from 0.05 of the accounts. No band or target is set: a literature search found no field
  figure for the share of exposure from bots, only shares of accounts (fewer than 5% to about 5% by the platforms' own
  figures, about 20% in academic studies) and of posts, so the shares stay model outputs (lab #79; 4.6). Every V check
  and facts 3, 6 and 7 are judged on this feed (4.3).
- **Known limits of the facts.** Since lab #73 one: fact 3's polarisation in the field's design (-0.039 against -0.03
  to +0.03), undecided with its mean outside the band, declared after its value was known (2.2, 3.1) and kept a known
  limit by the owner on 2026-11-30, with no calibration target (lab #76). Fact 1's size, a known limit from lab #68 to
  lab #73, agrees with the field in the field's designs (1.436 and 1.668); its whole-world ratio (8.74) is a reported
  row, and the absolute Outrage level of the model's feeds stays far above the field's (0.47 in a chronological feed
  of the engagement-ranking world against 18.4% anger in Milli et al.'s chronological timelines; 3.1). At the
  field's level, in a diagnostic without refits, fact 1's two field-design checks fail (2.151 and 2.181) and so does
  fact 3's polarisation (-0.072), while every headline check keeps its verdict (4.7). Lab #73's checks were run on the
  default world alone, not across worlds or under the conditions.
- **The Outrage-level diagnostic (lab #78).** One reading at one pair of the two new assumptions, with nothing
  refitted, so every difference mixes the lower level with a calibration made at the higher one; the facts and claims
  on seeds 1 to 16, the presets on 8, V1 to V10 unread, the default world alone. The registered bisection did not
  converge, and the step was amended on the issue before the scan and before any reading (4.7). The integrity
  preset's toxic share is steep in the toxicity near the anchor (0.036 at 0.315, 0.054 at 0.3325). The taste lowers
  only the Outrage style, so hostile authors shift to Attack posts, which roughly double, and harassment rises in
  every preset: the diagnostic's world has less Outrage and more Attack than the default world.
