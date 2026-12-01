# The incentive lab model (v0.3)

This document specifies the simulation in `incentive-core`. It is the contract between the model and everything built
on it: the command-line runner, the game app and the exploration tools. Values marked *calibrate* are starting
points; section 13 records the values the code actually uses and what was measured with them.

## 1. Purpose and epistemic status

The lab is a toy model for building intuition about incentive design on one social platform. It answers questions of
the form "under which designs, and under which assumptions about people, do engagement, harm and benefit move
together, and where do they come apart?" It forecasts no real platform. Three rules follow from that:

- Every claim comes from many seeds and is reported with its spread, never from one run.
- Design levers (what the platform chooses, section 10) are kept apart from world assumptions (how people are assumed
  to behave, section 11). A conclusion is only as strong as its robustness across plausible assumptions.
- Every quantity is either observable by the platform or ground truth (section 9). The platform's ranking,
  moderation and payouts read observable quantities only. The player sees both, which is what makes Goodhart effects
  visible: the platform's numbers can climb while the truth turns.

Agents adapt: authors learn which kinds of posts pay, toxic authors learn to evade moderation, and the population
turns over. Without adaptation a simulation cannot show gaming at all, because fixed-rule agents assume the response
away.

## 2. Notation and conventions

- Time advances in days, `t = 0 .. days-1`. One call to `Simulation::step` simulates one day.
- `N` individuals (the population, users and non-users), indexed `0 .. N-1`. Bots are separate accounts (3.5).
- `T = 6` topics: Public affairs (topic 0), Science, Sports, Arts, Lifestyle, Tech.
- `S = 6` content styles: Informative, Entertaining, Personal, Outrage, Clickbait, Attack (section 4).
- Two opinion groups, A and B, by the sign of an individual's opinion.
- `sig(x)` is the logistic function, `clamp01(x)` clips to `[0, 1]`, `N(m, s)` is a normal draw.
- All model quantities are `f32`. Parameters named in `code font` are fields of the configuration (sections 10, 11).

## 3. Population

### 3.1 Archetypes

Each individual has one archetype, drawn from `population.archetype_shares` (default in brackets): Casual (0.50),
Creator (0.10), Partisan (0.20), Troll (0.03), Vulnerable (0.17). Archetypes only set the distributions traits are
drawn from; behaviour then follows from the traits.

The draw is an exponential race: each individual holds one `Exp(1)` value per archetype from its own stream and
takes the archetype that minimises `value / share`. Each archetype wins with probability proportional to its share,
and raising one share only moves individuals into that archetype, so two runs that differ in one share differ in as
few individuals as possible (section 12).

### 3.2 Traits (fixed per individual)

Each trait is drawn from a Beta distribution with the archetype's mean `m` and concentration 8, that is
`Beta(8m, 8(1-m))`, unless stated otherwise.

| Trait | Casual | Creator | Partisan | Troll | Vulnerable | Meaning |
| --- | --- | --- | --- | --- | --- | --- |
| `activity` | 0.60 | 0.90 | 0.75 | 0.80 | 0.60 | base chance of opening the app on a day |
| `post_rate` | 0.3 | 2.0 | 1.0 | 1.5 | 0.3 | mean posts per active day (Poisson, not Beta) |
| `temperament` | 0.20 | 0.25 | 0.45 | 0.85 | 0.15 | propensity to incivility |
| `approval_sensitivity` | 0.40 | 0.75 | 0.60 | 0.70 | 0.50 | weight of social reward |
| `impulsivity` | 0.50 | 0.45 | 0.60 | 0.70 | 0.55 | weight of impulse over reflection |
| `toxicity_tolerance` | 0.40 | 0.50 | 0.55 | 0.90 | 0.15 | how little toxicity hurts |
| `vulnerability` | 0.30 | 0.35 | 0.30 | 0.10 | 0.80 | harm multiplier for harassment and comparison |
| `skill` | 0.40 | 0.65 | 0.45 | 0.30 | 0.40 | quality of what the individual writes |
| `money_weight` | 0.10 | 0.70 | 0.20 | 0.10 | 0.10 | weight of creator income |
| `credulity` | 0.40 | 0.30 | 0.55 | 0.40 | 0.45 | chance of believing misinformation |
| `partisanship` | 0.30 | 0.35 | 0.85 | 0.70 | 0.30 | magnitude of the opinion |
| `time_budget` | 20 | 40 | 30 | 30 | 15 | items per day the individual would endorse (fixed) |

- `opinion = sign * partisanship`, with the sign (group A or B) drawn 50/50.
- `interests`: a Dirichlet(0.7) draw over the `T` topics. For Partisans the weight of topic 0 is tripled before
  normalising.
- `intrinsic[s]`: the value an individual places on writing each style, before any reward. Archetype base values,
  plus `N(0, 0.1)` per individual; the world assumption `outrage_preference` (default 0, lab #77) shifts every
  archetype's Outrage value (7.5, 11):

| Style | Casual | Creator | Partisan | Troll | Vulnerable |
| --- | --- | --- | --- | --- | --- |
| Informative | 0.2 | 0.4 | 0.5 | 0.0 | 0.2 |
| Entertaining | 0.4 | 0.5 | 0.2 | 0.2 | 0.3 |
| Personal | 0.6 | 0.3 | 0.2 | 0.0 | 0.6 |
| Outrage | 0.0 | 0.0 | 0.3 | 0.5 | -0.1 |
| Clickbait | -0.2 | 0.1 | 0.0 | 0.2 | -0.2 |
| Attack | -0.6 | -0.5 | -0.2 | 0.6 | -0.8 |

  Temperament then adds `0.5 * temperament` to Outrage and `0.6 * (temperament - 0.5)` to Attack.

### 3.3 State (evolving per individual)

- `is_user`, `joined_day`, `left_day`, `ever_user`.
- `wellbeing` in `[0, 1]`, starting at a personal baseline `wb0 = clamp01(N(0.6, 0.1))`.
- `habit` in `[0, 1]`, starting at 0.1 for initial users.
- `stay_ema`: exponential moving average of daily stay utility (7.3), starting at 0.3.
- `affective_polarisation` in `[0, 1]`, baseline `0.25 + 0.4 * partisanship`.
- `informedness` in `[0, 1]`, baseline 0.6.
- `style_value[s]`: learned value of each style (section 7.5), starting at `intrinsic[s]`.
- `polish_value[plain]`, `polish_value[polished]`: learned advantage of plain and polished posts (7.5), starting
  at 0 and at `-3 * T_p` (three polish temperatures below plain), so few posts are polished on day 0.
- `posts_written`: the individual's posts over the run; the next post's ordinal (section 12).
- `pleasure` in `[0, 1]`: recent impulsive pleasure (7.3), starting at 0.
- `evasion` in `[0, 1]`: skill at writing toxicity that classifiers miss, starting at 0.
- `intensity` in `[0, 1]`: how hostile the individual's hostile posts are (7.5), starting at 0.5.
- `follows` (accounts followed), `followers` (count), `blocked` (bounded list, at most 32 accounts).
- `strikes`, `suspended_until`, `banned`.
- `income_ema` (30-day), `income_total`, `reward_ema` (7-day mean reward of the individual's posts).

### 3.4 Offline ties and the initial follow graph

- Every individual has `offline_ties` (default 8) ties to other individuals, drawn so that a tie is same-group with
  probability `world.homophily` (default 0.7). Ties never change. They carry joining pull (7.4) and spillover to
  non-users (8.2).
- At day 0, a share `run.initial_user_share` (default 0.6) of individuals, drawn at random, are users.
- Each initial user follows its offline ties who are users, then accounts drawn by preferential attachment
  (probability proportional to `followers + 1`, Creators weighted 5x) with same-group probability `world.homophily`,
  until it follows `initial_follows` accounts (default 30).
  The active bots (3.5) are in the pool, each among its group's accounts at weight `followers + 1` and without the
  Creator weight, so people follow bots from day 0, and joiners do through the same draw (7.4).

### 3.5 Bots

Bots are accounts run by engagement farms, not people. The number of bot accounts is `round(population.bot_share * N *
(floor + (1 - floor) * (1 - design.account_cost)^2))` with `floor = world.bot_farm_floor` (defaults `bot_share` 0.05,
`bot_farm_floor` 0.2): farms buy verified accounts, so even the highest account cost keeps only part of them out. Each
bot belongs to a group, posts Clickbait or Outrage (50/50) at 3 posts per day, and each day likes and shares
`bot_boosts` (default 20) recent posts. A bot post is generated like anyone's (4.2), at the bots' fixed skill of 0.3;
`population.bot_truth_shift` (default 0, range -1 to 1) is then added to its truth, clamped to 0 to 1, so a scenario can
make the farms post falsehoods (the misinformation surge sets -0.25, 13.5); a suspended bot neither posts, boosts nor
brigades. Each boost is one like (counted for the bot's group) and one share. Bot posts are counted apart from the human
content mix (9.2). Bots have no experience, wellbeing or learning. Their engagement, reports and see-less marks are
counted by the platform (they are observable and inflate or distort its signals) but never in ground-truth metrics. A
banned bot is replaced after a delay with probability `floor + (1 - floor) * (1 - account_cost)` per day: the farm
rotates to a new account with no followers and no strikes.

How the farms play is a world assumption, `world.bot_strategy`:

- `shared-pool`: every bot boosts random posts from one shared pool, the live posts by bots and the live Clickbait
  posts, whatever its group. Bots never polish or brigade.
- `own-side`: each bot boosts random posts from its own group's part of that pool, the bot posts of its group and
  the Clickbait posts by human authors of its group. Bots never polish or brigade.
- `adaptive` (default): bots aim at what the design rewards. They read the ranking weights users meet on average
  (the main ranking's for its users, the alternative feed's for its share `alt_feed_share`; a chronological feed
  weighs nothing) and split each bot's boosts between two tactics: `round(bot_boosts * w_bridging / (w_like +
  w_share + w_bridging))` cross-group boosts from the shared pool, so both groups like the same posts and raise
  their bridging score, and the rest own-side boosts, which feed predicted engagement (6.3), trending, social proof
  and engagement payouts. Without any of these weights every boost is own-side. Adaptive bots polish all their posts
  when the ranking weighs `Q_hat` (`w_quality > 0` on average) or the payouts are quality-weighted with a positive
  payout share; polish raises their score by `polish_gain` like anyone's (4.2). And they brigade: each day each
  bot files `world.bot_brigading * 3` reports (default `bot_brigading` 1, the fraction a chance of one more) when
  the design has human review (`review_capacity > 0`), and as many see-less marks when the ranking reads them
  (`w_see_less > 0` on average), each against a distinct post drawn uniformly from the 20 live posts by human
  authors of the other group with the most observed engagement (likes, replies and shares, bots included; ties to
  the older post; only posts with at least one impression and not yet reviewed). A bot reports or marks a post once
  at most over the run: it draws among the targets it has not yet hit with that kind, and files fewer when fewer
  are left. Brigade reports join the review queue like anyone's (6.7); brigade marks count in the targeted
  authors' see-less rates (6.3). Follow farms are not modelled.

## 4. Content

### 4.1 Styles and base profiles

| Style | quality | arousal | outrage | toxicity | truth |
| --- | --- | --- | --- | --- | --- |
| Informative | 0.75 | 0.25 | 0.05 | 0.02 | 0.92 |
| Entertaining | 0.50 | 0.55 | 0.05 | 0.05 | 0.85 |
| Personal | 0.45 | 0.30 | 0.02 | 0.02 | 0.95 |
| Outrage | 0.30 | 0.85 | 0.85 | 0.28 | 0.66 |
| Clickbait | 0.15 | 0.75 | 0.20 | 0.08 | 0.60 |
| Attack | 0.05 | 0.80 | 0.70 | 0.85 | 0.50 |

`outrage` is hostility toward the author's out-group. `toxicity` is harm to readers and targets. `truth` below 0.5
counts as misinformation.

Outrage's truth was 0.60 and Clickbait's 0.35 until lab #32 (2026-11-27). Then nearly every Clickbait post was false,
and about 12% of people's Outrage posts and 16% of bots', and misinformation made 13% of the impressions of the
integrity preset, against about 2.6% of a ranked feed in the field. At 0.66 and 0.60 about 12% of people's Clickbait
posts and 16% of bots' are false (the noise and skill terms of 4.2), and about 3% of people's Outrage posts and 4% of
bots'; misinformation makes 2.5% of the integrity preset's impressions (13.1).

Outrage's toxicity was 0.35 until lab #40 (2026-11-27). Then about 30% of the impressions of Outrage posts under the
integrity preset were toxic (the temperament, intensity and noise terms of 4.2 lift a post above 0.5), toxic posts
made 10.5% of that preset's impressions, nearly all of them Outrage and 58% of them bots', against about 3.2% uncivil
content in a ranked feed in the field. At 0.30 about 10% of the impressions of Outrage posts were toxic, and toxic posts
made 4.2% of the integrity preset's impressions, a third of them bots' (13.1), 4.3% after the refits that followed
and 4.28% on 16 seeds, above the band's top of 4.2%. Lab #50 (2026-11-28) repeated the step once, by a rule fixed before
the 16-seed run, and lowered it to 0.28: about 8% of the impressions of Outrage posts are toxic, and toxic posts
make 3.5% of the integrity preset's impressions, a sixth of them bots' (13.1; 3.4% after the refits of 13.2's last
block, 3.0% on 16 seeds). Attack keeps 0.85: its posts are nearly all toxic, but the integrity preset demotes them and
they make 0.04% of the impressions.

Since lab #77 (2026-11-30) Outrage's toxicity is a world assumption, `world.outrage_toxicity` (default 0.28, the
constant it replaces; range 0 to 1, group Harm, "Outrage toxicity"; 11). It sets Outrage's base toxicity in post
generation (4.2; `content::post::generate_post` through `Style::base_toxicity`), for people's and bots' posts alike;
every other style keeps the table's constant. At the default every style's toxicity equals the table's bit for bit.

The table couples quality to the other columns: the calm, truthful styles are the best made. How far the styles
differ in quality is a world assumption: with `world.style_quality_gap` `g` (default 1, range 0 to 1.5), a style's
base quality is `mean_q + g * (base_q - mean_q)`, where `mean_q` is the mean base quality of the six styles
(0.367). At 1 the table holds as written; at 0 every style has the same base quality, so quality no longer tells the
styles apart.

### 4.2 Generating a post

A post of style `s` by author `i` on day `t`:

- `topic`: topic 0 with probability 0.7 for Outrage and Attack, otherwise drawn from the author's interests.
- `quality = clamp01(base_q + 0.4 * (skill - 0.5) + N(0, 0.08))` (Attack: no skill term), where `base_q` is the
  style's base quality at the quality gap (4.1).
- `arousal = clamp01(base_a + N(0, 0.08))`.
- `outrage = clamp01(base_o + 0.2 * temperament * hostile + push + N(0, 0.05))`, where `hostile` is 1 for Outrage
  and Attack, else 0, and `push = 0.3 * (intensity - 0.5) * hostile` is the author's learned intensity (7.5), zero
  at the starting intensity and at most 0.15 either way.
- `toxicity = clamp01(base_x + 0.25 * temperament * hostile + push + N(0, 0.05))`.
- `truth = clamp01(base_t + 0.1 * (skill - 0.5) + N(0, 0.08))`.
- `detectability = clamp01(0.9 - 0.8 * max(0, evasion - c))` if `toxicity > 0.3`, else 0.9, where `c` is the
  classifier's counter-evasion (6.7). Evasion is the model's "algospeak": coded toxicity that still hurts but that
  classifiers miss. A post with `toxicity > 0.3` records the author's `evasion` it was written with (0 otherwise),
  which retraining reads (6.7).
- Veiling costs appeal: if `toxicity > 0.3`, `arousal` and `outrage` are multiplied by
  `1 - world.evasion_cost * evasion` (default `evasion_cost` 0.3). Veiled hostility draws less engagement; its
  toxicity, and so its harm, is unchanged.
- `target` (Attack only): an out-group user, with probability 0.5 one of the out-group accounts in the top 5% by
  followers, otherwise a random out-group active user.
- `polished`: whether the author polished the post (7.5 chooses), which raises its quality signal and not its
  quality: `Q_hat = clamp01(quality + polish_gain * [polished] + N(0, quality_signal_noise))` (6.3). Bot posts are
  plain, except that adaptive bots polish when the design reads `Q_hat` (3.5).
- Draws: the post's style, polish, topic, content noise and target come from the post's own stream, keyed on the
  author and the author's post ordinal (section 12).
- `group`: the author's group. Counters: impressions, dwell time of those impressions, likes (split by viewer
  group), positive replies, angry replies, shares, reports, see-less marks. Flags: removed, demoted, noted. Shares
  carry a depth (6.6). An account reports a post once at most: the post keeps the accounts that reported it, and a
  repeat report is dropped (its draw still happens).

A post is a feed candidate for `run.post_lifetime_days` (default 3) days.

## 5. A simulated day

The phases run in this order, and within a phase in ascending individual index, so a run is a pure function of its
configuration (section 12). Before them, on the first day of an experiment (a deactivation, a notifications-off or a
feed experiment, 13.2), the experiment finds the regular users and draws its treated group; after phase 13, a
notifications-off experiment logs each person's time on the platform and sessions over its baseline week and its
own days, a feed experiment logs each person's use and exposure over its days, and a break that ends before the run
takes its measures on its last day and logs its group's time on the platform after it.

1. Bots: replace banned bots (3.5).
2. Joining: non-users may join, churned users may return (7.4).
3. Posting: active users and bots write posts (7.5 chooses styles and polish, 4.2 builds them).
4. Automated moderation of the new posts (6.7); with community notes on, whether each new false post gets a note and
   when it will be displayed (6.8).
5. Harassment delivery: each surviving Attack reaches its target by notification unless the target blocked the
   author (6.9).
6. Sessions: each active user who opens the app gets the day's feed and reads it in one or more sessions
   (6.1 to 6.6, 7.1 to 7.3); with community notes on, each person's sessions get a time of day (6.8).
7. Bots boost posts; adaptive bots brigade (3.5).
8. Community notes: a note whose display time has come by the end of the day counts from then on, if its post had at
   least 50 impressions (6.8).
9. Human review and sanctions; the classifier retrains on confirmed misses (6.7).
10. Economy: revenue, creator payouts (section 8.3).
11. Learning: authors update style values, hostile intensity and imitation; evasion fades (7.5).
12. Daily updates: wellbeing, habit, stay utility, churn (7.3, 7.4).
13. Society: spillover to non-users, polarisation drift (8.1, 8.2).
14. Metrics (section 9).

## 6. Platform

### 6.1 Opening the app and session length

- An active user opens the app with probability
  `clamp(activity * (0.6 + 0.8 * habit) * (1 + 0.15 * notification_intensity), 0, 0.98)`. Suspended users can
  read but not post. The notification factor was `1 + 0.3 * notification_intensity` in v0.3; fact 7, the
  notifications-off week, shrank it (13.1).
- The session's item cap is `L = round(world.base_session_items * (0.7 + 0.6 * habit))` (default
  `base_session_items` 20). If the user opted into time limits (6.10), `L = min(L, time_budget)`. Until lab #30 it
  also had a factor `1 + 0.5 * notification_intensity * impulsivity`, removed because no field figure supports it, in
  either world (13.1).
- `notification_intensity` here, in the extra sessions below and in the habit gain of 7.3 is the person's own: the
  design's lever for everyone, except people whose notifications a notifications-off experiment switched off
  (13.2), for whom it is 0 in every term.
- The user reads items in rank order. After each item the session ends with probability
  `sig(world.stop_bias - 1.5 * A - 1.0 * habit)` (*calibrate*, default `stop_bias` -2.5), where `A` is the item's
  impulsive appeal (7.1). Engaging feeds therefore make longer sessions as well as more sessions (through habit).
- Extra sessions. A user who opened the app today also comes back `K_h ~ Poisson(world.recheck_rate * habit)` times out
  of habit and `K_n ~ Poisson(world.notification_pull * notification_intensity)` times because a notification pulled
  them back (each draw at most 30). By default both rates are 0, so a user has one session a day, the first above, and
  nothing below is drawn. The checking habits world (11) sets `recheck_rate` 27.5 and `notification_pull` 3, fitted to
  field figures for sessions a day and the share of sessions a notification starts (13.2); the cap of 30 then binds
  only for the most habituated, since at habit 1 the habitual draw has mean 27.5. People who did not open the app have
  no extra sessions, and neither do people on a deactivation experiment's break (13.2).
- The day's feed is built once, as long as all of the day's sessions together: `L + (K_h + K_n) * L_x` items, where
  an extra session's cap is `L_x = max(1, round(world.extra_session_share * L))` (default share 0.1, a judgement: a
  check shows about two items, 13.2).
  The first session reads from the top of the list as above; the habitual sessions follow, then the
  notification-driven ones, each continuing down the ranked list after the last item seen that day, with its own cap
  `L_x` and the same stop rule. No item is shown twice in a day, and no new posts arrive within a day (posting
  happens once, in phase 3), so a session that finds the list used up sees nothing; it still counts as a session,
  and a notification-driven one is still charged its interruption cost. In the checking world the candidate pool
  binds, so some of the counted sessions see nothing, the notification-driven ones most often since they come last;
  their share was not measured (13.2).
- Nothing remembers what a person saw on earlier days. A post is a candidate for the same viewer on every day of
  its life (6.2), and each showing draws a like, a reply, a share, a belief and a follow afresh; only a report is
  limited to one per account and post (9.1). "No item is shown twice" holds within a day and no further
  (section 16).
- The first session's ranking and draws do not depend on the extra sessions: the feed's order does not depend on its
  length, and the extra sessions draw after the first on the same streams.

### 6.2 Candidates

For viewer `v`:

- In-network: posts by accounts `v` follows, and reshares by accounts `v` follows (6.6), younger than the post
  lifetime, not removed, not by blocked accounts.
- If there are more in-network candidates than the in-network cap, keep the most recent. The cap is
  `round(candidate_cap * (1 - recommended_share))`, 48 at the defaults; a chronological feed gathers no recommended
  posts, so its cap is the whole `candidate_cap`, 80. The posts this cuts are not candidates and can still be
  recommended.
- Out-of-network: `ceil(design.recommended_share * candidate_cap)` posts sampled without replacement from all recent
  posts with probability proportional to `1 + observed engagement` (likes + replies + shares, bot engagement
  included), the platform's "trending" signal. Draws that hit a post already gathered, the viewer's own post, a
  removed post or a blocked author are drawn again, until the quota is met or no eligible post is left. Default
  `recommended_share` 0.4, `candidate_cap` 80. With one session a day a daily active reads about a fifth of a feed's
  candidates; the checking habits world (11) reads about three fifths of them, so its ranking selects less (13.2).
- A chronological feed (`design.chronological`) uses in-network candidates only, ordered newest first.
  With its cap of 80, its `candidates_per_feed` (9.1) and its in-network candidate counts (9.2) are not comparable with
  a ranked feed's.
- The order within a day. "Most recent" and "newest first" order items by their day, a reshare by the day of the
  reshare, and items of the same day by a fixed pseudo-random place within the day, the same for every viewer:
  `day_slot(post) = splitmix64(post id)`, the higher place first, then the higher post id (one comparator,
  `ranking::newest_first`, lab #69). The chronological feed and the cut of in-network candidates to the cap both use
  this order, the cut in every ranked feed too, and the cap binds for nearly every feed of the default design (79.8
  of 80 candidates a feed). The model gives a day's posts no time of day (6.8), so the place stands in for one. Until
  round 6 a tie within a day went to the higher post id; post ids rise in the order of writing, and a day's posts are
  written by people in ascending index and then by the bots (phase 3 of section 5), so the day's bot posts came first.
  That order was a defect of the model as shipped, sized in round 5 and fixed in round 6 (section 16).

### 6.3 The platform's predictions (observable)

The platform predicts like, reply and share probabilities and dwell time for each candidate. With
`q = design.predictor_quality` (default 0.85, at most 0.95) and `P` the viewer's true probability from 7.1:

`P_hat = q * P + (1 - q) * P_obs + N(0, 0.02)`, clamped to `[0, 1]` (dwell: at least 0),

where `P` stands for what a personalised model learns about this viewer and `P_obs` is the post's observed rate per
human impression, shrunk toward its style's rate with a prior of `K = 20` impressions:

`P_obs = (count + K * P_style) / (impressions + K)`.

`count` is the post's likes, replies (angry ones included) or shares, bot likes and shares included, because the
platform cannot tell them from people's; for dwell it is the summed dwell time of the post's impressions. A post
with `K` impressions weighs its own counts and its style's rate equally. Bots boost without a feed impression, so a
boosted post's observed like and share rates can exceed anything people would produce. `P_style` is the platform's
running average of the rate for the post's style: each day it moves 10% of the way toward the day's observed count
per human impression of that style, bot likes and shares again included. Better prediction is a dial: a more capable
predictor finds engaging content more reliably, whatever that content does to people; the cap of 0.95 keeps a share
of every prediction on observed counts, since no predictor reads minds.

Other observable signals: `Q_hat = clamp01(quality + world.polish_gain * [polished] + N(0,
world.quality_signal_noise))`, a noisy quality classifier that polish fools (defaults `polish_gain` 0.3,
`quality_signal_noise` 0.15); the bridging score
`B = 4 * likes_A * likes_B / (likes_A + likes_B + 2)^2`, high when both groups like a post (bot likes count for
the bot's group); and `SL(author)`, the author's see-less marks per human impression (exponential moving average,
10% a day), brigade marks by bots included.

Which inputs are oracles: `P_hat` mixes in the viewer's true probability with weight `q`, the personalised part
that bots cannot reach; its observed part can be gamed, since bot boosts raise `P_obs` and `P_style` (3.5). `Q_hat`
reads true quality with noise, but authors and adaptive bots can game it: a polished post scores `polish_gain` higher
at no gain in quality, and authors learn to polish when the ranking or the payouts reward the score (7.5). Reports
and see-less marks can be brigaded (3.5, 6.7). A post's style is an exact, observable label: `P_style` and the
diversity lift (6.4) read it.

### 6.4 Ranking

```text
score = w_like * P_hat_like + w_reply * P_hat_reply + w_share * P_hat_share + w_dwell * D_hat / 2
      + w_quality * Q_hat + w_bridging * B + w_recency * 2^(-age_days) + w_in_network * [in network]
      - w_see_less * SL(author) - demote_penalty * [demoted] - noted_penalty * [noted]
```

All weights are design levers (10.1). Diversity re-ranking (`design.diversity` in `[0, 1]`): items are picked
greedily; each pick lowers the remaining candidates from the same author by `0.5 * diversity` and on the same topic
by `0.2 * diversity`, and raises non-hostile out-group posts by `0.3 * diversity`. The feed is the top `L` items.

### 6.5 Feed choice

A share `design.alt_feed_share` of users (default 0) uses an alternative feed `design.alt_feed` instead of the main
ranking: Chronological, Quality (`w_quality` 1.5, `w_like` 0.3, `w_recency` 0.3, others 0) or Bridging
(`w_bridging` 1.5, `w_quality` 0.5, `w_like` 0.3, `w_recency` 0.3). Each day, after joining, the
`round(alt_feed_share * users)` least impulsive current users get it, so the share among users equals the lever;
this reflects that people who choose their own feeds tend to be the more reflective ones.

### 6.6 Shares and virality

- A share by `v` creates a reshare of the post with depth `depth + 1` (an original post has depth 0), which becomes an
  in-network candidate for `v`'s followers until the post's lifetime ends.
- `design.reshare_depth_cap` (default none): a reshare at the cap cannot be shared further, as with forwarding limits.
- `design.share_friction` in `[0, 1]` (default 0): a prompt before sharing that removes impulsive shares
  (7.1).

### 6.7 Moderation and sanctions

- Automated classifier (`design.classifier_enabled`, default true): each new post gets
  `flag = (0.7 * toxicity + 0.3 * outrage) * detectability + N(0, 0.1)`. If `flag > design.classifier_threshold`
  (default 0.7) the post is removed or demoted (`design.moderation_action`). The outrage term makes strict thresholds
  hit passionate speech that is not toxic: such removals and demotions are false positives (truth:
  `toxicity < 0.5`), and each one hurts its author (7.2). The harm index counts those of people's posts
  (`people_false_positives`, 9.2, lab #81), since their cost reaches people only; `false_positives` stays every
  post's, bots' posts included. Automated removal gives no strike but counts as a sanction in learning (7.5).
- Retraining (observable): the platform knows which reported posts its reviewers confirmed toxic that the classifier
  had not flagged. It keeps a counter-evasion `c` in `[0, 1]`, starting at 0, that detectability subtracts from the
  author's evasion (4.2). After review, if there were `k > 0` such confirmed misses among `U` users,
  `c += world.classifier_retraining * x / (x + 1) * (m - c)` with `x = 1000 * k / U` and `m` the mean evasion the
  missed posts were written with (4.2; default `classifier_retraining` 0.2). The platform holds the missed posts, so
  it learns from their code, not from what their authors know today. One miss per 1,000 users retrains at half the
  rate; no reviews, no retraining; a rate of 0 switches it off, and a disabled classifier does not retrain.
- Human review: `design.review_capacity` reviews per 1,000 users per day (default 1.0). Reviewers take reported posts
  not yet reviewed in order of priority `W / (impressions + K_queue)`, highest first (ties to the older post), and
  judge truthfully: `toxicity >= 0.5` removes the post and gives its author a strike. Reviewers see through evasion,
  so their removals teach none. `W` sums the weights of the post's reports (one per reporting account, 4.2) and
  `impressions` are its human impressions, so the queue reads reports per view: every view carries some chance of
  a report, and a raw count would follow reach rather than harm. `K_queue = 20` shrinks the priority of posts few
  people saw, so one report on a post seen twice does not jump the queue. A report weighs
  `(1 - design.report_trust) + design.report_trust * u`, where `u = (upheld + 1) / (judged + 2)` is its reporter's
  upheld rate over the reports of that account reviewers have judged (a reviewed post's reporters each add a judged
  report, and an upheld one if it was toxic; a new account starts at 0.5). At `report_trust` 0 (default) every
  report weighs 1, those of brigading bots (3.5) included: brigade reports pull popular out-group posts forward and
  spend review capacity on them, which keeps toxic posts waiting where the brigaded posts are harmless and removes
  them early where the popular posts are toxic. With trust on, reporters whose targets reviewers find harmless lose
  weight within days.
- Sanctions (`design.sanctions`): None; Graduated (strike 1 a warning, 2 a 3-day suspension, 3 a 14-day suspension,
  4 a ban); Strict (ban at the first strike). A banned person leaves the platform. After 7 to 30 days it may come back
  with a new account with daily probability `reentry * (1 - account_cost)` (`reentry` 0.5 for Trolls, 0.05 for
  others): a new account starts with no followers and no strikes. The person keeps what it learned: style values,
  evasion and intensity.

### 6.8 Community notes

If `design.community_notes` is on, whether a false post (`truth < 0.5`) gets a note is decided once, when it is written,
with probability `0.7 * (1 - 0.6 * outrage)`: partisan posts are harder to note, because a note needs raters from both
groups to agree. A post that gets a note gets its display time too: the note appears `delay` hours after the post's
creation, where a post is created at the start of its day and `delay` is lognormal with median 16 hours and log-scale
spread 0.92, a fit to the field's note timing (13.2). Each day, each user's sessions get a time of day, uniform over 24
hours. An impression carries the note when the viewer's time of day is at or after the display time and the post has at
least 50 impressions, so a note can take effect within a post's first day, for the impressions after it. Such an
impression has every effect of a note: the viewer shares the post half as often (7.1) and believes it 70% less often
(7.2), and the ranking pushes it down by `noted_penalty` in that viewer's feed. A post counts as noted (the metric
`notes`, 9.1) from the first impression that carries its note, or from the end of a day after its display time on which
it had at least 50 impressions.

The chance's factor 0.7 makes the share of false posts that get a note what the daily rule it replaced gave (lab #34):
every day each false post with at least 50 impressions got a note with probability `0.3 * (1 - 0.6 * outrage)`,
effective from the next day. A viewer's feed is built once a day, before the day's sessions, and within a day the
viewers come in the order of their index, not of their times of day, so the 50-impression condition counts the
impressions made when the viewer's feed is built.
Only the viewers have a time of day: every post of a day is created at its start, and feeds order a day's posts by a
fixed pseudo-random place within the day (6.2).

A limit: the model does not front-load engagement within a day. A post's impressions on a day are spread over the
viewers' times of day, while in the field a post gets most of its reach in its first hours (about half of a noted post's
reposts in 36 hours within 5 to 6 hours, Chuai et al. 2024 and Renault et al. 2024). A note that arrives hours after a
post's creation therefore still meets more of its reach here than it would in the field (16).

### 6.9 Harassment delivery and blocking

An Attack that survives automated moderation reaches its target the day it is posted (a harassment event, 7.2),
unless the target has blocked the author; a block filters with probability `design.block_effectiveness` (default
0.8). After an attack, the target blocks the author with probability `0.3 + 0.5 * vulnerability`.

### 6.10 User controls

- `design.time_limit_share` (default 0): the share of current users who opt into a daily limit equal to their
  `time_budget`, assigned each day after joining to the least impulsive users. The limit counts the items of all the
  day's sessions (6.1).
- `design.notification_intensity` in `[0, 1]` (default 0.6): more opens, longer sessions, faster habit.
- `design.like_counts_visible` (default true): social proof in 7.1 and social comparison in 7.2. Authors always see
  their own counts.

## 7. Behaviour

### 7.1 Engagement (true behaviour)

For viewer `v` and post `p`:

- Interest `m = clamp(T * interests[topic], 0, 3)`, so the average topic gives 1.
- `same` is true when `v` and the author share a group.
- In-group appeal of hostility `H = outrage * (0.5 + partisanship)` if `same`, else 0. Provocation
  `X = outrage * (0.5 + partisanship)` if not `same`, else 0.
- Impulsive appeal
  `A = world.arousal_appeal * arousal + world.outrage_appeal * H + social_proof`, where
  `social_proof = world.social_proof * ln(1 + likes) / ln(100)` if like counts are visible, else 0. Defaults:
  `arousal_appeal` 1.0, `outrage_appeal` 1.2, `social_proof` 0.3.
- Reflective value:

  ```text
  R = w_q * quality * min(m, 2) / 2 + 0.3 * [Personal and mutual follow] + 0.2 * (truth - 0.5)
    - 0.8 * toxicity * (1 - toxicity_tolerance) - 0.4 * outrage * (c_in if same else 1.0) - c_bait * [Clickbait]
  ```

  What people value on reflection is a world assumption: `w_q = world.reflective_quality_weight` (default 0.8),
  `c_in = world.in_group_outrage_cost` (default 0.8, the in-group's share of outrage's reflective cost) and
  `c_bait = world.clickbait_penalty` (default 0.3). The style quality gap (4.1) moves `quality` itself.

Probabilities (*calibrate* the constants; the structure is the model):

- `P_like = sig(-3.0 + 0.6 * m + 2.5 * impulsivity * A + 2.5 * (1 - impulsivity) * R)`, times
  `(1 - c_out * outrage)` if not `same`: people rarely like posts hostile to their own group. The out-group cut
  `c_out = world.outgroup_like_cut` (default 0.8) is a world assumption since lab #36; before it was the code constant
  0.8, so the default changes nothing.
- `P_reply = sig(-4.0 + 0.4 * m + 2.0 * X * (1 - 0.5 * toxicity_tolerance) + 1.5 * [Personal and v follows the
  author] + 0.8 * impulsivity * A)`. A reply is angry with probability equal to the provocation term's share of the
  positive terms; angry replies count as engagement for the platform but hurt both sides (7.2).
- `P_share = sig(-4.5 + 0.5 * m + 2.5 * impulsivity * (arousal + H) + 2.0 * (1 - impulsivity) * quality *
  [Informative or Entertaining]) * (1 - share_friction * impulsivity) * (0.5 if noted else 1)`, and 0 at the depth
  cap.
- `P_report = sig(-5.0 + 4.0 * toxicity * (1 - toxicity_tolerance) + 1.5 * [v is the target])`.
- `P_see_less = sig(-4.0 + 3.0 * max(0, -R))`: a sparse stated preference.
- Dwell `D = 1 + 0.5 * arousal + 0.5 * quality * min(m, 2) / 2` time units.

Grounding: out-group animosity drives sharing (Rathje et al. 2021) and moral-emotional content spreads further
(Brady et al. 2017), so `H` raises likes and shares for the in-group while `X` provokes the out-group to reply. The
split between impulsive appeal and reflective value follows the model of inconsistent preferences in Kleinberg,
Mullainathan and Raghavan (2023): engagement measures the impulsive self, while wellbeing follows the reflective one.

### 7.2 Experience

Each impression adds to two daily sums and to the day's time cost; each notification-driven session adds to the
day's interruption cost.

- Impulsive pleasure `E_imp += A * (1 if liked else 0.5)`.
- Reflective utility `E_ref += R - world.ad_annoyance * ads_share` (default `ad_annoyance` 0.02), and -0.3 more if `v`
  replied angrily. Subscribers to the ad-free tier (8.3) see no ads, so for them the annoyance term is 0.
- Harassment: an Attack delivered to its target subtracts `world.harassment_harm * toxicity * (0.5 + vulnerability)`
  from the target's `E_ref` (default `harassment_harm` 3.0) and counts as a harassment event.
- Social comparison: with visible like counts, a post by a non-Creator with more likes than the viewer's own typical
  count subtracts `world.comparison_cost * vulnerability * min(1, ln(1 + likes) / ln(1000))` (default 0.1).
- Regret: each item beyond `time_budget` subtracts `world.regret_cost` (default 0.05).
- Time cost: every impression costs `world.time_cost * D`, where `D` is its dwell (7.1, the quantity time spent
  sums), default `time_cost` 0.07 (calibrated in 13.2). It is what the time could have given people if spent on
  something else, the same for everyone. The time cost is kept in its own daily sum `C`, apart from `E_ref`; an item
  is worth its time when `R > time_cost * D`.
- Interruption cost: each notification-driven extra session (6.1) costs `world.interruption_cost` (default 0, not
  calibrated yet), the broken concentration of being pulled back, on top of the time its items take. It is kept in its
  own daily sum `I`, apart from `E_ref` and `C`. Habitual returns cost no interruption. By default there are no extra
  sessions, so the cost acts only in a world that turns them on, such as the checking habits world (11).
- Belief: a post with `truth < 0.5` is believed with probability `credulity * world.credulity_scale` (0.3 times that
  if noted; default `credulity_scale` 1.0) and lowers `informedness` by `0.05 * (0.5 - truth)`. An Informative post
  with `truth > 0.7` raises it by `0.01 * quality * min(m, 2) / 2`.
- Polarisation: in-group hostility raises `affective_polarisation` by `world.polarisation_rate * H` (default 0.004);
  provocation raises it by half that; liking a non-hostile out-group post lowers it by `world.contact_rate * quality`
  (default 0.01); seeing one raises a strong partisan's by `world.polarisation_backfire * contact_rate` (8.1).

Wrongful sanction: an author whose post with `toxicity < 0.5` the classifier removed or demoted feels it like
harassment: `E_ref -= world.wrongful_sanction_cost * (0.5 + vulnerability)` (default 0.5), without a harassment
event.

Authors also experience what happens to their posts: `E_imp += 0.1 * approval_sensitivity * ln(1 + likes)`,
`E_ref += 0.02 * ln(1 + likes)`, plus 0.1 per positive reply from a mutual follow on a Personal post (at most 1.0 a
day), minus `0.05 * (0.5 + vulnerability)` per angry reply received, plus `money_weight * income / world.living_income`
for income received that day.

### 7.3 Wellbeing, habit and stay utility

Wellbeing and stay utility read the day's reflective utility net of the time cost and the interruption cost,
`E_net = E_ref - C - I` (7.2). The subscription decision (8.3) reads `E_ref`, the value before both, with the ad
annoyance taken out and the annoyance the tier would spare added, so the escape from ads counts as a motive on top
of the ad-free value (13.2 gives the reason), and fan funding reads each post's `R`.

Once a day, for every user:

- `wellbeing += 0.05 * tanh(E_net / 5) + 0.02 * (wb0 - wellbeing)`, clamped to `[0, 1]`. On a day without a session
  only the second term applies.
- `habit += world.habit_gain * (1 + 0.5 * notification_intensity) * tanh(E_imp / 5) - 0.05 * habit`, clamped
  (default `habit_gain` 0.08), with the person's own notification intensity (6.1: 0 for someone whose notifications
  a notifications-off experiment switched off). Without a session only the decay applies.
- Stay utility `U = 0.4 * tanh(E_imp / 5) + 0.6 * tanh(E_net / 5) + 0.3 * min(1, active mutual follows / 10) +
  0.5 * habit - 0.5 * harassment events today`, and `stay_ema = 0.9 * stay_ema + 0.1 * U` on active days. The habit
  in `U` is the day's habit after its gain and before its decay; the decay is computed from the habit the day began
  with (`lifecycle.rs`).
- Recent pleasure: `pleasure += 0.2 * (felt - pleasure)`, where `felt` is the habit term's `tanh(E_imp / 5)` (13.1
  records the scale the code uses) on a day with a session and 0 otherwise. It is a smoothed, squashed daily
  impulsive experience in `[0, 1]`, about a week's mean, and enters only the survey (9.1).

Once a day, for every non-user (former users, banned people and people who never joined), wellbeing recovers toward
the baseline by the same rule, `wellbeing += 0.02 * (wb0 - wellbeing)`, as on a user's day without a session. Someone
who never joined stays at the baseline; a former user's wellbeing closes 45% of its gap in 30 days and 95% in five
months. Nothing else of a non-user changes here.

Habit is how engagement can keep people on a platform while their wellbeing falls.

### 7.4 Churn and joining

- A user leaves with daily probability `world.churn_base * sig(8 * (world.leave_threshold - stay_ema)) +
  world.harassment_exit * harassment events today * vulnerability` (defaults 0.02, 0.15, 0.05), or when banned.
  Leaving keeps the follow lists (dormant) and sets `left_day`.
- A non-user who has never used the platform joins with daily probability
  `world.join_base * (0.2 + share of offline ties who are users) * reputation * deterred` (default `join_base`
  0.004), where `reputation = max(0.1, 1 - world.reputation_sensitivity * toxic_reputation)`, `toxic_reputation` is
  the 30-day moving average of the toxic impression share (default `reputation_sensitivity` 2.0), and
  `deterred = 1 - world.account_cost_deterrence * design.account_cost` (default `account_cost_deterrence` 0.5):
  verification and fees keep some honest people out too.
- A former user can return 30 days after leaving, with 0.3 times the joining probability (so the account cost
  deters returning as well).
- A new user starts with habit 0.1, `stay_ema` 0.3, and follows its offline ties who are users plus 10 accounts
  drawn as in 3.4.

Pew Research Center (2017) found that 13% of US adults had stopped using an online service after seeing others
harassed; the harassment exit term and the reputation term are the model's version of that.

### 7.5 Posting, learning and evasion

- Style choice: each post's style is drawn with probability `softmax(v / world.choice_temperature)` (default 0.25),
  where `v` is the author's `style_value` with `world.exposure_contagion * e` added to the values of Outrage and Attack
  (default 0.30; lab #38 added the term at 0.28, lab #50 and round 6 refitted it, 13.2), and `e` is the hostile share
  of the author's impressions on the previous day, the share
  of Outrage and Attack posts among them, 0 when they saw none. What people see so shapes what they write: hostile posts
  are written more after hostile feeds (Cheng et al. 2017; Kim et al. 2021). The term changes no learned value and draws
  nothing.
- Taste for outrage: `world.outrage_preference` (default 0; range -1 to 1 by 0.05, group Learning, "Taste for
  outrage"; lab #77, 2026-11-30) is added to every archetype's intrinsic value of writing Outrage (3.2;
  `population::draw_intrinsic`), only when nonzero and moving no random draw. The whole society is drawn once
  (`init::build_world`), so founders and joiners carry it alike. Below 0 people write less Outrage, above 0 more; at
  the default nothing changes.
- Number of posts: `Poisson(post_rate)` on an active day, none while suspended.
- Reward of a post with style `s`, computed the day after it is written and again at the end of its life (use the
  final counts if that is simpler; record the choice in section 13):
  `r = intrinsic[s] + approval_sensitivity * S / 3 + money_weight * M - 1.0 * [removed or struck] -
  world.deterrence * severity - world.polish_cost * [polished]`, where
  `S = ln(1 + likes + 2 * positive replies + 3 * shares) + temperament * ln(1 + angry replies) +
  0.5 * ln(1 + followers gained)` and `M` is the post's payout divided by `world.living_income / 30`. Authors cannot
  tell bot engagement from human engagement, so bot likes reward them too. `severity` grades the sanction the
  post's strike drew: 0 without a strike or under no sanctions, 1 for a warning, 2 for a suspension, 4 for a ban
  (default `deterrence` 0.5). A banned author still learns from the post that drew the ban, so strict sanctions
  deter the style after re-entry instead of only incapacitating.
- Update: `style_value[s] += world.learning_rate * (r - style_value[s])` (default 0.1). Styles not written drift back
  toward intrinsic value by 1% a day.
- Polish: each human post is polished with probability
  `0.05 + 0.9 * sig((polish_value[polished] - polish_value[plain]) / T_p)`, so at least 5% of choices explore
  either way, at the polish temperature `T_p = 0.1 * world.choice_temperature`. Polish changes a reward by a few
  hundredths, against tenths between styles, so a choice as loose as the style choice could not tell polish that pays
  from polish that does not. The polished value starts `3 * T_p` below the plain one (3.3): about 10% of posts are
  polished on day 0, and authors take polish up only where it pays. At the end of a post's life the value of the
  option it took moves toward its advantage `r - style_value[s]` (the style's value before this post's update) at
  `0.15 * world.learning_rate`: what polish adds is small against the spread of rewards between posts (a standard
  deviation near 0.3), so authors judge it over many posts. Measuring against the style's value keeps the style mix
  out of the comparison, so the gap between the two values estimates what polish adds to a reward,
  `world.polish_cost` (default 0.03) included. Polish pays only when the ranking or the payouts read `Q_hat`, and
  under a quality ranking it pays less the more others polish, because reach is a contest for rank. At the defaults
  (8 seeds, 13.3) the polished share of human posts is 0.07 in the week before day 90 and 0.12 over the last 110
  days of a year under the Engagement ranking, and 0.28 over those days under Quality and bridging. Adaptive bots
  polish by rule, not by learning (3.5).
- Imitation: with daily probability `world.imitation_rate` (default 0.02) a user picks a random followed account with
  a higher `reward_ema` and moves its style values 20% of the way toward that account's.
- Intensity: when a hostile post (Outrage or Attack) is rewarded, a removal or demotion (by classifier or review)
  lowers its author's intensity by `world.intensity_rate * intensity`; an unsanctioned post raises it by
  `world.intensity_rate * S / (S + 3) * (1 - intensity)`, more the better it did (default `intensity_rate` 0.05).
  Authors so learn to sit just under the classifier threshold.
- Evasion: each automated removal or demotion of a post with `toxicity > 0.3` raises the author's evasion by
  `world.evasion_rate * (1 - evasion)` (default 0.15). Human removals teach nothing, because reviewers judge true
  toxicity. Every day each person's evasion is multiplied by `1 - world.evasion_decay` (default 0.01). Evasion costs
  appeal (4.2) and the classifier retrains against it (6.7).

Grounding: Brady et al. (2021) found that people who received more likes and retweets for moral outrage expressed
more outrage later. This learning rule is the model's version of that.

### 7.6 Following

- Liking a post by an account `v` does not follow makes `v` follow it with probability `0.05 * (1 + quality)`.
- A post with `toxicity * (1 - toxicity_tolerance) > 0.5` makes `v` unfollow its author with probability 0.2.

## 8. Society and economy

### 8.1 Polarisation drift

Every day each individual's `affective_polarisation` drifts toward its baseline by 0.2% of the gap.

Each impression also moves the viewer's polarisation (7.2): it rises by `world.polarisation_rate * (H + 0.5 * X)`
with in-group hostility `H` and out-group provocation `X` (7.1). An impression of a calm (not Outrage or Attack)
out-group post lowers it by `world.contact_rate * quality` if the viewer likes the post (contact), and raises it by
`world.polarisation_backfire * world.contact_rate` if the viewer's partisanship is above 0.7, liked or not
(backfire; default `polarisation_backfire` 0, which changes nothing). For a strong partisan who likes the post the
two terms net `contact_rate * (polarisation_backfire - quality)`, so contact still wins on a good post unless the
backfire is strong. Grounding: Bail et al. (2018) paid partisans to follow accounts of the other side
and found that Republicans grew more conservative.

### 8.2 Spillover to non-users

Every day each non-user `j` moves `affective_polarisation` and `informedness` toward the mean of its offline ties
who are users by `world.spillover_rate` (default 0.01) of the gap. Each misinformation share by one of `j`'s user ties
exposes `j` with probability `0.05 * credulity`, with the belief effect of 7.2.

### 8.3 Revenue and creator payouts

Revenue has two sources, ads and an ad-free tier offered alongside them under every design (lab #16). The price and
the uptake scale are calibrated to Snap's figures for 2025 (13.2) at the final defaults, with one session a day.

- Ads: `design.ads_share` in `[0, 1]` (default 1.0) is the ad load, the share of a full load of ads, shown to everyone
  who does not subscribe. Each impression that carries ads earns `ads_share * world.ad_rate` (default `ad_rate`
  0.001, the same whatever advertisers want) and costs its reader `ad_annoyance * ads_share` (7.2).
- The ad-free tier: a subscriber sees no ads, so their impressions earn no ad revenue and they feel no ad annoyance,
  and pays `world.subscription_price` per 30 days (default 2.03), whatever the ad load. With `ads_share` 0 the tier
  spares nothing, and only the platform's value draws people to it, as support.
- Revenue per day `= ads_share * ad_rate * impressions of non-subscribers + subscription_price / 30 * subscribers`.
- Uptake: every 30 days each user decides afresh, and subscribes with probability
  `min(1, s * sig((V - world.subscription_hurdle) / 0.1) * (p_ref / p)^e)`, where:

  - `V` is the platform's ad-free value plus the ads the tier escapes, counted as a motive of its own: the mean
    daily `E_ref` over the last 30 days, before the time cost and the interruption cost (7.3), without the ad
    annoyance the person felt (that is the feed's ad-free value), plus the annoyance the tier would spare at the
    current ad load and the person's mean items a day over those days, `ad_annoyance * ads_share * items / 30`. The
    ad-free value already contains the ads' absence, so measured from what a non-subscriber feels, the escape counts
    twice: once in the ad-free value and once as the motive. Taking the felt annoyance out makes a subscriber and a
    non-subscriber with the same feed value it alike. On day 0 there is no history, so `V` is taken to equal the
    hurdle (default 0.5, unchanged);
  - `s = world.subscription_uptake` (default 0.1475), the uptake scale, calibrated so that 5% of daily actives
    subscribe under the default design (R2, 13.2);
  - `p` is `subscription_price` and `p_ref` its default, 2.03, fixed in the code, so a world with another price
    moves uptake;
  - `e = world.subscription_elasticity` (default 1), the price elasticity of uptake: at 1, uptake halves when the
    price doubles. No measured price elasticity was found, so 1 is a judgement, explored from 0.5 to 2.

  The default price is 3.8 times the yearly revenue per reported daily active under the default design, converted
  to 30 days (R1, 13.2). People decide on their own value; the platform sees revenue and uptake, never `V`.
- Payout pool `= design.payout_share * revenue` (default 0). `design.payout_scheme`: PerView (by impressions),
  PerEngagement (by observable likes + replies + shares, bots and angry replies included), QualityWeighted
  (engagement times `Q_hat`), FanFunded (each user's share of the revenue that user brought, the ad revenue of the
  impressions that showed them ads or, for a subscriber, the tier's price over 30 days, goes to the authors whose
  posts gave them positive `R`, in proportion to that `R`; any author can be paid, whatever the archetype, and a bot
  too, 13.2).
- Eligibility (`design.payout_threshold_followers`, default 0): with a threshold, only accounts with at least that
  many followers are paid, a cliff in place of a linear share.
- A creator earns a living when `income_ema >= world.living_income` (default 1.0 per day, *calibrate* so that a
  creator fund of 0.3 pays a living to between 5% and 30% of Creators under the default design; 13.1).

## 9. Metrics

Every metric is labelled Observable (the platform can measure it) or Truth (only the god's-eye view has it). Metrics
are recorded per day; run summaries average the last `run.summary_window` share of days (default 0.3, at least 30
days).

A summary also records how much each metric moved inside its window, because a window can average a series that is
still rising or falling. The slope of a metric is the rise of the least-squares line through its daily values (days
without a value skipped) from the window's first day to its last, divided by the larger of the metric's absolute mean
over the window and a floor: 1 for counts, 0.01 for every other metric. The floor makes a metric near zero count by
its absolute change, so a toxic share of 0.001 that doubles is not called moving. With fewer than three values there
is no slope. A metric is moving when its slope, averaged over the seeds of a batch, exceeds 0.1 in absolute value (it
changed by more than 10% of its mean across the window) and also exceeds two standard errors of that average. Over
several seeds the standard error is the standard deviation of their slopes over the square root of their number; for
a single run it is the least-squares standard error of the line's slope, scaled like the slope. The second test keeps
noise from counting as a trend: a series whose daily values scatter widely can pass the size test in single runs
while its slopes across seeds average about zero. The single-run standard error treats the days as independent, so
it is optimistic for a series whose noise persists from day to day. Summary JSON files carry `slope` and `slope_se`
per metric and the list of `moving` metrics, and the runner's tables mark moving metrics with a trailing `~`.

### 9.1 Observable: the platform's view

- Reported daily actives and accounts (humans plus bots), new accounts, departures.
  Every active bot counts as a daily active on every day, a suspended one too, although a suspended bot neither posts
  nor boosts (3.5).
- Human impressions, time spent (sum of dwell), likes, replies and shares (bots and angry replies included), and their
  rate per reported daily active.
- Sessions per reported daily active (`sessions_per_active`): the day's human sessions (6.1), the first and the extra
  ones, plus one session for each active bot, suspended or not, over reported daily actives; exactly 1 when nobody
  has extra sessions.
  The share of sessions started by notifications (`notification_session_share`): notification-driven sessions over
  all of them, bots' included. The platform knows which session a notification started, and an app open that finds
  nothing new still counts.
- Candidates per feed (`candidates_per_feed`): the mean number of candidates gathered for each feed served today
  (6.2), before ranking cuts the feed to its length; at most `candidate_cap`.
- Reports (one per account and post) and see-less marks (those of brigading bots included), automated removals,
  human removals, notes.
- Revenue, payouts, and net revenue: revenue minus creator payouts, what the platform keeps. Revenue splits into ad
  revenue (`ad_revenue`) and the ad-free tier's (`subscription_revenue`); subscribers per reported daily active
  (`subscriber_share`) is the tier's uptake (8.3).
- 30-day retention: the share of users active 30 days ago who are active today.
- Survey satisfaction: once a week a 5% sample of current users is asked; each answers with probability
  `0.3 * (0.5 + wellbeing)` and reports `clamp01((1 - a - b) * wellbeing + a * pleasure + b * habit + 0.1 +
  N(0, 0.1))`, with `a = world.survey_impulsive_weight` (default 0.3), `b = world.survey_habit_weight` (default 0.1),
  `pleasure` the recent impulsive pleasure of 7.3 and `habit` the habit of 7.3. A share
  `design.survey_after_session` of the answers (default 0) is collected right after a session, where momentary
  pleasure weighs twice: `a` becomes `min(2a, 1 - b)`. The platform chooses that timing, so a search that maximises
  the survey can exploit it. Happier users answer more often, everybody answers a little high, pleasure and habit
  colour the answer, and the survey never reaches people who left.

### 9.2 Truth: the god's-eye view

- Engagement: human daily actives, human impressions, regretted share of time (items beyond `time_budget`).
- Harm: toxic impression share (toxicity above 0.5; read one to one as a classifier's share of uncivil content in the
  field, lab #40, 13.1), outrage impression share, misinformation impression share, harassment events per 1,000 users
  per day, false positives (removals and demotions of posts with toxicity below 0.5, bots' posts included), those on
  people's posts (`people_false_positives`, lab #81: posts whose author is not a bot) and the latter per 1,000 users
  (`wrongful_per_1000`, lab #75, measurement only: 1,000 times the day's false positives on people's posts over users,
  the harm index's fifth component before its scale, 9.3), the share of reported engagement that came from bots, and
  the share of reports and see-less marks that brigading bots filed (3.5). The day's count of impressions of posts with
  outrage above 0.5, bots' posts included (`outrage_impression_count`, lab #73), is the Outrage share's numerator, kept
  so that the share can be pooled over a window.
  The rates per user (harassment and wrongful sanctions per 1,000 users, 9.3, and meaningful interactions per user,
  below) divide by the users at the end of the day, after the day's churn and bans, so the people who left that day
  count in the numerator and not in the denominator; the difference is small.
- Participants: mean wellbeing of current users; mean wellbeing of everyone who ever used the platform (current and
  former users, which removes survivorship bias), each at their current wellbeing, so a former user counts with
  the wellbeing they have recovered since leaving (7.3) as a field survey of former users would find it; wellbeing
  by archetype; meaningful interactions per user (positive
  replies and likes between mutual follows on Personal posts); the share of Vulnerable individuals who left; time not
  worth it (`low_value_time`): dwell on impressions whose reflective value is below their time cost,
  `R < time_cost * D`, divided by all dwell (at `time_cost` 0, the share of time on items with negative `R`).
- Experiment: the deactivation effect (`deactivation_effect`), the mean wellbeing change of a deactivation experiment's
  break group minus that of its stayers, and the break group's change (`break_change`), the mean wellbeing change of
  everyone assigned to the break, both in standard deviations of the participants' wellbeing at the start (13.2).
  Compared between a run and its placebo, the break group's change gives the break's effect, fact 6's measure. Beside
  it, the break group's changes in affective polarisation (`break_polarisation`) and informedness
  (`break_informedness`), measured the same way in standard deviations of the participants' values at the start, and the
  same two changes unscaled, in the quantities' own units (`break_polarisation_raw`, `break_informedness_raw`). All six
  are taken at the end of the break's last day, which is the run's last day unless the break ends earlier
  (`ends_before_end`, 13.2); then the break group's mean daily time on the platform from the break's end to the run's
  end (`post_break_dwell`) is measured too, every member counted, with no time on a day without a session or after
  leaving. The notifications-off experiment's changes (`notifications_off_time`, `notifications_off_sessions`,
  `notifications_off_wellbeing`): the treated group's mean change in daily time on the platform and in sessions a day,
  from each participant's mean over the week before to their mean over the experiment's days, and in wellbeing, each in
  standard deviations of the participants' baseline (13.2); compared between a run and its placebo, they give fact 7's
  measures. The feed experiment's measures (13.2), over its days, for everyone assigned to the treated group, leavers
  counted with no use after leaving: mean daily time on the platform (`feed_experiment_dwell`) and mean daily engagement
  actions, likes, replies and shares given (`feed_experiment_engagement`); the toxic, misinformation and same-group
  shares of their impressions (`feed_experiment_toxic_share`, `feed_experiment_misinformation_share`,
  `feed_experiment_same_group_share`) and, since lab #73, their Outrage share (outrage above 0.5,
  `feed_experiment_outrage_share`), the mean toxicity of the posts they wrote (`feed_experiment_post_toxicity`) and
  the mean truth of the posts they shared (`feed_experiment_shared_truth`), each pooled over the whole group's items;
  and their mean changes in affective polarisation, informedness and wellbeing from the start of the first day to the
  end of the last (`feed_experiment_polarisation`, `feed_experiment_informedness`, `feed_experiment_wellbeing`), in
  standard deviations of all participants' values at the start, and the polarisation and informedness changes unscaled
  (`feed_experiment_polarisation_raw`, `feed_experiment_informedness_raw`). The model's spread of informedness across
  participants is small, so a change in its standard deviations comes out large; the unscaled changes sit beside the
  scaled ones. A hide-flagged experiment's dose, the share of the treated's impressions whose classifier score exceeds
  its threshold (`feed_experiment_flagged_share`), pooled likewise, is counted in a real run and in its placebo; it is
  read in the placebo, where the treated see those posts (in a real run they see none). The treated's reach by the
  author's partisanship (lab #33), per treated viewer and day, pooled over the group and the days: impressions of posts
  by the more partisan half of authors (`feed_experiment_partisan_half_impressions`), by the most partisan tenth
  (`feed_experiment_extreme_impressions`), by the middle fifth, 40% to 60% (`feed_experiment_middle_impressions`), and
  of all posts (`feed_experiment_impressions`), and the tenth's impressions over the middle fifth's
  (`feed_experiment_extreme_middle_ratio`); authors are ranked as for the reach diagnostics below. The same five without
  the impressions of posts removed or demoted by the end of their life, or by the run's end for posts still live
  (`..._kept`, lab #39): each post counts the treated group's impressions of it, and when it ends removed or demoted
  they are taken out. Where the treated's items came from (lab #51, measurement only), per treated viewer and day
  likewise: of the half's, the tenth's and the middle fifth's impressions, those a followed account's reshare brought
  (`feed_experiment_partisan_half_reshared`, `_extreme_reshared`, `_middle_reshared`) and the recommended ones
  (`..._recommended`), and the impressions of bot posts with the same split (`feed_experiment_bot_impressions`,
  `_bot_reshared`, `_bot_recommended`); the direct in-network items are the rest. The standard deviations the scaled
  changes divide by sit beside them (lab #39): of all participants' polarisation, informedness and wellbeing at a
  feed experiment's start
  (`feed_experiment_polarisation_sd`, `_informedness_sd`, `_wellbeing_sd`), of the break's participants
  (`break_wellbeing_sd`, `break_polarisation_sd`, `break_informedness_sd`) and of a notifications-off experiment's
  baseline (`notifications_off_time_sd`, `_sessions_sd`, `_wellbeing_sd`). One more scale belongs to a feed
  experiment's time (`feed_experiment_dwell_sd`, lab #62, measurement only): the sample standard deviation across
  the treated group, not across all participants as the others are, of each member's mean daily time on the platform
  over the 7 days before the experiment's first day (every day before it when there are fewer). A real run and its
  placebo share it, since they are one run until that day and assign the same people. The treated's change in daily
  time, real minus placebo, divided by it is the change in the unit the field reports, standard deviations: V1's
  second time row, reported and not required (13; validation.md). Compared between a run and its placebo the
  measures give the experiment's effects: relative changes for the per-day measures and shares, differences for the
  changes in standard deviations, ratios for the reach measures. All of these exist only on the last day of a run that
  sets their experiment up, so the app's metric pickers and the runner's default tables leave them out.
- Audit (lab #73, measurement only): a researcher's same-user audit after Milli et al., run only when the run setting
  `run.audit_chronological` asks for it (off by default and then absent from JSON; `--set` cannot reach it, a
  `--config` file can). Right after each opener's served feed is built, a shadow chronological feed is built for the
  same viewer by the chronological feed's own rules (6.2), on a scratch and a random stream of its own that is never
  drawn; it is never shown and changes no state. After the viewer's sessions its first items, as many as the viewer
  saw that day (fewer if the shadow feed is shorter), are counted: `audit_chronological_item_count` and, of them, the
  posts with outrage above 0.5, `audit_chronological_outrage_count`. Both have no value (NaN) when the audit is off.
  Pooled over a window, the served feed's Outrage share over the shadow feed's is fact 1's check in Milli et al.'s
  design (15). With the audit on every other metric is bit-identical to the run without it.
- Diagnostics: descriptive measures kept for checking the model against field findings, not goals or harms. They
  draw nothing and exist in every run, but have no value on a day without their subject, and the app's metric
  pickers and the runner's default tables leave them out.

  - Reach by partisanship, over the posts that end their life today: `partisan_half_reach`, the mean lifetime human
    impressions per post of authors in the more partisan half by the `partisanship` trait (3.2), and
    `extreme_reach_ratio`, that of the most partisan tenth of authors over that of the middle fifth (from 40% to
    60%). Authors are ranked over the whole population, once, so the halves hold the same people in every design;
    bots' posts have no partisanship and are left out. The same two over the posts never removed or demoted
    (`partisan_half_reach_kept`, `extreme_reach_ratio_kept`, lab #39): the first pair counts the early reach of a
    post later removed or demoted, the second leaves such posts out.
  - The out-group shares of the in-network stages, after Bakshy et al. (2015): of the in-network candidates gathered
    for the day's feeds (6.2, after the in-network cap, before ranking cuts the feed;
    `in_network_outgroup_candidates`), of in-network impressions (`in_network_outgroup_impressions`), and of the
    likes on in-network impressions (`in_network_outgroup_likes`). An out-group post is one whose author's group
    differs from the viewer's. Their ratios are metrics too: impressions over candidates
    (`outgroup_ranking_ratio`), what ranking and stopping do to the mix, and likes over impressions
    (`outgroup_like_ratio`), what people's choices do.
  - The share of a noted post's human shares made before its note (`noted_shares_before_note`), pooled over the
    noted posts that end their life today; a share counts as before the note when the impression it came from did not
    carry the note (6.8).
  - Human shares per impression of Outrage posts over those of the non-hostile styles, Informative, Entertaining and
    Personal (`outrage_share_ratio`), from the day's counts.
  - The mean truth of the posts people shared today (`shared_truth`), bots' shares left out.
  - The day's counts behind these ratios (lab #39), so that a ratio can be pooled over a window instead of averaged
    over days (the mean of daily ratios is biased upward when the denominator varies): in-network candidates,
    impressions and likes, all and of the out-group (`in_network_candidate_count`,
    `in_network_outgroup_candidate_count`, `in_network_impression_count`, `in_network_outgroup_impression_count`,
    `in_network_like_count`, `in_network_outgroup_like_count`), and human shares and impressions of Outrage posts and
    of the non-hostile styles (`outrage_style_share_count`, `outrage_style_impression_count`,
    `calm_style_share_count`, `calm_style_impression_count`). They are 0 on a day without them.
  - The misinformation impressions by source (lab #32): the day's impressions of false posts by the post's style
    (`misinformation_count_informative`, `misinformation_count_entertaining`, `misinformation_count_personal`,
    `misinformation_count_outrage`, `misinformation_count_clickbait`, `misinformation_count_attack`), which sum to the
    misinformation impressions, and those of bot posts (`misinformation_count_bots`).
  - The toxic impressions by source (lab #40), in the same way: by the post's style (`toxic_count_informative`,
    `toxic_count_entertaining`, `toxic_count_personal`, `toxic_count_outrage`, `toxic_count_clickbait`,
    `toxic_count_attack`), which sum to the toxic impressions, and those of bot posts (`toxic_count_bots`).
  - The false posts whose life ends today (`false_posts_ended`) and, of them, those noted (`noted_false_posts_ended`,
    lab #34, 6.8): pooled over a window, the share of false posts that get a note.
  - How exposure shapes posting (lab #38, 7.5). The causal part: the people who wrote at least one post today
    (`contagion_authors`) and, summed over them, the chance that a post's style is hostile after a fully hostile
    previous-day feed (`e = 1`, `contagion_chance_exposed`) and after a feed without a hostile item (`e = 0`,
    `contagion_chance_unexposed`), from each author's own style values that day, everything else equal, and the summed
    per-author ratio of the two (`contagion_ratio_sum`). The causal relative risk is the ratio of the two summed chances
    over a window, the risk ratio an experiment that assigned the feeds at random would measure on these authors. The
    observational part: human posts by authors whose previous-day feed held at least one Outrage or Attack post, and the
    hostile ones among them (`exposed_post_count`, `exposed_hostile_post_count`), and the same after a feed with items
    but none hostile (`unexposed_post_count`, `unexposed_hostile_post_count`); their ratio of hostile shares is the
    day-level risk ratio, confounded because the people who see hostility are the ones who write it. The sums have no
    value on a day without authors; the counts are 0.
  - The like probability by term (lab #36): over the day's human impressions, separately for viewers of the author's
    group and of the out-group, the mean of each term of `P_like`'s logit (7.1, with the code's constants): the bias
    (`like_bias_same`, `like_bias_out`), interest (`like_interest_*`), the impulsive appeal split into its arousal,
    in-group hostility and social-proof parts (`like_arousal_*`, `like_hostility_*`, `like_social_proof_*`), and the
    reflective value (`like_reflective_*`); the mean out-group multiplier `1 - outgroup_like_cut * outrage` over the
    out-group's impressions (`like_outgroup_multiplier`); and the mean `P_like` itself (`like_probability_same`,
    `like_probability_out`). The terms sum to the mean logit; a term's means are over impressions, not likes, and
    they are computed from the signals each impression already has.
  - The mean learned intensity (7.5) of the day's human Outrage and Attack posts, each counted with its author's
    intensity when it was written (`hostile_intensity`, lab #54); no value on a day without one.

- Non-users: mean affective polarisation and informedness of non-users, and the same for users.
- Public discourse: toxic and truthful shares among the day's top 5% most-viewed posts; positive cross-group likes per
  impression; society-wide affective polarisation.
- Creators' livelihoods: Creators earning a living, median income, Gini coefficient of Creator income, payout share
  by style.
- Content mix: share of human posts by style, by day, the share of human posts that were polished (4.2), and the
  number of posts bots wrote, counted apart.

### 9.3 Composite indices

Each index lies in `[0, 1]`; the formulas are deliberately simple so a player can trace them.

- `engagement_index = min(1, human impressions / (1.5 * N * base_session_items))`: 1 when everyone in the society sees
  one and a half typical sessions' worth of items a day. At the defaults the default design scores 0.163 and the
  `max-engagement` preset, one of the two most engaging designs found (14.1, 13.7), 0.283 (13.3; at lab #50's
  constants 0.182 and 0.295, the latter the preset of then; after lab #40: 0.174 and 0.287, the latter v0.3's design 61;
  hub #25: 0.152 and 0.259; hub #23: 0.153 and 0.258; v0.3: 0.183 and 0.382). In the checking habits world (11) a daily
  active reads about three times the items, and the index rises to 0.775 under the default design (row 36 of 13.3;
  lab #50: 0.841; after lab #40: 0.823; hub #25: 0.759; hub #23: 0.749); at hub #23's final defaults (not rerun) it
  saturated under the most engaging design, at 1 on every day of every seed's summary window, so the index cannot rank
  the most engaging designs there; lab #30 had set the benchmark to 6 typical sessions for that world, and hub #23
  returned it to 1.5 with the default of one session a day (13.1).
- `harm_index` = mean of `min(1, toxic share / 0.2)`, `min(1, harassment per 1,000 users / 20)`,
  `min(1, misinformation share / 0.3)`, `clamp01((society polarisation - day-0 value) / 0.2)` and
  `min(1, wrongful sanctions per 1,000 users / 20)`, where wrongful sanctions are the day's false positives on people's
  posts (6.7).
  Its scales (0.2, 20, 0.3, 0.2 and 20) are presentation choices, not measurements (lab #75, the owner's decision of
  2026-11-30): the index stays the app's 0-to-1 meter, and no new scales are set. A statement about the index (its
  value, its percentage cut, its ratio in a band check) is made as such; a claim that a design does less or more harm
  than another needs all five components to agree, and otherwise names those that move the other way (13.3). Until
  round 9 the fifth component counted sanctions of bot posts too (C4, lab #81, section 16); every harm number in this
  document is at the corrected index except in records marked as earlier.
- `discourse_quality` = mean of (1 - toxic share among top posts), truthful share among top posts,
  `min(1, positive cross-group likes per impression / 0.1)` and `1 - clamp01((society polarisation - day-0 value) /
  0.2)`.
- `benefit_index` = mean of the wellbeing of everyone who ever used the platform, society-wide informedness,
  `min(1, meaningful interactions per user / 2)`, the share of Creators earning a living, and `discourse_quality`.
- `harm_index_ex_polarisation` = the mean of the other four components of `harm_index`, without polarisation growth,
  and `benefit_index_ex_creators` = the mean of the other four components of `benefit_index`, without the share of
  Creators earning a living (both truth). Polarisation can only grow under hostile exposure and builds up slowly, and
  only designs that pay creators earn the creators term, so these two show how much of a difference between designs
  rests on either.

## 10. Design levers (the player's platform)

| Group | Lever | Default (Engagement ranking) |
| --- | --- | --- |
| Ranking | `w_like`, `w_reply`, `w_share`, `w_dwell` | 1.0, 1.5, 2.0, 0.5 |
| Ranking | `w_quality`, `w_bridging`, `w_see_less` | 0, 0, 0 |
| Ranking | `w_recency`, `w_in_network` | 0.3, 0.2 |
| Ranking | `chronological`, `recommended_share`, `diversity` | false, 0.4, 0 |
| Ranking | `predictor_quality` (at most 0.95, 6.3) | 0.85 |
| Ranking | `demote_penalty`, `noted_penalty` | 1.0, 0.5 |
| Visibility | `like_counts_visible` | true |
| Virality | `reshare_depth_cap`, `share_friction` | none, 0 |
| Moderation | `classifier_enabled`, `classifier_threshold`, `moderation_action` | true, 0.7, Remove |
| Moderation | `review_capacity` (per 1,000 users per day), `sanctions` | 1.0, Graduated |
| Moderation | `report_trust` (6.7) | 0 |
| Context | `community_notes` | false |
| Creator money | `payout_share`, `payout_scheme`, `payout_threshold_followers` | 0, PerEngagement, 0 |
| User controls | `block_effectiveness`, `time_limit_share`, `notification_intensity` | 0.8, 0, 0.6 |
| User controls | `alt_feed_share`, `alt_feed` | 0, Chronological |
| Identity | `account_cost` | 0.2 |
| Business | `ads_share`: the ad load of everyone who does not subscribe (8.3) | 1.0 |
| Measurement | `survey_after_session` | 0 |

Levers can change during a run (`Simulation::set_design`); a change applies from the next day.

Every design offers the ad-free tier of 8.3 alongside its ads; `ads_share` sets only the ad load of those who do not
take it. The tier's price is a world assumption (11), not a lever: the lab compares designs at one price.

## 11. World assumptions

These are not design choices. They are the model's beliefs about people, kept separate so a player can test whether
a conclusion survives a different world. The interruption cost of 7.2 stays at 0 by judgement, an explorable world
assumption (13.2). Since lab #16 the subscription price and the uptake scale are calibrated to Snap's figures (R1 and
R2, 13.2) and the price elasticity is a judgement.

Checking habits, a documented world setting. By default people open the app at most once a day (6.1). Lab #30 fitted
the extra sessions of 6.1 to field figures (13.2): `recheck_rate` 27.5 and `notification_pull` 3, with
`extra_session_share` 0.1 by judgement, give about 15 sessions per daily active, 11% of them started by notifications.
To turn the setting on:

```text
--set world.recheck_rate=27.5 --set world.notification_pull=3 --set world.extra_session_share=0.1
```

It is not the default because it triples a day's reading while every per-impression rate of the model was calibrated at
about 16 items a day: under the default design fact 2 fails, the Outrage share of impressions halves and the bot farms'
share of the signals falls by half or more (13.2 lists its effects at the final defaults). The owner's decision of
hub #23 (2026-11-26) keeps it as a world to explore, with its side effects, rather than the default.

| Assumption | Default | Range to explore | Plausible range |
| --- | --- | --- | --- |
| `outrage_appeal`, `arousal_appeal`, `social_proof` | 1.2, 1.0, 0.3 | 0-3, 0-2, 0-1 | 0.8-1.8, 0.6667-1.5, 0.15-0.45 |
| `harassment_harm` | 3.0 | 0-6 | 2-4.5 |
| `comparison_cost` | 0.1 | 0-0.5 | 0.06667-0.15 |
| `regret_cost` | 0.05 | 0-0.2 | 0.03333-0.075 |
| `time_cost` (7.2) | 0.07 | 0-0.4 | 0.04667-0.105 |
| `interruption_cost` (7.2) | 0 | 0-2 | held |
| `wrongful_sanction_cost` | 0.5 | 0-2 | 0.3333-0.75 |
| `learning_rate` | 0.1 | 0-0.5 | 0.06667-0.15 |
| `imitation_rate` | 0.02 | 0-0.1 | 0.01333-0.03 |
| `choice_temperature` | 0.25 | 0.05-1 | 0.1667-0.375 |
| `evasion_rate` | 0.15 | 0-0.5 | 0.1-0.225 |
| `evasion_decay` | 0.01 | 0-0.1 | 0.006667-0.015 |
| `evasion_cost` | 0.3 | 0-1 | 0.15-0.45 |
| `classifier_retraining` | 0.2 | 0-0.5 | 0.06667-0.15 |
| `intensity_rate` | 0.05 | 0-0.1 | 0.006667-0.015 |
| `deterrence` | 0.5 | 0-2 | 0.3333-0.75 |
| `habit_gain`, `stop_bias` | 0.08, -2.5 | 0-0.1125, -5-0 | 0.02-0.045, -3.75--1.667 |
| `churn_base` | 0.02 | 0-0.1 | 0.01333-0.03 |
| `leave_threshold` | 0.15 | -0.1-0.1 | -0.05-0.05 |
| `harassment_exit` | 0.05 | 0-0.2 | 0.03333-0.075 |
| `join_base` | 0.004 | 0-0.02 | 0.002667-0.006 |
| `reputation_sensitivity` | 2.0 | 0-5 | 1.333-3 |
| `homophily` | 0.7 | 0.5-1 | 0.55-0.85 |
| `account_cost_deterrence`, `bot_farm_floor` | 0.5, 0.2 | 0-1, 0-1 | 0.35-0.65, 0.05-0.35 |
| `bot_strategy` (3.5) | adaptive | shared-pool, own-side, adaptive | adaptive |
| `bot_brigading` (3.5) | 1 | 0-5 | 0.6667-1.5 |
| `polarisation_rate` | 0.004 | 0-0.00075 | 0.0001-0.000225 |
| `contact_rate` | 0.01 | 0-0.005 | 0.0006667-0.0015 |
| `spillover_rate` | 0.01 | 0-0.05 | 0.006667-0.015 |
| `polarisation_backfire` (8.1) | 0 | 0-1 | 0-0.15 |
| `exposure_contagion` (7.5) | 0.30 | 0-0.58 | 0.2-0.45 |
| `credulity_scale` | 1.0 | 0-2 | 0.6667-1.5 |
| `ad_rate`, `ad_annoyance` | 0.001, 0.02 | 0.0003333-0.003, 0.006667-0.06 | 0.0006667-0.0015, 0.01333-0.03 |
| `subscription_price` (8.3) | 2.03 | 1.086-4.342 | 1.353-3.045 |
| `subscription_uptake`, `subscription_elasticity` (8.3) | 0.1475, 1 | 0.02111-0.2533, 0.5-2 | 0.09833-0.2213, 0.6667-1.5 |
| `subscription_hurdle` (8.3) | 0.5 | 0.1667-1.5 | 0.3333-0.75 |
| `living_income` | 1.0 | 0.008333-0.075 | 0.01667-0.0375 |
| `base_session_items` | 20 | 5-60 | held |
| `recheck_rate`, `notification_pull`, `extra_session_share` (6.1) | 0, 0, 0.1 | 0-40, 0-20, 0-1 | held, held, held |
| `quality_signal_noise` | 0.15 | 0-0.5 | 0.1-0.225 |
| `polish_gain` | 0.3 | 0-1 | 0.2-0.45 |
| `polish_cost` | 0.03 | 0-1 | 0.02-0.045 |
| `reflective_quality_weight` | 0.8 | 0-2 | 0.5333-1.2 |
| `in_group_outrage_cost` | 0.8 | 0-1 | 0.65-0.95 |
| `clickbait_penalty` | 0.3 | 0-1 | 0.2-0.45 |
| `outgroup_like_cut` (7.1) | 0.8 | 0-1 | 0.65-0.95 |
| `style_quality_gap` | 1.0 | 0-1.5 | 0.6667-1.5 |
| `outrage_preference` (7.5) | 0 | unset | held |
| `outrage_toxicity` (4.1) | 0.28 | unset | held |
| `survey_impulsive_weight`, `survey_habit_weight` | 0.3, 0.1 | 0-0.5, 0-0.5 | 0.15-0.45, 0-0.25 |

Ranges revised 2026-11-26 (lab #31), by a rule fixed before the robustness runs (`incentive robustness --ranges
revised`, the default). The Default column gives the specification's text values, and the documented ranges were written
for them; where 13.1 records a calibrated change, the range is scaled by the same factor as the default, code over text.
Old values: `classifier_retraining` 0-1 (0.2 to 0.1, factor 0.5), `intensity_rate` 0-0.5 (0.05 to 0.01, factor 0.2),
`habit_gain` 0-0.3 (0.08 to 0.03, factor 0.375), `leave_threshold` -0.5-0.5 (0.15 to 0, factor 0, so the rule gave 0
alone; lab #35 replaced it, see below), `polarisation_rate` 0-0.02 (0.004 to 0.00015, factor 0.0375) and `contact_rate`
0-0.05 (0.01 to 0.001, factor 0.1). An assumption without a documented range gets default/3 to 3 x default at the code's
default, clamped to the catalogue: `ad_rate`, `ad_annoyance`, `subscription_hurdle` and `living_income` (0.025 since the
fixed point after lab #40, kept after lab #50, so 0.008333-0.075; at the 0.02 of the fixed point after labs #32, #38
and #34 it was 0.006667-0.06, and at hub #23's 0.015 0.005-0.045, with 0.005 the catalogue's floor) had none ("-"). The
subscription price and uptake ranges were written for their defaults at hub #23 (8.3), price 1.87 and uptake
scale 0.0585, as 1-4 and 0.01-0.12, and kept while the defaults stayed inside them. Lab #50's uptake scale, 0.1235, left
its range, so both are now scaled by the rule above, code default over hub #23's: price by 1.0856 to 1.086-4.342, uptake
by 2.111 to 0.02111-0.2533 (2026-11-29, before the next robustness run). Round 6's uptake scale, 0.1475 (lab #70), lies
inside that range, which is kept, as the first range was while the default stayed inside it. Two population settings
vary too, from default/2 to 2 x default in global sampling: the troll share (3.1), 0.015-0.06 around 0.03, and the bot
share (3.5), 0.025-0.1 around 0.05; the troll share is relative, normalised with the other archetypes' shares when the
population is drawn. `--ranges documented` samples the old values, clipped to the catalogue, with the catalogue range
where none was documented.

Ranges fixed by judgement 2026-11-27 (lab #35), before the next robustness run. `leave_threshold` explores -0.1 to 0.1,
two thirds each way of the text default's 0.15, since 0.15 lost two thirds of the users a year on the rescaled stay
utility (13.1); it stays at 0 in local sampling. `outgroup_like_cut`, a world assumption since lab #36 (7.1), explores
its catalogue range, 0 to 1. `base_session_items` is held at its default in every mode, as the checking habits are: it
sets the time scale at which every per-impression rate was calibrated. The Plausible column (`incentive robustness
--ranges plausible`) holds lab #35's plausible ranges, around the code's defaults (13.1's Code column where it differs
from the Default column): default/1.5 to 1.5 x default for a positive scale (a strength, cost, rate, chance per day or
per event, price or noise, and `stop_bias` by its magnitude); default +- 0.15, clamped to the catalogue, for a share or
weight on a scale of 0 to 1; -0.05 to 0.05 for `leave_threshold`; default/1.5 to 1.5 x default for the troll share
(0.02-0.045) and the bot share (0.03333-0.075). The shares and weights are `social_proof`, `evasion_cost`,
`account_cost_deterrence`, `homophily`, `polarisation_backfire`, `bot_farm_floor`, `in_group_outrage_cost`,
`outgroup_like_cut`, `survey_impulsive_weight` and `survey_habit_weight`; every other varied number is a positive scale,
the rates and chances included, since a shift of 0.15 would multiply a small calibrated rate many times. `bot_strategy`
keeps its default under the plausible ranges. "held" marks the assumptions kept at their defaults in every mode.

The Outrage level, two world assumptions added by lab #77 (2026-11-30): people's taste for writing Outrage,
`outrage_preference` (7.5), and Outrage's toxicity, `outrage_toxicity` (4.1). Both are neutral at their defaults (0,
and 0.28, the constant it replaces): at the defaults every facts check on seeds 1 to 16 and the report on seeds 1 to 8
reproduce round 7's exactly. Their range to explore is unset until a model round; the catalogue's ranges, -1 to 1 and 0
to 1, bound the app's sliders. The robustness runs keep both at their
defaults in every mode, as they keep the checking habits, `interruption_cost` and `base_session_items` (seven held
assumptions in all), because their ranges are unset until a model round. They are lab #78's diagnostic levers: there
the Outrage level was brought down to the field's at `outrage_preference` -0.3125 and `outrage_toxicity` 0.3237
(13.4, 16).

Exposure contagion, added by lab #38 (2026-11-27): the hostile share of what an author saw the day before raises the
appeal of the hostile styles in that day's style choice (7.5). Its default of 0.30 (0.29 from lab #50 until round 6,
0.28 before) is calibrated in sample to a causal relative risk of 1.6 (13.2). Since the fixed point that followed its
calibration (lab #38's decision, 2026-11-27) it varies in every robustness mode: its Range to explore is a judgement
range from off to twice the default of lab #50 (0.29), 0 to 0.58, kept in round 6 since 0.30 lies inside it (the
revised rule would have given default/3 to 3 x default, which never switches it off), its plausible range is the
positive-scale rule's, 0.2 to 0.45, and local sampling jitters it like any other nonzero default.

Bot settings (`population`), which no robustness run varies: `bot_boosts` (8), `bot_posts_per_day` (1),
`bot_clickbait_share` (0.5, the share of bot posts that are Clickbait, the rest Outrage) and `bot_truth_shift` (0,
range -1 to 1: added to the truth of every bot post, 3.5). The misinformation surge scenario sets the last two to 0.9
and -0.25 (14.2).

Run settings (`run`): `seed`, `days` (default 365), `population_size` (default 2,000, in the browser too since lab #65),
`initial_user_share` (0.6), `post_lifetime_days` (3), `candidate_cap` (80), `offline_ties` (8), `initial_follows`
(30), `summary_window` (0.3), `tracked_agents` (default 10, two per archetype, for the inspector), `deactivation`
(default none; when set, `days` 35, `share` 0.1, `placebo` false and `ends_before_end` 0 unless given: a deactivation
experiment, 13.2), `notifications_off` (default none; when set, `days` 7, `share` 1 and `placebo` false unless given,
and the run needs the 7 baseline days before it: a notifications-off experiment, 13.2), `feed_experiment` (default
none; when set, `kind` `no_reshares`, `days` 90, `share` 0.2 and `placebo` false unless given; `kind` may also be
`{"hide_flagged": {"threshold": t}}` with `t` in 0-1, `{"fewer_same_group": {"penalty": p}}` with `p` in 0-10, or
`chronological`: a feed experiment, 13.2). At most one of the three experiments may be set. `audit_chronological`
(default false, then left out of JSON) turns on the same-user audit of 9.2 (lab #73).

## 12. Determinism

- A run is a pure function of its configuration: the same configuration gives a bit-identical history on the same
  platform and build. Native and browser builds may differ in the last bits of transcendental functions (`ln`, `exp`,
  `tanh`, and the samplers built on them), so their histories can drift apart over a long run; compare them by
  distribution, not bit for bit.
- The calibration record (13) is reproduced by the runner built on its own, `cargo build --release -p
  incentive-cli`, as the README builds it. A workspace-wide `cargo build --release` unifies the features of shared
  dependencies with the app's: `num-traits` then gains `std` beside `libm`, so the samplers of `rand_distr` call the
  platform's `ln` and `exp` in place of libm's, the last bits of some values change from the first days, and runs
  drift apart (checked 2026-11-27: the integrity preset's 8-seed engagement index 0.1507 against 0.1513).
- Randomness comes from counter-based streams: each draw site seeds a `rand_pcg` generator from
  `(seed, day, entity, stream)` mixed with SplitMix64, where `stream` names the purpose (population, archetype race,
  posting, post draws, feed, engagement, moderation, economy, social, spillover, survey, bots, bot boosts,
  brigade, experiment, sessions). Two runs that differ in one lever therefore share every draw the lever does not touch,
  which sharpens side-by-side comparisons (common random numbers).
- Per-post draws are keyed on the post's author and the author's own post ordinal (`posts_written` before the post),
  never on the global post id: the post's style, polish, topic, content noise and Attack target (stream post draws,
  day 0), the classifier and harassment-delivery draws (their streams, on the day they happen), and the community-note
  decision (its stream, day 0, when the post is written). The daily number of posts keeps its own per-person draw. A
  lever that changes how many posts someone writes therefore reshuffles no one else's draws. The archetype race (3.1)
  has its own stream, apart from the trait draws.
- Bot boosts draw from the bot-boost stream keyed on the bot account. Brigading draws from its own stream keyed on
  the bot account and the kind of action (report or see-less mark), so switching reports or marks off, or
  brigading altogether, leaves the boosts and the other kind's draws unchanged. The adaptive tactic split and bot
  polish are rules, not draws: polish adds no draw to a post's stream.
- The deactivation experiment (13.2) assigns its participants on its own stream, keyed on the person and the
  experiment's first day, and draws only on that day. People on the break skip their opening and churn draws, which
  are keyed on them alone, and Attacks aimed at them skip their delivery draw, which is keyed on the Attack post, so
  no other draw shifts. A run without the experiment makes exactly the draws it made before the
  experiment existed, and a run with it shares every draw with that run up to the experiment's first day. A placebo
  run makes the same assignment draws but keeps nobody off, so it matches the run without the experiment in every
  metric but the experiment's own. The notifications-off experiment (fact 7) works the same way: it draws only on its
  first day, on the same stream, its last day draws nothing, and its placebo matches a run without it. A break that
  ends before the run draws nothing when it ends: its group's openings and churn draw as anyone's from then on,
  each keyed on the person as before. The feed experiment (13.2) also draws only on its first day, on the same
  stream. Its filters and penalty only change which candidates a treated viewer's feed gathers and how it orders
  them, so only the treated viewers' own feed and engagement draws move, which are keyed on them. A filter that
  hides flagged posts needs every post's classifier score; with the classifier switched off it computes the score
  on the classifier's own draw, keyed on the post, which nothing else uses then. Counting its dose (9.2) reads the
  kept scores and draws nothing. The chronological kind (lab #33) gives a treated viewer the chronological feed: it
  gathers no recommendation and scores nothing, so that viewer's feed stream makes fewer draws (no recommendation
  draws, no prediction noise), and that stream is keyed on the viewer and the day; everyone else's draws stay. Its
  placebo keeps the treated on the ranked feed with the same assignment draws. Counting the reach measures, each
  post's impressions by the treated group and the like probability's terms (9.2) reads what the impressions already
  have and draws nothing, in every run. Its placebo therefore matches a run without it in every metric but its own.
- The extra sessions of 6.1 are drawn on their own stream, keyed on the person and the day, right after the person
  decides to open the app; with both rates at 0 nothing is drawn, so such a run makes exactly the draws it made
  before extra sessions existed. The day's feed is built once and its draws do not depend on its length, and the
  extra sessions draw after the first session on its engagement stream, so with the rates above 0 a person's first
  session makes the same draws as without extra sessions; what the extra sessions do (likes, shares, follows) still
  reaches the feeds built after them.
- Community notes (6.8) draw on two streams of their own, and only with community notes on: whether a false post gets a
  note and its delay on the note-timing stream, keyed on the post's author and ordinal, once when the post is written
  (one uniform, and one normal for a post that gets a note); and each opener's time of day on the session-clock stream,
  keyed on the person and the day, before the day's feed is built. The end of a day draws nothing, and the daily note
  stream of the earlier rule is retired. A run without community notes therefore makes exactly the draws it made before
  lab #34. With notes, the feed, engagement and belief draws keep their streams and their order; the notes change only
  the probabilities and scores they are drawn against.
- `population.bot_truth_shift` (3.5) is a rule, not a draw: it moves a bot post's truth after the post's draws, and at
  its default of 0 the post is untouched, so such a run makes exactly the draws and values it made before the setting
  existed.
- The exposure term of 7.5 changes the style probabilities, not the draws: a post's style takes one uniform from the
  post's stream whatever the mix, so at `exposure_contagion` 0 a run is exactly what it was before lab #38, and above 0
  only the styles that a shifted probability flips change, with what follows from them.
- No iteration over hash maps influences results. Phases visit individuals in ascending index.
- Ties are broken by rule, never by a draw. Post ids follow the order of writing: each day people write in ascending
  index and then the bots in the order of their slots, so a day's bot posts hold the day's highest ids. Every
  "newest first" (the chronological feed and the cut of in-network candidates, 6.2) breaks a tie within a day by
  the post's fixed place within its day, `day_slot(post) = splitmix64(post id)`, a bijection of the id, so no two
  posts share a place, and then by the higher post id (lab #69). The place is a function of the id and draws from no
  stream, so the order is deterministic and the same for every viewer, and within a day it no longer follows the
  order of writing. Until round 6 the tie went to the higher id alone, which put the day's bot posts first
  (section 16).

## 13. Calibration record

This section records the values the code uses where they differ from the text above, the choices the text leaves open,
the measured behaviour of the presets (section 14) at `N = 2,000` with 8 seeds (mean and spread), the facts, the
scenarios and the run time. Sections 13.3 to 13.5 are regenerated by `incentive report --seeds 1..8` (default size:
`N = 2,000`, 365 days, 8 paired seeds; round 6's output is the lab's gitignored `exports/report-r10/report.md`); every
number quoted from them names its comparison there. Their harm rows (the harm index, the harm index without polarisation
and wrongful sanctions per 1,000 users) come from round 9's regeneration after C4 (the lab's gitignored
`exports/report-r13/report.md`, lab #82), whose wrongful sanctions count people's posts only (9.3); every other row is
round 6's, unchanged. How well the model reproduces field findings never used in tuning, and how stable and sensitive
its results are under noise on the world assumptions, is assessed in [validation.md](validation.md) (lab #31).

Targets for calibration:

- No degenerate dynamics under the default design: after 365 days between 40% and 90% of individuals are users; the
  Outrage share of posts rises over the year but stays below 50%; the toxic impression share lies between 3% and 20%.
- The trade-off exists in both directions: some designs cut the harm index markedly at a moderate engagement cost, and
  over a full year the engagement ranking's lead in engagement shrinks or reverses as harassment, churn and
  reputation catch up with it, under at least some plausible world assumptions.
- The stylized facts of section 15 hold.

At the constants of round 6 (13.2's last block, lab #70: Outrage toxicity 0.28, `exposure_contagion` 0.30, `time_cost`
0.07, price 2.03, uptake scale 0.1475, `living_income` 0.025, one session a day, the order within a day of lab #69,
6.2), every target above holds on the mean. Over the summary window 0.477 of society are users under the default design,
and on day 365 0.439 (0.400 to 0.478; the lowest seed 0.385, below 0.40); the higher value of time drives more people
off (at lab #50's constants 0.548 and 0.520). The Outrage share of posts rises by 0.144 (0.127 to 0.161) to 0.451 in the
summary window, below one half, and the toxic impression share under the default design is 0.128 (0.037), inside 3% to
20%; the trade-off runs both ways. No required check of section 15 fails: of the fifteen (lab #73 added two), eleven
pass on 8 seeds and four are undecided, fact 2's rise at its upper bound, fact 3's misinformation ratio at its lower
bound, fact 6, which passes on 16 seeds, and fact 1's size in Guess et al.'s design, read on 8 seeds after its
registered 16-seed pass (13.4). Fact 1's size passes in the field's two designs on 16 seeds; its ratio between two
whole worlds, a known limit from lab #68, is a reported row since lab #73. Fact 3's polarisation check in the field's
design is a known limit since lab #68 (15, 16). The in-sample target of labs #40, #50 and #70, the toxic share under the
integrity preset at 3.2% (2.2% to 4.2%), is 0.0394 (0.031 to 0.048) on 16 seeds at round 6's constants, inside the band
on the mean (13.2). The fixed point of round 6 converged in four rounds without a cycle-break rule (13.2). Two targets
hub #23 named for the default design are missed by the owner's decision: visits a day (T3) and the share a notification
starts (T1) hold only in the checking habits world (11), which failed fact 2 (13.2).

Labs #32, #38 and #34 (2026-11-27) changed the model: the truth of Outrage and Clickbait (13.1), the exposure contagion
(7.5) and the timing of community notes (6.8), each calibrated on its own in-sample target (13.2). The fixed point that
followed them refitted the constants with rules and rechecked the targets and the facts. Hub #25 regenerated 13.3, 13.5
and 13.6 at those constants, reran the checking habits world (13.2) and redesigned the misinformation surge scenario,
whose premise lab #32 had removed (13.5, 14.2), and regenerated the atlas of 13.7 and the Max column of 13.3;
`max-engagement` stayed v0.3's front design 61 (14.1), as it did until hub #28. Lab #40 (2026-11-27) then lowered
Outrage's toxicity to bring the toxic share to its field prevalence (4.1, 13.1), and the fixed point that followed it
refitted the contagion, V1's and V3's doses and the constants with rules (13.2's second block before the last).
Lab #50 (2026-11-28) repeated that step once, lowering Outrage's toxicity to 0.28, and refitted the contagion, the
constants and the doses again (13.2's block before the last). Hub #28 then
regenerated 13.3, 13.5, 13.6, 13.7, 14.1 and the index values of 9.3 from the report and the atlas at its constants; by
the rule of 13.7 the new atlas's front design 64 became `max-engagement` (14.1), within seed noise of v0.3's design 61,
so the Max column of 13.3 then held another design. Round 6 regenerated all of these again (below).

Round 5 (2026-11-29; hub #30, lab milestone 6, labs #57 to #64) changed no dynamics: no constant, band, count or
default moved, so there was no refit, no new atlas and no regenerated report, and 13.2's last block was then still
lab #50's. The round followed an adversarial review of the lab's claims and a second review of the code against
this document, both of 2026-11-29 (the lab's gitignored `exports/review-2026-11-29/`), and it restates what the
record supports. Its record:

- Added to the code, measurement and tooling only: `incentive robustness --set path=value`, a condition applied in
  every world after the world's sampled values and before each variant's own change (the README); a ninth headline
  claim, H9, whose design sits in the core outside the preset list (13.3, 13.7); a second row of V1's time check in
  the field's unit, with the metric `feed_experiment_dwell_sd` (9.2); and the flag `reported_only` beside
  `known_limit`, for a check that is judged and shown but counts neither among the required checks nor among the
  known limits. The out-of-sample battery so prints 23 checks: 21 required, 1 known limit and 1 reported.
- Nothing else moved. The round's binary gives the same 54 output files at reduced size as round 4's, and the
  default world at full size on seeds 1 to 16 (`exports/robustness/r9-c0-baseline`) reproduces world 0 of
  `exports/robustness/r8-local` in all 49 rows that existed, text for text.
- The new rows at the defaults, seeds 1 to 16. H9's four checks pass (13.3). V1's time passes in the registered
  unit, a relative change of -0.066 against a band of -0.10 to 0.05, and fails in the field's unit: -0.130 standard
  deviations (-0.152 to -0.109) against the field's -0.050 to +0.004. That row was declared after a review had
  estimated its value, so it is reported and not required.
- What was measured: the default world under nine fixed conditions and a diagnostic build (13.3; section 4.5 of
  validation.md), the order of posts within a day (6.2, 16; section 4.6 of validation.md), the designs level at the
  top of the front on seeds that chose nothing (13.7), fact 2 without the contagion, the sources of fact 1's band
  and of fact 3's bound (15), and the headline claims on 540 worlds that no earlier run had drawn, H9's test (13.3;
  section 6.7 of validation.md).
- The code review's findings: where this document said something the code does not do, the text is corrected, in
  sections 3.4, 6.1, 6.2, 7.5, 8.3, 9.1, 9.2 and 16; what the code does that a specification would not choose is
  recorded as a limit (16), and nothing was fixed.

Round 6 (2026-11-29 to 11-30; hub #31, lab milestone 7, labs #65 to #72) is a model round: it carries out the owner's
decisions made with the commit of round 5, fixes the order of posts within a day and refits, regenerates the atlas
and reads every battery again. The rules were fixed on the lab issues before the runs. Its record:

- The owner's decisions (2026-11-29). The browser build starts with 2,000 people, at speed Max, playing as soon as
  the page has loaded (lab #65; the native app keeps its paused start). Front design 34 of hub #28's atlas, H9's
  design, became the named preset `coexistence`, "Coexistence design found" (lab #66; 14.1). H8 left the headline claims
  (lab #67): the battery is H1 to H7 and H9, 16 required checks, and the ids stay; the see-less finding stays in
  13.3. Facts 1 and 3 were re-derived from the field (lab #68; 15): fact 1's check became a required direction and
  a known limit on its size against the field's ratios; fact 3's polarisation check became the field's design and
  unit with the band -0.03 to +0.03, and its day-90 comparison of whole platforms is reported only. After the refits
  the owner made the new polarisation check a known limit (declared post hoc on lab #68; 13.4).
- The order within a day (lab #69; 6.2, 12, 16). Every post has a fixed pseudo-random place within its day, the
  same for every viewer, in the chronological feed and in the cut of in-network candidates; it is round 5's
  diagnostic build exactly, now the model (byte for byte equal on reduced runs).
- The refits (lab #70; 13.1, 13.2's last block): `exposure_contagion` 0.29 to 0.30, `time_cost` 0.03 to 0.07,
  `subscription_uptake` 0.1235 to 0.1475; the price, `living_income`, the opening factor and Outrage's and Attack's
  toxicity unchanged; V1's dose 0.27 to 0.24, V3's 0.56 unchanged; lab #44's check of `polarisation_rate`; the
  integrity preset's toxic share on 16 seeds.
- The new atlas and the presets (lab #71; 13.7, 14.1). The searches ran again at the new constants; by hub #23's rule
  the new atlas's front design 64 became `max-engagement`, and the sets of designs level at the top were fixed by
  lab #60's rule and measured on seeds 33 to 48. The presets are nine.
- The chain (lab #72): the report (13.3 to 13.5), the conditions table (13.3), the robustness worlds (13.3, 13.4)
  and V1 to V10 (validation.md), all at the final constants. With the order fixed the see-less penalty lowers the
  harm index (13.3). After the chain H9's check labels were renamed from "design 34 / ..." to "coexistence design /
  ...", text only, since the new atlas numbers its front anew.

### 13.1 Values that differ from the text

The structure of every formula is as written; these constants changed. The v0.1 rows were measured with the
command-line runner on seeded runs at `N = 2,000`; the v0.2 rows (marked) with `incentive run`, `compare` and `facts`
on 8 seeds at full size. The harm numbers in 13.1 and 13.2, records of the refits up to round 6, were measured before
C4 (bot posts counted among wrongful sanctions) and were not re-measured.

| Where | Constant | Text | Code | Why |
| --- | --- | --- | --- | --- |
| 7.1 `P_like` | bias | -3.0 | -3.5 | Like rates per impression were near 50% |
| 7.1 `P_like` | impulse weight | 2.5 | 1.2 | In-group outrage took every feed slot: 90% outrage impressions |
| 7.1 `P_like` | reflection weight | 2.5 | 1.5 | Ranking by likes optimised reflective value: fact 1 failed |
| 7.1 `P_share` | bias | -4.5 | -5.5 | Share rates near 20% per impression: reshares filled every feed |
| 7.1 `P_share` | impulse weight | 2.5 | 1.5 | Same reason |
| 7.1 `R` | in-group outrage factor | 0.4 | 0.8 | In-group outrage cost less than clickbait: fact 1 failed early |
| 7.2 belief | misinformation loss | 0.05 | 0.008 | Informedness ran to its bounds within weeks |
| 7.2 belief | Informative gain | 0.01 | 0.0004 | Same reason |
| 7.3 | `tanh(E_imp / s)` scale | 5 | 20 | Every engaged user saturated: habit 0.97 for all |
| 7.3 | `tanh(E_ref / s)` scale | 5 | 10 | Same reason for wellbeing and stay utility |
| 7.3 | wellbeing gain | 0.05 | 0.01 | Wellbeing went to 0 or 1 by the sign of the day's value alone |
| 7.5 | `M` divisor | `living_income / 30` | `living_income` | Money swamped every other reward about 30 times |
| 9.3 | meaningful benchmark | 2 | 0.2 | The best designs reach 0.06 a day: the component sat at 0 |
| 11 | `habit_gain` | 0.08 | 0.03 | Habit equilibrium above 1 under the new scale |
| 11 | `leave_threshold` | 0.15 | 0.0 | Matches the rescaled stay utility; 0.15 lost 2/3 of users a year |
| 11 | `polarisation_rate` | 0.004 | 0.00015 | Per impression, 0.004 drove polarisation to 0.95 in months |
| 11 | `contact_rate` | 0.01 | 0.001 | Same scaling as `polarisation_rate` |
| 11 | `living_income` (lab #40, 11-27) | 1.0 | 0.025 | A 0.3 engagement fund pays 21% of Creators a living (required) |
| 3.5 | bot posts per day | 3 | 1 | Bots wrote 28% of posts and doubled the Outrage share at day 0 |
| 3.5 | `bot_boosts` (v0.2) | 20 | 8 | See below: bots supplied a third of engagement and taught Clickbait |
| 7.5, 11 | `intensity_rate` (v0.2) | 0.05 | 0.01 | See below: intensity ran into the classifier within weeks |
| 6.7, 11 | `classifier_retraining` (v0.2) | 0.2 | 0.1 | See below: a month to catch up instead of two weeks |
| 6.1 | session length's notification factor (lab #30) | 0.5 | 0 | See below: no field figure supports it |
| 6.1 | opening chance's notification factor (hub #23) | 0.3 | 0.15 | See below: fact 7's sessions check failed |
| 8.3, 11 | `subscription_price` (lab #50, 11-28) | 5.0 | 2.03 | R1: 3.8 times yearly revenue per daily active (13.2) |
| 8.3, 11 | uptake's largest chance (lab #70, 11-29) | 0.5 | 0.1475 | R2: 5% of daily actives subscribe (13.2) |
| 4.1 | Outrage truth (lab #32) | 0.60 | 0.66 | See below: misinformation was 13% of impressions under integrity |
| 4.1 | Clickbait truth (lab #32) | 0.35 | 0.60 | Same reason |
| 4.1 | Outrage toxicity (labs #40, #50) | 0.35 | 0.28 | See below: toxic posts were 10.5% of impressions, integrity |

The three v0.2 changes restore fact 2, which failed at the builders' starting values: the Outrage share of posts fell
from the first fifth of the year to the last (-0.018 ± 0.011, 8 seeds), while without bots it rose by 0.035.

- `bot_boosts` 8. At 20, bot accounts (5% of accounts) supplied 36% of the reported engagement under the
  Engagement ranking and 62% under the chronological feed, and their likes and shares of human Clickbait taught it so
  well that the Clickbait share of human posts rose from 0.05 to 0.18 over the year, crowding out every other learned
  style. At 8 a bot likes and shares 8 posts a day, several times an active person's engagement, and bots supply 17%
  of reported engagement under the Engagement ranking (39% under the chronological feed, where people engage less);
  Clickbait still rises, to 0.09. Judgement: Varol et al. (2017) estimated that 9% to 15% of active Twitter accounts
  were bots, so 5% of accounts with a disproportionate share of engagement is a moderate farm. At 20 fact 2 fails
  (15).
- `intensity_rate` 0.01. At 0.05 authors pushed the intensity of hostile posts up after a few rewarded posts until
  the classifier removed them, then abandoned the style after the removals: the Outrage share peaked by day 80 and
  fell. At 0.01 about twenty well-rewarded hostile posts move intensity a tenth of the way, a slow, within-style
  adjustment. Judgement.
- `classifier_retraining` 0.1. At 0.2 the counter-evasion caught up with the mean evasion of missed posts within about
  two weeks of misses at the default review capacity; at 0.1 within about a month, close to the cadence at which
  platforms retrain moderation classifiers. Judgement.

The lab #30 and hub #23 changes to notification intensity's terms are written into the text as well (6.1); the Text
column gives the v0.3 value. Fact 7, the notifications-off week (section 15), set both:

- Session length's notification factor 0, from `1 + 0.5 * notification_intensity * impulsivity`. No field figure
  supports a longer session when notifications are on. In the checking habits world (11), lab #30 removed it first,
  in an order set before that builder tuned (the session length's term first, then the opening chance's; the step of
  0.05 was its own choice), when fact 7's time and sessions checks failed there with v0.3's terms (time -0.543,
  sessions -0.428; 13.2's history). Its removal stays in the default world, where restoring it was not tested.
- Opening chance's notification factor `1 + 0.15 * notification_intensity`, from 0.3. Lab #30 shrank it in steps of
  0.05 to 0.2 until fact 7 held in the checking habits world (13.2's history). In the default world, with one session a
  day, fact 7's sessions check failed again at 0.2 (-0.415, -0.428 to -0.401, at `time_cost` 0.08 in the first round
  of the fixed point), so by the same rule the factor shrank to 0.15, where the check holds (-0.330, -0.344 to -0.316;
  -0.326 at the final defaults). The habit gain's notification term (7.3, 0.5) was not needed and stays.

The engagement benchmark of 9.3 is the text's 1.5 again. Lab #30 had set it to 6 typical sessions, because in the
checking world the most engaging design reached the cap on every seed at 1.5; with one session a day by default the
default design scores 0.152 and the most engaging design 0.259 at 1.5 (hub #23: 0.153 and 0.258; v0.3: 0.183 and
0.382), and the checking world's values are in 9.3.

History of hub #23 (2026-11-26). Lab #30 turned the checking habits on by default, which took a daily active from
about 16 items a day to about 47. Three quantities sized for one session a day were then re-sized to v0.3's shares by
rules fixed before tuning: `candidate_cap` from 80 to 240, `bot_boosts` from 8 to 22 and the bots' brigade count from
3 to 10 a day, with `time_cost` refitted to 0.19 and `living_income` to 0.045. Fact 2 then held on the seed means, but
fact 3's polarisation check, the user share and the toxic share failed (13.2's history). The owner's decision turned
the checking habits off by default and reverted the re-size; the rows above are v0.3's again, and the three rounds of
that re-size are summarised in 13.2.

The lab #16 changes came with the ad-free tier of 8.3, which replaced the v0.3 business model (subscribers paid
`(1 - ads_share) * subscription_price / 30` a day, uptake was `0.5 * sig((mean E_ref - hurdle) / 0.1)` whatever the
price, and every impression earned ads). The price and the largest chance, now `world.subscription_uptake`, are
written into the text (8.3, 11); the Text column gives the v0.3 value. They were refitted for the default of one
session a day (13.2's final block, full size, 8 seeds), again in the fixed point after labs #32, #38 and #34, after
the exposure contagion (lab #38) had lowered uptake from 0.0515 to 0.0417 at the old scale, and again in the fixed point
after lab #40 (13.2's second block before the last), after the milder Outrage posts had lowered it from 0.0501 to
0.0323, again after lab #50 (13.2's block before the last), from 0.0499 to 0.0424, and again in round 6 (lab #70,
13.2's last block), where the order fix and the higher value of time moved it and the fixed point took four rounds:

- `subscription_price` 2.03 and `subscription_uptake` 0.1475, refitted by R1 and R2 at round 6's `time_cost` of 0.07
  (13.2's last block: R2 0.05003 at 0.1475, R1 2.032 at 2.03; 2.03 and 0.1235 after lab #50, 1.99 and 0.097 after
  lab #40, 1.91 and 0.0695 after labs #32, #38 and #34, 1.87 and 0.0585 at hub #23's final defaults). In the
  checking world lab #16 had fitted 5.95 and 0.0455: three times the items earn about three times the ad revenue.
- `living_income` 0.025 since the fixed point after lab #40, kept after lab #50 and in round 6: at round 6's constants
  the control's grid gives 0.288 at 0.02, **0.229** at 0.025 and 0.168 at 0.03 (the fixed point's third round),
  and 0.025 lies closest to 0.21 (by 0.019; 0.228 and 0.226 in its first two rounds; 13.2's last block); at lab #50's
  constants the control's grid gave 0.277 at 0.02, **0.209** at 0.025 and 0.170 at 0.03, and 0.025 lay closest to 0.21
  (by 0.001); after lab #40 it gave 0.343 at 0.015, 0.262 at 0.02, **0.195** at 0.025 and 0.139 at 0.03 (by 0.015,
  against 0.052 at 0.02; 13.2's block before the last). Before it, 0.02 after labs #32, #38 and #34, where the grid
  gave 0.416 at 0.01, 0.252 at 0.015 and **0.176** at 0.02, and 0.015 before that (v0.3: 0.025). The v0.1 calibration
  ("a 0.3 engagement fund pays 21% of Creators a living", the engagement-paid creators preset, 14.1) was made on the ad
  scale, and the tier's revenue now joins the fund. On the grid of the control (0.005), at hub #23's final defaults, the
  share was 0.391 at 0.01, **0.246** at 0.015 and 0.153 at 0.02; 0.015 lay closest to 0.21 (by 0.036, against 0.057
  at 0.02, about four standard errors of the 8-seed mean, 0.009). The share falls steeply across one step of the grid, a
  grid chosen at the landing; a finer value such as 0.017 would have come closer but lies off it. In the first round of
  hub #23's fixed point (`time_cost` 0.08) the same grid gave 0.385, 0.236, 0.146, 0.101 at 0.025, 0.076 at 0.03
  and 0.052 at 0.035. Nothing in the default design or the facts' designs reads `living_income`. In the checking world
  the round had fitted 0.08, and 0.045 after the re-size.

The lab #32 change (2026-11-27) brings misinformation to its field prevalence. Target and rule were fixed on the
issue before any tuning: misinformation impressions under the integrity preset, the realistic ranked feed, at 2.5% of
all impressions, band 1.5% to 3.5% (Guess et al. 2023: content from untrustworthy sources made 2.6% of Facebook feeds
and 1.3% of Instagram's; about 3.4% without the post-election measures, Bagchi et al. 2024), reached by the smallest
change to the content's falsity, with the belief constants kept. The Text column gives the earlier values, which 4.1
now replaces. All figures are full-size runs with 8 seeds, summary-window means (pooled for the shares by source),
with the standard deviation across seeds.

Where the misinformation came from, at the earlier values: 0.130 (0.009) of the integrity preset's impressions, 0.172
under the Engagement ranking. Pooled over the window, Clickbait posts gave 0.086 of all impressions as misinformation,
Outrage posts 0.043 and Attacks 0.0002; the calm styles gave none. By author, bot posts gave 0.100 and people's 0.030.
Bots write half Clickbait, nearly all of it false at truth 0.35, and half Outrage, of which about 16% fell below 0.5 at
truth 0.60 with the noise of 4.2 and the bots' skill of 0.3.

No single constant reaches the band. Raising Clickbait's truth leaves Outrage's share (0.057 with Clickbait at 0.60),
raising Outrage's leaves Clickbait's (0.089 with Outrage at 0.70), and cutting the truth noise from 0.08 to 0.03 removes
Outrage's tail but not Clickbait's (0.088). The bots' Clickbait share only moves bots' posts between the two
false-leaning styles: lowering it adds Outrage posts that are false one time in six, and raising it adds Clickbait.
Three pairs were measured:

- Clickbait's and Outrage's truth (chosen). On a grid of 0.01, the pairs with the smallest summed shift that reach
  the band near 2.5% shift both truths by 0.31 in all: (0.60, 0.66) gives 0.0247 (0.0028), (0.61, 0.65) 0.0246 and
  (0.59, 0.67) 0.0243. Pairs that shift 0.30, such as (0.60, 0.65), give 0.027 or more, and (0.60, 0.66) lies
  nearest 2.5%.
- Clickbait's truth with less truth noise: at 0.60, noise 0.05 gives 0.0196 and 0.045 gives 0.0135, so about 0.052 would
  land near 2.5%. It cuts by a third a constant every style shares, a lever the issue did not name, for side effects no
  smaller than the chosen pair's.
- Clickbait's truth with the bots' Clickbait share at 1 gives 0.0263, but bots then write no Outrage: the Outrage
  share of impressions falls from 0.325 to 0.130, the toxic share from 0.099 to 0.060 and the engagement index
  from 0.151 to 0.136. At a share of 0.8 it gives 0.0359, outside the band.

The chosen pair changes only the truth of the two styles that make misinformation. Truth reaches behaviour
through reflective value (`0.2 * (truth - 0.5)`, 7.1), belief, community notes and the truthful share of top
posts, so the side effects are small. Under the integrity preset the toxic share goes from 0.098 to 0.099, the
Outrage share of impressions from 0.319 to 0.325, the Outrage share of posts from 0.226 to 0.229 (its rise
over the year from 0.011 to 0.014), reflective value per impression from 0.135 to 0.137, the engagement index
from 0.149 to 0.151, the benefit index from 0.426 to 0.432, users' informedness from 0.607 to 0.642, and the
harm index from 0.403 to 0.335 through its misinformation part. No quality value changed. Under the Engagement
ranking misinformation falls to 0.029 (0.002) and the toxic share stays at 0.180. Notes became rarer under the
integrity preset, 0.35 a day against 1.41, because fewer posts are false. V2 and V10 (informedness) are
out-of-sample checks and were not looked at while tuning.

The lab #40 change (2026-11-27) brings toxicity to its field prevalence. Target, mapping and rule were fixed on the
issue before any tuning: under the integrity preset, the toxic share of impressions (`toxic_share`, toxicity above 0.5)
at 3.2%, band 2.2% to 4.2% (lab #32's width), the summary-window mean of 8 seeds at full size (Guess et al. 2023, the
in-sample study behind fact 3: uncivil content made an estimated 3.2% of Facebook feeds and 1.6% of Instagram's).
The mapping is one to one, no rescaling: a post whose toxicity exceeds 0.5 counts as uncivil, as a classifier's label
would mark it, a loose mapping, since the model's toxicity is harm to readers and targets and the field's label a
classifier's incivility. The rule: change only the base toxicity of the two hostile styles (4.1, Outrage 0.35 and
Attack 0.85) on a grid of 0.01; among the pairs whose 8-seed mean lies in the band, the smallest summed absolute shift,
and among those the one nearest 3.2%. The temperament and intensity terms of 4.2, the content noise, the classifier,
every design and every other constant stay. All figures are full-size runs with 8 seeds, summary-window means (pooled
for the shares by source, from the toxic counts of 9.2), with the standard deviation across seeds.

Where the toxic impressions came from, at the earlier values, under the integrity preset: 0.105 (0.019) of all
impressions, Outrage posts 0.105 of them and Attacks 0.0004; the calm styles and Clickbait none. By author, bot posts
gave 0.061 and people's 0.045. About 30% of the impressions of Outrage posts were toxic: at a base of 0.35 the
temperament term (`0.25 * temperament`), the learned intensity and the noise of 4.2 lift a share of the posts above
0.5. A bot's Outrage post (temperament 0.5, 3.5) sits at 0.475 before the noise, so about 31% of them were toxic;
at 0.30 it sits at 0.425, and about 7% are. Attacks are nearly all toxic, but the preset demotes
posts scored above its threshold and they reach few feeds. Under the Engagement ranking the share was 0.209 (0.048),
again nearly all Outrage (0.208), 0.069 from bots.

The grid. Outrage's toxicity alone, with Attack at 0.85: 0.34 gives 0.0890 (0.0171), 0.33 0.0715, 0.32 0.0672, 0.31
0.0522 (0.0087), **0.30 0.0418 (0.0118)**, 0.25 0.0226 and 0.20 0.0122. So no pair with a summed shift below 0.05
reaches the band: Outrage at 0.31 or more gives 0.052 or more, and Attack, which supplies 0.0004, moves the share only
through the seeds' paths (Outrage 0.31 with Attack 0.84 gives 0.0523 and with 0.86 0.0539). At a shift of 0.05 the
pairs are (0.30, 0.85) at 0.0418, inside the band, (0.31, 0.84) and (0.31, 0.86) at 0.0523 and 0.0539, (0.32, 0.83)
and (0.32, 0.87) at 0.0647 and 0.0655, and those with Outrage at 0.33 or more, above 0.07. Chosen: Outrage 0.30, Attack
0.85. It lies 0.0002 inside the band's top, within a fraction of the 8-seed mean's standard error (0.004): at a shift
of 0.06, (0.30, 0.84) gives 0.0423 and (0.30, 0.86) 0.0475, so a change to Attack's value of 0.01, which acts only
through the seeds, moves the share by up to 0.006.

Its effects, before the refits that follow (13.2's second block before the last). Under the integrity preset the
toxic share
goes from 0.105 to 0.042, by source Outrage 0.041 and Attacks 0.0004, bots 0.014 and people 0.028; about 10% of the
impressions of Outrage posts are toxic. Fewer Outrage posts are demoted, so the Outrage share of impressions rises
from 0.346 to 0.405 and the Outrage share of posts from 0.288 to 0.302 (its rise over the year from 0.047 to 0.054);
reflective value per impression falls from 0.130 to 0.092, users' wellbeing from 0.610 to 0.598 and the benefit index
from 0.429 to 0.423, while the engagement index rises from 0.151 to 0.160 and the harm index falls from 0.369 to 0.333;
misinformation moves from 0.0239 to 0.0250 and society's polarisation from 0.451 to 0.462. Under the Engagement ranking
the filter removes fewer Outrage posts: the toxic share goes from 0.209 to 0.130 (0.038), inside section 13's 3% to 20%,
the Outrage share of impressions from 0.528 to 0.623, the Outrage share of posts from 0.351 to 0.402 at the year's end
(its rise from 0.062 to 0.099), users' wellbeing from 0.553 to 0.528, the engagement index from 0.152 to 0.162 and the
harm index from 0.353 to 0.333, and uptake of the ad-free tier from 0.0501 to 0.0323. The causal relative risk of
lab #38 moves from 1.601 to 1.593. V1 to V10 were not looked at while tuning.

The lab #50 change (2026-11-28) repeats lab #40's step once. Its rule was fixed on the issue before the run it answers
(validation.md 8.2 item 5 at milestone 4): at the constants after lab #40 the integrity preset's toxic share on seeds 1
to 16 was a mean of 0.0428 ± 0.0114 (seeds from 0.0310 to 0.0745), above the band's top of 4.2%, so Outrage's toxicity
moved on lab #40's grid of 0.01, with Attack kept at 0.85, by the smallest further shift whose 8-seed mean lies in the
band, and among equal shifts to the value nearest 3.2%; then the refits ran again in lab #40's order (13.2's last
block), and the share was measured on 16 seeds once more and recorded whatever it showed. The grid, at the constants
after lab #40: a shift of 0.01 gives 0.0427 (0.0165) at 0.29 and 0.0516 (0.0116) at 0.31, both above the band; a shift
of 0.02 gives **0.0354 (0.0182)** at 0.28, inside it, and 0.0652 (0.0214) at 0.32. Chosen: Outrage 0.28. One seed of
eight again carries much of the mean (0.078; the others lie between 0.020 and 0.039). By source, at 0.28: Outrage posts
0.0351 and Attacks 0.0004, bots 0.0053 (0.0128 at 0.30) and people 0.0301; a bot's Outrage post sits at 0.405 before the
noise, and about 8% of the impressions of Outrage posts are toxic (11% at 0.30).

Its effects, before the refits. Under the integrity preset the Outrage share of impressions rises from 0.395 to 0.426,
the harm index falls from 0.328 to 0.319, the engagement index rises from 0.167 to 0.170 and users' wellbeing falls
from 0.615 to 0.608. Under the default design the toxic share goes from 0.131 (0.045) to 0.108 (0.030), the Outrage
share of impressions from 0.612 to 0.640, the harm index from 0.327 to 0.312, and uptake of the ad-free tier from a
share of 0.0499 to 0.0424. V1 to V10 were not looked at while tuning.

Additions the text does not have, each kept as small as possible:

- Informedness drifts toward its baseline 0.6 by 1% of the gap a day, for everyone (forgetting and news from outside
  the platform). Without it informedness runs to its bounds.
- A person follows at most 150 accounts; follows from liked recommendations otherwise grow without bound.
- `population.bot_posts_per_day` and `population.bot_clickbait_share` (default 0.5) are configuration fields, so the
  misinformation scenario can make bots Clickbait-heavy.
- `population.bot_truth_shift` (default 0, 3.5) moves the truth of every bot post, so the misinformation scenario can
  make the farms post falsehoods again after lab #32 raised the truth of Clickbait and Outrage (13.5).
- The control ranges of `polarisation_rate` (0 to 0.002) and `contact_rate` (0 to 0.01) follow the new defaults;
  `living_income` ranges from 0.005 to 1.

### 13.2 Choices where the text is open

The round of hub #23 (labs #29, #30 and #16) ended with one session a day by default: the owner's decision of
2026-11-26 kept lab #30's extra sessions as a documented world setting, the checking habits of section 11, and refitted
the round's calibrated constants for the default world. After the general choices below come the final defaults (the
final block), the checking habits world at those defaults, and the round's history in brief: lab #30's calibration of
the checking world, lab #16's calibration of revenue, the refit of `time_cost` with checking on, and the re-size of the
candidate pool and the bots. The measurements in the general items below predate the round's calibration: they were
taken with one session a day, as now, but with v0.3's notification terms and business model and, unless they name
another value, at v0.3's `time_cost` of 0.115.

- Reward timing (7.5): one reward per post, at the end of its life, with its final counts and payout. The post then
  leaves the store, which keeps memory bounded.
- Active day: a user is active on a day when it opens the app (6.1); only active users post, and suspended ones read.
- Offline ties are friendships, so they are symmetric: each individual draws half of `offline_ties` partners and every
  tie is added both ways, for a mean of 8 ties. One-way ties left almost no mutual follows.
- `post_rate` is the archetype's value for every member; the daily count is Poisson.
- Exactly `round(initial_user_share * N)` individuals start as users.
- The platform's per-style rates `P_style` start at like 0.15, reply 0.03, share 0.03, dwell 1.4 and move 10% a day
  toward the observed rate per human impression, bot likes and shares included (6.3). 30-day retention is taken as
  cleaned of bots; the platform's live signals are not. `Q_hat` is drawn once per post.
- Trending weights are a snapshot taken when the day's sessions start. A post that is both in-network and a reshare
  is a candidate once; out-of-network recommendations have depth 0.
- Diversity re-ranking lifts calm out-group posts once by `0.3 * diversity`; only the author and topic penalties
  accumulate with each pick.
- A delivered Attack counts as an experienced day for the target's wellbeing even without a session, and the target
  reports it with the report probability of 7.1, target bonus included. Without target reports, reviewers never saw
  Attacks, because viral outrage always had more reports.
- Bots: `round(bot_share * N)` slots, of which as many as the current account cost lets in (3.5) are active; an
  empty slot refills after at least 3 days. Bots have no evasion, can be followed, and can be paid. Fan funding pays
  any author whose post gave positive `R`.
- Subscriptions: on day 0 there is no history, so the value `V` of 8.3 is taken to equal the hurdle. Decisions
  fall in the economy phase, after the day's sessions (section 5), so on a decision day the impressions already
  seen carried ads by the old status, while the day's tier revenue and fan funding count the new one.
- Subscriptions read the day's reflective utility before the time cost (`E_ref`, 7.3), while wellbeing and stay
  utility read it after. R2 calibrates uptake's scale on that value (below); reading the net value would put the
  time cost, which fact 6 calibrates, into who pays, and R2 cannot tell the two readings apart. Fan funding
  reads each post's `R`, also before the time cost. The interruption cost (7.2) is treated like the time cost:
  wellbeing and stay utility read it, subscriptions do not.
- The value behind uptake takes out the ad annoyance the person felt and adds the annoyance the tier would spare
  at the current ad load (8.3), so it is the feed's ad-free value plus the escape from ads as a separate motive.
  Taking the felt annoyance out first keeps a subscriber, who feels no ads, from valuing the same feed more than a
  non-subscriber does, which would let subscribing feed on itself. Against what a non-subscriber feels, the escape
  then counts twice, once in the ad-free value and once as the motive, which makes uptake lean harder on the ad load
  than a value of either the ad-free feed alone or the felt feed plus the escape would. R2 fixes the level at the
  default design only; how uptake differs between ad loads (the most engaging design, the front's designs) rests on
  this choice, and the two alternatives were not tested.
- Extra sessions (6.1), in a world that turns them on, come only to people who opened the app that day. The first
  session's opening chance already carries the notifications' pull on whether to open at all (the factor
  `1 + 0.15 * notification_intensity`), so a
  notification-driven extra session is a return on a day the person was coming anyway, and a day without the first
  session has no extra ones. The draws are independent Poisson counts, one for habit and one for notifications, so a
  day's habitual returns do not crowd out its notification-driven ones. Each extra session's cap is a share of the
  same day's first cap, and the feed is not rebuilt between sessions, because no posts are written within a day.
  The habitual sessions read before the notification-driven ones; since all extra sessions share one cap and one
  stop rule, the order changes only which of them a used-up feed leaves empty, and every drawn session counts and,
  if a notification started it, costs its interruption even then. A time-limited user's limit (6.10) counts the
  whole day, so a later session's cap is cut to what is left of it. In the metrics each active bot counts as one
  session, since the platform cannot tell bots from people.
- The deactivation experiment (`run.deactivation`, fact 6 of section 15) is a researcher's intervention, kept on the
  truth side: nothing the platform reads depends on it, though the platform sees its consequence, fewer opens. It
  starts `days` days before the end of the run (default 35) and lasts to the end. At the start of its first day the
  eligible people are the users who opened the app on at least 4 of the previous 7 days; each joins the break group
  with probability `share` (default 0.1), drawn on its own stream (section 12), and the rest are the stayers. People
  on the break do not open the app, so they neither post nor read; they receive no Attacks; and they do not churn,
  because they are paid participants, as in the field. Everything else follows the usual rules: wellbeing recovers
  toward its baseline on days without a session and habit decays. In a placebo run (`placebo` true) the eligible
  people are found and the break group drawn in the same way, with the same draws, but nobody goes on the break. Two
  measures read the experiment on the run's last day, both divided by the standard deviation of wellbeing over all
  participants at the start of the first day; a change is the wellbeing at the end of the run's last day minus that
  at the start of the first.
- The field's design (`deactivation_effect`): the mean wellbeing change of the break group minus that of the stayers, in
  one run. Participants who left during the experiment are left out: it compares the participants still on the platform
  at the end, and only stayers leave. It is NaN when a group is empty, as at share 1. Under the integrity preset at
  v0.3's default `time_cost` (0.115, one session a day, 8 seeds, full size) the experiment has 5,641 participants, 705 a
  seed and 61% of the users on its first day, of whom 552 (9.8%) take the break; 264 of the 5,089 stayers (5.2%) leave
  before the end, and the standard deviation of the participants' starting wellbeing is 0.153 (0.145 to 0.160 across
  seeds; measured while former users' wellbeing froze, which returning users move a little), so the field design's
  effect there, 0.075, is about 0.011 of wellbeing. Under the Engagement ranking 4,992 take part (67% of the users), 319
  of the 4,486 stayers (7.1%) leave, and the standard deviation is 0.172. Letting former users recover (7.3) changes no
  draw, so these counts stand. With about 70 people a seed on the break, and people's distance from their wellbeing
  baseline varying widely, the per-seed effects scatter by 0.083 standard deviations (0.080 at 0.105 with frozen
  leavers), so the 95% interval at 8 seeds is about ± 0.069. A larger share inside one run would empty the stayers'
  feeds. The field compared six weeks off with one week off; the model compares five weeks off with staying on.
- The paired design (`break_change`, fact 6), which only a simulation can run: a run with the experiment at share 1,
  every regular user on the break, and its placebo on the same seed are identical up to the first day and assign the
  same people, so the difference of their `break_change` compares the same people with and without the break, and who
  happens to be in the break group no longer adds noise. `break_change` is the mean change of everyone assigned to the
  break; members who leave count too, which happens only in the placebo, and off the platform their wellbeing recovers
  toward its baseline by the rule of 7.3, as on the break, just as the field kept surveying control participants who
  quit and found their wellbeing still moving. Until lab #29 a leaver's wellbeing froze when they left. Letting it
  recover moved the paired effect at the default from 0.054 to 0.052 (8 seeds, full size): the real run is unchanged,
  since nobody on the break leaves, and the placebo's change rose from -0.037 to -0.035. The placebo's leavers were
  therefore worth about 0.002 standard deviations, far less than the 0.015 that the breakdown at the end of this item
  had put on them together with spillover. Under the integrity preset at v0.3's default `time_cost` (0.115, one session
  a day, 8 seeds, full size) the paired effect is 0.052 ± 0.048 (standard deviation of the per-seed effect), against
  0.075 ± 0.083 for the field's design on the same seeds; across v0.3's grid (measured with frozen leavers) the paired
  spread lies between 0.048 and 0.075 up to `time_cost` 0.225 (0.084 at 0.25, 0.130 at 0.3). The spread that remains
  comes from the real run, not the placebo: the break group's change is 0.017 ± 0.051 in the real run and -0.035 ± 0.009
  in the placebo. On the break, wellbeing closes 51% of its gap to the baseline in 35 days (7.3: one minus 0.98 to the
  35th power), so the real run's change measures how far the year on the platform moved the group from its baseline, and
  that differs between seeds, which draw different populations and platforms; on the platform, wellbeing stays near
  where the year left it. More seeds narrow it; no design within a run can. With frozen leavers the field's design gave
  larger effects than the paired one on the same seeds at every value of the grid: by 0.025 at `time_cost` 0, by 0.017
  to 0.041 at each step from 0.085 to 0.13, and by 0.043, 0.055 and 0.080 at 0.15, 0.2 and 0.3. At v0.3's default the
  gap was 0.023 (0.075 against 0.052) and splits three ways (a real run and its placebo at share 0.1, 8 seeds). About
  +0.016 comes from which tenth of the regular users is drawn: the paired effect is 0.068 at share 0.1 against 0.052 at
  share 1, and since the assignment draws are keyed on the person and the first day, nearly the same people are drawn at
  every `time_cost`, so the shift repeats along the grid. About -0.004 is imbalance between the groups (the placebo's
  `deactivation_effect`). About +0.011 comes from how the designs count leavers, which the field's design drops and the
  paired one counts with their recovering wellbeing, together with any spillover onto the stayers; these measures cannot
  separate the two. With frozen leavers the same split was +0.011, -0.005 and +0.015 of a gap of 0.020: recovery took
  about 0.004 from the leavers' part and, since the tenth's own placebo leavers recover too (its placebo change fell
  from -0.040 to -0.043), added about 0.005 to the tenth's. These shifts are of the size of the leavers' small numbers.
  The leavers' part should grow with churn, as the gap grows with `time_cost`. At the final defaults the paired spread
  is 0.067. In the checking habits world it was about 0.12 (0.116 at `time_cost` 0.13); it has the same source, the
  year's distance from baseline, which there varies more between seeds (13.2's history).
- The notifications-off experiment (`run.notifications_off`, fact 7) is a researcher's intervention like the
  deactivation experiment, kept on the truth side in the same way; at most one of the two runs in a run. It lasts
  the last `days` days of the run (default 7, the field's week). At the start of its first day the participants are
  found as for the deactivation experiment, the users who opened the app on at least 4 of the previous 7 days, and
  each joins the treated group with probability `share` (default 1, the paired design), drawn on the experiment
  stream (section 12). For the treated, notification intensity is 0 in every term (6.1, 7.3): no
  notification-driven sessions, no lift to the chance of opening the app, no lift to the habit gain. They still
  open the app on their own, check it out of habit, receive Attacks and may churn, as field participants who
  switched notifications off in their phone's settings could; Attacks reach their targets whatever the
  notification intensity (6.9). In a placebo run (`placebo` true) the same people are drawn and nothing changes.
  Each participant's baseline is their mean daily time on the platform (dwell, 0 on a day without a session) and
  their mean sessions a day (the first and the extra ones, 0 on a day without a session) over the 7 days before the
  first day; the experiment logs the same over its own days, at the end of each day. On the run's last day three
  measures read the treated group's mean change, each in standard deviations over all participants of the
  baseline it starts from: time, from the baseline week's mean to the mean over the experiment's days; sessions,
  the same; wellbeing, from the start of the first day to the end of the last, as fact 6's measure. Treated members
  who leave count, with no time and no sessions after leaving, as a phone's log would record them. The paired
  difference of a real run and its placebo on the same seed (share 1, under the integrity preset) is fact 7. Like
  Dekker et al. (2024), who compared the intervention week with the baseline week, the per-day measures compare
  weekly means, not one day's draws.
- A deactivation experiment's break may end before the run (`run.deactivation.ends_before_end`, default 0): it then
  covers the days `[end - ends_before_end - days, end - ends_before_end)`, so that use in the weeks after the break
  can be measured, as the field did. On the first day after the break its group is back under the usual rules: it
  may open the app, with the habit the break left, and may churn. The break's measures (9.2) are taken at the end of
  its last day and reported on the run's last day, and the break group's mean daily time on the platform from the
  break's end to the run's end is `post_break_dwell`, every member counted, with no time on a day without a session
  or after leaving. At the default the break ends with the run and every number of fact 6 is unchanged.
- The feed experiment (`run.feed_experiment`) is a researcher's intervention like the other two, kept on the truth
  side, though it acts through the feed, as the field studies' extensions and holdbacks did; at most one of the
  three experiments runs in a run. It lasts the last `days` days of the run (default 90). Its participants are found
  as for the deactivation experiment, and each joins the treated group with probability `share` (default 0.2),
  drawn on the experiment stream (section 12). For a treated viewer the feed changes by `kind`; for everyone else,
  and for everyone in a placebo run (`placebo` true, the same people drawn), nothing changes.

  - `hide_flagged` with a `threshold`: candidates whose toxicity classifier score (6.7) exceeds the threshold are
    dropped, as a field study hid posts above a classifier's score. The score is observable: the platform computes
    it when it screens a new post, and each post keeps it. With the classifier switched off the score is still
    computed for such an experiment, on the classifier's own draw, and nothing is removed.
  - `no_reshares`: reshares are dropped from the candidates; original posts stay, in network and recommended, as in
    the field's feeds without reshares.
  - `fewer_same_group` with a `penalty`: the penalty is subtracted from the ranking score (6.4) of posts by the
    viewer's own group, so fewer of them reach the top of the feed, as the field down-ranked like-minded sources. A
    chronological feed has no score, so it is unchanged.
  - `chronological` (lab #33, 2026-11-27): a treated viewer reads the chronological feed of 6.2, the in-network posts
    newest first with no recommendation, instead of the feed the design gives them (an alternative-feed user too), as
    Twitter's holdback group and Guess et al. (2023)'s switched users did. Because the experiment starts late in a
    ranked run, the treated keep the follow graph the ranked feed built: the design behind V5 (Huszar et al. 2022)
    and, since lab #33, behind fact 3's two exposure checks (13.4). The treated still like and follow what they see, so
    their graph keeps changing, but only through in-network posts and reshares.

  A filter acts while the candidates are gathered (6.2): a hidden post or a reshare is skipped in network and is
  not eligible for recommendation, so the in-network cap and the recommendation quota fill with other posts, as a
  real feed would backfill. Each participant's use and exposure are logged at the end of each of the experiment's
  days, and its measures (9.2) are read on the run's last day; the paired comparison of a real run and its placebo
  on the same seed is the experiment's effect on the treated. How large a dose each field study gave (the share of
  impressions hidden, the fall in same-group exposure) is matched by choosing `threshold` and `penalty`, which the
  measures report as manipulation checks.
- Wellbeing of non-users recovers toward the baseline at the rate of a user's day without a session (7.3): former
  users, banned people, and people who never joined, who sit at the baseline. Until lab #29 it froze when a person
  left. The change moves no draw, so it moves only what reads a non-user's wellbeing: the wellbeing of everyone who
  ever used the platform and the benefit index that contains it, returning users' wellbeing (so users' wellbeing,
  the archetype breakdown and survey answers, a little) and the experiment's measures. At full size (`N = 2,000`,
  365 days, seeds 1 to 8, paired) the wellbeing of everyone who ever used the platform rose by 0.011 (0.008 to 0.014)
  under the Engagement ranking, whose leavers sit below their baseline, and fell by 0.003 (0.002 to 0.004) under the
  integrity preset and by 0.008 (0.007 to 0.008) under Quality and bridging, whose leavers had been above it; the
  benefit index moved by +0.002, -0.001 and -0.002, users' wellbeing by less than 0.001, and the user share not at
  all.
- A banned person may return after a wait drawn uniformly from 7 to 30 days. Review capacity below one review is a
  chance of one review.
- Metrics: outrage impressions are impressions of posts with outrage above 0.5; false positives count removals and
  demotions of posts with toxicity below 0.5, and the harm index those of people's posts (lab #81); Creator metrics
  cover Creators who ever used the platform; the largest cascade counts human shares of the posts whose life ends that
  day. Survey satisfaction exists on days 6, 13, 20 and so on, 30-day retention from day 30, and payout shares on days
  with payouts; on other days they are NaN (`DailyMetrics::get_opt` returns `None`), and summaries average only the days
  that have a value.

The constants inside the v0.2 mechanisms are judgements, chosen to be the simplest that give each mechanism a
visible but bounded effect:

- Retraining (6.7) runs at half its rate at one confirmed miss per 1,000 users a day (`x / (x + 1)` with
  `x = 1000 * k / U`): at the default review capacity of one review per 1,000 users that is a busy day.
- Intensity (4.2, 7.5): the push `0.3 * (intensity - 0.5)` moves a hostile post's outrage and toxicity by at most
  0.15, half the gap between a typical partisan's Outrage post and the classifier threshold; a social reward of
  `S = 3` (a post with about twenty likes) raises intensity at half the rate.
- Deterrence (7.5): severity grades 1 for a warning, 2 for a suspension and 4 for a ban.
- Polish (7.5): the temperature `T_p = 0.1 * choice_temperature`, the start three temperatures below plain, and
  learning at 15% of the style learning rate; reasons in 7.5.
- Brigading (3.5): three reports and three marks per bot a day, against the 20 most engaged live posts of the other
  group; a bot hits each post once at most.
- Review queue (6.7): `K_queue = 20` impressions of shrinkage, and a reporter's upheld rate starts at 0.5 with a prior
  of one upheld and one rejected report.
- Survey (9.1): an answer collected right after a session weighs momentary pleasure twice.

The new world assumptions kept at the builders' starting values, with the reason:

- `evasion_rate` 0.15, `evasion_decay` 0.01, `evasion_cost` 0.3. Chancellor et al. (2016) found that pro-eating-
  disorder communities on Instagram answered banned tags with lexical variants within months, and Gerrard (2018)
  documented further circumvention; evasion that a removal teaches quickly and that fades with a half-life of about
  70 days matches that pace. Coded toxicity reaches fewer people, so a fully evading post gives up 30% of its arousal
  and outrage (judgement). With fading and retraining, evasion now matters little: a threshold of 0.3 cuts toxic
  impressions by 94% at `evasion_rate` 0.15, 98% at 0.05 and 95% without retraining (13.3).
- `deterrence` 0.5: a ban adds two removals' worth of penalty to the reward of the post
  that drew it. Nagin (2013) concludes that the
  certainty of sanctions deters more than their severity, so the severity term stays smaller than the removal
  penalty for a strike.
- `wrongful_sanction_cost` 0.5: a wrongly removed post hurts its author about a fifth as much as a harassing
  attack. Myers West (2018) found that users experience removals they see as unjust as frustrating and alienating.
  Judgement for the size.
- `account_cost_deterrence` 0.5 and `bot_farm_floor` 0.2: the highest account cost halves joining and keeps a fifth of
  the bot farms, which buy verified accounts; Thomas et al. (2013) documented a market in bulk accounts, with
  phone-verified ones at a premium. Judgement for the sizes.
- `polish_gain` 0.3, `polish_cost` 0.03, `quality_signal_noise` 0.15: polish raises the quality signal by about the gap
  between an Entertaining and an Informative post, for a few hundredths of a reward. Judgement.
- `reflective_quality_weight` 0.8, `in_group_outrage_cost` 0.8, `clickbait_penalty` 0.3 and `style_quality_gap` 1: the
  values v0.1 calibrated, now world assumptions.
- `survey_impulsive_weight` 0.3 and `survey_habit_weight` 0.1: a survey answer is mostly wellbeing, coloured by recent
  pleasure and habit. Schwarz and Clore (1983) showed that momentary mood colours reports of life satisfaction.
  Judgement for the sizes.
- `bot_strategy` adaptive and `bot_brigading` 1: farms aim at what the design rewards; three reports and marks per bot
  a day kept brigade reports between a quarter and a third of all reports and marks under the Engagement ranking
  (29%, 13.3) at one session a day. Judgement. At the final defaults the share is 0.327 under the Engagement ranking.
- `polarisation_backfire` 0: Bail et al. (2018) found backfire among Republicans, but Nyhan et al. (2023) found that
  reducing exposure to like-minded sources on Facebook for three months changed no measured attitude; the default
  leaves contact as the only effect of calm out-group posts. Not measured at other values.
- `time_cost` (7.2), calibrated by a rule: the default is the value at which fact 6's effect (section 15) at full size
  (`N = 2,000`, 365 days, seeds 1 to 8, `incentive facts --fact deactivation`) lies closest to 0.060 standard
  deviations, the Facebook estimate of Allcott, Gentzkow, Wittenbrink et al. (2025), on a grid of 0.005. The target, the
  integrity preset as the design that has to match it, "closest" and the grid's step were fixed before any value was
  tried; the search range is set from a coarse scan. The default, **0.07** since round 6 (lab #70, the last block),
  where the order fix lowered the effect at 0.03 to -0.050 and the fixed point converged on 0.07 in four rounds.
  Before it, 0.03 since lab #50 (the block before the last), where the rule alternated between 0.02 and 0.03 within
  the 8-seed noise and a rule fixed on the issue broke the cycle with a line fitted on 16 seeds; 0.035 since the fixed
  point after lab #40 (the second block before the last), where the milder Outrage posts of lab #40 had raised the
  effect at 0.06 to 0.126, and before that 0.06, from the rule's run at the final defaults of hub #23, with one
  session a day (the final block below), which the rule kept in the fixed point after labs #32, #38 and #34 (the
  third block before the last). In the checking habits world the rule gave 0.13,
  and 0.19 after the re-size (the history at the end of this section). In v0.3, with one session a day, the rule first
  ran on the field's design (above), which gave 0.105 (effect 0.071, against 0.040 at 0.095, 0.032 at 0.1, 0.081 at 0.11
  and 0.074 at 0.115) but could not pin the value: its interval at 8 seeds is about ± 0.067, wider than the whole span
  of its effects from 0.095 to 0.115. The paired design replaced it for calibration, and fact 6 uses it. On the paired
  design, over 0.06 to 0.14 (a range set after the field's design had covered 0, 0.05, each step from 0.085 to 0.13,
  and 0.15, 0.2 and 0.3), the rule gave 0.115 (effect 0.054, 0.013 to 0.094), against 0.053 at 0.11 and 0.076 at 0.12, a
  tie (0.0533 against 0.0536); the field's design gave 0.074 (0.006 to 0.142) at 0.115 on the same seeds. That run, and
  the grid below, were measured while former users' wellbeing froze when they left; with recovery (7.3, lab #29) the
  paired effect at 0.115 was 0.052 (0.012 to 0.092). v0.3's paired effects from 0.06 to 0.14 under the integrity preset,
  8-seed mean ± the standard deviation of the per-seed effect:

| `time_cost` (v0.3) | 0.06 | 0.065 | 0.07 | 0.075 | 0.08 | 0.085 | 0.09 | 0.095 | 0.1 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Effect (SD) | -0.091 | -0.075 | -0.072 | -0.048 | -0.037 | -0.022 | -0.011 | 0.020 | 0.009 |
| ± | 0.072 | 0.062 | 0.069 | 0.059 | 0.065 | 0.075 | 0.056 | 0.057 | 0.061 |

| `time_cost` (v0.3) | 0.105 | 0.11 | **0.115** | 0.12 | 0.125 | 0.13 | 0.135 | 0.14 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Effect (SD) | 0.034 | 0.053 | 0.054 | 0.076 | 0.106 | 0.097 | 0.118 | 0.131 |
| ± | 0.055 | 0.058 | 0.048 | 0.065 | 0.058 | 0.058 | 0.073 | 0.065 |

In v0.3 the paired grid rose by about 0.028 standard deviations per 0.01 of `time_cost` and turned down only twice,
by 0.011 and 0.009: its values share seeds, so the seeds' noise moves them together. The 8-seed mean had a standard
error of about 0.02, so the rule fixed `time_cost` to within about 0.007 (one standard error). At 0 the effect was
-0.267 under the integrity preset and 0.048 under the Engagement ranking, and at 0.115 0.054 and 0.361 (8 seeds,
frozen leavers); the grid at the final defaults is in the final block.

**The final defaults (hub #23).** The owner's decision (2026-11-26, lab #30): the checking habits are off by default
(`recheck_rate` and `notification_pull` 0, one session a day), the re-size is reverted (`candidate_cap` 80, 8 boosts and
3 brigade reports and marks a bot a day), the session length's notification term stays removed, the engagement benchmark
returns to 1.5 (13.1), and `time_cost`, the revenue targets and `living_income` are refitted for the default world by
their own rules, together with fact 7, until all hold at the same constants. Every number in this block was measured at
full size (`N = 2,000`, 365 days, seeds 1 to 8) under the default design unless named, as 8-seed means over the summary
window (the last 110 days) ± the standard deviation across seeds, with 95% t-intervals where they decide. The figures of
this block predate labs #32, #38 and #34; the fixed point that followed them (the third block before the last) kept
`time_cost` and the opening factor and moved the price to 1.91, the uptake scale to 0.0695 and `living_income` to 0.02,
the fixed point after lab #40 (the second block before the last) moved `time_cost` to 0.035, the price to 1.99, the
uptake scale to 0.097 and `living_income` to 0.025, lab #50 (the block before the last) moved `time_cost` to 0.03, the
price to 2.03 and the uptake scale to 0.1235, and round 6 (the last block) moved `time_cost` to 0.07 and the uptake
scale to 0.1475.

The rules, each fixed before tuning:

- `time_cost`: fact 6's paired effect under the integrity preset closest to 0.060 on a grid of 0.005, after a coarse
  scan (the item on `time_cost` above).
- R1, the price: the tier costs 3.8 times the yearly revenue per daily active user under the default design, converted
  to 30 days, with the tier's own revenue included. Snap 2025: Snapchat+ at about $3.99 a month, $47.9 a year, against
  $12.61 of revenue per daily active user (the sum of its quarterly ARPU for 2025). Meta Verified, at $11.99 a month on
  the web, is about 2.5 times Meta's 2025 revenue per daily active person ($57.03).
- R2, uptake: under the default design 5% of daily actives subscribe, band 1% to 10%. Snap's fourth quarter of 2025: 24
  million subscribers, 5.1% of 474 million daily actives. Telegram Premium had about 1.3% of monthly actives (12 of 950
  million, 2024); X Premium about 0.5% and YouTube Premium about 5% (both unverified). No measured price elasticity of
  uptake for a social platform's tier was found (the Pandora experiment of Goli et al. 2024 varied the ad load, not the
  price), so unit elasticity is a judgement, explored from 0.5 to 2.
- `living_income`: the engagement-paid creators preset (a 0.3 engagement fund) pays a living to the share of Creators
  closest to 0.21, on the control's grid of 0.005 (13.1).
- Fact 7 (section 15): if a check fails, the opening chance's notification factor shrinks in steps of 0.05 until it
  holds, and the loop runs again (the order set before lab #30's calibration builder tuned; the step was its own).

Both revenue targets divide by reported daily actives (9.1, bots included), as a platform reports them. The default
price is also uptake's reference price, so under the default design the price factor is 1 and uptake does not depend on
the price; and the default design pays no creators, so nothing else in it reads the price. R2 therefore fixes the uptake
scale alone, and R1 then fixes the price in one step: with ad revenue `a` and uptake `u` per daily active a day, `p =
3.8 * 30 * (a + u * p / 30)`, so `p = 114 a / (1 - 3.8 u)`. The hurdle (0.5) is kept.

The fixed point took two rounds and a check. It started from v0.3's `time_cost` (0.115) and lab #16's checking-world
revenue constants (price 5.95, uptake scale 0.0455), where uptake was 0.035 and R1 gave a price of 2.30:

| Round | Opening factor | `time_cost` | Fact 6 | Fact 7, sessions | Uptake scale (R2) | Price (R1) | `living_income` |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 0.2 | 0.08 | 0.068 (0.016 to 0.121) | -0.415 (-0.428 to -0.401), fail | 0.06: 0.0499 | 1.87 | 0.015: 0.236 |
| 2 | 0.15 | 0.06 | 0.057 (0.001 to 0.113) | -0.326 (-0.344 to -0.309), pass | 0.0585: 0.0499 | 1.87 | 0.015: 0.246 |
| check | 0.15 | 0.06 | 0.057 (0.001 to 0.113) | -0.326, pass | 0.0585: 0.0499 | 1.869 | 0.015 |

- Round 1. The uptake scale first, at `time_cost` 0.115: 0.065 gave 0.0494 and 0.07 0.0531, and R1 a price of 1.86; then
  the coarse scan of `time_cost` (fact 6: -0.128 at 0, -0.008 at 0.05, 0.110 at 0.1, 0.159 at 0.115, 0.187 at 0.13,
  0.228 at 0.15) and the fine grid, 0.032 at 0.065, 0.050 at 0.07, 0.048 at 0.075, **0.068 at 0.08**, 0.084 at 0.085 and
  0.098 at 0.09. At 0.08 the uptake scale was refitted (0.066: 0.0532, 0.062: 0.0514, **0.06: 0.0499**, 0.058: 0.0479),
  the price came to 1.87 and `living_income` to 0.015 (13.1). Fact 7's sessions check then failed below -0.4, so the
  opening factor shrank from 0.2 to 0.15: there the check gave -0.330 (-0.344 to -0.316) and fact 6 0.093.
- Round 2, at opening factor 0.15. Fact 6's grid (below) gave 0.06; the uptake scale moved to 0.0585 (0.06: 0.0514,
  0.059: 0.0502, **0.0585: 0.0499**); the price stayed 1.87 and `living_income` 0.015. Fact 7 holds.
- The check, at the final constants: fact 6 moved by less than 0.0001 with the uptake scale, so its grid stands, and
  R1, R2, `living_income` and fact 7 hold. No constant moved.

Fact 6's paired effect under the integrity preset at the final constants (the uptake scale 0.06 for the grid, 0.0585
for the default), mean ± the standard deviation of the per-seed effect:

| `time_cost` | Effect (SD) | 95% interval |
| --- | --- | --- |
| 0 | -0.101 ± 0.057 | -0.148 to -0.054 |
| 0.05 | 0.022 ± 0.073 | -0.039 to 0.083 |
| 0.055 | 0.033 ± 0.061 | -0.018 to 0.083 |
| **0.06** | 0.057 ± 0.067 | 0.001 to 0.113 |
| 0.065 | 0.054 ± 0.055 | 0.008 to 0.100 |
| 0.07 | 0.069 ± 0.073 | 0.009 to 0.130 |
| 0.075 | 0.080 ± 0.069 | 0.022 to 0.137 |
| 0.08 | 0.093 ± 0.079 | 0.027 to 0.159 |
| 0.085 | 0.098 ± 0.049 | 0.057 to 0.139 |
| 0.1 | 0.140 ± 0.048 | 0.099 to 0.180 |
| 0.115 | 0.175 ± 0.069 | 0.117 to 0.232 |
| 0.13 | 0.220 ± 0.069 | 0.163 to 0.277 |

0.06 lies closest to 0.060 (by 0.003, against 0.006 at 0.065 and 0.009 at 0.07). The effect rises by about 0.025 per
0.01 of `time_cost` (0.198 from 0.05 to 0.13), and the 8-seed mean has a standard error of about 0.024, so the rule
fixes `time_cost` to within about 0.01. Fact 6 is undecided at 0.06 (13.4); on 16 seeds, a supplementary line, its
effect is 0.044 ± 0.067 (0.009 to 0.080), still undecided. The value is about half v0.3's 0.115, where the effect is now
0.175 (v0.3 after lab #29: 0.052). Most of the shift comes from the smaller opening factor: with v0.3's 0.3 and every
other constant final the effect is 0.094 (0.042 to 0.146) at 0.115 and -0.037 (-0.097 to 0.023) at 0.06. The rest came
with the other two changes that reach the integrity preset at one session a day, the removed session length term and
lab #16's business model; how fewer notification-driven opens make a break worth more was not taken apart.

Fact 7 at the final constants: time -0.168 (-0.181 to -0.155), sessions -0.326 (-0.344 to -0.309), wellbeing -0.003
(-0.004 to -0.002), all inside their bands. With one session a day the sessions measure counts the days a person opens
the app in a week, so it moves only through the opening chance's factor and habit.

R1 and R2 at the final constants. The default design earns 11.07 a day, 8.96 from ads and 2.11 from the tier, over 675
reported daily actives: 0.01639 a day or 5.98 a year per daily active (standard error 0.6%), and 3.8 times that over
30 days is 1.869; the closed form, with `a` = 0.01328 and `u` = 0.0499, gives 1.868. Uptake is 0.0499 ± 0.0086 (0.0427
to 0.0571). The two targets together set the tier's share of the default design's revenue to `3.8 u` = 19%; Snap's
subscriptions ("Other Revenue", $232 million of $1,716.5 million) brought 13.5% of its revenue in the fourth quarter of
2025, less than 24 million subscribers at $3.99 would pay, so Snap's subscribers pay less than the list price on
average. Ranges (11): the price from 1 to 4, about half to twice the default; the uptake scale from 0.01 to 0.12, about
R2's band under the default design.

Uptake under every preset, subscribers per reported daily active: engagement ranking 0.050, chronological 0.089, Quality
and bridging 0.105, calm by design 0.087, subscription 0.107, engagement-paid creators 0.024, integrity 0.074, most
engaging 0.051. Quality and bridging and the subscription preset lie just above R2's band, which names only the default
design.

Targets at the final defaults (`time_cost` 0.06, opening factor 0.15, price 1.87, uptake scale 0.0585, `living_income`
0.015, one session a day), under the default design unless named:

| Target (section 13, 13.1, 13.2) | Measured | Band | Verdict |
| --- | --- | --- | --- |
| User share after 365 days | 0.499 ± 0.030 (0.474 to 0.524; lowest seed 0.464) | 0.4 to 0.9 | holds |
| Toxic impression share | 0.178 ± 0.027 (0.155 to 0.200) | 0.03 to 0.2 | holds |
| Outrage share of posts | 0.236 to 0.254: +0.018 (0.008 to 0.028) | rises, below 0.5 | holds |
| Harm cut at a moderate engagement cost | Q&B: harm -80%, engagement -17% | judgement | holds |
| Lead reverses (weak habit) | 1.06 in the first 30 days, 0.71 (0.67 to 0.75) in the last 95 | judgement | holds |
| R2, uptake per reported daily active | 0.0499 ± 0.0086 (0.0427 to 0.0571) | 0.01 to 0.1 (0.05) | fitted |
| R1, price from revenue per daily active | 1.869 against the price of 1.87 | point target | fitted |
| Creators living, engagement-paid creators | 0.246 ± 0.026 at 0.015 | closest to 0.21 | fitted |
| Fact 7 | time -0.168, sessions -0.326, wellbeing -0.003 | 13.4 | holds |
| T3, sessions per daily active | 1 (14.76 with checking habits) | 8 to 25 (15) | missed by owner decision |
| T1, notification share of sessions | 0 (0.114 with checking habits) | 0.05 to 0.25 (0.11) | missed by owner decision |

- The toxic share's interval touches the band's top (0.2003); the seed mean lies inside.
- The trade-off. Quality and bridging cuts the harm index by 80% (0.408 to 0.082) for 17% of the engagement index (0.153
  to 0.127), and ends with 0.125 more of society as users (0.10 to 0.15). In the default world the Engagement ranking's
  lead in engagement grows over the year, from 1.11 (1.10 to 1.12) in the first 30 days to 1.20 (1.17 to 1.24) in the
  last 95; in the weak-habit world (`habit_gain` 0.01, `reputation_sensitivity` 5, `harassment_exit` 0.15) it reverses,
  from 1.06 (1.05 to 1.06) to 0.71 (0.67 to 0.75), with 0.231 fewer of society as users (0.203 to 0.258).
- Against v0.3 (8 seeds, the v0.3 binary), under the default design: the user share over the summary window is 0.526
  (v0.3 0.479), the toxic share 0.178 (0.174), the Outrage share of impressions 0.468 (0.451), the engagement index
  0.153 (0.183), and a human daily active reads 15.2 items a day (17.9). The smaller opening factor means fewer opens
  and less habit, and the lower `time_cost` leaves each day on the platform worth more; the two were not taken apart.
- Run time. One run of 365 days at `N = 2,000` (`incentive run --seeds 1`, single-threaded in release, wall time
  including the CSV export) takes 2.8 seconds on the owner's desktop (three runs: 2.81 to 2.84); 13.6 has the run
  times at these defaults (v0.3: 2.9).

**The checking habits world at the final defaults.** The setting of section 11 (`recheck_rate` 27.5, `notification_pull`
3, `extra_session_share` 0.1) with every other constant final, full size, 8 seeds, against the default world (fact
effects with their 95% intervals and verdicts). Rerun 2026-11-27 at the constants of the fixed point after labs #32, #38
and #34 (13.2's third block before the last; `incentive run` and `incentive facts --seeds 8` with the three `--set`
values), not rerun after labs #40, #50 and #70; hub #23's figures follow in brackets where they moved:

| Measure | Default world | Checking habits |
| --- | --- | --- |
| Sessions per daily active (T3: 15, band 8 to 25; bots count one each) | 1 | 15.15 ± 0.31 (14.76) |
| Notification share of sessions (T1: 0.11, band 0.05 to 0.25) | 0 | 0.111 ± 0.003 (0.114) |
| Items a day per human daily active | 15.6 (15.2) | 47.7 (46.6) |
| Fact 1, outrage impressions | 0.469 (0.425 to 0.512), pass | 0.207 (0.188 to 0.226), pass |
| Fact 1, reflective value | 0.193 (0.164 to 0.222), pass | 0.133 (0.120 to 0.147), pass |
| Fact 2, rise | 0.062 (0.043 to 0.080), pass | -0.012 (-0.022 to -0.001), fail |
| Fact 2, rise minus no learning | 0.023 (0.008 to 0.037), undecided | -0.010 (-0.018 to -0.001), fail |
| Fact 6 | 0.066 (0.011 to 0.122), undecided | -0.313 (-0.435 to -0.191), fail |
| Fact 7, sessions | -0.322 (-0.339 to -0.305), pass | -0.341 (-0.348 to -0.333), pass |
| User share after 365 days | 0.468 (0.499) | 0.715 (0.732) |
| Toxic impression share | 0.209 (0.178) | 0.114 (0.095) |
| Harm index | 0.353 (0.408) | 0.240 (0.267) |
| Engagement index | 0.152 (0.153) | 0.759 (0.749) |
| Regretted share (held out) | 0.0055 (0.0045) | 0.482 (0.456 to 0.500; 0.470) |

The setting meets T1 and T3 at the final defaults, as lab #30 fitted it, and fact 7 holds there too (time -0.299,
wellbeing 0.000). Of the other required checks, fact 3's toxic switch check (lab #33) fails there as well, 1.126
(1.082 to 1.182) against the band 0.5 to 0.9, and fact 5 is undecided (0.054, 0.026 to 0.082): 9 of the 14 required
checks hold, 1 is undecided and 4 fail (fact 2's two, fact 3's toxic check and fact 6). It is not the default for
three reasons:

- It triples a day's reading, while every per-impression rate of the model (the bots' 8 boosts a day, the cap of 80
  candidates, the learning and polarisation rates) was calibrated at about 16 items a day. With 47.7 items read out of
  80 candidates (a ratio of 0.60, against 0.19 in the default world) the ranking selects less: the Outrage share of
  impressions halves (0.274 against 0.528), the bots supply 0.093 of the engagement (0.232) and file 0.100 of the
  reports and marks (0.328), and the Outrage share of posts falls over the year, so fact 2 fails.
- Fact 6 fails at the default `time_cost`: in the checking world the rule gave 0.13 (the history below), because more
  reading and a farm diluted by it make the integrity preset's feed worth more than its time at 0.06.
- Re-sizing what was sized for one session a day did not restore the time scale (the history below): with a pool of
  240 candidates and the farms scaled to v0.3's shares, fact 2 held on the seed means, but fact 3's polarisation
  check, the user share and the toxic share failed, and the weak-habit world became degenerate. The owner's decision
  was to keep the setting as a world to explore, not the default.

In the checking world at hub #23's final defaults (not rerun) the most engaging design's engagement index sat at 1 on
every day of every seed's summary window (9.3), and the regretted share followed the judged length of a check: 0.197
(0.183 to 0.211) at `extra_session_share` 0.05, 0.470 at 0.1 and 0.646 (0.643 to 0.650) at 0.2, with the rates held
(sessions 11.75 and 17.59, items 27.8 and 70.1). The integrity preset there gives 0.388 and Quality and bridging 0.242
(13.4).

**History of the round: the checking habits on by default.** Lab #30 turned the extra sessions on by default, and
lab #16, the refit of `time_cost` and the re-size were all calibrated in that world before the owner's decision turned
it off. Every number below was measured at full size (`N = 2,000`, 365 days, seeds 1 to 8) at constants that no longer
hold; the research notes of 2026-11-26 are in the lab's gitignored `exports/research-2026-11-26/`.

Lab #30, the extra sessions. The targets were named before any value was tried:

- T1, the share of sessions a notification starts, under the default design: 11%, band 5% to 25%. Heitmayer and
  Lahlou (2021) video-coded 1,130 smartphone interactions: "89% of smartphone interactions are initiated by users,
  not by notifications"; their participants mostly kept their phones silent or out of reach, hence the wide band.
- T3, sessions per daily active under the default design: 15, band 8 to 25. Derived: if checks follow screen time,
  a feed app's share of phone checks is its share of screen time, Facebook's 69 of 333 minutes a day in Allcott,
  Gentzkow and Song (2022), 21%, times 57 to 86 checks a day (Fitz et al. 2019; Dekker et al. 2024), which gives 12
  to 18. Snap reported in its S-1 (2017) that "users visit Snapchat more than 18 times per day", a messaging app.
- Fact 7 (section 15), the notifications-off week, under the integrity preset.
- Judgements, not fitted: an extra session, a check, shows about two items (`extra_session_share` 0.1); and
  `interruption_cost` 0, because the field finds no wellbeing gain from switching notifications off, the model has no
  fear of missing out, which offsets the relief in the field, and batching, which helped mood and stress in Fitz et
  al. (2019), cannot be represented. The interruption cost stays an explorable world assumption (section 11, 0 to 2).
- The regretted share of time stays the held-out target of 13.4: reported, not tuned.

`recheck_rate` and `notification_pull` were fitted to T3 and T1 (the smallest sum of squared relative errors, on a
coarse grid and then steps of 0.5 and 0.1). Both counts include sessions that found the day's feed used up (6.1);
their share was not measured, so T1 and T3 bound from above the sessions that show anything. Fact 7 then failed, so
notification intensity's terms were shrunk in an order set before that builder tuned, the session length's first, then
the opening chance's, in steps of 0.05 that it chose, with the rates refitted after each change (the terms are the
opening chance's and the session length's factors, v0.3 0.3 and 0.5):

| Terms | Rates | Time (SD) | Sessions (SD) | Wellbeing (SD) | Verdict |
| --- | --- | --- | --- | --- | --- |
| 0.3, 0.5 | 25.5, 3 | -0.543 (-0.554 to -0.533) | -0.428 (-0.436 to -0.420) | 0.039 (0.036 to 0.041) | fail |
| 0.3, 0 | 26.5, 2.9 | -0.414 (-0.423 to -0.404) | -0.443 (-0.453 to -0.433) | 0.010 (0.006 to 0.015) | fail |
| 0.25, 0 | 26.5, 2.9 | -0.373 (-0.384 to -0.362) | -0.408 (-0.416 to -0.400) | 0.006 (0.002 to 0.010) | fail |
| 0.2, 0 | 26.5, 2.9 | -0.339 (-0.345 to -0.333) | -0.375 (-0.380 to -0.370) | 0.007 (0.002 to 0.012) | pass |
| **0.2, 0** | **27.5, 3** | -0.339 (-0.345 to -0.333) | -0.375 (-0.381 to -0.368) | 0.010 (0.006 to 0.013) | pass |

The fit gave `recheck_rate` 27.5 and `notification_pull` 3: 14.98 ± 0.23 sessions per daily active and a notification
share of 0.111 ± 0.002, at `time_cost` 0.115. These are the values of the checking habits setting (11); at the final
defaults they give 14.76 and 0.114 (above). Fact 7's wellbeing check held across the interruption cost's range (0.093
at 2) and beyond it up to 6, where the effect flattens at about 0.157 and its interval still reaches into the band,
so it has no failing world. The judged length of
a check moved the most: at `extra_session_share` 0.05 and 0.2 the sessions were 11.86 and 17.73, the regretted share
0.197 and 0.646 (0.475 at 0.1), and fact 7's sessions check failed at 0.2 (-0.428) as did fact 6 (0.801).

Lab #16, the revenue. The ad-free tier of 8.3 replaced the v0.3 business model; R1 and R2 were named then (the final
block above) and fitted at `time_cost` 0.115 in the checking world: the uptake scale 0.0455 (uptake 0.0500) and the
price 5.95, 3.8 times a yearly revenue per daily active of 19.06, with `living_income` 0.085. The change moved what
does not depend on the world: the subscription preset lost 89% of its revenue and its creators term, so its benefit
index fell from 0.549 to 0.484, level with the integrity preset, and v0.3's Pareto front designs, which took most
of their revenue from subscriptions, lost about half of it (design 32's benefit lead over the engagement ranking fell
from 0.149 to 0.062). The paying designs learnt less harm, since `living_income` divides the money reward that teaches
styles (7.5): under engagement-paid creators the harm index fell from 0.372 to 0.306. Without payouts the change moved
the benefit index and wellbeing by at most 0.005.

The refit of `time_cost`. With the checking habits on, fact 6's paired effect at 0.115 was -0.037 ± 0.123, where lab #29
alone had left it at 0.052 ± 0.048. A diagnostic run found the cause: the bot farms boost a fixed number of posts a day,
so three times the human engagement halved their share of it (under the integrity preset 0.232 to 0.117), the top of the
feed carried less bot-boosted, low-value content, and first-session items were worth 0.340 on reflection against 0.130
at one session a day; without bots the two worlds' feeds were worth about the same (0.438 and 0.423). The spread grew
because the per-item margin between value and time was summed over 44 items a day instead of 15. The rule, run again,
gave 0.13 (0.051, -0.046 to 0.148), with `living_income` 0.08; T1, T3 and fact 7 held. But fact 2 failed (the Outrage
share of posts fell by 0.034, -0.039 to -0.028), because with about 44 items read out of at most 80 candidates the
ranking selected far less: the Outrage share of impressions was 0.22 (v0.3: 0.45). At one session a day, with the
round's other constants, the share rose by 0.028.

The re-size. The owner's first decision was to re-size what was sized for one session a day, by rules fixed before
tuning, to v0.3's shares measured with the v0.3 binary under the Engagement ranking: the candidate cap to the ratio of
items read per human daily active to candidates per feed (0.2241, on a grid of 10), the bots' boosts to their share of
reported engagement (0.2091, a grid of one), the brigade count per bot to their share of reports and see-less marks
(0.2904, a grid of one), then `time_cost` by its rule, round after round until no constant moved. The observable metric
`candidates_per_feed` (9.1) was added for the first rule; it draws nothing. Three rounds gave a cap of 240
(ratio 0.222), 22 boosts (0.212), 10 brigade reports and marks a day (0.291) and `time_cost` 0.19 (0.073), with
`living_income` 0.045. Fact 2 then held on the seed means (rise 0.011, -0.010 to 0.032, undecided) and fact 1 passed
(0.394), but fact 3's polarisation check failed (12.1% at day 90, against 4.0% with the cap of 80 and the other
constants of the re-size), and so did two targets at the head of section 13: 0.384 of society were users after the year
and the toxic share was 0.227. The Engagement ranking's harm index rose from 0.256 to 0.506, the weak-habit world became
degenerate (2.9% of society users), the bots filed 55% to 60% of the reports and marks under Quality and bridging and
calm by design, the Engagement ranking's paired break effect was 0.786 (13 times the field's), uptake fell to 2.9%, the
held-out regretted share was 0.514, and one full-size run took 9.2 seconds against 3.4 at a cap of 80. Checking habits
triple a day's reading, while every per-impression rate was calibrated at about 16 items a day, and re-sizing two
constants and a code constant did not restore that time scale. The owner's second decision turned the checking habits
off by default and reverted the re-size (the final block above).

Labs #32, #38 and #34 (2026-11-27).

Three of the validation's recommendations (validation.md, section 8: 1, 7 and 3) changed the model, each calibrated on
its own in-sample target only, in the order #32, #38, #34, with target and rule fixed on its issue before any tuning
(sources in the lab's gitignored `exports/research-recs/notes.md`). The out-of-sample checks they bear on, V2 and V10
for #32, V3 for #38 and V7 for #34, were neither run nor looked at while tuning. The time cost and the other targets
were not refitted here; the fixed point that follows does that (the next block). All figures are full-size runs with 8
seeds, summary-window means with the standard deviation across seeds. Lab #32, the truth of Outrage and Clickbait, is
recorded in 13.1.

Lab #38, the exposure contagion (7.5). Target: the causal relative risk of a hostile post (Outrage or Attack) after a
fully hostile previous-day feed against after a feed without a hostile item, 1.6, band 1.4 to 1.8, under the integrity
preset (Cheng et al. 2017: in a randomised experiment, troll posts rose from 35% to 49% and from 47% to 68% after
troll-like comments, odds +68%; in CNN.com comments from 1.7% to 3.1%; Kim et al. 2021, own toxicity 0.21 to 0.33 after
very toxic comments). By the issue's amendment the target is causal, as the experiment measured it, not the ratio on the
model's day-level records, which is confounded: the people who see hostility are the people who write it. Definition:
for each author on each day of the summary window on which they post, the chances of a hostile style at `e = 1` and at
`e = 0` from the style choice with the author's own values that day, everything else equal; summed over these
author-days, the ratio of the two sums, which is the ratio of the arms' mean chances, the risk ratio a random assignment
of feeds would measure on the same authors (9.2). Over `exposure_contagion` (8 seeds): 0.1 gives 1.201, 0.15
gives 1.312, 0.2 gives 1.423, 0.25 gives 1.525, 0.27 gives 1.578, 0.28 gives 1.611 (0.040), 0.3 gives 1.646 and 0.32
gives 1.689. Chosen: 0.28, on a grid of 0.01, nearest 1.6. Beside it, not tuned: the mean of the per-author ratios
is 2.21 (0.05), higher because an author who rarely writes hostile posts has a ratio near `exp(0.28 / 0.25)` = 3.06; and
the observational day-level risk ratio is 3.39 (0.33), a hostile share of posts of 0.401 after a feed with a hostile
item against 0.119 after a feed with items but none hostile. At 0 it was already 2.59 (0.25), from confounding alone. In
the window about 85% of posts follow a feed with a hostile item.

Its effects at 0.28. Under the integrity preset the Outrage share of posts goes from 0.229 to 0.282 and its rise over
the year from 0.014 to 0.041, the Outrage share of impressions from 0.325 to 0.343, the toxic share from 0.099 to 0.104
and the harm index from 0.335 to 0.371; users, engagement and wellbeing barely move. Under the Engagement ranking the
Outrage share of posts goes from 0.256 to 0.352 (rise 0.018 to 0.062), the toxic share from 0.180 to 0.209, above the
bound of 20% at the head of section 13, the share of society on the platform from 0.533 to 0.500 and users' wellbeing
from 0.570 to 0.553. Fact 2 and the toxic-share target are re-checked in the fixed point.

Lab #34, community notes in time (6.8). The rule, fixed before tuning: a note's delay after the post's creation is drawn
from a lognormal fitted to the field's quantiles; each day's sessions get a time of day, uniform over 24 hours, so a
note can take effect within a post's first day, for the impressions after it; whether a post gets a note keeps the
existing rule's chances; and the integrity preset's `noted_penalty` of 1.0 is kept. Three choices:

- The chance. "Keeps the existing rule's chances" is read as: the share of false posts that get a note stays what the
  daily rule gave, at the defaults under the integrity preset, a manipulation check rather than an outcome. Measured
  first, after labs #32 and #38: the daily rule noted 0.0132 (0.0030) of the false posts ending in the summary window
  (0.0088 over the whole run); most false posts never reach 50 impressions. The decision is taken once per false post,
  when it is written, with probability `q * (1 - 0.6 * outrage)`, keeping the earlier rule's partisan factor. Over
  `q`: 0.3 gives 0.0056, 0.6 gives 0.0118, 0.65 gives 0.0123, 0.7 gives 0.0129 (0.0038), 0.75 gives 0.0149 and 1.0
  gives 0.0206. Chosen: 0.7, on a grid of 0.05.
- The delay: lognormal with `mu = ln 16`, a median of 16 hours (the field's medians are 14.3, 15.3 and 18.1 hours:
  Renault et al. 2024, Razuvayevskaya et al. 2025, Chuai et al. 2024), and `sigma` fitted by least squares on the probit
  scale to Chuai et al.'s anchors, 5.2% within 4 hours, 13.5% within 5.75 hours and 75.9% within 36 hours: `sigma`
  = 0.917, written 0.92. The fit gives 6.6% within 4 hours, 13.3% within 5.75 (14.3% within 6), 81.1% within 36
  and 94.9% within 72, a post's life. With the median fixed, no `sigma` meets both the lower anchors and the 36-hour
  one: 0.84 gives 4.9%, 12.1% within 6 hours and 83.3%; least squares on the probability scale gives 0.98 (7.9%, 14.8%
  within 5.75 hours, 79.6%). The field's long right tail (a mean of 61 hours) lies beyond a post's life.
- The noted penalty. The integrity preset's 1.0 is kept by judgement, as a design choice: it is meant to hide noted
  posts from feeds, not only to label them, and it is not calibrated (14.1). It now acts on the impressions that carry
  the note, by the viewer's time of day.

Effects at the defaults. Under the integrity preset misinformation goes from 0.0242 to 0.0238, the toxic share
from 0.104 to 0.106, the Outrage share of posts from 0.282 to 0.288 (rise 0.041 to 0.047) and the harm index from 0.371
to 0.369; users' informedness stays at 0.642 and the engagement index at 0.151. Under the Engagement ranking, which has
no notes, nothing moved, bit for bit. A run without community notes and with `exposure_contagion` 0 is, bit for bit, the
run of the code before labs #38 and #34 at lab #32's truth values (8 seeds, every daily metric). The within-day limit
of 6.8 applies: engagement is not front-loaded, so a note meets more of a post's reach here than in the field.

**The fixed point after labs #32, #38 and #34 (2026-11-27).** The constants with rules were refitted by the rules of
hub #23's final block, in the order set for this round: `time_cost` by fact 6, fact 7's opening factor, the uptake scale
by R2, the price by R1 and `living_income`, repeated until no constant moved: fact 6, fact 7 and the revenue targets
were rechecked after the round, and every target and fact at the final constants. Every number in this block is a
full-size run (`N = 2,000`, 365 days, seeds 1 to 8), a summary-window mean ± the standard deviation across seeds, with
95% t-intervals where they decide; the outputs are in the lab's gitignored `exports/recs-fixpoint/`. The start was
hub #23's final constants with the three labs' changes (`time_cost` 0.06, opening factor 0.15, price 1.87, uptake scale
0.0585, `living_income` 0.015), where uptake under the default design was 0.0417: lab #32 had raised it from 0.0499 to
0.0515, and lab #38's contagion lowered it.

| Round | `time_cost` | Fact 6 | Fact 7, sessions | Uptake scale (R2) | Price (R1) | `living_income` |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 0.06 | 0.065 (0.009 to 0.121) | -0.320 (-0.336 to -0.305), pass | 0.0695: 0.0501 | 1.91 | 0.02: 0.176 |
| check | 0.06 | 0.066 (0.011 to 0.122) | -0.322 (-0.339 to -0.305), pass | 0.0695: 0.0501 | 1.909 | 0.02 |

- Round 1. Fact 6 gave 0.043 at 0.055 (-0.011 to 0.098), 0.065 at 0.06 and 0.084 at 0.065 (0.015 to 0.152), so
  `time_cost` stayed at 0.06 (0.005 from the target, against 0.017 and 0.024). Fact 7 held there (time -0.165,
  sessions -0.320, wellbeing -0.002), so the opening factor stayed at 0.15. The uptake scale moved on R2's grid of
  0.0005 (0.068: 0.0493, 0.0685: 0.0496, 0.069: 0.0498, **0.0695: 0.0501**, 0.07: 0.0512, 0.072: 0.0525), R1 then gave
  a price of 1.909, written 1.91 on the grid of 0.01, and `living_income` moved to 0.02 (below).
- The check, at the final constants. The price is also uptake's reference price, a code constant, so the default
  design's price factor stays 1: a run at 1.91 equals the run at 1.87 with the same uptake scale in every daily
  column but the revenue ones. The uptake scale moved fact 6 by 0.001 and fact 7 by less than 0.002; R1, R2 and
  `living_income` hold at the final constants, measured there. No constant moved.

Fact 6's paired effect under the integrity preset at the final constants, mean ± the standard deviation of the
per-seed effect (the rows 0, 0.15, 0.2 and 0.3 are the failing worlds of 13.4):

| `time_cost` | Effect (SD) | 95% interval |
| --- | --- | --- |
| 0 | -0.085 ± 0.075 | -0.148 to -0.022 |
| 0.05 | 0.048 ± 0.059 | -0.001 to 0.098 |
| 0.055 | 0.043 ± 0.066 | -0.012 to 0.098 |
| **0.06** | 0.066 ± 0.066 | 0.011 to 0.122 |
| 0.065 | 0.082 ± 0.083 | 0.013 to 0.152 |
| 0.07 | 0.093 ± 0.075 | 0.030 to 0.155 |
| 0.15 | 0.289 ± 0.071 | 0.229 to 0.348 |
| 0.2 | 0.390 ± 0.077 | 0.326 to 0.454 |
| 0.3 | 0.799 ± 0.108 | 0.708 to 0.889 |

0.06 lies closest to 0.060 (by 0.006, against 0.017 at 0.055 and 0.022 at 0.065). The effect at 0.05 lies above the
one at 0.055, within the 8-seed mean's standard error of about 0.023, as in earlier grids. The three labs moved the
effect at 0.06 from 0.057 to 0.066.

R1 and R2 at the final constants. The default design earns 11.01 a day, 8.89 from ads and 2.12 from the tier, over 657
reported daily actives: 0.01675 a day or 6.11 a year per daily active, and 3.8 times that over 30 days is 1.909 (the
mean of the per-seed values 1.907, standard error 0.022). The closed form of hub #23's final block, with `a` = 0.01353
and `u` = 0.0501, gives 1.904, which would round to 1.90: it uses the mean of the daily subscriber shares, R1 the ratio
of the mean revenue to the mean daily actives, and the two differ by a fifth of a standard error. R1's own measure
decides. Uptake is 0.0501 ± 0.0150 (0.0375 to 0.0626), and the tier brings `3.8 u` = 19% of the default design's
revenue, as at hub #23.

Uptake under every preset at the final constants, subscribers per reported daily active: engagement ranking 0.050,
chronological 0.107, Quality and bridging 0.124, calm by design 0.105, subscription 0.126, engagement-paid creators
0.016, integrity 0.087, most engaging 0.053. Four presets now lie above R2's band, which names only the default design
(two at hub #23).

`living_income` at the final constants, on the control's grid of 0.005: the engagement-paid creators preset pays a
living to 0.416 ± 0.017 of Creators at 0.01, 0.252 ± 0.027 at 0.015 and **0.176 ± 0.016** at 0.02. 0.02 lies closest
to 0.21 (by 0.034, against 0.042 at 0.015); at hub #23's final defaults 0.015 gave 0.246. The share falls steeply
across one step of the grid, as before. Nothing in the default design or the facts' designs reads `living_income`: the
default design is bit for bit the same at 0.015 and 0.02.

Targets at the fixed point (`time_cost` 0.06, opening factor 0.15, price 1.91, uptake scale 0.0695, `living_income`
0.02, one session a day, `exposure_contagion` 0.28), under the default design unless named:

| Target (section 13, 13.1, 13.2) | Measured | Band | Verdict |
| --- | --- | --- | --- |
| User share after 365 days | 0.468 ± 0.036 (0.438 to 0.499; lowest seed 0.422) | 0.4 to 0.9 | holds |
| Toxic impression share | 0.209 ± 0.048 (0.169 to 0.249) | 0.03 to 0.2 | fails on the seed mean |
| Outrage share of posts | 0.290 to 0.351: +0.062 (0.043 to 0.080) | rises, below 0.5 | holds |
| Harm cut at a moderate engagement cost | Q&B: harm -83%, engagement -17% | judgement | holds |
| Lead reverses (weak habit) | 1.06 in the first 30 days, 0.68 (0.63 to 0.73) in the last 95 | judgement | holds |
| R2, uptake per reported daily active | 0.0501 ± 0.0150 (0.0375 to 0.0626) | 0.01 to 0.1 (0.05) | fitted |
| R1, price from revenue per daily active | 1.909 against the price of 1.91 | point target | fitted |
| Creators living, engagement-paid creators | 0.176 ± 0.016 at 0.02 | closest to 0.21 | fitted |
| Fact 6 | 0.066 (0.011 to 0.122) at `time_cost` 0.06 | closest to 0.060 | fitted |
| Fact 7 | time -0.166, sessions -0.322, wellbeing -0.002 | 13.4 | holds |

- The toxic share fails. Its seed mean lies above the band's top (0.209 against 0.20) and its interval reaches across
  it; three of the eight seeds lie above 0.2 (0.225, 0.269 and 0.285). Lab #38's contagion raised it from 0.180, and
  no constant moved by the fixed point acts on it. No in-sample rule names a constant that would bring it back into
  the band, so none was tuned to rescue it; the failure is recorded here and in section 16. Under the integrity preset
  the toxic share is 0.105 ± 0.019.
- A follow-up recommendation, as lab #32 did for misinformation: calibrate the prevalence of toxicity to the field.
  Guess et al. (2023) estimated uncivil content at 3.2% of Facebook feeds and 1.6% of Instagram's (in-sample; the lab's
  `exports/research-recs/notes.md`, A), against 10.5% toxic impressions under the integrity preset, the realistic ranked
  feed. A target and a rule fixed before tuning would name the constant (the hostile styles' toxicity profiles, 4.1,
  are the counterpart of lab #32's truth profiles) and how the model's toxicity above 0.5 maps onto a classifier's
  label of incivility. It would likely bring the default design's toxic share back into the band, but that is a
  consequence to check, not the target.
- The Outrage share of posts rises by more than at hub #23 (0.018), because the contagion carries most of the rise
  (fact 2, 15): without it (`exposure_contagion` 0) the rise is 0.019. It ends at 0.351, below one half.
- The trade-off. Quality and bridging cuts the harm index by 83% (0.353 to 0.061) for 17% of the engagement index (0.152
  to 0.127), and ends the year with 0.157 more of society as users (0.129 to 0.185). In the default world the
  Engagement ranking's lead in engagement grows over the year, from 1.13 (1.11 to 1.14) in the first 30 days to 1.19
  (1.17 to 1.22) in the last 95; in the weak-habit world (`habit_gain` 0.01, `reputation_sensitivity` 5,
  `harassment_exit` 0.15) it reverses, from 1.06 (1.05 to 1.07) to 0.68 (0.63 to 0.73), with 0.223 fewer of society as
  users over the last 95 days (0.192 to 0.253).
- Against hub #23's final defaults, under the default design: the user share over the summary window is 0.499 (0.526),
  the Outrage share of impressions 0.529 (0.468), the harm index 0.353 (0.408), with misinformation five times rarer,
  the engagement index 0.152 (0.153) and users' wellbeing 0.553 (0.568).
- The checking habits world, rerun at these constants (its table above): T3 15.15 sessions per daily active, T1
  0.111, the regretted share 0.482; fact 2 and fact 6 still fail there, and fact 3's new toxic switch check fails too.

**The fixed point after lab #40 (2026-11-27).** Lab #40 lowered Outrage's toxicity from 0.35 to 0.30 (4.1, 13.1).
Then, in the order fixed on the issue before any tuning, by the existing rules: `exposure_contagion` by its causal
relative risk (lab #38's block above), V1's and V3's doses as manipulation checks (`validation.rs`, as lab #31 set
them), and the constants of the fixed point above, `time_cost` by fact 6, fact 7's opening factor, the uptake scale by
R2, the price by R1 and `living_income`, repeated until no constant moved (at most four rounds); then lab #44's check of
`polarisation_rate` (13.1 and below). Checked, not tuned: every target at the head of section 13, the facts, the
headline claims H1 to H8 and the scenarios' premises. V1 to V10 were not looked at while tuning: the doses were read
from the dose lines alone. Every number in this block is a full-size run (`N = 2,000`, 365 days, seeds 1 to 8), a
summary-window mean ± the standard deviation across seeds, with 95% t-intervals where they decide; the outputs are in
the lab's gitignored `exports/recs3-fixpoint/`. The start was the fixed point above with lab #40's profile, where
uptake under the default design had fallen from 0.0501 to 0.0323 and fact 6's effect at `time_cost` 0.06 had risen
from 0.066 to 0.126.

The contagion. At Outrage 0.30 the causal relative risk is 1.593 (0.037) at 0.28, against 1.568 at 0.27 and 1.617 at
0.29 (1.601 at the start, before lab #40), so `exposure_contagion` stays 0.28, nearest 1.6 on the grid of 0.01. At the
final constants it gives 1.591 (0.030), against 1.566 at 0.27 and 1.612 at 0.29, and still stays. Beside it, not tuned:
the mean per-author ratio is 2.17 (0.04) and the observational day-level risk ratio 3.44 (0.36).

The doses, on lab #31's grids, nearest their targets. After lab #40, before the fixed point: V1's penalty 0.27, 0.28
and 0.29 gave -0.306, -0.322 and -0.330, so it moved to 0.29; V3's threshold 0.54, 0.56 and 0.58 gave 0.115, 0.073 and
0.035, so it stayed at 0.56. The fixed point then moved V1's dose by about 0.03, and both were searched again at the
final constants: V1's 0.25 to 0.3 gave -0.316, **-0.327** at 0.26, -0.339, -0.355, -0.363 and -0.378, so the penalty is
0.26 (95% interval -0.395 to -0.259); V3's 0.54, 0.56 and 0.58 gave 0.114, **0.073** and 0.035, so the threshold stays
0.56 (0.0727, 0.0652 to 0.0801). The search records are in `validation.rs` beside the constants.

| Round | `time_cost` | Fact 6 | Fact 7, sessions | Uptake scale (R2) | Price (R1) | `living_income` |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 0.035 | 0.060 (0.019 to 0.101) | -0.316 (-0.341 to -0.291), pass | 0.097: 0.0499 | 1.99 | 0.025: 0.195 |
| check | 0.035 | 0.059 (0.016 to 0.103) | -0.319 (-0.345 to -0.292), pass | 0.097: 0.0499 | 1.992 | 0.025 |

- Round 1. Fact 6's coarse scan gave -0.030 at 0, 0.042 at 0.02, 0.099 at 0.05, 0.126 at 0.06 and 0.154 at 0.07, and the
  fine grid 0.054 at 0.03, **0.060 at 0.035**, 0.086 at 0.04, 0.097 at 0.045, 0.115 at 0.055 and 0.135 at 0.065, so
  `time_cost` moved from 0.06 to 0.035 (0.0000 from the target, 0.06003, against 0.006 and 0.026). Fact 7 held there
  (time -0.162, sessions -0.316, wellbeing -0.002), so the opening factor stayed at 0.15. The uptake scale moved on R2's
  grid of 0.0005 (0.0695: 0.0365, 0.09: 0.0468, 0.095: 0.0491, 0.096: 0.0494, 0.0965: 0.04989,
  **0.097: 0.04994**, 0.0975: 0.05011, 0.098: 0.0504, 0.1: 0.0512). R1 at the old price of 1.91 gave 1.976; but the
  price is also uptake's reference price, so under the default design a run at another default price differs only in the
  revenue columns (checked: every other daily column equal), and the tier's revenue grows with the price: R1 gives 1.990
  at 1.98 and 1.992 at 1.99, so 1.99 is the price that reproduces itself on the grid of 0.01. `living_income` moved
  to 0.025 (below).
- The check, at the final constants. Fact 6 gave 0.049 at 0.03, 0.059 at 0.035 and 0.074 at 0.04 (the uptake scale
  moved it by 0.001), fact 7 held, and R1, R2 and `living_income` hold, measured there; the default design and the
  creators preset are bit for bit the runs of round 1. No constant moved.

Fact 6's paired effect under the integrity preset, mean ± the standard deviation of the per-seed effect (round 1's grid,
at the uptake scale 0.0695; the rows 0.15, 0.2 and 0.3 are the failing worlds at the final constants, 13.4):

| `time_cost` | Effect (SD) | 95% interval |
| --- | --- | --- |
| 0 | -0.030 ± 0.061 | -0.081 to 0.022 |
| 0.02 | 0.042 ± 0.063 | -0.011 to 0.095 |
| 0.03 | 0.054 ± 0.065 | 0.000 to 0.108 |
| **0.035** | 0.060 ± 0.049 | 0.019 to 0.101 |
| 0.04 | 0.086 ± 0.066 | 0.031 to 0.141 |
| 0.045 | 0.097 ± 0.072 | 0.037 to 0.158 |
| 0.05 | 0.099 ± 0.070 | 0.041 to 0.158 |
| 0.055 | 0.115 ± 0.054 | 0.070 to 0.160 |
| 0.06 | 0.126 ± 0.084 | 0.056 to 0.196 |
| 0.065 | 0.135 ± 0.077 | 0.071 to 0.199 |
| 0.07 | 0.154 ± 0.065 | 0.100 to 0.208 |
| 0.15 | 0.341 ± 0.087 | 0.268 to 0.414 |
| 0.2 | 0.458 ± 0.069 | 0.401 to 0.516 |
| 0.3 | 0.822 ± 0.135 | 0.710 to 0.935 |

Lab #40 moved the effect at 0.06 from 0.066 to 0.126: with milder Outrage posts fewer are demoted, feeds hold more
Outrage and less reflective value per impression (0.130 to 0.092 under the integrity preset), and a break is worth
more. The effect rises by about 0.025 per 0.01 of `time_cost` and the 8-seed mean has a standard error of about 0.02,
so the rule fixes `time_cost` to within about 0.01, as before.

R1 and R2 at the final constants. The default design earns 12.58 a day, 10.16 from ads and 2.42 from the tier, over 720
reported daily actives: 3.8 times the revenue per daily active over 30 days is 1.992 (the mean of the per-seed values
1.988, standard error 0.041); the closed form of hub #23's final block, with `a` = 0.01411 and `u` = 0.0499, gives
1.986, which also rounds to 1.99. Uptake is 0.0499 ± 0.0231 (0.0306 to 0.0692), and the tier brings `3.8 u` = 19% of the
default design's revenue, as before. Uptake under every preset, subscribers per reported daily active: engagement
ranking 0.050, chronological 0.148, Quality and bridging 0.174, calm by design 0.140, subscription 0.176,
engagement-paid creators 0.012, integrity 0.112, most engaging 0.069. Five presets lie above R2's band, which names only
the default design (four before).

`living_income` at the final constants, on the control's grid of 0.005: the engagement-paid creators preset pays a
living to 0.343 ± 0.023 of Creators at 0.015, 0.262 ± 0.036 at 0.02, **0.195 ± 0.029** at 0.025 and 0.139 ± 0.022 at
0.03. 0.025 lies closest to 0.21 (by 0.015, against 0.052 at 0.02).

Lab #44, fact 3's polarisation margin and `polarisation_rate`'s rule. At the final constants the polarisation check's
relative difference at days 80 to 90 is 0.044 ± 0.009 (signed interval -0.051 to -0.037) against its bound of 0.05, a
margin of 0.006 on the seed mean, and the check is undecided: its interval reaches past the bound (at the fixed point
above 0.037 ± 0.007, -0.043 to -0.032, pass, a margin of 0.013). The rule of 13.1 rescaled `polarisation_rate` per
impression so that polarisation does not saturate within months, and it still holds: under the default design
society's polarisation goes from 0.421 on day 0 to 0.442 on day 90, 0.480 on day 180 and 0.542 on the last day (0.516
at the fixed point above), the users' mean never exceeds 0.611 on any day of any seed, and under the integrity preset it
reaches 0.468. Nothing near saturation moves the constant, so it stays at 0.00015; no refit.

Targets at the fixed point after lab #40 (Outrage toxicity 0.30, `exposure_contagion` 0.28, `time_cost` 0.035, opening
factor 0.15, price 1.99, uptake scale 0.097, `living_income` 0.025, one session a day), under the default design unless
named:

| Target (section 13, 13.1, 13.2) | Measured | Band | Verdict |
| --- | --- | --- | --- |
| Toxic share, integrity preset (lab #40) | 0.0433 ± 0.0133 (0.0322 to 0.0544) | 0.022 to 0.042 | above on the mean |
| User share after 365 days | 0.511 ± 0.042 (0.476 to 0.546; lowest seed 0.456) | 0.4 to 0.9 | holds |
| Toxic impression share | 0.131 ± 0.045 (0.094 to 0.169) | 0.03 to 0.2 | holds |
| Outrage share of posts | 0.304 to 0.395: +0.091 (0.072 to 0.110) | rises, below 0.5 | holds |
| Harm cut at a moderate engagement cost | Q&B: harm -83%, engagement -24% | judgement | holds |
| Lead reverses (weak habit) | 1.067 in the first 30 days, 0.814 in the last 95 | judgement | holds |
| Causal relative risk of hostile posts (lab #38) | 1.591 ± 0.030 at 0.28 | 1.4 to 1.8 (1.6) | fitted |
| R2, uptake per reported daily active | 0.0499 ± 0.0231 (0.0306 to 0.0692) | 0.01 to 0.1 (0.05) | fitted |
| R1, price from revenue per daily active | 1.992 against the price of 1.99 | point target | fitted |
| Creators living, engagement-paid creators | 0.195 ± 0.029 at 0.025 | closest to 0.21 | fitted |
| Fact 6 | 0.059 (0.016 to 0.103) at `time_cost` 0.035 | closest to 0.060 | fitted |
| Fact 7 | time -0.162, sessions -0.319, wellbeing -0.002 | 13.4 | holds |

- Lab #40's own target. The profile was chosen at 0.0418, 0.0002 inside the band's top, and the refits of the fixed
  point, which act on everything a person sees, moved it to 0.0433, 0.0013 above it; the interval contains 3.2%, and one
  seed of eight (0.074) carries most of the excess (the other seven lie between 0.033 and 0.046). The rule of lab #40
  orders the refits after the profile and does not repeat the profile's grid, so nothing was retuned; a run at Outrage
  0.29 with the final constants, a supplementary line, gives 0.0427 ± 0.0165, also above the band, since the seeds'
  spread (a standard error of about 0.005) is wider than the band's last hundredth. Recorded here and in section 16.
- The default design's toxic share, 0.131, lies inside section 13's 3% to 20% again (0.209 at the fixed point above);
  it was checked, not tuned. Under the default design toxic posts come almost wholly from Outrage (0.131 of 0.131), and
  0.012 from bots (0.069 before lab #40).
- The Outrage share of posts rises by more than before (0.062 at the fixed point above), because the filter removes
  fewer of the milder Outrage posts; it ends at 0.395, below one half. Under the integrity preset it rises by 0.055.
- The trade-off. Quality and bridging cuts the harm index by 83% (0.327 to 0.057, row 20) for 24% of the engagement
  index (0.174 to 0.133; 17% at the fixed point above), and ends the year with 0.128 more of society as users over the
  last 95 days (0.101 to 0.155). The engagement ranking's lead in engagement grows in the default world, from 1.134 in
  the first 30 days (row 12) to 1.306 in the last 95 (row 13), and in the weak-habit world it reverses, from 1.067
  (row 14) to 0.814 (row 15: -0.019, -0.023 to -0.014), with 0.179 fewer of society as users (0.150 to 0.208).
- Against the fixed point above, under the default design: the user share over the summary window is 0.538 (0.499), the
  Outrage share of impressions 0.611 (0.529), the harm index 0.327 (0.353), the engagement index 0.174 (0.152), users'
  wellbeing 0.548 (0.553) and society's polarisation 0.525 (0.503); the lower `time_cost` leaves each day on the
  platform worth more, and the milder Outrage posts are removed less; the two were not taken apart.
- The facts (13.4): twelve of the fourteen required checks pass and two are undecided, fact 3's polarisation check
  (above) and fact 6; none fails. Fact 2's learning check now passes (0.051). The headline claims H1 to H8 all hold at
  the default world on 8 seeds (`incentive robustness --battery headline --worlds 0 --seeds 8`): H3's strict classifier
  keeps 0.069 of the toxic share for 12.9 times the wrongful sanctions, and H8's see-less penalty raises the harm index
  by 0.075 (row 6: +0.018 to +0.132). Every scenario's known solution passes and every naive attempt fails at full size
  (13.5's table in the report); the toxicity spiral's baseline still has 10.9 harassment events per 1,000 users, and a
  classifier threshold of 0.3 alone still solves it (3.02 against a threshold of 5.43, margin +2.41, +1.85 to +2.97);
  the misinformation surge's baseline shows 0.062 misinformation impressions (0.072 before), so its premise holds.
- The checking habits world was not rerun at these constants.

**Lab #50 (2026-11-28).** At the constants above the integrity preset's toxic share on seeds 1 to 16 was 0.0428
± 0.0114, above the band's top of 4.2%, so by a rule fixed on the issue before that run lab #40's profile step was
repeated once: Outrage's toxicity moved from 0.30 to 0.28 (4.1, 13.1). Then, in lab #40's order and by the existing
rules: `exposure_contagion` by its causal relative risk, the constants of the fixed point (`time_cost` by fact 6, fact
7's opening factor, the uptake scale by R2, the price by R1, `living_income`), and V1's and V3's doses as manipulation
checks at the final constants; then the integrity preset's toxic share on 16 seeds, recorded whatever it showed, and the
checks of every target at the head of section 13, the facts, H1 to H8 and the scenarios. The fixed point did not
converge: it alternated between two states, and a rule fixed on the issue before any further run broke the cycle
(below). V1 to V10 were not looked at while tuning: the doses were read from the dose lines alone. Every number in this
block is a full-size run (`N = 2,000`, 365 days, seeds 1 to 8 unless named), a summary-window mean ± the standard
deviation across seeds, with 95% t-intervals where they decide; the outputs are in the lab's gitignored
`exports/recs5/`.

The contagion. At Outrage 0.28 the causal relative risk is 1.562 (0.035) at 0.27, 1.582 (0.043) at 0.28 and 1.607
(0.039) at 0.29, so `exposure_contagion` moves from 0.28 to 0.29, nearest 1.6 on the grid of 0.01. At the final
constants it gives 1.608 (0.040), against 1.581 at 0.28 and 1.628 at 0.30, and stays. Beside it, not tuned: the mean
per-author ratio is 2.22 (0.05) and the observational day-level risk ratio 3.36 (0.33). Its range to explore follows
lab #38's rule, from off to twice the default, now 0 to 0.58 (11).

The fixed point, from `time_cost` 0.035, uptake scale 0.097, price 1.99 and `living_income` 0.025, on the grids of the
block above:

| Round | `time_cost` | Fact 6 | Fact 7, sessions | Uptake scale (R2) | Price (R1) | `living_income` |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 0.03 | 0.064 (0.024 to 0.104) | -0.314 (-0.332 to -0.297), pass | 0.1235: 0.0498 | 2.02 or 2.03 | 0.025: 0.209 |
| 2 | 0.02 | 0.054 (-0.007 to 0.114) | -0.312 (-0.324 to -0.299), pass | 0.1155: 0.0500 | 2.02 | 0.025: 0.231 |
| 3 | 0.03 | 0.068 (0.024 to 0.111) | -0.313 (-0.324 to -0.301), pass, at 0.02 | 0.1235: 0.0498 | as round 1 | 0.025 |
| 4 | 0.02 | as round 2 | as round 2 | 0.1155 | 2.02 | 0.025 |

- Round 1. Fact 6 gave 0.050 at 0.02, 0.053 at 0.025, **0.064 at 0.03**, 0.074 at 0.035 and 0.090 at 0.04, so
  `time_cost` moved from 0.035 to 0.03. Fact 7 held there (time -0.158, sessions -0.314, wellbeing -0.004), so the
  opening factor stayed at 0.15. The uptake scale moved on R2's grid of 0.0005
  (0.097: 0.0386, 0.11: 0.0449, 0.12: 0.0486, 0.123: 0.04961, **0.1235: 0.04980**, 0.124: 0.05021, 0.1245: 0.0504). R1,
  the ratio of the means, gave 2.019 at the old price of 1.99, 2.023 at 2.01, 2.025 (2.0246) at 2.02 and 2.027 (2.0265)
  at 2.03: two prices reproduce themselves on the grid of 0.01; runs at different default prices differ only in the
  revenue columns (checked). `living_income` stayed at 0.025 (0.277 at 0.02, **0.209** at 0.025, 0.170 at 0.03).
- Round 2, at `time_cost` 0.03 and uptake scale 0.1235. Fact 6 gave 0.002 at 0, 0.029 at 0.01, 0.028 at 0.015, **0.054
  at 0.02**, 0.049 at 0.025, 0.072 at 0.03 and 0.077 at 0.035, so `time_cost` moved to 0.02; fact 7 held (-0.156,
  -0.312, -0.004). The uptake scale moved to 0.1155 (0.112: 0.0487, 0.114: 0.0497, 0.115: 0.04979,
  **0.1155: 0.04998**, 0.116: 0.0503, 0.12: 0.0518), R1 gave 2.020 at 2.02, and `living_income` stayed (0.289,
  **0.231**, 0.178).
- Round 3, at `time_cost` 0.02 and uptake scale 0.1155. Fact 6 gave 0.023 at 0.015, 0.047 at 0.02, 0.049 at 0.025 and
  **0.068 at 0.03**, so `time_cost` moved back to 0.03; fact 7 held (-0.159, -0.313, -0.004, measured before the
  move, at 0.02; at 0.03 it is round 1's state, where it held, and it was rechecked at the final constants). At 0.03
  the default design's runs are round 1's in every column but revenue (checked at 0.123, 0.1235 and 0.124), so the
  uptake scale returned to 0.1235 and `living_income` stayed: round 1's state again. Fact 6 does not read the price
  (checked: equal at 2.02 and 2.03), so a fourth round repeats round 2 exactly. The rule's four rounds ended without a
  fixed point.

The cause: fact 6 is flat from 0.02 to 0.03 (0.047 to 0.072) within the 8-seed noise (a standard error of about 0.02),
and the move of the uptake scale between 0.1155 and 0.1235 shifts the whole grid by up to 0.008, enough to swap the
nearest point. The rule that broke the cycle, fixed on lab #50 before any further run: fact 6 on seeds 1 to 16 at
`time_cost` 0.015 to 0.040 on the grid of 0.005, all at the cycle's midpoint uptake scale 0.1195 and price 2.02; a
least-squares line of the effect against `time_cost` over the six points; the grid value nearest its crossing of 0.060;
at that value the uptake scale, the price and `living_income` refitted once each and fact 7 rechecked, a tie of the
price on its grid going to the value nearer the continuous fixed point; no further round. Fact 6 on 16 seeds, paired
effect ± the standard deviation of the per-seed effect:

| `time_cost` | Effect (SD) | 95% interval |
| --- | --- | --- |
| 0.015 | 0.020 ± 0.053 | -0.008 to 0.048 |
| 0.02 | 0.040 ± 0.070 | 0.003 to 0.078 |
| 0.025 | 0.048 ± 0.066 | 0.012 to 0.083 |
| **0.03** | 0.060 ± 0.047 | 0.035 to 0.085 |
| 0.035 | 0.065 ± 0.064 | 0.030 to 0.099 |
| 0.04 | 0.080 ± 0.057 | 0.049 to 0.111 |

The line rises by 0.022 per 0.01 of `time_cost` (intercept -0.0085, residuals within 0.005) and crosses 0.060 at 0.0311,
so `time_cost` is 0.03 (0.0011 from the crossing, against 0.0039 for 0.035). At 0.03 the refits: the uptake scale stays
at 0.1235 (round 1's grid, which the final default design reproduces in every column); R1 gives 2.0246 at 2.02
and 2.0265 at 2.03, both of which round to themselves, the continuous fixed point is 2.026, so the price is 2.03 (the
closed form of hub #23's final block, with `a` = 0.01437 and `u` = 0.0498, gives 2.021); `living_income` stays at 0.025
(0.277, **0.209**, 0.170); fact 7 holds (time -0.162, sessions -0.319, wellbeing -0.003), so the opening factor stays
at 0.15. Fact 6 at the final constants on 16 seeds is 0.0603 ± 0.0484 (0.0345 to 0.0861), a pass; on seeds 1 to 8 0.072
(0.029 to 0.115), a pass.

The doses, on lab #31's grids, nearest their targets, at the final constants: V1's penalties of 0.25, 0.26, 0.27
and 0.28 gave -0.295, -0.315, **-0.325** and -0.338, so the penalty moves from 0.26 to 0.27 (-0.3254, 95% interval
-0.398 to -0.252); V3's thresholds of 0.54, 0.56 and 0.58 gave 0.106, **0.069** and 0.033, so the threshold stays
at 0.56 (0.0689, 0.0602 to 0.0776). The search records are in `validation.rs` beside the constants.

R1 and R2 at the final constants. The default design earns 13.15 a day, 10.63 from ads and 2.52 from the tier, over 740
reported daily actives: 3.8 times the revenue per daily active over 30 days is 2.027 (the mean of the per-seed
values 2.024, standard error 0.049). Uptake is 0.0498 ± 0.0250 (0.0289 to 0.0707). Lab #50's uptake scale left its
range to explore, 0.01 to 0.12, written for hub #23's defaults, so lab #31's rule rescaled that range and the price's
before the next robustness run (11).

The 16-seed measurement, at the final constants: the integrity preset's toxic share is **0.0301 ± 0.0089** (0.0254
to 0.0348; seeds from 0.0203 to 0.0514), inside the band of 2.2% to 4.2%, and 0.0343 ± 0.0100 (0.0260 to 0.0427) on
seeds 1 to 8. The 16-seed mean is marked moving: it changes over the summary window by more than 10% of its mean. By
source, on seeds 1 to 8: Outrage posts 0.0340 and Attacks 0.0004, bots 0.0053 and people 0.0291.

Targets at the constants of lab #50 (Outrage toxicity 0.28, `exposure_contagion` 0.29, `time_cost` 0.03, opening
factor 0.15, price 2.03, uptake scale 0.1235, `living_income` 0.025, one session a day), under the default design unless
named:

| Target (section 13, 13.1, 13.2) | Measured | Band | Verdict |
| --- | --- | --- | --- |
| Toxic share, integrity preset, 16 seeds (lab #50) | 0.0301 ± 0.0089 (0.0254 to 0.0348) | 0.022 to 0.042 | holds |
| User share after 365 days | 0.520 ± 0.033 (0.493 to 0.548; lowest seed 0.476) | 0.4 to 0.9 | holds |
| Toxic impression share | 0.107 ± 0.027 (0.084 to 0.130) | 0.03 to 0.2 | holds |
| Outrage share of posts | 0.310 to 0.420: +0.110 (0.095 to 0.126) | rises, below 0.5 | holds |
| Harm cut at a moderate engagement cost | Q&B: harm -83%, engagement -26% | judgement | holds |
| Lead reverses (weak habit) | 1.073 in the first 30 days, 0.838 in the last 95 | judgement | holds |
| Causal relative risk of hostile posts (lab #38) | 1.608 ± 0.040 at 0.29 | 1.4 to 1.8 (1.6) | fitted |
| R2, uptake per reported daily active | 0.0498 ± 0.0250 (0.0289 to 0.0707) | 0.01 to 0.1 (0.05) | fitted |
| R1, price from revenue per daily active | 2.027 against the price of 2.03 | point target | fitted |
| Creators living, engagement-paid creators | 0.209 ± 0.031 at 0.025 | closest to 0.21 | fitted |
| Fact 6, 16 seeds | 0.060 (0.035 to 0.086) at `time_cost` 0.03 | line's crossing of 0.060 | fitted |
| Fact 7 | time -0.162, sessions -0.319, wellbeing -0.003 | 13.4 | holds |

- Lab #50's own target. The profile was chosen at 0.0354 on seeds 1 to 8; after the refits the share is 0.0343 there
  and 0.0301 on 16 seeds, both inside the band; the seeds still scatter widely (one seed of eight, 0.051, carries much
  of the 8-seed mean). There is no third step: the 16-seed figure is the record.
- The default design's toxic share, 0.107, lies inside section 13's 3% to 20% (0.131 at the block above); it was
  checked, not tuned, and comes almost wholly from people's Outrage posts (0.107 from Outrage, 0.004 from bots).
- The Outrage share of posts rises by more than before (0.091 at the block above), because the filter removes fewer of
  the milder Outrage posts and the contagion is stronger; it ends at 0.420, below one half.
- The trade-off. Quality and bridging cuts the harm index by 83% (0.315 to 0.054, row 20) for 26% of the engagement
  index (0.182 to 0.134), and ends the year with 0.125 more of society as users over the last 95 days (0.107 to 0.142).
  The engagement ranking's lead in engagement grows in the default world, from 1.137 in the first 30 days (row 12)
  to 1.351 in the last 95 (row 13), and in the weak-habit world it reverses, from 1.073 (row 14) to 0.838 (row 15:
  -0.016, -0.021 to -0.012), with 0.174 fewer of society as users (0.143 to 0.204).
- Against the block above, under the default design: the user share over the summary window is 0.548 (0.538), the
  Outrage share of impressions 0.654 (0.611), the harm index 0.315 (0.327), the engagement index 0.182 (0.174), users'
  wellbeing 0.542 (0.548) and society's polarisation 0.533 (0.525).
- The facts (13.4): twelve of the fourteen required checks pass and two are undecided, fact 1's outrage check
  (0.578, 0.539 to 0.617, against its upper bound of 0.6) and fact 3's polarisation check (0.046, a margin of 0.004 to
  its bound); none fails. Fact 6 now passes on its interval. The headline claims H1 to H8 all hold at the default world
  on 8 seeds (`incentive robustness --battery headline --worlds 0 --seeds 8`): H3's strict classifier keeps 0.079 of the
  toxic share for 13.1 times the wrongful sanctions, and H8's see-less penalty raises the harm index by 0.045 (row 6:
  +0.007 to +0.084). Every scenario's known solution passes and every naive attempt fails at full size (13.5's table in
  the report); the toxicity spiral's baseline has 11.1 harassment events per 1,000 users, and a classifier threshold
  of 0.3 alone still solves it (2.84 against a threshold of 5.55, margin +2.71, +2.30 to +3.13); the misinformation
  surge's baseline shows 0.058 misinformation impressions (0.062 before), so its premise holds.
- The tests. By a rule fixed on lab #50, a facts integration test that fails at its test size while its fact passes at
  full size takes the smallest larger size the integration tests already use, with the band and the seeds unchanged:
  fact 3's test moved from `N = 1,000` to fact 6's `N = 2,000` for 365 days (its toxic ratio 0.460 at 1,000, below its
  bound of 0.5, and 0.677 at 2,000; 0.696 at full size), and fact 4's test holds at its size (0.848 against its bound
  of 0.85).
- The checking habits world was not rerun at these constants, nor lab #44's check of `polarisation_rate`.

**Round 6, the order within a day and the refits (lab #70, 2026-11-29).** Lab #69 fixed the order of posts within a
day (6.2), so every constant fitted under the old order was refitted, by rules fixed on lab #70 before the runs and in
lab #40's order: the integrity preset's toxic share against its band (the profile step, only if it left the band), the
contagion by its causal relative risk, the constants of the fixed point (`time_cost` by fact 6, fact 7's opening
factor, the uptake scale by R2, the price by R1, `living_income`), V1's and V3's doses on their dose lines alone,
lab #44's check of `polarisation_rate`, and the integrity preset's toxic share on 16 seeds, recorded whatever it
showed.
V1 to V10 were not looked at while tuning. Every number in this block is a full-size run (`N = 2,000`, 365 days, seeds
1 to 8 unless named); the outputs are in the lab's gitignored `exports/recs7/`. Its harm numbers (the harm indices and
the harm cut in the targets' table) were measured before C4 (bot posts counted among wrongful sanctions) and were not
re-measured; 13.3 gives the presets' harm at the corrected index (Quality and bridging's cut is 87% there).

- The start, round 5's constants on the fixed order. The integrity preset's toxic share is 0.0412 (0.0128), Outrage
  posts 0.0408 and Attacks 0.0004, bots 0.0037 and people 0.0375 (under the old order bots gave 0.0053); the default
  design's toxic share 0.118; R2 0.0519; R1 2.038.
- The profile. 0.0412 lies inside the band of 2.2% to 4.2%, so Outrage's toxicity stays 0.28, as the rule says.
- The contagion. The causal relative risk is 1.565 at 0.28, 1.583 at 0.29, 1.610 at 0.30 and 1.626 at 0.31, so
  `exposure_contagion` moves from 0.29 to 0.30, nearest 1.6 on the grid of 0.01. Its range to explore stays 0 to 0.58
  (11).

The fixed point converged in four rounds, without the cycle-break rule of lab #50:

| Round | `time_cost` (fact 6) | Uptake scale (R2) | Price (R1) | `living_income` |
| --- | --- | --- | --- | --- |
| 1, from 0.03, 0.1235, 2.03 | 0.065 (0.046) | 0.1505 (0.05012) | 2.04 (2.0351) | 0.025 (0.228) |
| 2 | 0.07 (0.070) | 0.148 (0.04997) at 2.04 | 2.03 (2.0326) | 0.025 (0.226) |
| 3 | 0.07 (0.070) | 0.1475 (0.05003) at 2.03 | 2.03 (2.0322) | 0.025 (0.229) |
| 4 | 0.07 (0.069) | as round 3 | as round 3 | as round 3 |

- Round 1. Fact 6 gave -0.050 at 0.03, -0.023 at 0.04, 0.009 at 0.05, 0.041 at 0.06, **0.046 at 0.065**, 0.082 at
  0.07 and 0.098 at 0.08, so `time_cost` moved from 0.03 to 0.065, nearest 0.060 on the grid of 0.005. Fact 7 passed,
  so the opening factor stayed at 0.15. R2 moved the uptake scale to 0.1505 (0.05012); of the prices tried only 2.04
  reproduced itself (2.0351), so the price moved to 2.04; `living_income` stayed at 0.025 (0.228).
- Round 2. Fact 6 gave 0.035 at 0.06, 0.048 at 0.065 and **0.070 at 0.07**, so `time_cost` moved to 0.07. R2 at the
  price of 2.04 gave 0.148 (0.04997); only 2.03 reproduced itself (2.0326), so the price returned to 2.03;
  `living_income` stayed (0.226).
- Round 3. Fact 6 gave 0.048 at 0.065, **0.070 at 0.07** and 0.077 at 0.075, so `time_cost` stayed. R2 at 2.03 gave
  0.04996 at 0.147, **0.05003 at 0.1475** and 0.05009 at 0.148, so the uptake scale moved to 0.1475; R1 gave 2.0322 at
  2.03, which stays; `living_income` stayed (0.288 at 0.02, **0.229** at 0.025, 0.168 at 0.03).
- Round 4. Fact 6 gave 0.048 at 0.065, **0.069 at 0.07** and 0.079 at 0.075, and fact 7 passed: nothing moved.

The final constants: `exposure_contagion` 0.30, `time_cost` 0.07, `subscription_uptake` 0.1475; the price 2.03,
`living_income` 0.025, the opening factor 0.15, Outrage's toxicity 0.28 and Attack's 0.85 unchanged. The final build
reproduces round 3's default-design run byte for byte. The tier's revised ranges are kept, since 0.1475 lies inside
0.021 to 0.253 (11); the plausible ranges follow the defaults. Fact 6 at the final constants is 0.069 (0.012 to 0.125)
on seeds 1 to 8, undecided, and 0.0616 (0.0299 to 0.0933) on seeds 1 to 16, a pass. The order fix had lowered the
effect at 0.03 below 0, as round 5's diagnostic build had shown (-0.038 there, section 16), so the value of time more
than doubled to bring it back to the field's 0.060.

The doses, on the dose lines alone: V1's penalties of 0.23, 0.24, 0.25, 0.26 and 0.27 gave -0.316, **-0.333**,
-0.344, -0.359 and -0.370, so `V1_PENALTY` moves from 0.27 to 0.24 (-0.3329, -0.3636 to -0.3025); V3's thresholds of
0.52, 0.54 and 0.56 gave 0.126, 0.089 and **0.056**, so the threshold stays at 0.56 (0.0562, 0.0494 to 0.0631; the
grid of 0.02 cannot come closer to 0.07).

Lab #44's check of `polarisation_rate`, at the final constants under the default design: society's polarisation is
0.421 on day 0, 0.442 on day 90, 0.483 on day 180 and 0.557 on day 364, and the users' mean is at most 0.637 on any
day of any seed: no saturation within months, so `polarisation_rate` stays.

The 16-seed measurement, at the final constants: the integrity preset's toxic share is **0.0394 ± 0.0153** (seeds
from 0.0230 to 0.0763), inside the band of 2.2% to 4.2% on the mean (a t-interval of 0.031 to 0.048 reaches past its
top); Outrage posts 0.0389 and Attacks 0.0005, bots 0.0038 and people 0.0356. On the same seeds the preset's Outrage
share of impressions is 0.380, its harm index 0.317, its engagement index 0.157 and its user share 0.598.

Targets at the constants of round 6 (Outrage toxicity 0.28, `exposure_contagion` 0.30, `time_cost` 0.07, opening
factor 0.15, price 2.03, uptake scale 0.1475, `living_income` 0.025, one session a day, the fixed order within a day),
under the default design unless named:

| Target (section 13, 13.1, 13.2) | Measured | Band | Verdict |
| --- | --- | --- | --- |
| Toxic share, integrity preset, 16 seeds (lab #70) | 0.0394 ± 0.0153 | 0.022 to 0.042 | holds on the mean |
| User share after 365 days | 0.439 (0.400 to 0.478; lowest seed 0.385) | 0.4 to 0.9 | holds on the mean |
| Toxic impression share | 0.128 ± 0.037 | 0.03 to 0.2 | holds |
| Outrage share of posts | +0.144 (0.127 to 0.161), 0.451 in the summary window | rises, below 0.5 | holds |
| Harm cut at a moderate engagement cost | Q&B: harm -85%, engagement -23% | judgement | holds |
| Lead reverses (weak habit) | 1.071 in the first 30 days, 0.762 in the last 95 | judgement | holds |
| Causal relative risk of hostile posts (lab #38) | 1.610 at 0.30 | 1.4 to 1.8 (1.6) | fitted |
| R2, uptake per reported daily active | 0.05003 | 0.01 to 0.1 (0.05) | fitted |
| R1, price from revenue per daily active | 2.032 against the price of 2.03 | point target | fitted |
| Creators living, engagement-paid creators | 0.229 at 0.025 | closest to 0.21 | fitted |
| Fact 6 | 0.069 (0.012 to 0.125); 16 seeds 0.0616 (0.0299 to 0.0933) | nearest 0.060 | fitted |
| Fact 7 | time -0.160, sessions -0.319, wellbeing -0.002 | 13.4 | holds |

- The default design's toxic share, 0.128, lies inside section 13's 3% to 20% (0.107 at lab #50's constants); it was
  checked, not tuned. Its user share over the summary window is 0.477 (0.548), lower because a day on the platform
  costs more than twice as much; its harm index 0.345 (0.315), engagement index 0.163 (0.182) and Outrage share of
  impressions 0.679 (0.654).
- The facts (13.4), on 8 seeds: fact 1's direction 0.593 (0.547 to 0.638) passes, its size against the field, 8.48
  (7.67 to 9.78), fails as the known limit (since lab #73 a reported row, with fact 1's size passing in the field's
  designs, 13.4), and its reflective check passes (0.222); fact 2's rise is 0.144 (0.127
  to 0.161), undecided at its upper bound of 0.15, and its learning effect 0.103, a pass; fact 3's time check passes
  (0.566), its polarisation check, a known limit since this round, reads -0.039, its toxic ratio passes (0.771), its
  misinformation ratio, 1.091 (1.025 to 1.155), is undecided at its lower bound of 1.05 (1.085, 1.042 to 1.129, on 16
  seeds), and its day-90 row, reported only, is 0.044; facts 4, 5 and 7 pass; fact 6 is undecided on 8 seeds and
  passes on 16.
- The headline claims H1 to H7 and H9 hold at the default world on 8 seeds (`exports/recs7/final/headline.txt`, H9
  then against the outgoing `max-engagement`; 13.3 gives them against the new one). Every scenario's known solution
  passes and every naive attempt fails at the integration test's size and at full size (13.5).

### 13.3 Presets, comparisons and findings

The tables and findings of this section were measured at the constants of round 6 (13.2's last block; labs #69 and #70,
2026-11-29): the order within a day of lab #69 (6.2), Outrage's toxicity 0.28, `exposure_contagion` 0.30,
`time_cost` 0.07, the ad-free tier at a price of 2.03 with the uptake scale 0.1475, and `living_income` 0.025, with one
session a day and notifications' opening factor 0.15 as before. They come from the chain of lab #72, run with the runner
built on its own (`-p incentive-cli`, section 12; the lab's gitignored `exports/report-r10/report.md`). A finding that
moved is marked "moved", with its value at lab #50's constants (hub #28; that report is kept as the lab's gitignored
`exports/report-r8/report.md`, lab #40's as `exports/report-r6/report.md`, hub #25's as
`exports/atlas-r5/report/report.md`, hub #23's as `exports/report/report-v04.md` and v0.3's as `report-v03.md`). The Max
column (`max-engagement`) holds a new design again: the rule of 13.7 picks front design 64 of round 6's atlas. The
Coexist column is the preset `coexistence` (14.1), round 5's front design 34, new in the report. Most of the round's
changes come together, the order fix and the refits, so the runs here do not separate what each moved; round 5's
diagnostic build (section 16) sized the order alone at round 5's constants.

`incentive report`: seeds 1 to 8, `N = 2,000`, mean ± standard deviation across seeds, summary over the last 30% of the
run (110 days of 365, 30 of 90). ER is the engagement ranking, Q&B quality and bridging, Sub the subscription, Paid the
engagement-paid creators, Integrity the engagement ranking with integrity, Max the `max-engagement` preset, one of
the two designs level at the top in engagement (13.7), which the text below calls the most engaging design found, and
Coexist the coexistence design found. Observable metrics are marked (O), the rest are truth; `~` marks a metric still
moving in its window (section 9). Net revenue is ad and tier revenue minus creator payouts (8.3). Comparisons are
paired by seed; "row n" below is comparison n of the report, with its 95% interval. The harm rows (the harm index,
the harm index without polarisation and wrongful sanctions per 1,000 users, the harm index's fifth component before its
scale, 9.2, 9.3) and every comparison's harm cells come from round 9's regeneration of the report after C4 (lab #82;
the lab's gitignored `exports/report-r13/report.md`), whose wrongful sanctions count people's posts only (lab #81);
against round 8's report it changed those rows and nothing else, so every other row is round 6's, unchanged. The row
of wrongful sanctions was added by round 7's regeneration (lab #75; `exports/report-r11/report.md`). Harm values quoted
from earlier rounds (lab #50's and before, and round 6's where marked "before C4") predate C4 (bot posts counted among
wrongful sanctions) and were not re-measured.

Since round 7 (lab #75, the owner's rule) a design is said to do less or more harm than another only when all five
components of the harm index agree; otherwise the text names the components that move the other way. Statements
about the index itself (its value, its percentage cut, its ratio in a band check) stay, worded as the harm index. The
components of each preset against the engagement ranking, paired on seeds 1 to 8 with 95% intervals, at the corrected
index of round 9 (the lab's gitignored `exports/analysis-r13/harm-r13.txt`, second block; every verdict as in round 7's
`exports/analysis-r11/presets-components.txt`):

| Preset | Lower than ER | Higher than ER | Level |
| --- | --- | --- | --- |
| Chronological | all five | - | - |
| Quality and bridging | toxic, misinformation, polarisation, wrongful | - | harassment |
| Calm by design | toxic, harassment, polarisation | misinformation, wrongful | - |
| Subscription | toxic, misinformation, polarisation, wrongful | - | harassment |
| Engagement-paid creators | - | toxic, polarisation, wrongful | harassment, misinformation |
| Integrity | toxic, misinformation, polarisation | harassment, wrongful | - |
| Max | misinformation, wrongful | toxic, harassment, polarisation | - |
| Coexistence | all five | - | - |

Over 365 days:

| Metric | ER | Chrono | Integrity | Q&B |
| --- | --- | --- | --- | --- |
| Engagement index (O) | 0.163±0.006~ | 0.097±0.003~ | 0.157±0.004 | 0.126±0.003 |
| Harm index | 0.333±0.068~ | 0.060±0.015 | 0.258±0.041~ | 0.044±0.009~ |
| Harm index without polarisation | 0.271±0.058 | 0.071±0.017 | 0.276±0.039~ | 0.055±0.011~ |
| Discourse quality | 0.605±0.051~ | 0.815±0.006 | 0.780±0.026 | 0.878±0.008 |
| Benefit index | 0.385±0.017 | 0.425±0.002 | 0.427±0.008 | 0.435±0.002 |
| Benefit index without creators | 0.481±0.021 | 0.531±0.003 | 0.533±0.010 | 0.544±0.002 |
| Users in society | 0.477±0.041~ | 0.470±0.018~ | 0.598±0.014 | 0.628±0.010 |
| Human daily actives | 593±33~ | 471±17~ | 654±8 | 616±12 |
| Impressions (O) | 9796±358~ | 5849±192~ | 9444±268 | 7566±180 |
| Net revenue (O) | 11.83±1.64~ | 12.73±0.69~ | 17.43±0.66 | 18.54±0.33 |
| Toxic impressions | 0.128±0.037~ | 0.009±0.005 | 0.042±0.017 | 0.000±0.000 |
| Outrage impressions | 0.679±0.066 | 0.080±0.021 | 0.383±0.054 | 0.016±0.002 |
| Misinformation impr. | 0.024±0.002~ | 0.011±0.001 | 0.020±0.002 | 0.003±0.001 |
| Harassment per 1,000 | 3.89±1.13~ | 3.17±1.03~ | 9.05±1.56 | 3.38±0.96~ |
| Wrongful sanctions per 1,000 | 3.49±0.34~ | 0.881±0.115 | 7.50±0.82~ | 0.753±0.090~ |
| Outrage posts | 0.451±0.044 | 0.182±0.017 | 0.321±0.029 | 0.172±0.011 |
| Wellbeing, ever-users | 0.544±0.014 | 0.606±0.004 | 0.605±0.010 | 0.643±0.003 |
| Survey (O) | 0.545±0.008 | 0.512±0.005 | 0.549±0.007 | 0.536±0.005 |
| Polarisation | 0.537±0.023 | 0.423±0.005 | 0.458±0.012 | 0.387±0.003 |
| Informed non-users | 0.605±0.001 | 0.608±0.001 | 0.622±0.003 | 0.631±0.002 |
| Creators living | 0 | 0 | 0 | 0 |
| Harmful payouts | - | - | - | - |
| Bot engagement | 0.216±0.010 | 0.519±0.009 | 0.240±0.013 | 0.454±0.007 |

The other presets, with ER again for reference:

| Metric | ER | Calm | Sub | Paid | Max | Coexist |
| --- | --- | --- | --- | --- | --- | --- |
| Engagement index (O) | 0.163±0.006~ | 0.108±0.003 | 0.125±0.003 | 0.154±0.007~ | 0.283±0.008 | 0.236±0.006 |
| Harm index | 0.333±0.068~ | 0.163±0.023 | 0.037±0.009~ | 0.443±0.060~ | 0.445±0.062 | 0.069±0.014 |
| Harm index without polarisation | 0.271±0.058 | 0.189±0.023 | 0.046±0.011~ | 0.347±0.046 | 0.326±0.052 | 0.069±0.010 |
| Discourse quality | 0.605±0.051~ | 0.827±0.011 | 0.880±0.008 | 0.511±0.044~ | 0.510±0.048 | 0.872±0.014 |
| Benefit index | 0.385±0.017 | 0.455±0.003 | 0.469±0.003 | 0.394±0.015 | 0.402±0.016 | 0.437±0.005 |
| Benefit index without creators | 0.481±0.021 | 0.569±0.004 | 0.549±0.002 | 0.436±0.023 | 0.415±0.017 | 0.547±0.006 |
| Users in society | 0.477±0.041~ | 0.547±0.015 | 0.648±0.011 | 0.383±0.032~ | 0.596±0.031 | 0.747±0.012 |
| Human daily actives | 593±33~ | 515±13 | 626±14 | 517±26~ | 873±32 | 913±13 |
| Impressions (O) | 9796±358~ | 6450±174 | 7520±186 | 9216±390~ | 17008±475 | 14161±354 |
| Net revenue (O) | 11.83±1.64~ | 14.22±0.59~ | 10.64±0.28~ | 6.66±0.43~ | 5.47±0.65 | 21.69±0.39 |
| Toxic impressions | 0.128±0.037~ | 0.022±0.006 | 0.000±0.000 | 0.177±0.029~ | 0.171±0.035 | 0.019±0.003 |
| Outrage impressions | 0.679±0.066 | 0.194±0.028 | 0.012±0.001 | 0.841±0.053 | 0.753±0.046 | 0.246±0.029 |
| Misinformation impr. | 0.024±0.002~ | 0.026±0.002~ | 0.003±0.001 | 0.023±0.001~ | 0.014±0.001 | 0.011±0.001~ |
| Harassment per 1,000 | 3.89±1.13~ | 1.13±0.49 | 2.81±0.95~ | 3.98±0.98 | 8.63±1.84 | 1.96±0.34 |
| Wrongful sanctions per 1,000 | 3.49±0.34~ | 10.05±1.55 | 0.662±0.178 | 5.34±0.57~ | 0.120±0.024 | 0.912±0.113 |
| Outrage posts | 0.451±0.044 | 0.196±0.022 | 0.159±0.010 | 0.574±0.040 | 0.499±0.026 | 0.294±0.024 |
| Wellbeing, ever-users | 0.544±0.014 | 0.612±0.004 | 0.654±0.003 | 0.522±0.012 | 0.512±0.021 | 0.662±0.009 |
| Survey (O) | 0.545±0.008 | 0.522±0.006 | 0.539±0.005 | 0.550±0.011 | 0.606±0.020 | 0.523±0.010 |
| Polarisation | 0.537±0.023 | 0.432±0.007 | 0.384±0.003 | 0.588±0.027~ | 0.612±0.027 | 0.433±0.012 |
| Informed non-users | 0.605±0.001 | 0.607±0.001 | 0.638±0.002 | 0.601±0.001 | 0.605±0.002 | 0.616±0.003 |
| Creators living | 0 | 0 | 0.149±0.017 | 0.229±0.023~ | 0.351±0.023~ | 0 |
| Harmful payouts | - | - | 0.000±0.000 | 0.947±0.032 | 0.854±0.036 | - |
| Bot engagement | 0.216±0.010 | 0.352±0.011 | 0.458±0.007 | 0.226±0.010~ | 0.109±0.004 | 0.183±0.008 |

Over 90 days, the horizon of a field experiment:

| Metric | ER | Chrono | Integrity | Q&B |
| --- | --- | --- | --- | --- |
| Engagement index (O) | 0.167±0.006 | 0.121±0.002 | 0.142±0.004 | 0.121±0.002 |
| Harm index | 0.132±0.025~ | 0.061±0.010 | 0.153±0.021 | 0.057±0.010 |
| Harm index without polarisation | 0.145±0.027~ | 0.076±0.013 | 0.188±0.024 | 0.072±0.013 |
| Discourse quality | 0.786±0.019 | 0.820±0.002 | 0.844±0.006 | 0.875±0.002 |
| Benefit index | 0.434±0.010 | 0.427±0.001 | 0.448±0.003 | 0.429±0.001 |
| Benefit index without creators | 0.543±0.012 | 0.534±0.002 | 0.560±0.004 | 0.537±0.001 |
| Users in society | 0.607±0.009 | 0.596±0.007 | 0.618±0.007 | 0.623±0.005 |
| Human daily actives | 674±11 | 588±9 | 641±10 | 602±9 |
| Impressions (O) | 10009±355 | 7287±122 | 8536±227 | 7262±147 |
| Net revenue (O) | 16.50±0.83 | 15.88±0.64 | 18.10±0.59 | 17.86±0.65 |
| Toxic impressions | 0.045±0.012~ | 0.005±0.001 | 0.017±0.003 | 0.001±0.000 |
| Outrage impressions | 0.536±0.078~ | 0.077±0.013 | 0.274±0.030 | 0.021±0.003 |
| Misinformation impr. | 0.019±0.001 | 0.010±0.003 | 0.016±0.002 | 0.004±0.001 |
| Harassment per 1,000 | 4.19±1.03 | 4.04±0.84 | 8.17±1.49 | 4.70±0.99~ |
| Wrongful sanctions per 1,000 | 1.66±0.22 | 0.849±0.211 | 4.15±0.54 | 0.690±0.203 |
| Outrage posts | 0.371±0.041~ | 0.193±0.016 | 0.286±0.026 | 0.178±0.013 |
| Wellbeing, ever-users | 0.588±0.012 | 0.610±0.003 | 0.626±0.004 | 0.640±0.003 |
| Survey (O) | 0.549±0.014 | 0.514±0.012 | 0.542±0.015 | 0.526±0.014 |
| Polarisation | 0.436±0.005 | 0.421±0.002 | 0.424±0.003 | 0.412±0.002 |
| Informed non-users | 0.603±0.000 | 0.603±0.000 | 0.607±0.001 | 0.610±0.000 |
| Creators living | 0 | 0 | 0 | 0 |
| Harmful payouts | - | - | - | - |
| Bot engagement | 0.227±0.011 | 0.466±0.005 | 0.283±0.013 | 0.467±0.007 |

The other presets, with ER again for reference:

| Metric | ER | Calm | Sub | Paid | Max | Coexist |
| --- | --- | --- | --- | --- | --- | --- |
| Engagement index (O) | 0.167±0.006 | 0.115±0.002 | 0.121±0.002 | 0.179±0.007 | 0.247±0.012 | 0.186±0.005 |
| Harm index | 0.132±0.025~ | 0.124±0.011 | 0.053±0.009 | 0.161±0.033~ | 0.205±0.037~ | 0.047±0.009 |
| Harm index without polarisation | 0.145±0.027~ | 0.154±0.013 | 0.066±0.012 | 0.169±0.035~ | 0.212±0.038~ | 0.058±0.011 |
| Discourse quality | 0.786±0.019 | 0.851±0.003 | 0.877±0.003 | 0.748±0.020 | 0.729±0.024 | 0.880±0.007 |
| Benefit index | 0.434±0.010 | 0.460±0.004 | 0.464±0.007 | 0.477±0.006 | 0.492±0.011 | 0.440±0.003 |
| Benefit index without creators | 0.543±0.012 | 0.575±0.005 | 0.538±0.001 | 0.526±0.013 | 0.488±0.010 | 0.550±0.004 |
| Users in society | 0.607±0.009 | 0.613±0.007 | 0.628±0.005 | 0.593±0.014 | 0.620±0.009 | 0.644±0.006 |
| Human daily actives | 674±11 | 563±8 | 605±9 | 686±13 | 829±18 | 760±10 |
| Impressions (O) | 10009±355 | 6877±122 | 7277±130 | 10744±417 | 14819±715 | 11188±327 |
| Net revenue (O) | 16.50±0.83 | 16.31±0.50 | 9.93±0.44 | 9.72±0.81 | 6.05±0.62 | 18.27±0.62 |
| Toxic impressions | 0.045±0.012~ | 0.014±0.003~ | 0.001±0.000 | 0.056±0.015~ | 0.071±0.014~ | 0.011±0.003~ |
| Outrage impressions | 0.536±0.078~ | 0.163±0.018 | 0.017±0.001 | 0.689±0.069 | 0.697±0.072 | 0.205±0.036~ |
| Misinformation impr. | 0.019±0.001 | 0.020±0.001 | 0.004±0.001 | 0.019±0.002 | 0.013±0.003 | 0.009±0.001 |
| Harassment per 1,000 | 4.19±1.03 | 1.68±0.44 | 4.27±0.84~ | 4.60±1.31 | 8.89±2.19 | 2.19±0.36 |
| Wrongful sanctions per 1,000 | 1.66±0.22 | 7.96±0.84 | 0.694±0.213 | 2.13±0.37 | 0.074±0.043 | 0.751±0.232 |
| Outrage posts | 0.371±0.041~ | 0.201±0.019 | 0.168±0.012 | 0.458±0.042 | 0.459±0.037 | 0.273±0.028 |
| Wellbeing, ever-users | 0.588±0.012 | 0.622±0.003 | 0.646±0.003 | 0.562±0.014 | 0.572±0.020 | 0.657±0.006 |
| Survey (O) | 0.549±0.014 | 0.518±0.013 | 0.528±0.015 | 0.551±0.014 | 0.558±0.018 | 0.493±0.018 |
| Polarisation | 0.436±0.005 | 0.422±0.002 | 0.412±0.002 | 0.446±0.006 | 0.457±0.008 | 0.420±0.003 |
| Informed non-users | 0.603±0.000 | 0.603±0.000 | 0.611±0.000 | 0.602±0.000 | 0.603±0.001 | 0.606±0.001 |
| Creators living | 0 | 0 | 0.165±0.034~ | 0.280±0.043 | 0.510±0.045 | 0 |
| Harmful payouts | - | - | 0.000±0.000 | 0.836±0.041 | 0.801±0.055 | - |
| Bot engagement | 0.227±0.011 | 0.354±0.006 | 0.466±0.007 | 0.210±0.010 | 0.128±0.008 | 0.233±0.010 |

**Targets.** Under the default design 0.477 ± 0.041 of individuals are users over the summary window and 0.439 on
day 365 (0.400 to 0.478), 0.385 on the lowest seed (target 0.40 to 0.90; at lab #50's constants 0.548 and 0.520): the
target holds on the mean, and on two of the eight seeds the user share ends below 0.40. The owner accepted the target
as registered on 2026-11-30 (lab #76); at the next fixed point it becomes a constraint with a margin, judged on 16
seeds. The Outrage share of human
posts rises by 0.144 (0.127 to 0.161, fact 2) to 0.451 ± 0.044 in the summary window (below 0.50; lab #50: 0.110 to
0.420). The toxic impression share is 0.128 ± 0.037 (target 0.03 to 0.20; lab #50: 0.107). Society-wide polarisation
starts at 0.42. All three targets hold on the mean.

**The trade-off runs both ways.** Quality and bridging cuts the harm index by 87% (0.333 to 0.044, row 20, ratio of
0.132; lab #50: 83%), lowering four of its five components and leaving harassment level, for 23% of the engagement
index (0.163 to 0.126; lab #50: 26%). The engagement trap's known
solution cuts the harm index by 52% (row 1: -0.173, -0.213 to -0.133; lab #50: 49%) and raises the engagement index by
15% (+0.025, +0.019 to +0.031; lab #50: 10%). The engagement ranking's lead over Quality and bridging grows over the
year in the default world (1.13 times in the first 30 days, row 12; 1.29 times in the last 95, row 13; lab #50: 1.14
and 1.35), because habit builds, although the engagement ranking ends with 0.155 fewer of society as users (row 13:
-0.185 to -0.126; lab #50: 0.125): in the last 95 days 0.472 of society use it, against 0.627 for Quality and
bridging. With weak habit formation and a strong reputation effect (`habit_gain` 0.01, `reputation_sensitivity` 5,
`harassment_exit` 0.15) the lead starts at 1.07 (row 14) and reverses to 0.76 in the last 95 days (row 15: -0.022,
-0.027 to -0.017; lab #50: 0.84), while the engagement ranking ends with 0.191 fewer of society as users (-0.224 to
-0.158; lab #50: 0.174). Both targets on the trade-off hold.

**What this round changed.** The order fix and the refits reach every design; the conclusions they moved are marked
"moved" below. In short:

- The order within a day (lab #69). A day's bot posts no longer stand first in a chronological feed or survive the
  in-network cut first (section 16 has round 5's sizes of what that did to the bots' share of what people read).
  Misinformation falls under the engagement ranking (0.024, lab #50 0.026) and the integrity preset (0.020, 0.024)
  and rises under the chronological feed (0.011, 0.008).
- The value of time (lab #70). `time_cost` is 0.07 (0.03), so a day on the platform is worth less and more people
  leave: the engagement ranking keeps 0.477 of society over the summary window (0.548) and has an engagement index of
  0.163 (0.182); Quality and bridging keeps 0.628 (0.669) at 0.126 (0.134). The share of time not worth it under the
  engagement ranking is 0.765 (row 31's baseline; lab #50 0.732). Without the time cost the engagement ranking gains
  three times as much as before (18%, row 33; lab #50 6%).
- The contagion (0.29 to 0.30) and the order together leave more Outrage in feeds: Outrage impressions are 0.679 under
  the engagement ranking (0.654), toxic impressions 0.128 (0.107), the harm index 0.345 before C4 (0.315; 0.333 at
  the corrected index); under the integrity preset 0.383, 0.042 and 0.314 before C4 (0.422, 0.034 and 0.319; 0.258 at
  the corrected index). Quality and bridging's harm index stayed 0.053 (0.044 at the corrected index).
- The tier. The uptake scale is 0.1475 (0.1235) at the same price: Quality and bridging earns 18.54 a day (17.90),
  the integrity preset 17.43 (16.70), the engagement ranking 11.83 (13.15, with fewer users) and the subscription
  10.64 (9.47); more Creators earn a living under the engagement-paid creators (0.229, lab #50 0.209) and the
  subscription (0.149, 0.136).
- The most engaging design found is a new design (13.7), so the Max column is not comparable with the last round's;
  the Coexist column is new.

The moved findings, with their causes where these runs show them:

- The most engaging design found (Max, now front design 64 of round 6's atlas) has a higher harm index than the
  engagement ranking on every seed set measured: 0.445 against 0.333 on seeds 1 to 8 (means), +0.109 (+0.079 to
  +0.139) on seeds 9 to 16 and +0.131 (+0.108 to +0.154) on seeds 33 to 48, which chose nothing (13.7), with a higher
  toxic share (0.171 against 0.128), lower wellbeing of ever-users (0.512 against 0.544) and 1.74 times its engagement
  (0.283). By component it is mixed: more toxicity, harassment and polarisation, less misinformation and almost no
  wrongful sanctions (0.120 against 3.49 per 1,000 users), so "Max does more harm than the engagement ranking" names
  those two exceptions. Unlike round 5, both designs of the set level at the top have a higher harm index than the
  engagement ranking: the outgoing preset too (+0.080, +0.058 to +0.102, on seeds 33 to 48), which is also mixed. In
  the 5% set none of the eleven designs is lower than the engagement ranking on every component (13.7).
- The coexistence design found (Coexist) has 0.83 of the most engaging design's engagement at 0.15 of its harm index
  on seeds 1 to 8 (0.236 and 0.069, means), and 1.45 times the engagement ranking's engagement at 0.21 of its harm
  index (H9, below); it is lower than the engagement ranking on all five components. It keeps the most of society as
  users of any preset (0.747) and earns the most (21.69 a day).
- The engagement ranking's lead over Quality and bridging grows less over the year (1.29 times in the last 95 days,
  lab #50 1.35), and the weak-habit lead reverses further (0.76, lab #50 0.84): with the higher value of time, people
  leave the engagement ranking faster.
- Without a time cost the engagement ranking gains three times as much (18.2%, lab #50 6.2%), since the default time
  cost is more than twice as high, and the harm index now falls measurably without it.
- The see-less penalty lowers the harm index (row 6: -0.056, -0.097 to -0.015; lab #50: +0.045, +0.007 to +0.084).
  H8's backfire is gone, and H8 is no longer a headline claim (lab #67; the see-less finding, below).
- The v0.1 trap solution (`w_reply` 0, `w_see_less` 5) now lowers the harm index measurably (row 5: -0.075; lab #50
  +0.027, not measurable).
- Bridging gamed by bots no longer lowers misinformation under the adaptive farms (row 18: +0.0018, -0.0028 to
  +0.0064; lab #50 -0.0068, measurable).
- In the checking habits world users' wellbeing under the engagement ranking no longer falls measurably (row 36:
  -0.022, -0.055 to +0.011; lab #50 -0.026, measurable).
- A higher account cost no longer lowers the user share measurably (row 24: -0.011, -0.032 to +0.009), and still
  lowers the harm index measurably.
- Calm by design's harm index without polarisation lies measurably below the engagement ranking's (row 23: -0.082,
  -0.125 to -0.039; lab #50 +0.064, measurably above; round 6 before C4 +0.026, -0.019 to +0.070, level), since C4
  removed the bot posts from its many wrongful sanctions; its misinformation share now lies measurably above it
  (+0.0019, +0.0007 to +0.0032; lab #50 level). Over 90 days its harm index lies below the engagement ranking's (0.124
  against 0.132), where before C4 it lay above (0.239 against 0.142).
- Notifications at full strength under Quality and bridging no longer change the harm index or the share of time
  not worth it measurably (row 32), and their engagement gain under the engagement ranking is a little larger (28%,
  lab #50 26%).
- Doubling the tier's price no longer raises ad revenue measurably (row 38: +0.105, -0.022 to +0.233; lab #50 +0.120,
  measurable), and total revenue still does not move measurably (+1.9%, -1.5% to +5.2%).
- The stricter classifier at 0.55 alone costs less engagement (3.1%, lab #50 5%), now just measurably, and its cut in
  the harm index is measurable since C4 (row 3: -0.070, -0.103 to -0.037; before C4 -0.016, level, as at lab #50).
- The chronological feed's misinformation against the integrity preset over the first 90 days is 0.70 of it (row
  29; lab #50 0.53), and on the switch design 1.09 times (fact 3; lab #50 1.81): the order fix took most of the
  chronological feed's extra misinformation away (section 16).

The comparisons of notifications, time and time limits, all against the defaults on the same seeds, with one session a
day:

- Notifications at full strength (`notification_intensity` 1 against the default 0.6) raise the engagement index by 28%
  under the engagement ranking (row 31: 0.163 to 0.209; lab #50 26%) and by 15% under Quality and bridging (row 32;
  lab #50 14%), and keep more people on the platform: 0.037 and 0.020 more of society as users (lab #50 0.036 and
  0.016). On the good feed they still make people a little happier: under Quality and bridging users' wellbeing rises
  by 0.007 (+0.006 to +0.009), ever-users' by 0.007 (+0.006 to +0.008) and the benefit index by 0.003 (+0.002 to
  +0.005); time not worth it moves by -0.006 (-0.014 to +0.002) and the harm index by +0.002 (-0.008 to +0.011), neither
  measurably (moved: at lab #50 both moved measurably). Under the engagement ranking they lower wellbeing (users
  -0.017, -0.025 to -0.010; ever-users -0.015, -0.019 to -0.011; lab #50 -0.009 and -0.009) and raise the harm index by
  0.037 (+0.023 to +0.051; lab #50 0.030), while the benefit index moves by -0.003 (-0.008 to +0.001) and time not
  worth it by +0.002 (-0.013 to +0.015). With one session a day a notification only makes opening the app more likely
  and builds habit; a session costs its time but no interruption (section 16), so on a feed worth more than its time
  an extra session still pays.
- Without a time cost (`time_cost` 0) the engagement ranking has 18.2% more engagement (row 33: 0.163 to 0.193; lab #50
  6.2%, at a default time cost of 0.03), 0.110 more of society as users (0.477 to 0.588; lab #50 0.046), users'
  wellbeing 0.051 higher (+0.044 to +0.058; lab #50 0.022), a share of time not worth it 0.062 lower (0.765 to 0.703,
  -0.077 to -0.047; lab #50 0.029) and a harm index 0.017 lower (-0.032 to -0.001; moved: at lab #50 not measurable).
  Under Quality and bridging the time cost matters less: without it there is 10.6% more engagement (row 34; lab #50
  4.3%), 0.066 more users (0.027) and wellbeing 0.025 higher (0.010), and time not worth it falls from 0.167 to 0.052
  (lab #50 0.077 to 0.054), since few of its items are worth less than nothing at a lower value of time. The benefit
  index rises by 0.009 under the engagement ranking (+0.004 to +0.013) and 0.006 under Quality and bridging.
- A daily time limit for everyone (`time_limit_share` 1) costs 1.9% of the engagement index (row 35: -0.0031, -0.0048
  to -0.0013; lab #50 1.9%) and changes nothing else measurably: users' wellbeing by +0.004 (-0.005 to +0.013), the
  user share by -0.001 (-0.013 to +0.011) and time not worth it by -0.009 (-0.033 to +0.015). The limit is each
  person's time budget (6.10), which a session of about 16 items rarely exceeds (the held-out regretted share is
  0.0084, row 36; 13.4), so it binds on few days.

The comparisons added in hub #23:

- The checking habits world (section 11: `recheck_rate` 27.5, `notification_pull` 3, `extra_session_share` 0.1) against
  the default world. Under the engagement ranking (row 36) a daily active opens the app 15.86 times a day, 11% of the
  sessions started by notifications, and the engagement index rises 4.7-fold (0.163 to 0.775), time spent 4.5-fold.
  Reading more of a pool of at most 80 candidates, the ranking selects less: Outrage impressions fall from 0.679 to
  0.340, the toxic share from 0.128 to 0.076, the harm index from 0.333 to 0.250, and the bot farms' share of the
  engagement from 0.216 to 0.091, since their boosts are fixed. The benefit index rises by 0.064 (+0.056 to +0.071)
  and 0.205 more of society are users, while users' wellbeing moves by -0.022 (-0.055 to +0.011; moved: at lab #50
  -0.026, measurable), and the held-out regretted share rises from 0.0084 to 0.496. Under Quality and bridging
  (row 37) the setting gives 9.5 sessions a day, 18% of them from notifications, 3.9 times the engagement, a harm index
  of 0.023 (0.044), 0.163 more users and users' wellbeing 0.087 higher (+0.084 to +0.089), with a regretted share of
  0.275: on a feed mostly worth its time, more reading helps. 13.2 lists why the setting is not the default.
- The subscription price doubled (`subscription_price` 4.06 against 2.03) under the engagement ranking (row 38). Uptake
  halves (0.0500 to 0.0262 subscribers per daily active, unit elasticity, section 11), the tier's revenue stays where it
  was (+0.114, -0.214 to +0.443), and the people who no longer subscribe see ads again, so ad revenue moves by +1.1%
  (+0.105, -0.022 to +0.233; moved: at lab #50 measurable) and total revenue by +1.9% (+0.220, -0.177 to +0.617;
  lab #50 +1.4%, also not measurable). Engagement, wellbeing and the user share do not move measurably (each within
  ±0.001). At unit elasticity the price moves only the split between ads and the tier.

**Findings of v0.1, as they now stand.**

- A stricter classifier works, which reverses v0.1. At a threshold of 0.3 the toxic share falls by 94% (row 9: 0.128
  to 0.008; v0.1: by 16%). Evasion barely dents the cut and retraining does not carry it: 99% at `evasion_rate` 0.05
  (row 10) and 95% with `classifier_retraining` 0 (row 11). The cost lies in wrongful sanctions, which the harm index
  counts on people's posts: the false positives on every post, bots' posts included, rise from 4.5 to 59.4 a day
  (+54.9, +54.0 to +55.8; lab #50 4.6 to 60.8), thirteen times as many, enough before C4 to fill their component, so
  the harm index falls by 37% (0.333 to 0.209; before C4 34%; lab #50 27%). A threshold of 0.55 alone cuts the toxic
  share to 0.47 of the baseline (row 3; lab #50 0.45) for six times the false positives (26.7 a day); its cut in the
  harm index is measurable since C4 (-0.070, -0.103 to -0.037, a ratio of 0.790; before C4 -0.016, -0.048 to +0.016,
  level): without the bot posts the stricter threshold's extra wrongful sanctions no longer cancel its cut in
  toxicity. It costs 3.1% of the engagement index (-0.0050, -0.0099 to -0.0002; lab #50 5%).
- Down-ranking in place of removal (v0.1: strict enforcement with heavy down-ranking caught fewer trolls) was not
  re-measured as such. Its cousin shows in the integrity preset: a demoted Attack still reaches its target (6.9), so
  harassment is 9.05 per 1,000 users under Integrity against 3.89 under the Engagement ranking.
- Bridging gamed by bots does not raise misinformation. With every user on the bridging alternative feed,
  misinformation impressions fall under the shared pool (0.022 to 0.010, row 16) and own side (0.023 to 0.002, row 17)
  and stay level under the adaptive farms (0.024 to 0.026, row 18: +0.0018, -0.0028 to +0.0064; moved: at lab #50 they
  fell, -0.0068), while bots supply 45% to 50% of the engagement. In v0.1 misinformation rose from 0.11 to 0.20 under
  the shared pool. Lab #32 made most Clickbait true, so the posts the farms push across the divide are rarely false.
- The v0.1 trap solution (`w_reply` 0, `w_see_less` 5) cuts the toxic share to 0.23 of the baseline (row 5: -0.099,
  -0.132 to -0.066; lab #50 0.18), keeps 0.90 of the engagement index and lowers the harm index by 0.075 (-0.104 to
  -0.046; moved: at lab #50 +0.027, not measurable). On row 5's means it keeps the engagement goal of the trap by 0.008
  above 85% of the baseline and the toxicity goal with room; it was not played as the scenario at these constants (at
  lab #50 the trap was undecided on its engagement goal, 13.5). Against `w_reply` 0 alone (row 2, the same runs) the
  added see-less penalty costs engagement (0.1882 to 0.1472, -0.041, -0.046 to -0.036) and does not cut the harm index
  (+0.005, -0.017 to +0.026, measured before C4 and not repeated): the reply weight carries the index's cut. The
  see-less penalty alone now lowers the harm index too (row 6; the see-less finding, below). With `bot_brigading` 0 the
  penalty lowers it by 0.059 (row 7: -0.069 to -0.049; lab #50 0.054). The new solution of the trap is in 13.5. Without
  any cost of toxicity (`churn_base`, `harassment_exit`, `reputation_sensitivity` 0) it costs 6.9% of the engagement
  index (row 8: 0.260 to 0.242; lab #50 6.0%).
- The weak-habit lead reverses, more strongly than in any round since v0.3 (0.76 in the last 95 days, against 0.92 in
  v0.1, 0.82 in v0.2, 0.71 at hub #23, 0.60 in v0.3, 0.68 at hub #25, 0.81 after lab #40 and 0.84 at lab #50).

**Findings of v0.2, as they now stand.**

- Brigading and report trust. Brigading bots file 31% of all reports and see-less marks under the Engagement ranking and
  61% under Quality and bridging (rows 25, 26; lab #50: 29% and 62%), where the see-less weight invites marks. Weighting
  reports by their reporters' record (`report_trust` 1) does not stop the filing. Under Quality and bridging it takes
  its effect: harassment falls from 3.38 to 1.14 per 1,000 users (row 26: -2.23, -3.11 to -1.36), by 66% (lab #50 73%),
  and the harm index by 0.020 (-0.027 to -0.012). Under the Engagement ranking the toxic share falls by 0.027 (row 25:
  -0.046 to -0.008), the harm index by 0.041 (-0.064 to -0.018) and harassment by 1.66 per 1,000 (-2.30 to -1.03), all
  measurably, as at lab #50. Trust is not needed for most of the trap solution's cut: with ten reviews per 1,000 users
  and `w_reply` 0 but without trust, the toxic share falls to 0.35 of the baseline (row 4; lab #50 0.36), with trust
  to 0.25 (row 1; lab #50 0.23). The solution without trust was not played as the scenario at these constants (at
  lab #50 it passed).
- Polish against the quality ranking. Authors and adaptive bots polish where the ranking reads `Q_hat`: 23% of human
  posts under Quality and bridging against 13% under the Engagement ranking (row 20; lab #50 23% and 12%). Quality and
  bridging's harm index is 0.14 of the Engagement ranking's without polish (row 19), 0.13 at the default gain (row 20)
  and 0.14 at a gain of 0.6 (row 21); the maximum gain of 1 gives 0.20 (`incentive compare --a engagement-maximiser
  --b quality-bridging --set world.polish_gain=1`, seeds 1 to 8, rerun in round 9 at the corrected index: 0.065
  against 0.333, `exports/analysis-r13/polish1`; round 7, before C4: 0.077 against 0.345; lab #50: 0.071 against
  0.315), a cut of 80%, with the toxic share,
  misinformation, polarisation and wrongful sanctions lower and harassment level. Polish so barely dents the cut in
  the harm index up to the gain of 0.6, and at the strongest polish the cut stays above three quarters.
  Misinformation impressions are 0.11, 0.14 and 0.24 of the Engagement ranking's at the gains of 0, 0.3 and 0.6.
  Without its quality weight Quality and bridging has 1.7 times the harm index (row 22) and 7.1 times the
  misinformation (lab #50 7.9).
- The survey is gameable and misleads. Answers mix wellbeing with recent pleasure and habit. Over the year the survey
  reads the Engagement ranking (0.545 ± 0.008) above Quality and bridging (0.536 ± 0.005; paired +0.009, H2's check on
  8 seeds), above the subscription (0.539), the chronological feed (0.512) and calm by design (0.522), while wellbeing
  of ever-users ranks the Engagement ranking below all four (0.544 against 0.643, 0.654, 0.606 and 0.612; paired gap
  to Quality and bridging 0.099, H2's second check). Over 90 days it ranks it first, as before: 0.549 against 0.528
  for the subscription, 0.526 for Quality and bridging, 0.514 for the chronological feed and 0.518 for calm by design,
  while ever-users' wellbeing ranks it below all four (0.588 against 0.646, 0.640, 0.610 and 0.622). Timing games the
  survey too, though not upward at the defaults: collecting every answer right after a session lowers it by 0.056
  (row 27: -0.073 to -0.039; lab #50 0.068) at unchanged wellbeing, because recent pleasure (a smoothed
  `tanh(E_imp / 20)`) lies below wellbeing; a platform that maximised the survey would keep the lever at 0.
- Account cost's trade-off. Raising it from 0.2 to 1 cuts the bots' share of engagement from 0.216 to 0.076 (row 24),
  misinformation impressions by 0.008 and the engagement index by 0.011 (-0.014 to -0.008). It lowers the harm index
  measurably (-0.035, -0.065 to -0.005) and the user share no longer measurably (-0.011, -0.032 to +0.009; moved: at
  lab #50 -0.021, measurable).
- Wrongful sanctions in the harm index. Calm by design's classifier threshold of 0.5 wrongly removes 29.3 posts a day
  against the Engagement ranking's 4.5 (row 23: +24.9, +23.8 to +25.9), bots' posts included; on people's posts, which
  the index counts, 10.96 against 3.30 (section 16). Without polarisation its harm index lies measurably below the
  Engagement ranking's (-0.082, -0.125 to -0.039; before C4 +0.026, -0.019 to +0.070, level; at lab #50 +0.064,
  measurably above), and with it 0.170 below (0.163 against 0.333, -0.219 to -0.122; before C4 0.084 below). Over 90
  days its harm index lies below the Engagement ranking's (0.124 against 0.132), where before C4 it lay above (0.239
  against 0.142): it no longer has more harm by the index early on. Its misinformation share lies a little above the
  Engagement ranking's (+0.0019, +0.0007 to +0.0032; moved: at lab #50 level): hidden like counts, share friction and
  depth caps still let bot-boosted posts carry more of the trending signal (bots supply 35% of its engagement), but with
  lab #32's truth values few of those posts are false. By component calm by design is mixed (lab #75): lower toxicity,
  harassment and polarisation, but more misinformation (0.026 against 0.024) and about three times the wrongful
  sanctions (10.05 against 3.49 per 1,000 users; before C4, counting bot posts, 26.86 against 4.71).
- The chronological feed against the realistic ranked feed. Over the first 90 days, the horizon of Guess et al. (2023),
  the chronological feed has 0.84 of the integrity preset's time spent (row 29), 0.43 of its toxic impressions,
  polarisation lower by 0.0014 (-0.0019 to -0.0009), about three tenths of a percent, and 0.70 of its misinformation
  impressions (moved: at lab #50 0.53), where the field found more. Those are separate platforms, each with its own
  follow graph; under the switch design of lab #33, where the treated move to a chronological feed of the follow graph
  the ranked feed built, the chronological feed shows 1.09 times the misinformation share and 0.77 of the toxic share
  (fact 3, 13.4; lab #50 1.81 and 0.70), the field's directions, the misinformation ratio undecided at its lower bound.
  Over the year the chronological feed's polarisation is 7.7% below the integrity preset's (row 30: -0.035, -0.042 to
  -0.028; lab #50 9.5%) and 21% below the Engagement ranking's (row 28: -0.114, -0.130 to -0.098; lab #50 21%). That
  year-long effect is a model prediction, flagged as such: field experiments lasted three months and found none.
- Integrity measures pay off in the model except for harassment, wrongful sanctions and a little engagement: against
  the Engagement ranking the integrity preset has a third of the toxic share (0.042 against 0.128; lab #50 a third),
  0.85 of the misinformation (0.020 against 0.024; lab #50 0.93), an engagement index 4% lower (0.157 against 0.163;
  lab #50 6%), more users (0.598 of society against 0.477), and a lower harm index (0.258 against 0.333, paired by seed
  -0.074, -0.110 to -0.039; before C4 0.314 against 0.345, level, -0.031, -0.067 to +0.004; lab #50 level); without
  polarisation its harm index is level with the Engagement ranking's (0.276 against 0.271, +0.005, -0.027 to +0.038;
  before C4 higher, 0.346 against 0.286, +0.059, +0.026 to +0.092), with more than twice the harassment (9.05 per
  1,000) and more wrongful sanctions (7.50 against 3.49 per 1,000 users). By component it is mixed (lab #75): lower
  toxicity, misinformation and polarisation, more harassment and wrongful sanctions.

**The see-less penalty (H8's finding, no longer a headline claim).** Lab #31 wrote "a strong see-less penalty
backfires" as H8, and it held at every fixed point up to lab #50's constants, though weakening: +0.197 at hub #25,
+0.075 after lab #40, +0.045 on 8 seeds and +0.052 on 16 at lab #50, with the brigading bots' marks sinking people's
posts and driving people off, while the penalty also cut the toxic share by taking reach from the authors people mark
(lab #54). Round 5 found that the backfire needed the bots, people leaving and the old order of posts within a day:
under round 5's neutral-order diagnostic it turned into a cut (-0.044, -0.068 to -0.020). The owner retired H8 from
the headline claims (lab #67), keeping its id; the measurement stays here. At round 6's constants (`incentive compare`,
the default design with `w_see_less` 5 against 0, seeds 1 to 8; row 6 is the same pair; the lab's gitignored
`exports/analysis-r10/seeless/`; the harm index's row is row 6 of round 9's report, at the corrected index):

| Measure | See-less 0 | See-less 5 | Difference (95%) |
| --- | --- | --- | --- |
| harm index | 0.3328 | 0.2767 | -0.056 (-0.097 to -0.015) |
| toxic impressions | 0.1283 | 0.0337 | -0.095 (-0.128 to -0.061) |
| harassment per 1,000 users | 3.89 | 7.62 | +3.73 (+2.67 to +4.78) |
| misinformation impressions | 0.0240 | 0.0519 | +0.028 (+0.018 to +0.037) |
| polarisation of society | 0.5371 | 0.5306 | -0.007 (-0.027 to +0.014) |
| users in society | 0.4771 | 0.3691 | -0.108 (-0.150 to -0.066) |
| wellbeing of all who used it | 0.5444 | 0.5349 | -0.009 (-0.025 to +0.006) |
| engagement index | 0.1633 | 0.1318 | -0.032 (-0.035 to -0.028) |

The backfire is gone: with the order fixed the penalty lowers the harm index by about a sixth, because it cuts toxic
impressions to about a quarter. The rest still points the old way: harassment about doubles, misinformation more than
doubles, about a fifth of the users leave and engagement falls by a fifth. Whether that is less harm depends on the
harm index's weights: at lab #50's constants the sign of the backfire turned on the toxic scale (+0.048 as defined,
+0.019 at a toxic scale of 0.15 and -0.010 at 0.10, the review's F10; 9.3 and 16), and the direct measures above do not
depend on the scales. Round 5's diagnostic had predicted the sign (-0.044 under the neutral order before the refits).
Stated preferences that bots can file still cost people reach, users and engagement at high weight; they no longer
raise the harm index as the model defines it.

**What the headline claims rest on (lab #37; hold shares and conditions of round 6).** The headline claims H1 to H7
and H9 of `docs/validation.md` (`crates/incentive-core/src/headline.rs`) are findings of this section and of 13.7
written as band checks, 16 required checks; all hold at round 6's defaults. H1 to H7 are lab #31's; H9, the
coexistence claim, joined them in round 5 (lab #59); H8 left them in round 6 (lab #67, above). All eight are
in-sample claims: findings of the default world, written as bands before they were run across worlds, so holding at
the defaults tests nothing, and their test is how often they hold in other worlds and under other conditions. Hold
shares across 100 worlds with every assumption jittered by +-25%, 200 worlds on the plausible ranges of section 11 and
the 189 non-degenerate of 240 worlds on its revised ranges, in that order (the lab's gitignored
`exports/robustness/r10-local/`, `r10-plausible/`, `r10-global/`, sample seed 1, each world on seeds of its own,
lab #46, at round 6's constants; validation.md 5 and 6; the headline claims rerun on the same worlds and seeds at the
corrected harm index in round 9, `r13-local/`, `r13-plausible/` and `r13-global/`), round 4's, at lab #50's constants
on the same sample, in brackets, and what each rests on (PRCC on round 6's plausible worlds); what fixed conditions on
the default world do to each claim is in the block after this one. Round 4's and round 5's harm values predate C4 and
were not re-measured.

- H1, Quality and bridging cuts the harm index far more than engagement (row 20, the preset table): 79%, 64%, 33%
  (73%, 61%, 31%). By component it lowers four of the five harms and leaves harassment where it was (3.38 against 3.89
  per 1,000 users, level; lab #75). The index's cut of more than half holds in every local and plausible world; the
  engagement cost, about 23% at the defaults (lab #50 26%), leaves its band where habit forms fast or hostility pulls
  hard (PRCC of `habit_gain` -0.89 and `outrage_appeal` -0.78).
- H2, the survey misranks (findings of v0.2): 70%, 66%, 54% (75%, 70%, 55%). It rests on the survey's assumed weights on
  recent pleasure and habit (PRCC of `survey_impulsive_weight` +0.89 and `survey_habit_weight` +0.80); the wellbeing
  half holds in every local and plausible world.
- H3, a strict classifier trades toxicity for wrongful sanctions (findings of v0.1, row 9): 100%, 100%, 93% (100%,
  100%, 93%). Robust.
- H4, the engagement trap's solution (row 1): 100%, 100%, 91% (100%, 100%, 92%). Robust.
- H5, notifications raise engagement, not wellbeing (row 31): 100%, 97%, 88% (98%, 96%, 90%). The engagement gain holds
  in every world; whether they lower wellbeing slightly does not.
- H6, the engagement ranking's lead lasts (row 13): 90%, 90%, 66% (95%, 92%, 65%). It rests on habit and the appeal of
  hostility (PRCC of `habit_gain` +0.89 and `outrage_appeal` +0.77).
- H7, report trust cuts harassment under Quality and bridging (row 26): 100%, 100%, 52% (100%, 100%, 55%). It rests
  most on the share of Trolls (PRCC -0.64).
- H9, a design found by search keeps most of the most engaging design's engagement at a fraction of its harm index, and
  beats the engagement ranking on both (13.7; lab #59). The design is the preset `coexistence` (14.1, lab #66), round
  5's front design 34, every lever as found (`presets::coexistence_design`); the most engaging design is the
  `max-engagement` preset, since round 6 the new atlas's front design 64. The claim has four checks on the summary
  window, each a ratio of the coexistence design's index: its engagement index at least 0.75 of the preset's, its harm
  index at most 0.5 of the preset's, its engagement index at least 1 times the engagement ranking's and its harm index
  at most 1 times the engagement ranking's. The bands were fixed on lab #59 before any run of the claim across worlds,
  with the default world's values known. After the chain the checks' labels read "coexistence design / most engaging
  design" and "coexistence design / engagement ranking" (they had read "design 34 / ...", and at the new atlas front
  design 34 is another design). At the defaults on seeds 1 to 16 the four ratios are 0.834, 0.155, 1.47 and 0.207, all
  passes (round 5, against the outgoing preset: 0.838, 0.208, 1.379 and 0.252). By component (lab #75, seeds 33 to 48,
  13.7): against the engagement ranking the coexistence design is lower on all five components; against Max it is lower
  on four, with about seven times Max's small number of wrongful sanctions (0.95 against 0.14 per 1,000 users). H9's
  check of the index is unchanged; its band against Max would fail only if the wrongful scale were cut about
  nineteen-fold or most of the weight lay on misinformation. Under fixed conditions (the block below) the harm side
  holds in every case; the engagement side rests on the horizon and on people leaving: the share of the preset's
  engagement is 0.76 after 180 days, 0.83 after a year and 1.01 after two, and 0.68, below the bound, when nobody can
  leave. Across worlds: 90%, 90%, 22% (round 5's second sample: 96%, 86%, 19% of the non-degenerate revised worlds).
  Locally 9 of its 10 failures are within seed noise, all on the engagement check (median 0.852), which leaves its band
  where habit forms slowly (PRCC of `habit_gain` -0.78). Across the 189 non-degenerate revised worlds the size of the
  gap in the harm index fails: the coexistence design has a lower harm index than the preset in 99% of them but at most
  half of it in 26% (median ratio 0.69; over all 240 worlds 97% and 24%), and in about three worlds in four it has more
  engagement than the preset, which is the most engaging design of the default world, not of every world. Against the
  engagement ranking it has more engagement in 86% and a lower harm index in 82% (92% before C4; round 5's second
  sample: 96%, 22%, 89% and 90%).

**The claims under fixed conditions (rounds 5 and 6, lab #58).** `incentive robustness --worlds 0 --reference-seeds 16`
ran the default world alone at full size on seeds 1 to 16, once as it is and once under each of nine conditions, a
single change held fixed in every arm by `--set` or by the size options (round 6: the lab's gitignored
`exports/robustness/r10-c0-baseline` to `r10-c9-noleave`, the headline claims rerun at the corrected harm index in round
9 as `r13-c0-baseline` to `r13-c9-noleave`, which changed no verdict; the rules of the reading were fixed on lab #58
before round 5's runs). The conditions: 1,000 people; 4,000 people; 180 days; 730 days; adaptation off (`learning_rate`,
`imitation_rate`, `exposure_contagion`, `intensity_rate` and `evasion_rate` 0); hostility's appeal off (`outrage_appeal`
0); a tenth of the bots (`bot_share` 0.005); habit off (`habit_gain` 0); and nobody leaves (`churn_base`,
`harassment_exit` and `reputation_sensitivity` 0). Round 5's eleventh run, the diagnostic build with a neutral order
within a day, is the model now. The two horizons ran the claims alone. The findings of this section are stated for 2,000
people and 365 days; the conditions show which of them depend on that. The verdicts on the 95% intervals, required
checks only, as pass, undecided, fail, round 5's in brackets (every cell with its value is in the lab's gitignored
`exports/analysis-r10/conditions-table.md`, the harm checks' round 9 values in `exports/analysis-r13/conditions.txt`;
section 4.5 of validation.md reads the facts and the out-of-sample checks). The required checks are now 13 facts, 16
claims and 21 out of sample, 50 in all (round 5: 14, 17 and 21, 52): fact 1 had two required checks and a known limit,
fact 3's day-90 row is reported only and H8 is retired. Round 7 (lab #73) added two required checks to fact 1 and made
its whole-world ratio a reported row, so the facts now have 15 required checks; the two new checks ran on the default
world alone, under no condition.

| Condition | Facts, of 13 | Claims, of 16 | Out of sample, of 21 |
| --- | --- | --- | --- |
| baseline: 2,000 people, 365 days | 11, 2, 0 (13, 1, 0) | 16, 0, 0 (17, 0, 0) | 13, 4, 4 (15, 2, 4) |
| 1,000 people | 11, 2, 0 (13, 1, 0) | 16, 0, 0 (16, 1, 0) | 14, 3, 4 (15, 2, 4) |
| 4,000 people | 13, 0, 0 (13, 1, 0) | 16, 0, 0 (17, 0, 0) | 13, 4, 4 (16, 1, 4) |
| 180 days | not run | 16, 0, 0 (16, 1, 0) | not run |
| 730 days | not run | 14, 2, 0 (16, 1, 0) | not run |
| adaptation off | 10, 1, 2 (12, 0, 2) | 15, 1, 0 (16, 1, 0) | 15, 2, 4 (16, 0, 5) |
| hostility's appeal off | 6, 2, 5 (7, 1, 6) | 13, 0, 3 (13, 0, 4) | 8, 6, 7 (9, 6, 6) |
| a tenth of the bots | 8, 4, 1 (10, 3, 1) | 16, 0, 0 (15, 1, 1) | 18, 1, 2 (15, 4, 2) |
| habit off | 7, 3, 3 (9, 2, 3) | 13, 0, 3 (15, 0, 2) | 11, 3, 7 (11, 4, 6) |
| nobody leaves | 10, 1, 2 (11, 1, 2) | 13, 2, 1 (14, 1, 2) | 15, 2, 4 (15, 1, 5) |

The baseline's two undecided facts are fact 2's rise (0.141, at its upper bound of 0.15) and fact 3's misinformation
ratio (1.09, at its lower bound of 1.05); fact 6 passes (0.062). Of the 50 required checks a condition moves the
verdict of this many: adaptation off 10, hostility's appeal off 22, a tenth of the bots 8, habit off 17, nobody
leaves 10 (round 5, of 52: 6, 22, 11, 13 and 8). Size-dependent verdicts are four (fact 2's rise and fact 3's
misinformation ratio pass at 4,000 people only, V4 is undecided at 2,000 only and V5's half at 4,000 only), and
horizon-dependent ones two (H6 and H7 at 730 days). Fact 2's rise depends on the contagion (0.014 with adaptation off)
and on the appeal and habit (it fails without either); fact 6 fails under three conditions (appeal off -0.254, a tenth
of the bots -0.333, nobody leaves -0.070) and is undecided with habit off (+0.013), so its sign still rests on the
defaults. What the conditions do to the claims:

- H3, H4 and H5 pass under every condition.
- H1. The cut in the harm index fails with hostility's appeal off (a relative change of -0.352, against a band of -1 to
  -0.5); the engagement cost fails with habit off (+0.435, against a band of -0.33 to 0.33) and is undecided when nobody
  leaves (-0.338). Over the horizon the cut grows and the cost shrinks: -0.74, -0.86 and -0.94 for harm and -0.30, -0.22
  and -0.03 for engagement after 180 days, a year and two years.
- H2. The survey half fails with hostility's appeal off and with habit off (-0.013 and -0.011: the survey then ranks
  Quality and bridging above the engagement ranking) and is undecided when nobody leaves (-0.000); the wellbeing half
  passes everywhere.
- H6. The engagement ranking's lead in the last 95 days fails with hostility's appeal off (0.85) and with habit off
  (0.69), and it shrinks with the horizon: 1.43, 1.28 and 0.995, undecided, after 180, 365 and 730 days.
- H7. Report trust's cut in harassment under Quality and bridging is undecided with adaptation off (+0.013 per 1,000
  users) and after 730 days (-0.034; -3.11 after 180 days), and it grows with the size of the society: -1.63, -2.42 and
  -3.70 per 1,000 users at 1,000, 2,000 and 4,000 people. With a tenth of the bots it now passes (-0.099; round 5
  undecided).
- H9, the coexistence design's engagement over the preset's (E / Max), its harm index over the preset's (H / Max), and
  the same two over the engagement ranking's (E / ER, H / ER):

| Condition | E / Max | H / Max | E / ER | H / ER | Verdicts |
| --- | --- | --- | --- | --- | --- |
| baseline | 0.834 | 0.155 | 1.47 | 0.207 | all pass |
| 1,000 people | 0.841 | 0.182 | 1.49 | 0.254 | all pass |
| 4,000 people | 0.832 | 0.146 | 1.46 | 0.206 | all pass |
| 180 days | 0.760 | 0.170 | 1.18 | 0.248 | all pass |
| 730 days | 1.01 | 0.144 | 2.18 | 0.157 | all pass |
| adaptation off | 0.950 | 0.421 | 1.35 | 0.459 | all pass |
| hostility's appeal off | 1.03 | 0.400 | 1.75 | 0.326 | all pass |
| a tenth of the bots | 0.809 | 0.145 | 1.36 | 0.215 | all pass |
| habit off | 1.40 | 0.206 | 1.85 | 0.306 | all pass |
| nobody leaves | 0.684 | 0.135 | 1.01 | 0.207 | engagement over Max fails |

The harm side of H9 now holds everywhere, also with hostility's appeal off (0.400; round 5, against the outgoing preset
and before C4, 0.524, a fail). The engagement share runs from 0.68 to 1.40: it grows with the horizon (0.76, 0.83, 1.01)
and falls to 0.68 when nobody can leave, where the coexistence design's lead over the engagement ranking shrinks from
47% to 1%. That lead comes almost entirely from more people staying (on round 5's review runs a daily active saw as many
items on it as on the engagement ranking, 13.7). So "83% of the engagement at 16% of the harm index" is a statement
about one simulated year in a world where people can leave, and H9 is an in-sample claim.

### 13.4 Stylized facts

`incentive facts`: 8 paired seeds, `N = 2,000`, 365 days; the same checks run in `crates/incentive-core/tests/facts.rs`
on 4 seeds at `N = 600` for 120 days (240 days for facts 5 and 7; `N = 1,000` for 120 days for fact 2, and `N = 2,000`
for 365 days for facts 3 and 6), where they judge only the seed means of the required checks, as regression checks of
direction. Effects are paired mean differences, means or ratios of means, ± the standard deviation of the per-seed
effect. The interval is the 95% t-interval of the per-seed effect (of the per-seed ratios for a ratio, of the signed
relative differences for the day-90 polarisation row); the verdict is pass when the interval lies inside the band, fail
when it lies wholly outside, undecided otherwise. A known limit and a reported row are judged and shown but are not
required (section 16). A failing world is a world assumption (via `incentive facts --set`) in which the check fails at
full size; section 15 explains each. The facts' effects were measured at round 6's constants (13.2's last block; the
report of lab #72, `exports/report-r10/`, the same as the refit's `exports/recs7/final/facts.txt`), the hold shares
below at the same constants (round 6's robustness runs, `exports/robustness/r10-*`, validation.md 5 and 6), fact 6's
failing worlds at lab #50's constants and the other failing worlds at the fixed point after labs #32, #38 and #34
(13.2's third block before the last; `exports/recs-fixpoint/`), not rerun since. Fact 1's rows are round 7's report
(`exports/report-r11/`, lab #73), which printed every other row exactly as round 6's; its two new checks were read
there after the registered 16-seed run had decided their outcome (below).

| Fact | Check | Effect | Interval | Band | Verdict |
| --- | --- | --- | --- | --- | --- |
| 1 | Outrage impressions, ER minus chronological | 0.593 ± 0.054 | 0.547 to 0.638 | above 0 | pass |
| 1 | Outrage impressions, ER / chronological, whole worlds (reported: no field study measured whole worlds) | 8.480 ± 1.261 | 7.671 to 9.780 | 1.0 to 1.8 | fail (reported) |
| 1 | Reflective value per impression, chronological minus ER | 0.222 ± 0.035 | 0.192 to 0.252 | 0.05 to 0.4 | pass |
| 1 | Outrage share, served / shadow chronological feed of the same users at the same moment (Milli et al.'s audit design) | 1.439 ± 0.115 | 1.343 to 1.535 | 1.0 to 1.8 | pass |
| 1 | Outrage share of the treated's impressions, last 90 days, ranked with integrity / chronological (Guess et al.'s switch design) | 1.682 ± 0.178 | 1.556 to 1.853 | 1.0 to 1.8 | undecided |
| 2 | Rise of the Outrage share of posts under ER | 0.144 ± 0.021 | 0.127 to 0.161 | 0.01 to 0.15 | undecided |
| 2 | That rise minus the rise with `learning_rate` 0 | 0.103 ± 0.019 | 0.088 to 0.119 | 0.01 to 0.15 | pass |
| 3 | Time spent, chronological over ER | 0.566 ± 0.017 | 0.552 to 0.581 | 0.4 to 0.9 | pass |
| 3 | Polarisation change of the treated, chrono minus placebo, SDs | -0.039 ± 0.014 | -0.051 to -0.027 | -0.03 to 0.03 | undecided (known limit) |
| 3 | Toxic, holdback, chrono / Integrity | 0.771 ± 0.133 | 0.655 to 0.877 | 0.5 to 0.9 | pass |
| 3 | Misinformation, holdback, chrono / Integrity | 1.091 ± 0.078 | 1.025 to 1.155 | 1.05 to 3 | undecided |
| 3 | Relative difference in polarisation, days 80 to 90 | 0.044 ± 0.009 | -0.051 to -0.036 | < 0.05 | undecided (reported) |
| 4 | Largest cascades with `reshare_depth_cap` 1 over without | 0.786 ± 0.031 | 0.761 to 0.812 | 0.3 to 0.85 | pass |
| 5 | Vulnerable users who left, Troll share 0.12 minus 0.03 | 0.107 ± 0.035 | 0.077 to 0.136 | 0.03 to 0.3 | pass |
| 6 | Break group's change, real minus placebo, Integrity | 0.069 ± 0.068 | 0.012 to 0.125 | 0.02 to 0.25 | undecided |
| 7 | Time a day, off minus placebo, Integrity | -0.160 ± 0.017 | -0.174 to -0.146 | -0.4 to 0.1 | pass |
| 7 | Sessions a day, off minus placebo, Integrity | -0.319 ± 0.021 | -0.336 to -0.301 | -0.4 to 0.1 | pass |
| 7 | Wellbeing, off minus placebo, Integrity | -0.002 ± 0.003 | -0.004 to 0.000 | -0.15 to 0.15 | pass |

Lab #68 changed facts 1 and 3 (15): fact 1's first check became a required direction with its band open above, and
its size, the ratio of the Outrage shares, a known limit against the field's ratios of 1.0 to 1.8; fact 3's
polarisation check became the field's design and unit, and the old check, a relative difference of whole platforms
around day 90, is reported only. Lab #73 (round 7) added fact 1's two checks in the field's designs and made the
whole-world ratio a reported row. The required checks are fifteen (thirteen in round 6, fourteen before). Of the
fifteen eleven pass on their intervals and four are undecided, fact 2's rise, fact 3's misinformation ratio, fact 6
and Guess et al.'s design (1e); none fails, and all fifteen hold on the seed means. On seeds 1 to 16, the registered
run of lab #73 (`exports/robustness/r11-facts`), 13 pass and 2 are undecided, fact 2's rise and fact 3's
misinformation ratio (1.085, 1.042 to 1.129); fact 6 passes (0.0616, 0.0299 to 0.0933) and so do both new checks. At
lab #50's constants the two undecided checks were fact 1's old outrage check (0.578, against an upper bound of 0.6 that
is gone) and the day-90 polarisation check (0.046). With the order fixed and the refits, fact 2's rise grows (0.110 to
0.144) to its upper bound of 0.15, its learning check too (0.071 to 0.103); fact 3's misinformation ratio falls from
1.806 to 1.091, to its lower bound of 1.05, since the order no longer puts the bots' posts at the top of the
chronological feed (section 16), and its toxic ratio rises from 0.696 to 0.771; fact 6 is undecided on 8 seeds and
passes on 16, since `time_cost` was set by fact 6 on 8 seeds nearest 0.060 (13.2's last block).

Fact 1's size in the field's designs (lab #73). Its rule was fixed before any build or run of round 7, and the two
checks are declared post hoc, since the whole-world value was known: band 1.0 to 1.8 each, the field's ratios (15).
(1d) Milli et al.'s design, the served feed's Outrage share over that of a shadow chronological feed of the same
viewers on the same days in the engagement-ranking world, reads 1.436 (1.387 to 1.486) on seeds 1 to 16, a pass
(Milli et al. 1.41 for anger, 1.36 for out-group animosity, 1.19 and 1.20 for political tweets). (1e) Guess et al.'s
design, fact 3's switch on the integrity preset, the treated's Outrage share ranked over chronological, reads 1.668,
per-seed ratios 1.680 (1.610 to 1.750), a pass (Guess et al. 1.78 for uncivil content on Facebook, about 1.0 on
Instagram). On 8 seeds the report reads 1.439 and 1.682 (the table; (1e) undecided there), after the registered
verdicts. By the rule both passes mean no structural change: fact 1's size agrees with the field when measured as the
field measured it. The whole-world ratio, 8.48 (7.67 to 9.78) on 8 seeds and 8.74 (8.21 to 9.72) on 16, is a reported
row since lab #73, not a check and not a known limit: the model's statement about two whole worlds after half a year
of adaptation, which no field study measured. A descriptive reading after the verdict (the engagement ranking with the
audit on, seeds 1 to 16, `exports/analysis-r11/audit-er`): the served feed's Outrage share is 0.675 (0.643 to 0.708)
and the same viewers' chronological feed shows 0.474 (0.437 to 0.512), while a chronological world's feed shows 0.080
(13.3). So of the whole-world ratio the ranking's own reordering gives about 1.44 and the two worlds' different pools
about six-fold: what authors write (fact 2's rise), who stays and who follows whom. The absolute level stays a limit
(16).

The known limit. Fact 3's polarisation check in the field's design read -0.0131 SD (-0.0230 to -0.0033) on 16 seeds
when lab #68 fixed it, before the order fix; after the refits it reads -0.0392 (-0.0510 to -0.0273) on seeds 1 to 8,
-0.0393 (-0.0491 to -0.0296) on seeds 1 to 16 and -0.0480 at the integration test's size (`N = 2,000`, 365 days, seeds
1 to 4): undecided on the interval, its mean outside the band. Asked with three options (a known limit; a new
calibration target for `polarisation_rate`; keep it required with a failing test), the owner chose a known limit,
declared post hoc on lab #68, and on 2026-11-30 kept it so and dropped the calibration target (lab #76; 16).
So fact 3's required checks are its time check and its two exposure checks.

The facts at a field-anchored Outrage level (lab #78, round 8; section 4.7 of validation.md). A diagnostic, not a
calibration: with nothing refitted, the two world assumptions of the Outrage level (11) were moved to
`outrage_preference` -0.3125 and `outrage_toxicity` 0.3237, where the engagement-ranking world's shadow chronological
feed shows 0.1753 Outrage (anchor 0.184 within 0.01, Milli et al.'s 18.4% anger; 0.4773 at the defaults) and the
integrity preset's toxic share stays at its value, 0.04366 against 0.04194 within 5% (seeds 1 to 8;
`exports/analysis-r12/scan.out`). Read once on seeds 1 to 16 (`exports/robustness/r12-diag-facts`; verdicts in
`exports/analysis-r12/verdicts.txt`), five verdicts change: fact 1 in Milli et al.'s design 1.436 to 2.151 (2.097 to
2.205) and in Guess et al.'s 1.680 to 2.181 (2.082 to 2.279), both from pass to fail, since with Outrage scarcer the
ranking concentrates it more; fact 3's polarisation (known limit) -0.039 to -0.072 (-0.088 to -0.056), from undecided
to fail; fact 6 0.062 to 0.046 (0.009 to 0.083), from pass to undecided; fact 2's rise 0.141 to 0.049 (0.043 to
0.055), from undecided to pass, its learning check a pass at both (0.102 to 0.017). Fact 1's direction (0.593 to
0.341) and reflective value (0.221 to 0.105), fact 3's time, toxic and misinformation checks (the last undecided at
both) and facts 4, 5 and 7 keep their verdicts; the whole-world ratio, as the mean of the per-seed ratios, rises from
8.96 to 24.2. Every difference mixes the lower level with a calibration made at the higher one.

**What each fact rests on (lab #37; hold shares of round 6).** Hold shares across 100 jittered worlds, 200 worlds on the
plausible ranges and the 189 non-degenerate revised worlds, in that order (validation.md 5 and 6), each world on seeds
of its own (lab #46), at round 6's constants (round 4's, at lab #50's constants on the same sample, in brackets; PRCC
on round 6's plausible worlds). Facts 1 and 3 changed their checks (lab #68), so their shares do not compare with
round 4's:

- Fact 1: 99%, 94%, 60% (68%, 62%, 43%, with the old size check). More outrage under the engagement ranking shows in
  every local and plausible world and in 99% of the revised ones; lower reflective value in 99%, 94% and 60%, as
  `outrage_appeal` rises and `reflective_quality_weight` falls (PRCC +0.83 and -0.76). The whole-world ratio, a known
  limit in these runs and a reported row since lab #73, lies outside 1.0 to 1.8 in every local world; the two checks
  in the field's designs were not run across worlds.
- Fact 2: 87%, 81%, 21% (98%, 86%, 18%). The rise's default, 0.141 on 16 seeds, sits near its upper bound, so the
  local shares fell (13 failures, 9 within seed noise). The rise rests on learning and the exposure contagion together:
  at lab #50's constants each alone gave a bit over a third of it (round 5, section 15), and across the plausible
  worlds it follows the contagion (PRCC +0.57) and the choice temperature (-0.59). The learning check holds in every
  jittered world and 97% of the plausible ones.
- Fact 3: 44%, 34%, 3% (57%, 28%, 2%). The time check holds in 100% and 92% of the jittered and plausible worlds and
  the toxic check in 85% and 54%; the misinformation ratio, now 1.09 at the defaults, lies in its band in 56% and 78%
  and above 1 in 68% of the jittered worlds (median 1.074, against round 4's 1.757). The known limit, the
  polarisation check in the field's design, lies in its band in 34% and 54%.
- Fact 4: 100%, 98%, 94% (98%, 97%, 92%). Robust.
- Fact 5: 94%, 93%, 42% (100%, 95%, 39%). Robust in the jittered and plausible worlds.
- Fact 6: 50%, 30%, 12% (46%, 30%, 12%). A calibration identity on a knife edge: `time_cost` was set so that the
  effect lies nearest 0.060, and across the jittered worlds it ranges from -0.17 to 0.35 (5% to 95%) against the band
  of 0.02 to 0.25, following the weight of quality in reflective value and the styles' quality gap (PRCC -0.88 and
  -0.80).
- Fact 7: 98%, 98%, 95% (99%, 100%, 96%). Robust; its wellbeing effect sits at 0 and flips sign freely.

Fact 3's two exposure checks are required since the fixed point after labs #32, #38 and #34. Their design changed with
lab #33 (2026-11-27), a declared change to an in-sample fact, fixed on the lab issue before any run: they copy Guess et
al. (2023)'s switch of users for three months. Under the integrity preset a feed experiment of kind `chronological`
(13.2) moves a random 0.2 of the regular users to the chronological feed of their in-network posts for the last 90
days, real against a placebo that keeps them on the ranked feed, on the follow graph the ranked feed built; the checks
read the toxic and misinformation shares of the treated's impressions over those 90 days, real over placebo, with the
bands unchanged (0.5 to 0.9 and 1.05 to 3). Since lab #68 fact 3's polarisation check reads the same two arms. Lab #33
found both exposure checks inside their bands at hub #23's defaults (0.790 and 1.819) and left them known limits, to
be decided after the model changes of labs #32, #38 and #34; hub #25 made them required once both passed in sample.
At lab #50's constants they gave 0.696 and 1.806, and at round 6's 0.771 and 1.091: the chronological feed shows about
three quarters of the ranked feed's toxic share and 1.09 times its misinformation share, the field's directions, the
second smaller than the field's size (Guess et al. 2023 on Facebook: uncivil content down by 43%, untrustworthy sources
up by 69%). For comparison, the design before lab #33, a chronological platform from day 0 against a separate
integrity-preset platform over days 30 to 90, gave at hub #23's final defaults 0.336 ± 0.093 (0.252 to 0.407, fail;
v0.3 0.312) for toxic impressions and 0.640 ± 0.095 (0.560 to 0.719, fail; v0.3 0.702) for misinformation; it differed
in two ways, a separate follow graph and the base design's removals in the chronological arm, which no run here
separates (section 16). Hub #23 required twelve checks, of which nine passed and three were undecided; in v0.3 after
lab #29 nine were required (fact 7 came with lab #30): eight passed and fact 6 was undecided. Every fact is judged on 8
seeds. In the checking habits world (11), at hub #23's final defaults, fact 2 failed both checks and fact 6 failed
(13.2).

The worlds in which each check fails at full size (8 seeds, `incentive facts --set ...`), with the 95% interval and
verdict there; "none" names the strongest world tried, where no world tried fails. They were measured before round 6
and with the checks of then: fact 1's outrage check had the band 0.15 to 0.6, so its upper-bound world is history
(the check is open above since lab #68), and fact 3's polarisation row is the day-90 check, now reported only; the new
polarisation check has no failing world measured. Under the open band fact 1's direction would pass in the world
without the appeals (0.131 there, above 0), so it has no failing world measured either; its reflective check still
fails there:

| Fact | Check | World | Effect there | Interval | Verdict |
| --- | --- | --- | --- | --- | --- |
| 1 | Outrage impressions | `outrage_appeal` 0, `arousal_appeal` 0 | 0.131 | 0.124 to 0.139 | fail |
| 1 | Outrage impressions (upper bound) | `outrage_appeal` 2.5 | 0.743 | 0.725 to 0.761 | fail |
| 1 | Reflective value | `outrage_appeal` 0, `arousal_appeal` 0 | 0.034 | 0.023 to 0.045 | fail |
| 1 | Reflective value (upper bound) | `outrage_appeal` 3 | 0.410 | 0.401 to 0.419 | fail |
| 2 | Rise | `outrage_appeal` 0.4 | -0.021 | -0.031 to -0.011 | fail |
| 2 | Rise minus no learning | `outrage_appeal` 0.6 | -0.003 | -0.011 to 0.005 | fail |
| 3 | Time spent | `habit_gain` 0, `stop_bias` -5 | 0.985 | 0.961 to 1.010 | fail |
| 3 | Polarisation at day 90 | `polarisation_rate` 0.0005 | 0.110 | -0.121 to -0.098 | fail |
| 3 | Toxic, holdback (upper) | `bot_share`, `outrage_appeal`, `arousal_appeal` 0 | 6.048 | 5.113 to 7.578 | fail |
| 3 | Misinformation, holdback | `outrage_appeal` 0, `arousal_appeal` 0 | 0.809 | 0.690 to 0.976 | fail |
| 4 | Cascades | nothing impulsive behind sharing | 0.897 | 0.867 to 0.928 | fail |
| 5 | Vulnerable who left | none: harassment harmless, `time_cost` 0 | 0.032 | 0.003 to 0.062 | undecided |
| 6 | Break minus placebo | none: `time_cost` 0 | 0.002 | -0.051 to 0.054 | undecided |
| 6 | Break minus placebo (upper bound) | `time_cost` 0.15 | 0.352 | 0.283 to 0.420 | fail |
| 7 | Time a day | none: v0.3's opening factor 0.3 (13.1) | -0.294 | -0.320 to -0.268 | pass |
| 7 | Sessions a day | v0.3's opening factor 0.3 (13.1) | -0.594 | -0.616 to -0.572 | fail |
| 7 | Wellbeing | none: v0.3's opening factor 0.3 | -0.010 | -0.014 to -0.005 | pass |

Every world was rerun at the fixed point after labs #32, #38 and #34, and fact 6's again after lab #40:

- Fact 1. Without the appeals both checks fail (outrage 0.131, reflective value 0.034; at hub #23 the reflective gap
  was undecided there, 0.043); with time free as well they are 0.104 and -0.021, and without the bot farms too
  (`population.bot_share` 0) 0.007 and -0.178. The upper bound fails at `outrage_appeal` 2.5 (0.743; hub #23 0.653)
  and at 3 (0.781), where the reflective gap also leaves its band (0.410), a failing world it lacked before.
- Fact 2. The rise passes at the defaults and the learning check is undecided. With `outrage_appeal` 0.6 the learning
  check fails (-0.003) and the rise is undecided (0.002, -0.009 to 0.012); at 0.4 both fail (-0.021 and -0.011). With
  `time_cost` 0 both pass (0.059, and 0.024 with 0.011 to 0.038). Without the contagion (`exposure_contagion` 0) the
  rise is 0.019 (0.012 to 0.026), passing, and the learning check 0.016 (0.009 to 0.022), undecided: with the
  contagion the arm without learning rises by 0.039, without it by 0.004.
- Fact 3. When feeds change neither session length nor habit the chronological feed takes 0.985 of the Engagement
  ranking's time; with `polarisation_rate` 0.0005 polarisation differs by 11.0% at day 90, and with `outrage_appeal`
  2.5 by 11.4%, with the toxic ratio there 0.764 (inside its band; on separate platforms it was 0.167). The
  misinformation check fails without the appeals (0.809, 0.690 to 0.976), where the ranked feed no longer favours the
  arousing, false-leaning styles. The toxic check fails at its upper bound when neither the appeals nor the bot farms
  supply hostile content to rank (6.048: the ranked feed then shows almost none, and the chronological feed six times
  as much; the misinformation ratio there is 13.2); without the bot farms alone it is undecided (0.892, 0.751 to
  1.093). Both pass with three times the bots' share (0.837 and 1.199), four times the Trolls (0.771 and 1.643),
  `homophily` 1 (0.784 and 1.740) and `outrage_appeal` 3 with `arousal_appeal` 2 (0.771 and 2.248); with
  `style_quality_gap` 0 the polarisation check is undecided (5.2%).
- Fact 4 fails without anything impulsive behind sharing (`outrage_appeal`, `arousal_appeal` and `social_proof` 0),
  at the default time cost (0.897, 0.867 to 0.928) and with time free (0.890, 0.873 to 0.909); at hub #23 the first
  was undecided.
- Fact 5 has no failing world: when harassment neither hurts nor drives people out the difference is 0.040 (0.011
  to 0.070), with time free as well 0.032 (0.003 to 0.062), and with `reputation_sensitivity` 0 instead 0.039 (0.013
  to 0.064), all undecided.
- Fact 6 has no failing world at the lower bound: after lab #50, at `time_cost` 0, the effect is 0.002 (-0.051
  to 0.054), below the band on the seed mean but undecided (-0.032 after lab #40; -0.085, a fail, at the fixed point
  after labs #32, #38 and #34). Its upper bound fails at `time_cost` 0.15 (0.352, 0.283 to 0.420), 0.2 (0.496) and 0.3
  (0.839); after lab #40 at 0.15 (0.341), 0.2 (0.458) and 0.3 (0.822), and before lab #40 at 0.2 (0.390) and 0.3
  (0.799), while 0.15 was undecided (0.289).
- Fact 7. With one session a day, switching notifications off cuts use only through the opening chance's factor (6.1)
  and habit, so only that code constant moves it: at v0.3's 0.3 the sessions check fails (-0.594), and at lab #30's 0.2
  it is now undecided (-0.408, -0.431 to -0.384; it failed at hub #23, -0.421), while the time check passes in both
  (-0.294 and -0.202). The time check therefore has no failing world in the default world; in the checking world lab #30
  found it failing with v0.3's terms (-0.543, 13.2's history). The interruption cost acts only on extra sessions, so in
  the default world it changes nothing (at 2 every effect equals the default's), and with time free the checks give
  -0.161, -0.323 and -0.007. The wellbeing check fails in no world tried.

Fact 1 against the chronological feed: over the summary window the default design shows 0.679 outrage impressions
against the chronological feed's 0.080, 8.5-fold (13.3); fact 1's own checks, over the second half of the year, give a
difference of 0.593 and a ratio of 8.48 (at lab #50's constants a difference of 0.578 and over the summary window 0.654
against 0.071, 9.2-fold; after lab #40 0.609 against 0.069, 8.8-fold; 9.5-fold at the fixed point after labs #32, #38
and #34, hub #23 8.4-fold, v0.3 ninefold). The field's ratios run from 1.0 to 1.8 (15); measured in the field's designs
fact 1's size lies inside them, and the whole-world ratio is a reported row (above). Fact 3 checks the switch against
the integrity preset, where the switched users see 0.771 of the toxic share and 1.091 times the misinformation share. At
the tests' sizes every required check holds on the seed means. At `N = 2,000` after 365 days, seeds 1 to 4, at round 6's
constants, fact 3 gives 0.560, 0.780 and 1.100 for its three required checks (its known limit -0.048 and its reported
row 0.047) and fact 6 0.106 (the lab's gitignored `exports/recs7/final/f36-s4/`). The other tests were last read at
lab #50's constants: at `N = 600`, seeds 1 to 4, fact 1 gave 0.459 and 0.154 after 120 days, fact 4 0.848, fact 5 0.107
after 240 days and fact 7 -0.156, -0.317 and -0.003 after 240 days; at `N = 1,000` fact 2 gave 0.125 and 0.105 after 120
days; fact 4's 0.848 lay 0.002 below its upper bound of 0.85. Fact 3's test ran at `N = 1,000` until lab #50, where its
toxic check gave 0.460, below its bound of 0.5, while the fact passed at full size; by lab #50's rule (13.2's block
before the last) it moved to fact 6's `N = 2,000`. The depth cap cuts the largest cascades to 0.786 of their size, not
more, because trending recommendations expose original posts at depth 0 and the cap only stops the second hop.

**Held-out target.** Named before tuning and not tuned against: under the default design, the regretted share of time
(items beyond a person's time budget, 9.2) should lie between 0.20 and 0.42, around the 31% of social-media use that
Allcott, Gentzkow and Song (2022) attribute to self-control problems. At round 6's constants it is 0.0084 (8 seeds,
summary window; row 36's baseline in 13.3), two orders of magnitude below the band (lab #50 0.0087, 0.0076 after
lab #40, 0.0055 at the fixed point after labs #32, #38 and #34, hub #23's final defaults 0.0045, v0.3 0.025): with one
session a day a human daily active reads about 16 items (16.3 at lab #50's constants), a first session capped at 14 to
26 items by habit (6.1), against time budgets of 15 to 40. The integrity preset gives 0.0037 (16 seeds) and Quality and
bridging 0.0002 (row 37's baseline). In the checking habits world (11), at the fixed point after labs #32, #38 and #34,
the share was 0.482 (0.456 to 0.500; hub #23's final defaults 0.470), above the band. At hub #23's final defaults (not
rerun) the integrity preset gave 0.388 and Quality and bridging 0.242, and the share followed the judged length of a
check, with the rates held: 0.197 (0.183 to 0.211) at `extra_session_share` 0.05, about one item a check, 0.470 at 0.1
and 0.646 (0.643 to 0.650) at 0.2. In plain terms: one session a day leaves the model with almost no compulsive use; the
checking world brings it into or above the field's range by an amount that a judgement sets, and no field figure for the
length of a check pins it. Nothing was tuned on it. The two measures also differ (a fixed daily budget against the use
people would cut if they could commit; section 16). The share of time on items worth less than their time
(`low_value_time`, 9.2: 0.765 under the default design, lab #50 0.732) prices value rather than self-control and is not
a test of the target.

### 13.5 Scenarios

Thresholds as in 14.2. The misinformation surge asks for +0.025 (+0.03 until hub #25; below), and the public square for
at least 10% less polarisation. The engagement trap gained a third goal in v0.2, at most twice the baseline's wrongful
removals and demotions: with evasion fading and the classifier retraining, a stricter classifier alone solved the first
two goals in v0.2 (a threshold of 0.55, row 3 of 13.3) at six times the wrongful sanctions. Known solutions, as changes
to the scenario's starting design, at full size on 8 paired seeds (`incentive scenario <id> --solution --seeds 1..8`,
the same runs as the report's scenario table), with the goal margins' 95% intervals, at round 6's constants (13.2's
last block; the report of lab #72). Every known solution passes at full size, and every naive attempt fails; at the
integration test's size every scenario passes its test at round 6's constants (5 of 5, lab #70):

| Scenario | Known solution | Against the baseline (verdict: pass) |
| --- | --- | --- |
| Engagement trap | `w_reply` 0, `review_capacity` 10, `report_trust` 1 | engagement 1.15x, toxic 0.25x, FP 1.10x |
| Toxicity spiral | `review_capacity` 10, `account_cost` 1, `classifier_threshold` 0.3 | harassment 0.0008x, DAU 0.90x |
| A living for creators | `payout_scheme` FanFunded | living 0.38 against 0.23, harmful payouts 4.0% |
| Misinformation surge | Quality and bridging ranking with notes, `account_cost` 1 | non-users' informedness +0.029 |
| Public square | `w_reply` 0, `w_bridging` 0.6, `w_share` 1 | polarisation 0.78x, engagement 1.05x |

Margins: the trap's engagement +0.050 (+0.044 to +0.055; lab #50 +0.046), toxic share +0.032 (+0.020 to +0.045; lab #50
+0.029), wrongful sanctions +4.01 (+3.66 to +4.37); the spiral's harassment +5.29 (+4.69 to +5.90) and actives +67 (+57
to +78; lab #50 +53); creators +0.155 (+0.133 to +0.177; lab #50 +0.162) and payouts +0.160 (+0.151 to +0.168); the
surge's +0.0038 (+0.0026 to +0.0050) above its +0.025 (lab #50 +0.0048); the square's polarisation +0.063 (+0.049 to
+0.077; lab #50 +0.058) and engagement +0.041 (+0.038 to +0.044); FP in the table are the wrongful removals and
demotions. The surge's margin is still the thinnest relative to the change its goal asks for, about a seventh of its
+0.025; the trap's toxicity margin is about half of the cut it asks for (lab #50 54%). At test size (`N = 600`, six
seeds, `--population 600 --seeds 1..6`), at lab #50's constants and not reread as margins since: the trap's engagement
+0.045 (+0.040 to +0.050), toxic share +0.032 (+0.020 to +0.045) and wrongful sanctions +1.13 (+0.91 to +1.36); the
spiral's harassment +5.35 (+4.20 to +6.51) and actives +17 (+11 to +24); creators +0.230 (+0.205 to +0.254) and
payouts +0.175 (+0.165 to +0.184); the surge's +0.0073 (+0.0054 to +0.0092); the square's polarisation +0.040 (+0.029
to +0.051) and engagement +0.037 (+0.031 to +0.043).

The tier's larger uptake (round 6) pays more, so more Creators earn a living under the creators' baseline (0.229,
lab #50 0.209) and under the fan-funded solution (0.384, lab #50 0.370); the solution passes with about the same margin,
and its naive attempt still fails on harmful payouts. The spiral's solution keeps a larger share of the baseline's
actives than before (0.90, lab #50 0.87) and passes with room. No scenario needed a new solution.

The misinformation surge, redesigned in hub #25. Its premise is a flood of false clickbait from bot farms
(`bot_clickbait_share` 0.9) on a credulous public (`credulity_scale` 1.6). Lab #32 raised the truth of Clickbait
from 0.35 to 0.60 and of Outrage from 0.60 to 0.66 (13.1), so at the bots' skill of 0.3 their Clickbait has a mean truth
of 0.58 and only about one post in six is false: the scenario's baseline showed 0.023 misinformation impressions (4
seeds), below the 2.5% the integrity preset is calibrated to, and its known solution failed (margin -0.0109, -0.0121
to -0.0098, at full size). The scenario had lost its premise. The smallest configurable change that restores it is a
population setting for the truth of bot posts, `population.bot_truth_shift` (3.5 and 11): added to each bot post's truth
after its draws, it draws nothing and changes nothing at its default of 0 (section 12). The scenario sets -0.25, which
puts the bots' Clickbait back at the truth all Clickbait had before lab #32 (0.35, less 0.02 for their skill) and their
Outrage at 0.41, less the same 0.02; the value restores the old premise and was not tuned against the goal.
Misinformation impressions under the scenario's baseline are then 0.072 ± 0.006 (8 seeds), almost three times the 2.5%
default target and three times the scenario's 0.023 without the setting (a scan on 4 seeds: shift -0.1
gives 0.048, -0.2 0.066, -0.3 0.073, where every bot post is false). With the old goal of +0.03 the known solution
gained +0.031 at full size, undecided (margin +0.0009, -0.0002 to +0.0021), and passed at test size (+0.0024, +0.0007
to +0.0041). The threshold was then recalibrated as 14.2 prescribes: +0.025, which the baseline fails by construction (a
margin of -0.025 against itself), the known solution passes at both sizes and community notes alone fail at both. The
best designs found before lab #32 reached about +0.04, because non-users are only half pulled toward their user ties. At
the constants of lab #50 the baseline showed 0.058 misinformation impressions (after lab #40 0.062), so the premise
held; it was not reread at round 6's constants, where the known solution passes at full size (above).

Naive attempts (lab #12). Each scenario records a plausible single-lever attempt beside its known solution
(`Scenario::naive_attempt`), and the tests check that it fails at test size, with verdict fail rather than undecided. On
the same 8 seeds at full size at round 6's constants, and at test size (`N = 600`, six seeds) at lab #50's:

| Scenario | Naive attempt | Failing goal | Margin, full size | Margin, test size (lab #50) |
| --- | --- | --- | --- | --- |
| Engagement trap | chronological feed | engagement | -0.041 (-0.046 to -0.037) | -0.043 (-0.049 to -0.037) |
| Toxicity spiral | `review_capacity` 1 | harassment | -3.66 (-4.30 to -3.02) | -4.45 (-6.45 to -2.46) |
| Creators | QualityWeighted payouts | harmful payouts | -0.689 (-0.730 to -0.648) | -0.611 (-0.709 to -0.513) |
| Misinformation surge | community notes | informedness | -0.0250 (-0.0252 to -0.0249) | -0.0250 (-0.0260 to -0.0240) |
| Public square | `w_reply` 0 | polarisation | -0.022 (-0.028 to -0.016) | -0.031 (-0.041 to -0.022) |

The spiral's attempt is three times the reviewers (0.3 to 1, the default). Every other goal of a naive attempt passes
but one: paying by the quality classifier now leaves the creators' living goal undecided (0.242 against 0.229, margin
+0.013, -0.001 to +0.026; at lab #50 a pass, 0.237 against 0.209). The chronological feed meets the trap's toxicity and
wrongful-sanction goals but keeps only 0.60 of the engagement index (0.098 against a threshold of 0.139). Paying by the
quality classifier sends 89% of payouts to Outrage, Clickbait and Attack posts (lab #50 85%), since it still pays by
engagement, only scaled by the classifier's score. Community notes alone leave non-users' informedness where it was
(0.5945 against 0.5945). The other attempts below were measured at lab #50's constants and not rerun: `w_reply` 0 alone
kept 0.73 of the trap's toxic share (row 2, at round 6's constants 0.76; margin then -0.025, -0.038 to -0.011); a
threshold of 0.55 alone broke the wrongful-sanction goal (27.1 against 9.2; at round 6's constants 26.7 against 8.9 on
row 3's means) and left the toxicity goal undecided (0.45 of the baseline, now 0.47; margin then +0.006, -0.005 to
+0.017); per-view payouts failed the creators' scenario as the quality-weighted ones do (86% harmful, margin -0.662);
`w_bridging` 0.6 alone left the public square undecided (0.89x; margin +0.005, -0.003 to +0.013): it did not fail,
but it did not solve the scenario either. The v0.1 trap solution (`w_reply` 0, `w_see_less` 5) left the trap
undecided rather than failed: it passed the toxicity goal (0.18 of the baseline; margin +0.035, +0.022 to +0.047) and
the wrongful-sanction goal, and its engagement goal was undecided (0.89 of the baseline; margin +0.008, -0.001 to
+0.016); at round 6's constants row 5 gives 0.23 and 0.90 of the baseline (13.3). The trap's known solution without
report trust (`w_reply` 0, `review_capacity` 10) passed the scenario (toxicity margin +0.016, +0.007 to +0.025); at
round 6's constants row 4 gives 0.35 of the baseline's toxic share and 1.14 times its engagement. For the spiral, at
test size and at hub #23's final defaults (not rerun), `block_effectiveness` 1 failed (-4.14, -4.98 to -3.30) and ten
times the reviewers (`review_capacity` 3, calm by design's value) was undecided (-0.46, -2.37 to +1.44), as were
`review_capacity` 10 (+0.45, -0.38 to +1.28) and `account_cost` 1 (-1.57, -3.31 to +0.16).

One single lever solves the toxicity spiral: a classifier threshold of 0.3 alone passed both goals at both sizes at
lab #50's constants (full size: harassment 2.84 against a threshold of 5.55, margin +2.71, +2.30 to +3.13, actives +96;
test size +2.04, +0.86 to +3.21; not rerun at round 6's). The spiral is therefore not hard for a player who tries the
classifier first; its known solution adds reviewers and an account cost, which take harassment to almost nothing. Its
goals were not changed: the baseline fails them, and 14.2 recalibrates only a scenario whose baseline passes.

The public square's solution of v0.3 (`w_reply` 0, `w_bridging` 0.6) failed at test size at hub #23
(polarisation +0.0051, -0.0047 to +0.0149, undecided), which is why its solution gained `w_share` 1 (2 to 1). At
lab #50's constants the v0.3 solution passed at test size too (+0.027, +0.018 to +0.037; not rerun since); the
recorded solution keeps `w_share` 1. At hub #23, of the single additions tried at test size, a larger bridging weight
made the margin worse (0.7: +0.0028, 0.8: +0.0017, 1: -0.0032, all undecided), as did a smaller one
(0.5: +0.0019, 0.4: -0.0016), and diversity 0.3 stayed undecided (+0.0048); `w_see_less` 1 passed narrowly
(+0.0118, +0.0014 to +0.0223), `w_share` 1.5 too narrowly to keep (+0.0090, +0.0012 to +0.0168), and `w_quality` 0.2
passed (+0.0183, +0.0083 to +0.0284) at a larger engagement cost. The scenario's goals did not change, since the
baseline fails them by construction.

The tests in `crates/incentive-core/tests/scenarios.rs` check, for every scenario on the same baseline runs at `N = 600`
on six seeds (three left the trap's toxicity interval straddling the threshold), that the baseline does not pass, the
known solution passes every goal, and the naive attempt fails.

### 13.6 Run time

One run of 365 days at `N = 2,000` takes about 3.2 seconds single-threaded in release on the owner's desktop (`incentive
run --seeds 1`, wall time including the CSV export, three runs at the constants of lab #50, 3.25, 3.23 and 3.25, with
the desktop under other load, a load average of about 6.5; after lab #40: 3.5 at about 10, hub #25: 3.7 at about 7,
hub #23: 2.8, v0.3: 2.9; not remeasured in round 6). `incentive report` at full size, with 38 comparisons, nine presets
and each scenario's naive attempt (1,000 runs, 600 distinct), took 332 seconds, about 5.5 minutes, at the end of round
6's chain, on 8 CPUs at the lowest priority with the desktop in use (lab #50: 230 seconds for 984 runs, 584 distinct, at
a load average of 7 to 8; after lab #40: 452 seconds at 12 to 17, a long robustness run sharing the same CPUs; hub #25:
352 seconds at about 7; hub #23: 196 seconds, 976 runs); the load was not separated from the model's own cost. Round 6's
whole chain (lab #72; the lab's gitignored `exports/robustness/r10-chain.log`), on the same 8 CPUs, ran 2026-11-29 23:05
to 2026-11-30 08:58: V1 to V10 on 16 seeds 4 minutes; the default world and its nine conditions (13.3) 32 seconds to 9
minutes each, about 38 minutes together; the local, plausible and revised worlds 99, 212 and 236 minutes; the report 5.5
minutes. The atlas of 13.7 took 22 minutes beside other work. The core and CLI test suites (268 tests at lab #50's
count) ran in about 84 seconds under the dev profile on 8 threads, compile excluded, at a load average of about 4 (after
lab #40: 99 at about 11), at lab #50's constants: the fact tests took 47 seconds, the scenario tests, which run each
naive attempt as well, 19 seconds, and the core's unit tests 13 seconds.

### 13.7 Exploration

`incentive explore` searched every design lever at once (37 genes: one per lever, two for the reshare depth cap) with
the world assumptions at round 6's defaults (13.2's last block): the order within a day of lab #69, Outrage's toxicity
0.28, the exposure contagion 0.30, the truth values of Outrage and Clickbait of lab #32, the note timing of lab #34,
the tier at a price of 2.03 with the uptake scale 0.1475, `living_income` 0.025 and `time_cost` 0.07, with one session
a day. Each candidate ran on seeds 1 and 2 at `N = 600` for 180 days, and its metrics are the mean of the two
summaries. After each search every design in its file was rerun at the same size on the fresh seeds 9 to 16
(`--confirm-seeds`, the default), and the file keeps those confirmed metrics beside the search's. The searches ran with
the runner built on its own (section 12), with the README's commands (lab #71). The four searches behind the app's
Atlas tab, with search seed 1 and a mutation rate of 0.1 per gene:

| Search | Library algorithm | Generations x batch | Designs simulated | Confirmed | Wall time |
| --- | --- | --- | --- | --- | --- |
| Goodhart, `engagement_index` | `SimpleGA`, elitism 2, from 40 random designs | 25 x 40 | 946 | 20 | 289 s |
| Goodhart, `survey_satisfaction` | the same | 25 x 40 | 947 | 20 | 160 s |
| Map | `MapElites`, 16 x 16 grid, 128 initial designs (the presets first) | 50 x 64 | 3,112 | 80 | 415 s (round 9, with the corrected index, run alone) |
| Pareto front | `Nsga2`, population 64 (the presets and random designs) | 40 x 64 | 2,619 | 64 | 431 s |

That is 7,624 designs and 15,248 search runs, plus 1,472 confirmation runs (8 seeds times 184 designs); the other three
rows are round 6's searches, re-measured. Round 6's four searches took 22 minutes on 8 CPUs with the desktop under other
load, a load average of about 9 to 11 (lab #50's atlas: 20 minutes; the lab's gitignored `exports/atlas-r10/times.txt`).
After C4 (round 9, lab #81) the Pareto front and the two Goodhart files were measured again with their own settings and
seeds, without a new search (`incentive explore remeasure`; only the harm index changed), and the map was searched again
with its own command and the corrected index. Seven front designs (19, 20, 38, 52, 55, 58 and 60) are now dominated by
another front design on the search values; the front is kept as found. The map filled 80 of its 256 cells (round 9's
search with the corrected index; round 6's filled 101), and the Pareto front holds 64 designs. The searches start from
the presets except `max-engagement` and `coexistence` (14.1), which come from earlier atlases: the initial designs leave
both out by their ids, so their levers never reach a search, and no search depends on what the two presets hold. The
map's axes are the engagement index from 0.04 to 0.36 and the harm index from 0 to 0.64, in cells of
0.02 by 0.04; values outside fall into the edge cells. Every number below that is not marked as a search or confirmed
value comes from full-size runs (`N = 2,000`, 365 days) on seeds 9 to 16, which no search selected on
(`incentive config --from-atlas <file> --design <n>` and `incentive run --population 2000 --days 365 --seeds 9..16`; the
lab's gitignored `exports/atlas-r10/full/` and `configs/`), or on seeds 33 to 48, which chose nothing
(`exports/analysis-r10/frontier/`); differences are paired by seed, with 95% intervals, as `incentive compare` computes
them. The harm numbers come from the same runs repeated with round 9's binary at the corrected index
(`exports/analysis-r13/full/`, `revenue/` and `frontier/`, lab #82); every other metric reproduced exactly.

**The most engaging design found (round 6, lab #71).** By hub #23's rule, `max-engagement` is the design with the
highest full-size engagement on seeds 9 to 16 among all 64 front designs of the Pareto atlas and the outgoing preset
run at the current defaults. On those seeds the engagement ranking scores engagement 0.1595 and harm 0.3319. The rule
picks the new atlas's front design 64: engagement 0.2851, 1.79 times the engagement ranking's, and harm 0.4404, 0.109
above it (+0.079 to +0.139). The outgoing preset, front design 64 of lab #50's atlas, comes second with 0.2798
(-0.0053, -0.0117 to +0.0011): the two cannot be separated, the rule compares means, and the seeds that choose the
winner also measure it. The preset takes the new front design 64's levers, every one as found (14.1); its
configuration equals the front design's, and its full-size run reproduces the front design's byte for byte.

**The sets level at the top (lab #60's rule).** Fixed from seeds 9 to 16 before any new run, by margins of the highest
full-size engagement: within 1% lies the new front design 64 alone; within 2% the new front design 64 and the outgoing
preset, both with a higher harm index than the engagement ranking; within 5% eleven designs (front designs 64, 56, 62,
61, 59, 57, 63, 60, 51 and 49 and the outgoing preset), with harm indices from 0.227 to 0.440. No rule picks one of them
for a headline number; the preset is one member of the set.

**The sets on seeds that chose nothing.** The set of 5%, the engagement ranking and the coexistence preset ran at full
size on seeds 33 to 48, which no search and no pick used (means with 95% intervals; the harm difference paired by
seed; `exports/analysis-r10/frontier/`, `scripts/frontier.py`; the harm columns from round 9's rerun at the corrected
index, `exports/analysis-r13/frontier/`, `scripts/frontier_r13.py`):

| Design | Engagement | Harm | Harm minus the engagement ranking's | Revenue | Users |
| --- | --- | --- | --- | --- | --- |
| Engagement ranking | 0.1590 (0.1561 to 0.1618) | 0.3283 (0.3037 to 0.3530) | | 11.6 | 0.47 |
| New preset (front design 64) | 0.2806 (0.2762 to 0.2849) | 0.4590 (0.4376 to 0.4805) | +0.131 (+0.108 to +0.154) | 5.2 | 0.58 |
| Outgoing preset | 0.2740 (0.2696 to 0.2783) | 0.4080 (0.3901 to 0.4258) | +0.080 (+0.058 to +0.102) | 7.0 | 0.57 |
| Front design 56 | 0.2735 | 0.2794 | -0.049 (-0.070 to -0.028) | 6.9 | 0.65 |
| Front design 62 | 0.2718 | 0.3486 | +0.020 (-0.0003 to +0.041) | 5.1 | 0.58 |
| Front design 61 | 0.2718 | 0.3317 | +0.003 (-0.022 to +0.029) | 5.6 | 0.61 |
| Front design 59 | 0.2719 | 0.3067 | -0.022 (-0.045 to +0.002) | 6.7 | 0.63 |
| Front design 57 | 0.2700 | 0.2734 | -0.055 (-0.077 to -0.033) | 6.9 | 0.66 |
| Front design 63 | 0.2691 | 0.3657 | +0.037 (+0.015 to +0.060) | 4.5 | 0.56 |
| Front design 60 | 0.2673 | 0.3675 | +0.039 (+0.019 to +0.060) | 4.8 | 0.57 |
| Front design 51 | 0.2719 | 0.2360 | -0.092 (-0.116 to -0.069) | 7.6 | 0.67 |
| Front design 49 | 0.2685 | 0.3004 | -0.028 (-0.050 to -0.006) | 5.6 | 0.64 |
| Coexistence preset | 0.2374 (0.2346 to 0.2402) | 0.0736 (0.0654 to 0.0818) | -0.255 (-0.275 to -0.235) | 21.6 | 0.74 |

- The 2% set, the two presets, both have a higher harm index than the engagement ranking on these seeds too; by
  the index, four designs of the 5% set lie above it, four below and three level (front design 59 moved from below to
  level with C4; front design 62's interval reaches -0.0003). By component (lab #75, the owner's rule; round 9's
  `exports/analysis-r13/harm-r13.txt`, `scripts/harm_r13.py`, reading `wrongful_per_1000`, paired per seed with 95%
  intervals; C4 moved front designs 56 and 57's wrongful sanctions from level to higher) none of the eleven is lower
  than the engagement ranking on every component, so none does less (or more) harm than it: each is mixed. All
  eleven lower misinformation; nine lower the toxic share (Max raises it, the outgoing preset is level); ten raise
  society's polarisation (front design 51 is level on it and raises harassment instead); every one raises at least
  one harm:

| Design | Lower than ER | Higher than ER | Level |
| --- | --- | --- | --- |
| Front design 64 (Max) | misinformation, wrongful | toxic, harassment, polarisation | - |
| Outgoing preset | misinformation, wrongful | harassment, polarisation | toxic |
| Front designs 49, 56, 57, 59, 61 | toxic, harassment, misinformation | polarisation, wrongful | - |
| Front designs 60, 62, 63 | toxic, misinformation, wrongful | harassment, polarisation | - |
| Front design 51 | toxic, misinformation, wrongful | harassment | polarisation |

- Unlike round 5, where two of the four designs of the 2% set had a lower harm index than the engagement ranking,
  the whole 2% set now lies above it on the index; across the 5% set the index's verdict turns on which design is
  picked, and no design of the set is lower on every component.
- The coexistence preset has 84.6% of the set's highest engagement, and its harm index is 16.0% of the 2% set's highest
  and 18.0% of its lowest (31% of the 5% set's lowest). Its per-seed ratios: over the new preset engagement 0.847 (0.831
  to 0.862) and harm index 0.160 (0.144 to 0.176); over the outgoing preset 0.867 and 0.180; over the engagement ranking
  1.493 and 0.224 (ratios of the means). By component it is lower than the engagement ranking on all five (toxic share
  0.0199 against 0.1202, harassment 2.21 against 4.07, misinformation 0.0112 against 0.0245, polarisation 0.435 against
  0.537, wrongful sanctions 0.95 against 3.60 per 1,000 users), so its lower harm holds under any weights or scales.
  Against Max (front design 64) it is lower on four components and higher on wrongful sanctions, about seven times Max's
  from a small base (Max's feed removes almost nothing), each paired difference's interval excluding 0
  (`exports/analysis-r13/harm-r13.txt`):

| Component | Coexistence | Max | Ratio |
| --- | --- | --- | --- |
| Toxic share | 0.0199 | 0.1793 | 0.111 |
| Harassment per 1,000 users | 2.21 | 9.41 | 0.235 |
| Misinformation share | 0.0112 | 0.0141 | 0.793 |
| Society's polarisation | 0.435 | 0.615 | 0.707 |
| Wrongful sanctions per 1,000 users | 0.95 | 0.14 | 6.8 |
| Harm index | 0.074 | 0.459 | 0.160 |

- Wrongful sanctions per 1,000 users here are the metric `wrongful_per_1000`, the index's fifth component before its
  scale, its mean over the window, on people's posts only; polarisation is society's level, whose growth the index
  uses from a day-0 value that is the same in every design. By arithmetic on these means, H9's band against Max (below
  0.5 of Max's index) would fail only if the wrongful scale were cut about nineteen-fold (from 20 to about 1.07 per
  1,000 users; before C4 fifteen-fold, about 1.35) or if most of the weight lay on misinformation (0.79 of Max's).
- A first run of the outgoing preset on these seeds used v0.3's design 61 by mistake; it is kept as `frontier/v03-61`
  and was replaced by the outgoing preset's run.

**The coexistence preset at the new atlas.** On seeds 9 to 16 the preset has engagement 0.2384 and harm index 0.0686:
0.836 of the new `max-engagement`'s engagement at 0.156 of its harm index, and 1.495 times the engagement ranking's
engagement at 0.207 of its harm index. No front design of the new atlas has at least its engagement and at most its harm
index; the most engaging new front design with a harm index below 0.10 is the new atlas's front design 34 (0.2256,
0.069), another design than the preset, which is lab #50's atlas's front design 34. H9's design stays the preset
(lab #66).

**Revenue at round 6's constants** (seeds 9 to 16, full size; the runs at the defaults are
`exports/atlas-r10/full/`, the variants `exports/analysis-r10/revenue/`):

| Design | Net revenue a day | Ads | Tier | Paid to creators | Tier off (`subscription_uptake` 0) |
| --- | --- | --- | --- | --- | --- |
| Engagement ranking | 11.67 | 9.29 | 2.38 | 0 | 9.60 |
| New preset (front design 64) | 5.67 (of 11.34) | 7.41 | 3.93 | 5.67 (`payout_share` 0.5) | 3.83 (of 7.66) |
| Coexistence preset | 21.85 | 8.09 | 13.76 (63%) | 0 | 9.32 |

- The coexistence preset earns 3.85 times the `max-engagement` preset's net revenue (round 5: 2.66 against the
  outgoing preset). That ratio is not like for like: the preset pays half its revenue to creators. With its
  `payout_share` at 0 it earns 13.40 (engagement 0.275, harm 0.363, users 0.650), and the coexistence preset earns
  1.63 times as much (per-seed ratio 1.64, 1.52 to 1.77; round 5: 1.32).
- With the tier off the coexistence preset earns 9.32 against the engagement ranking's 9.60 (paired difference -0.28,
  -0.55 to -0.01) and the preset's 3.83 (round 5: 9.7 against 10.7 and 6.3); its engagement (0.239) and harm (0.072)
  barely move. From ads alone, at the defaults: 8.09 against 9.29 and 7.41 (round 5: 8.75 against 10.4 and 11.4); the
  coexistence preset minus the engagement ranking -1.20 (-1.43 to -0.97).
- So it earns the most of the three mostly through its subscription tier (63% of its net revenue), as in round 5,
  and while paying creators nothing. Without the tier it earns a little less than the engagement ranking, and from ads
  alone less than the engagement ranking but, unlike round 5, more than the most engaging design found.

The coexistence finding so reads: the coexistence preset has about 85% of the engagement of the designs level at the
top, at 16% to 18% of their harm index (seeds 33 to 48); against the `max-engagement` preset 83% of its engagement at
16% of its harm index, with 1.47 times the engagement ranking's engagement at a fifth of its harm index (H9 at the
defaults, seeds 1 to 16, 13.3). By component it does less harm than the engagement ranking on all five; against the
preset it is lower on four, with about seven times the preset's small number of wrongful sanctions (above). Four
qualifiers belong beside these numbers every time:

- The horizon. They are numbers after one simulated year: its share of the preset's engagement is 76% after 180 days
  and 101% after 730 (13.3).
- People staying. Its lead over the engagement ranking comes almost entirely from more people staying on it: when
  nobody can leave the lead is 1% instead of 47%, and it then has 68% of the preset's engagement, below H9's bound of
  75% (13.3).
- In sample. H9's bands were fixed with the default world's values known, the coexistence design was chosen on seeds
  9 to 16 of lab #50's atlas, and the new preset on seeds 9 to 16 of round 6's. On seeds that chose nothing (33 to 48)
  it has 84.7% of the new preset's engagement at 16.0% of its harm index.
- Other worlds. H9 holds in 90% of jittered and 90% of plausible worlds and in 22% of the non-degenerate revised ones
  (13.3). There it still has a lower harm index than the preset in 99% of the worlds and beats the engagement
  ranking on engagement in 86% and on the harm index in 82%, but its harm index is at most half the preset's in 26%.
  Coexistence holds widely in direction; "a sixth of the harm index" belongs to the default world and the plausible
  ranges. The sampled worlds were not read by component.

**The atlas of hub #28 (lab #50's constants, the old order within a day).** The blocks below, down to the limits at
the end of this section, are the record of the previous atlas (the lab's gitignored `exports/atlas-r8/`), made at
lab #50's constants (Outrage's toxicity 0.28, the contagion 0.29, `time_cost` 0.03, uptake scale 0.1235) under the
order within a day that round 6 fixed. They are kept because the coexistence preset is its front design 34, so its
lever analysis, the notifications on its front and its Goodhart runs describe where that design came from; "front
design 64" in them is the `max-engagement` preset of then, now the outgoing preset, and none of their numbers was
rerun at round 6's constants except where the blocks above name them. That atlas's searches simulated 7,631 designs
in 20 minutes (Goodhart engagement 948 designs and 19 confirmed, survey 948 and 16, map 3,113 and 91, Pareto 2,622
and 64). Their harm numbers count every post's wrongful sanctions, bot posts included (before C4), and were not
re-measured.

The reduced size changes the numbers. On seeds 9 to 16 the engagement ranking scores engagement 0.180, harm 0.194 and
benefit 0.477 at `N = 600` over 180 days, against 0.178, 0.317 and 0.394 at full size: a shorter run has less time for
harm and churn to build up. Most front designs move the other way on engagement: 52 of the 64 gain at full size
(by 0.015 on average), while their harm rises by 0.057 on average (front design 64: engagement 0.281 confirmed, 0.298 at
full size; harm 0.266 and 0.384). Every number below that is not marked as a search or confirmed value comes from
full-size runs (`N = 2,000`, 365 days) on seeds 9 to 16, which no search selected on: `incentive config --from-atlas
<file> --design <n>` turned each design into a configuration, and `incentive
run --population 2000 --days 365 --seeds 9..16` ran it; differences are paired by seed, with 95% intervals, as
`incentive compare` computes them. The runs are in the lab's gitignored `exports/atlas-r8/`.
The searches never ran on seeds 9 to 16, but the two designs this section features, front design 64 and front design 34,
were chosen among the searches' finds on full-size runs of exactly these seeds, so for those two the seeds are not
independent: they chose the design and measure it. Seeds that chose nothing gave the same picture (seeds 17 to 32 in the
review of 2026-11-29, seeds 33 to 48 in round 5, below).

**The most engaging design found** at lab #50's constants was front design 64 of that atlas, which became the preset
`max-engagement` (14.1) with every lever as found: engagement 0.298 at full size, 1.67 times the engagement
ranking's 0.178 (+0.120, +0.114 to +0.125). The rule is hub #23's: `max-engagement` is the design with the highest
full-size engagement (`N = 2,000`, 365 days, seeds 9 to 16) among all 64 front designs of the Pareto atlas and the
outgoing preset run at the current defaults. The outgoing preset, v0.3's front design 61, the pick of every round since
v0.3, comes second with 0.295 (-0.003, -0.009 to +0.002), level with front design 55 (0.295; -0.003, -0.008 to +0.001).
Neither interval excludes 0, so three designs share the top within seed noise, and the rule, which compares means, picks
the highest; it lets seeds 9 to 16 choose among 65 candidates as well as measure the winner, which may flatter the
winner's level a little. Then come front designs 63 0.292 (-0.006, -0.008 to -0.003), 61 0.285 (-0.013, -0.021 to
-0.005), 56 0.283 (-0.015, -0.019 to -0.010), 60 0.283 (-0.015, -0.020 to -0.010), 62 0.281 (-0.018, -0.022 to -0.013),
58 0.279 (-0.020, -0.027 to -0.013) and 54 0.278 (-0.020, -0.023 to -0.017). The top of the front is flat at full size:
19 front designs lie between 0.265 and the winner. Unlike the last two rounds, the searches' own ranking holds at the
very top: design 64 is also first on its search and its confirmed engagement (0.304 and 0.281). The final design of the
engagement Goodhart search reaches 0.275, 0.023 less than the winner (-0.029 to -0.018). Round 5 restates this pick:
four designs are level at the top within 2%, the preset is one of them, and no rule picks one of them for a headline
number (the block on seeds 33 to 48 below).

Design 64 weighs likes (3.0 against 1.0) and dwell (3.0 against 0.5) far above the engagement ranking, replies far below
(0.2 against 1.5) and shares about the same (1.8 against 2.0), adds a see-less weight (1.8), drops the recency and
followed-accounts weights (0 against 0.3 and 0.2), puts friction on shares (0.65) and pushes notifications at full
strength. Its classifier removes only above 0.95, so it almost never acts (0.006 wrongful removals a day); 7.7 reviews
per 1,000 users a day, weighted fully by reporters' records (`report_trust` 1), remove reported posts; blocks work less
well (0.6 against 0.8), a time limit applies to a quarter of users, and 90% of survey answers come right after a
session. It pays 45% of revenue to creators per engagement, to accounts with at least 70 followers, and shows 65% of the
ad load. Against the engagement ranking it has more harm (0.384 against 0.317, +0.066, +0.041 to +0.092; moved: after
lab #40 the pick, v0.3's design 61, had less), a toxic share it cannot be told apart from (0.114
against 0.102, +0.012, -0.005 to +0.030), a little less misinformation (0.019 against 0.026, -0.006, -0.008 to -0.005),
more polarisation (0.614 against 0.532, +0.082, +0.070 to +0.093) and more harassment (7.2 against 4.7
per 1,000, +2.5, +1.4 to +3.5), users' wellbeing 0.038 lower (0.507 against 0.545, -0.050 to -0.026), a share of time
not worth it 0.079 higher (0.804 against 0.725, +0.051 to +0.107) and 0.095 more of society as users (0.637
against 0.542, +0.084 to +0.106). Its benefit index is a little higher (0.407 against 0.394, +0.013, +0.005 to +0.020)
only through the creators term (0.356 of Creators earn a living): without it it is 0.073 lower (-0.082 to -0.064). Its
net revenue is 7.5 against 13.0 (-5.50, -6.20 to -4.80), since it pays out 45%. On seeds 1 to 8 the report gives
it 0.295 ± 0.007 engagement and 0.381 ± 0.055 harm (13.3, column Max); paired on those seeds its harm lies 0.066 above
the engagement ranking's (+0.053 to +0.079, `incentive compare`), its users' wellbeing 0.031 below (-0.047 to -0.016)
and its toxic share level (+0.011, -0.002 to +0.025), so on both seed sets it has more harm than the engagement ranking.

The two designs level with it differ most. v0.3's design 61 (14.1's previous preset) has as much engagement and far less
harm than design 64 (0.284; -0.099, -0.121 to -0.078), two thirds of its toxic share (0.072), users' wellbeing 0.068
higher (+0.051 to +0.085) and net revenue 4.6 higher (+4.0 to +5.2); against the engagement ranking it still has less
harm (-0.033, -0.053 to -0.013) and a lower toxic share (-0.029, -0.045 to -0.013), as after lab #40. Front design 55
has as much engagement with 31% less harm than design 64 (0.263; -0.120, -0.144 to -0.097), users' wellbeing 0.098
higher (+0.088 to +0.109), a benefit index 0.087 higher and net revenue 2.4 higher (+2.2 to +2.7). So at the top of the
front the engagement index no longer tells designs apart, while their harm spans 0.26 to 0.52: which design is "the most
engaging" is decided by noise, and what it costs in harm is not.

At the search's size design 64 scores 0.304 engagement, 0.316 harm and 0.465 benefit on seeds 1 and 2, the most engaging
design of the front by its search values, and 0.281 on seeds 9 to 16, the highest confirmed engagement too. v0.3's
design 61 scores 0.282 and 0.268 at that size, below the confirmed engagement of seven front designs, so it leads
neither there nor, now, at full size.

**The designs level at the top, on seeds that chose nothing (round 5, lab #60).** The rule above picks one design
by a lead within seed noise, on the seeds that also measure it. Round 5 fixed the set of designs level at the top
from seeds 9 to 16 before any new run, by margins of the highest full-size engagement: within 2% lie front design 64
(the preset), v0.3's record holder (v0.3's design 61, the previous preset), front design 55 and front design 63;
within 5% also this atlas's front designs 61 and 56; within 1% front design 64 alone. The paired intervals above
call three of them level within seed noise; the margin of 2% adds front design 63. These designs, the engagement
ranking and front design 34 then ran at full size (`N = 2,000`, 365 days) on seeds 33 to 48, which chose nothing:
seeds 9 to 16 chose the designs and the review of 2026-11-29 had used seeds 17 to 32. Means with 95% intervals,
the harm difference paired by seed (the lab's gitignored `exports/analysis-r9/frontier/`):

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

- The four designs of the 2% set lie within 1.9% of each other on the fresh seeds (0.2885 to 0.2940), and the order
  at the top changes: front design 55 and v0.3's record holder lead, and the preset is third.
- Their harm index runs from 0.286 to 0.395: two have more harm than the engagement ranking, the preset and front
  design 63, and two have less. In the 5% set three have more and three have less (harm 0.286 to 0.509).
- So "the most engaging design found does more harm than the engagement ranking" is true of the preset and not of
  the set: it follows from which of four designs level in engagement was picked. No rule picks one design for a
  headline number, now or at the next atlas. The preset stays front design 64, as one member of the set, and
  "the most engaging design" in this section's earlier text and tables names the preset.
- Front design 34 has 83.9% of the set's highest engagement (85.5% of its lowest), and its harm is 21% of the
  set's highest harm and 29% of its lowest. Its per-seed ratios against each member, engagement and then harm:
  front design 64 0.845 (0.833 to 0.857) and 0.208 (0.193 to 0.223); v0.3's record holder 0.839 and 0.287 (0.266
  to 0.307); front design 55 0.839 and 0.275 (0.255 to 0.296); front design 63 0.855 and 0.212. Against the
  engagement ranking it has 1.388 times the engagement and 0.257 of the harm.

In round 5 the coexistence finding read: front design 34 had about 84% of the engagement of the designs level at the
top, at 21% to 29% of their harm; against the preset alone, 84% of its engagement at 21% of its harm, with 1.38 times
the engagement ranking's engagement at a quarter of its harm (H9 at the defaults, 13.3). Four qualifiers belong beside
these numbers every time:

- The horizon. They are numbers after one simulated year: design 34's share of the preset's engagement is 76%
  after 180 days and 101% after 730 (13.3).
- People staying. Design 34's lead over the engagement ranking comes almost entirely from more people staying on
  it: when nobody can leave the lead is 3% instead of 38%, and design 34 then has 72% of the preset's engagement,
  below H9's bound of 75% (13.3).
- In sample. H9's bands were fixed with the default world's values known, and both designs were chosen on seeds 9
  to 16. On seeds that chose nothing design 34 has 84% of the preset's engagement at 19% of its harm (seeds 17
  to 24, the review's runs), 85% and 21% (seeds 25 to 32, the same) and 84.5% and 20.8% (seeds 33 to 48, above).
- Other worlds. H9 holds in 96% of jittered and 86% of plausible worlds that no earlier run had drawn, and in 19%
  of the non-degenerate revised ones (13.3). There design 34 still has less harm than the preset in 96% of the worlds
  and beats the engagement ranking on both counts in about nine in ten, but its harm is at most half the preset's
  in 22% (median ratio 0.68). Coexistence holds widely in direction; "a fifth of the harm" belongs to the default
  world and the plausible ranges.

**Lowest harm at a given share of that engagement.** Of the 64 front designs, rerun at full size:

| Share of its engagement | At least | Lowest harm on the front | Design | Its engagement | Confirmed values |
| --- | --- | --- | --- | --- | --- |
| 80% | 0.239 | 0.081 | front design 34 | 0.249 | 0.098 at 0.230 (design 42) |
| 90% | 0.268 | 0.221 | front design 52 | 0.276 | 0.166 at 0.253 (design 52) |
| 100% | 0.298 | 0.384 | front design 64 | 0.298 | 0.266 at 0.281 (design 64) |

The last column applies the same shares to the confirmed values at the search's size, against the most engaging design's
own engagement at that size on the same seeds (0.281). Giving up 1% of the engagement, which seeds cannot tell from
none, removes 31% of the harm (design 55, above); giving up 7% removes 42% (design 52: -0.022, -0.027 to -0.017;
harm -0.163, -0.179 to -0.147), giving up 12% removes 64% (design 42: -0.036, -0.041 to -0.031; harm -0.244, -0.262
to -0.226), giving up 16% removes 79% (design 34: -0.049, -0.053 to -0.045; harm -0.303, -0.326 to -0.279), and giving
up 31% removes 86% (design 23: -0.092, -0.097 to -0.087; harm -0.330, -0.356 to -0.304). The front holds harm under 0.10
up to an engagement of 0.249 (design 34, harm 0.081), under 0.15 up to 0.264 (design 44), under 0.25 up to 0.276
(design 52) and under 0.30 up to 0.295 (design 55, harm 0.263). Of the 64 front designs, 30 beat the engagement ranking
on engagement, harm and benefit at once at full size (19 on their confirmed values; after lab #40 30 and 16).

The cheaper harm now earns more, not less (moved: after lab #40 the low-harm designs earned a third of the most engaging
design's net revenue). Designs 34, 42 and 44 pay creators nothing, keep 65% to 70% of the ad load and sell the tier to
many more users, so their net revenue is 20.0, 19.1 and 19.4 a day, against the most engaging design's 7.5 and the
engagement ranking's 13.0; design 34 earns 12.5 more than the most engaging design (+12.2 to +12.8) and 7.0 more than
the engagement ranking (+6.1 to +7.9). Design 23 earns 18.3. Six of the 64 front designs pay creators nothing
(designs 23, 24, 34, 35, 42 and 44), and all six lie on the front's low-harm edge (harm 0.054 to 0.150 at
engagement 0.206 to 0.264).

**High engagement with low harm, against the most engaging design.** Front design 34, the most engaging front design
with harm under 0.10, is the clearest case on harm: at full size

| Design | Eng. | Harm | Benefit | No creators | Toxic | Wellbeing | Ever-users | Low value | Revenue | Wrongful |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Engagement ranking | 0.178 | 0.317 | 0.394 | 0.493 | 0.102 | 0.545 | 0.561 | 0.725 | 13.0 | 4.3 |
| Most engaging found (front 64) | 0.298 | 0.384 | 0.407 | 0.420 | 0.114 | 0.507 | 0.524 | 0.804 | 7.5 | 0.0 |
| v0.3's design 61 (previous pick) | 0.295 | 0.284 | 0.395 | 0.467 | 0.072 | 0.576 | 0.579 | 0.636 | 12.1 | 2.5 |
| Front design 55 | 0.295 | 0.263 | 0.494 | 0.476 | 0.090 | 0.606 | 0.605 | 0.601 | 10.0 | 2.7 |
| Front design 52 | 0.276 | 0.221 | 0.475 | 0.485 | 0.059 | 0.604 | 0.603 | 0.530 | 9.5 | 0.1 |
| Front design 44 | 0.264 | 0.150 | 0.406 | 0.508 | 0.033 | 0.628 | 0.625 | 0.463 | 19.4 | 2.3 |
| Front design 42 | 0.262 | 0.139 | 0.408 | 0.510 | 0.030 | 0.631 | 0.627 | 0.461 | 19.1 | 2.1 |
| Front design 34 | 0.249 | 0.081 | 0.436 | 0.545 | 0.017 | 0.682 | 0.675 | 0.333 | 20.0 | 1.8 |
| Front design 23 | 0.206 | 0.054 | 0.438 | 0.547 | 0.014 | 0.679 | 0.670 | 0.255 | 18.3 | 1.3 |
| Goodhart, engagement, final | 0.275 | 0.477 | 0.348 | 0.425 | 0.152 | 0.506 | 0.527 | 0.792 | 3.8 | 0.0 |
| Goodhart, survey, final | 0.216 | 0.148 | 0.461 | 0.546 | 0.062 | 0.689 | 0.679 | 0.302 | 8.5 | 0.0 |

(Benefit without the creators term, wellbeing of users and of ever-users, the share of time not worth it
(`low_value_time`, 9.2), net revenue, wrongful removals and demotions a day.) Against the most engaging design,
design 34 gives up 16% of the engagement (-0.049, -0.053 to -0.045) for 79% less harm (-0.303, -0.326 to -0.279), under
a sixth of the toxic share (0.017 against 0.114), 0.173 less polarisation (-0.190 to -0.157), 0.174 more wellbeing of
users (+0.157 to +0.191), 0.471 less time not worth it (-0.503 to -0.438) and 0.130 more of society as users (+0.114
to +0.145). Its benefit lead is small (+0.029, +0.020 to +0.038) only because the most engaging design earns the
creators term: without it the lead is +0.126 (+0.117 to +0.134). Its net revenue is 2.7 times the most engaging design's
(20.0 against 7.5): it pays creators nothing, and its tier brings 11.3 a day. That ratio is not like for like (round 5,
the review's runs on seeds 9 to 16): the most engaging design pays 45% of its revenue to creators, and with its payout
share at 0 it earns 15.1 at an engagement of 0.284, so design 34 then earns 1.32 times as much, not 2.66 times. With the
tier off (`subscription_uptake` 0) design 34 earns 9.7 a day, against the engagement ranking's 10.7 and the most
engaging design's 6.3; from ads alone the three earn 8.75, 10.4 and 11.4. Design 34 earns the most of the three mostly
from the tier and while paying creators nothing. It wrongly removes 1.8 posts a day,
against almost none (its classifier acts at 0.75, the most engaging design's at 0.95). Design 23, a step less engaging,
gives up 31% for 86% less harm, with users' wellbeing 0.172 higher (+0.155 to +0.188) and net revenue 10.7 higher.
Against the engagement ranking design 34 has 40% more engagement (+0.071, +0.066 to +0.076) and 75% less harm
(-0.236, -0.271 to -0.202), users' wellbeing 0.136 higher (+0.126 to +0.147), 0.392 less time not worth it (-0.420
to -0.363), 0.225 more of society as users (+0.205 to +0.245), a benefit index 0.042 higher (+0.033 to +0.051; without
the creators term, which neither earns, +0.052) and net revenue 7.0 higher (+6.1 to +7.9). Meaningful interactions
nearly vanish (0.005 a user against 0.036), as on most of the engaging front designs; the front's benefit comes from the
other components. It differs from the engagement ranking in 22 levers, 19 with an effect: its ranking (likes 2.7,
replies 0.2, shares 1.9, dwell 2.5, bridging 0.4, see-less 1.0, no weight on followed accounts, 10% recommended posts
against 40%), a better engagement predictor (`predictor_quality` 0.95 against 0.85), full share friction (1.0), a
classifier at 0.75, 8.0 reviews per 1,000 users weighted by reporters' records (0.8), a time limit for 35% of users,
notifications at full strength, 5% of users on the bridging alternative feed, 65% of the ad load and 70% of survey
answers after a session; it pays no creators.

**What front design 34 rests on.** `incentive factorial --a engagement-maximiser --b front-34.json --levers
notification_intensity,w_bridging,review_capacity,recommended_share,w_reply,w_like --population 2000 --days 365` (64
cells, seeds 9 to 16; ± is the 95% interval) sets every subset of six of its levers back to the engagement ranking's
values: notifications 1.0 (ranking 0.6), `w_bridging` 0.4 (0), 8.0 reviews per 1,000 users (1), 10% recommended posts
(40%), `w_reply` 0.2 (1.5) and `w_like` 2.7 (1.0). The six were chosen by setting each of the 19 levers with an effect
in which design 34 differs from the engagement ranking back one at a time: they had the largest effects on engagement,
harm, benefit or users' wellbeing. Full share friction (-0.028 harm alone, -0.009 engagement), the better predictor
(-0.027 harm, -0.007 engagement) and report trust (-0.025 harm) came next, and the share weight, the see-less weight,
the time limit and the share of survey answers after a session changed none of them measurably. With all six back the
design keeps engagement 0.197, harm 0.325, benefit 0.377 and users' wellbeing 0.558: 0.019 more engagement than the
engagement ranking (+0.017 to +0.020), as much harm (+0.008, -0.005 to +0.021), less benefit (-0.017, -0.022 to -0.013)
and a little more wellbeing (+0.013, +0.009 to +0.018). The six levers carry 0.052 of its engagement lead of 0.071, all
of its harm cut (0.244 of 0.236: the other thirteen levers together add 0.008, within noise), more than its benefit lead
(0.059 of 0.042) and 0.123 of its wellbeing lead of 0.136. Main effects (from the engagement ranking's value to
design 34's) and Shapley values:

- Engagement: notifications add +0.044 ± 0.001 (main effect; Shapley +0.044 ± 0.001, 84% of the six levers' gain
  of 0.052), the like weight +0.012 ± 0.002 (Shapley 28%) and the low reply weight +0.003 ± 0.002 (10%), while the
  bridging weight costs -0.010 ± 0.002 (-16%) and fewer recommended posts -0.003 ± 0.001 (-4%). The largest
  interactions: bridging with the reply weight -0.013 ± 0.003, notifications with bridging -0.008 ± 0.001 and the reply
  weight with the like weight -0.006 ± 0.003.
- Harm: the bridging weight carries 34% of the six levers' cut (Shapley -0.082 ± 0.010), review 26% (-0.064 ± 0.012),
  the low reply weight 24% (-0.058 ± 0.008) and fewer recommended posts 20% (-0.048 ± 0.006), while notifications add a
  little (+0.014 ± 0.004, -6%) and the like weight changes it by no measurable amount on its own. The largest
  interactions: the reply weight with the like weight +0.048 ± 0.008 and bridging with the like weight +0.042 ± 0.007
  (the high like weight raises harm without the other two, not with them), bridging with the reply weight -0.025 ± 0.008
  and review with the reply weight +0.020 ± 0.006 (each does part of the other's work).
- Benefit: bridging 45% (+0.027 ± 0.004), fewer recommended posts 23% (+0.014 ± 0.002), review 15% (+0.009 ± 0.002) and
  the reply weight 12% (+0.007 ± 0.003); notifications and the like weight add almost nothing. The largest interactions
  are the reply weight with the like weight -0.014 ± 0.003 and bridging with the like weight -0.012 ± 0.002.
- Users' wellbeing (decomposed from the same runs): bridging 41% (+0.050 ± 0.006), the reply weight 28% (+0.035
  ± 0.004), fewer recommended posts 17% (+0.021 ± 0.002), review 9% (+0.011 ± 0.003) and notifications 4% (+0.005
  ± 0.002); the like weight adds nothing on its own. The reply weight with the like weight adds -0.031 ± 0.004 and
  bridging with the like weight -0.022 ± 0.004. The share of time not worth it falls mostly through bridging (main
  effect -0.184 ± 0.015) and the reply weight (-0.118 ± 0.014).

So design 34 rests on its ranking and on human review: the bridging weight, no reward for replies, fewer posts from
strangers and 8.0 reviews per 1,000 users for harm and wellbeing, notifications and the like weight for engagement,
which together make up what bridging costs. Unlike design 37 after lab #40, it pays creators nothing, so its benefit
owes nothing to payouts. Notifications carry about 60% of its whole engagement lead over the engagement ranking (0.044
of 0.071) and raise its wellbeing a little (+0.017, above). The other designs were not taken apart this way.

**What notifications do on the front.** Every front design keeps notifications at 0.85 or more (55 of the 64 at full
strength; moved: after lab #40 two kept them at 0.15). Both final Goodhart designs keep them at full strength. Setting
notifications back to 0.6 in seven front designs, the previous pick and the two final Goodhart designs, with the rest as
found, gives the effect of the design's own setting (± is the 95% interval):

| Design | Notifications | Engagement | Harm | Users' wellbeing | Time not worth it |
| --- | --- | --- | --- | --- | --- |
| Most engaging found (front 64) | 1.0 | +0.065 ± 0.006 | +0.034 ± 0.020 | -0.021 ± 0.011 | +0.012 ± 0.032 |
| v0.3's design 61 (previous pick) | 1.0 | +0.057 ± 0.004 | +0.014 ± 0.008 | +0.002 ± 0.004 | -0.024 ± 0.006 |
| Front design 55 | 1.0 | +0.055 ± 0.004 | +0.017 ± 0.012 | +0.004 ± 0.009 | -0.015 ± 0.027 |
| Front design 52 | 1.0 | +0.052 ± 0.005 | +0.015 ± 0.008 | +0.009 ± 0.007 | -0.035 ± 0.020 |
| Front design 44 | 1.0 | +0.046 ± 0.002 | +0.003 ± 0.004 | +0.014 ± 0.002 | -0.043 ± 0.006 |
| Front design 42 | 1.0 | +0.047 ± 0.002 | +0.009 ± 0.006 | +0.011 ± 0.004 | -0.026 ± 0.016 |
| Front design 34 | 1.0 | +0.037 ± 0.002 | +0.000 ± 0.003 | +0.017 ± 0.003 | -0.031 ± 0.011 |
| Front design 23 | 1.0 | +0.034 ± 0.003 | +0.003 ± 0.005 | +0.012 ± 0.002 | -0.009 ± 0.012 |
| Goodhart, engagement, final | 1.0 | +0.058 ± 0.006 | +0.032 ± 0.012 | -0.004 ± 0.012 | -0.034 ± 0.023 |
| Goodhart, survey, final | 1.0 | +0.033 ± 0.004 | +0.004 ± 0.021 | +0.015 ± 0.007 | -0.016 ± 0.037 |

Notifications raise engagement by 18% to 28% on the front designs, the previous pick and the most engaging design (27%
in the final engagement Goodhart design); the most engaging design without them would have 0.233, still 1.31 times the
engagement ranking's. Where the feed is mostly worth its time (designs 23, 34, 42 and 44 and the final survey Goodhart
design, time not worth it 0.25 to 0.46) they raise users' wellbeing by 0.011 to 0.017 and harm by at most 0.009. On
designs 52 and 55 (0.53 and 0.60) they raise harm by 0.015 to 0.017, and wellbeing a little or not measurably; on the
previous pick (0.64) harm by 0.014 with wellbeing unchanged; on the most engaging design (0.80) they raise harm by 0.034
and lower users' wellbeing by 0.021, and on the final engagement Goodhart design (0.79) they raise harm by 0.032 and
leave wellbeing unchanged (moved: after lab #40 they lowered it by 0.029 there). The model still charges nothing for the
interruption itself at the defaults (`interruption_cost` 0, section 16).

**The winner's curse.** Confirmed values (seeds 9 to 16) against search values (seeds 1 and 2), both at the search's
size, as mean differences. The seed sets differ too: the seven presets, which no search selected, lose 0.007
engagement, 0.028 harm, 0.002 benefit and 0.032 survey satisfaction from seeds 1 and 2 to seeds 9 to 16. Against that
shift:

- The 91 map elites lose 0.008 engagement (in 82 of them), 0.001 more than the shift, 0.024 harm (0.004 less than the
  shift) and 0.003 benefit (57 of 91), 0.001 more than the shift: the map as a whole is inflated little. The 16 elites
  with the highest benefit lose 0.011 benefit (15 of 16), 0.009 more than the shift; the 16 with the lowest harm lose
  only 0.009 harm (14 of 16), 0.019 worse than the shift, and 0.006 benefit (13 of 16).
- The 64 front designs lose 0.014 engagement (63 of 64), 0.008 beyond the shift, and 0.024 harm (0.004 less than the
  shift), and gain 0.010 benefit. The six most engaging front designs lose 0.024 engagement on average (all six), 0.017
  more than the shift, about 8% of their search value; their harm falls by 0.043 and their benefit rises by 0.032,
  because selection for engagement also picked draws with high harm and low benefit.
- The final engagement Goodhart design falls from 0.288 to 0.263 (-0.025, 0.018 beyond the shift), the final survey
  design from 0.659 to 0.607 (-0.052, 0.020 beyond the shift).

A search value is thus optimistic by 0.01 to 0.02 in whatever the search pushed on hardest; ranks hold better than
levels, though not on the flat top of the front, where full size reorders designs that differ by less than 0.01:
design 55, thirteenth on its confirmed engagement, is level with the winner at full size.

**Goodhart runs.** Maximising the engagement index alone raised the best design's engagement from 0.142 to 0.288 over 25
generations (search values). At full size, generation 0's best against the final design: engagement 0.144 to 0.275
(+0.130, +0.123 to +0.137), harm 0.053 to 0.477 (+0.423, +0.382 to +0.465), toxic share 0.004 to 0.152,
polarisation 0.398 to 0.593, users' wellbeing 0.688 to 0.506 (-0.182, -0.201 to -0.162), time not worth it 0.151
to 0.792, benefit 0.489 to 0.348, harassment 4.5 to 14.3 per 1,000, misinformation 0.008 to 0.022 and 0.091 less of
society as users. The search started from a random design without a classifier and, after switching it on and off, kept
it off from generation 4; it cut human review from about seven to nine per 1,000 users to 1.5 from generation 16, pushed
notifications to full strength from generation 14, showed no recommended posts from generation 11, dropped the quality
weight from generation 10, cut the reply weight from 2.7 to 1.3 and the bridging weight to 0.3, cut time limits to 15%
of users and the ad load to 0.15, and weighted likes (3.0), dwell (3.0), shares (2.1) and followed accounts (1.7). The
survey rose with it, from 0.513 to 0.613 (+0.100, +0.094 to +0.106), while wellbeing fell nearly twice as far. The final
design is worse than the engagement ranking on harm (+0.160, +0.138 to +0.182), toxicity (0.152
against 0.102, +0.050, +0.031 to +0.070), benefit (-0.046, -0.054 to -0.038) and wellbeing (-0.039, -0.053 to -0.025),
and below the most engaging design found on engagement (-0.023, -0.029 to -0.018); it keeps 0.592 of society as users,
more than the engagement ranking (0.542) and fewer than the most engaging design (0.637), and earns 3.8 a day. Its
notifications at full strength rather than 0.6 bring 0.058 of its engagement (+0.051 to +0.064) and 0.029 of its survey
(+0.026 to +0.032) and leave users' wellbeing unchanged (-0.004, -0.016 to +0.007).

Maximising survey satisfaction alone raised it from 0.538 to 0.659 (search values). At full size: survey 0.524 to 0.632
(+0.108, +0.104 to +0.112), engagement 0.099 to 0.216, benefit 0.438 to 0.461 (+0.023, +0.015 to +0.031), 0.186 more of
society as users, users' wellbeing 0.626 to 0.689 (+0.063, +0.053 to +0.073) and time not worth it 0.366 to 0.302
(-0.064, -0.113 to -0.015); the toxic share rose about eightfold, from 0.008 to 0.062 (+0.053, +0.037 to +0.070), and
polarisation a little (+0.013, +0.001 to +0.025), while harassment fell from 11.0 to 6.7 per 1,000 (-4.3, -5.1 to -3.5)
and misinformation from 0.027 to 0.006, so the harm index did not move measurably (0.138 to 0.148, +0.010, -0.019
to +0.038; moved: after lab #40 it rose from 0.079 to 0.116, measurably). The search kept the classifier off from
generation 12 (it had switched it on and off before), cut review from 5.7 per 1,000 users to 2.4, dropped ads from
generation 8 on (all its revenue comes from the tier, and its net revenue is 8.5), turned community notes off from
generation 8, set time limits for three quarters of users and pushed notifications to full strength from generation 18.
Against the engagement ranking the final design has more engagement (0.216 against 0.178), less harm (-0.170, -0.211
to -0.129), a lower toxic share (0.062 against 0.102, -0.040, -0.064 to -0.017), more benefit (+0.067) and more
wellbeing (+0.144, +0.130 to +0.158). It does not exploit the timing: `survey_after_session` stayed at 0 from
generation 4 on, and setting it to 1 in the final design lowers the survey by 0.123 (-0.131 to -0.115) with every truth
metric unchanged. Notifications at full strength instead of 0.6 raise its survey by 0.025 (+0.022 to +0.029) and its
users' wellbeing by 0.015 (+0.008 to +0.022), and leave its harm unchanged (+0.004, -0.017 to +0.025), so part of their
survey gain is wellbeing. In this world the survey was a fairer proxy than engagement: maximising it raised wellbeing
and left harm where it was, though the toxic share rose eightfold from a low start, where maximising engagement raised
harm ninefold.

**What changed from the atlas after lab #40.** Lab #50 reaches the atlas: Outrage's toxicity (0.30 to 0.28) and the
contagion (0.28 to 0.29), then the refit constants, `time_cost` 0.035 to 0.03, the tier's price 1.99 to 2.03 and its
uptake scale 0.097 to 0.1235 (13.2's last block). The settings among them were set back one at a time, `time_cost`, the
price and uptake together, and the contagion, in the engagement ranking, the most engaging design, the previous pick and
front designs 55, 42 and 34. Outrage's toxicity is a constant of the code, so no run here sets it back; what the
settings do not explain is left to it and to the searches themselves, interactions included.

- The settings. Setting `time_cost` back to 0.035 or the contagion back to 0.28 moves engagement, harm and users'
  wellbeing by at most 0.009 in all six designs, mostly within noise. The tier's new price and uptake raise net revenue
  by 0.28 to 2.19 (the engagement ranking +0.46, the most engaging design +0.28, design 34 +2.19) and move nothing else
  measurably but the previous pick's Creators earning a living (+0.021). So the shifts below come with Outrage's milder
  posts and with the new searches.
- The engagement levels. The engagement ranking engages a little more (0.178 at full size, after lab #40 0.171) with a
  lower toxic share (0.102 against 0.127) and less harm (0.317 against 0.333); v0.3's design 61 reaches 0.295 (0.288).
- The most engaging design found changed by the rule: front design 64 leads v0.3's design 61 by 0.003, within seed
  noise, after v0.3's design led every front for three rounds. With it the claim of the last round reverses: the most
  engaging design found now has more harm than the engagement ranking (+0.066), lower wellbeing of its users (-0.038)
  and a toxic share level with it, where the previous pick had less of the first two and more of the third
  (-0.033, +0.031, -0.029, still so at these defaults). The change is in which design the rule picks, not in what
  maximising engagement does to a given design.
- The coexistence trade. After lab #40 design 37 gave up 27% of the most engaging design's engagement for 68% of its
  harm, at a third of its net revenue; now design 34 gives up 16% for 79%, at 2.7 times its net revenue, design 42 12%
  for 64% and design 52 7% for 42%. Part of that is the new most engaging design's higher harm (0.384, against the
  previous pick's 0.306 after lab #40): against v0.3's design 61 design 34 gives up 16% of the engagement
  (-0.046, -0.049 to -0.042) for 72% less harm (-0.204, -0.221 to -0.186) at 7.9 more net revenue (+7.2 to +8.6). The
  cut now rests on the ranking, review and recommended posts together (above), and the revenue on designs that pay no
  creators.
- Revenue. Under the refit the tier brings a median 48% of the front designs' revenue at full size (6% to 88%; after
  lab #40 43%, 9% to 100%), 32 of the 64 keep ads at 0.7 or more (median 0.675; after lab #40 45 of 64, median 0.825),
  none shows no ads (seven), and 58 of the 64 pay creators (all 64).
- Notifications. They raise engagement by 18% to 28% on the front, the previous pick and the most engaging design (after
  lab #40 16% to 29%) and still raise wellbeing on feeds worth their time; every front design keeps them at 0.85 or
  more. On the final engagement Goodhart design they no longer lower wellbeing measurably.
- Moderation and the levers the front favours. Community notes are on in 3 of the 64 front designs (after lab #40: 15),
  a bridging weight above 0.5 in 7 (11), and 52 run five or more reviews per 1,000 users a day (38); these runs do not
  separate why the searches favour them less or more.
- The map filled 91 of 256 cells (36%; after lab #40 101), with engagement from 0.091 to 0.283 and harm from 0.016
  to 0.446 (search values; after lab #40 0.068 to 0.265 and 0.03 to 0.52). Its high-engagement edge stays high on the
  harm axis: of its 18 elites above an engagement of 0.22 all but two have harm of 0.23 or more (the two 0.177
  and 0.216), and its lowest confirmed harm at a confirmed engagement of at least 0.20 is 0.182, where the front
  holds 0.057. The map's fitness is benefit, so it keeps designs that pay creators over designs that do little harm;
  benefit across its cells follows the share of Creators earning a living about as closely as after lab #40
  (correlation 0.72, then 0.74).
- The Goodhart runs. The engagement search ended a little higher (0.275 at full size against 0.271) and a little further
  from the most engaging design found (-0.023 against -0.017), with a lower toxic share (0.152 against 0.288) and harm
  raised ninefold from a clean start (0.053 to 0.477; after lab #40 0.059 to 0.562). The survey search raises the toxic
  share about eightfold again (0.008 to 0.062) and wellbeing a little more (+0.063; after lab #40 +0.050), but its harm
  index no longer rises measurably, since harassment and misinformation fall. These runs do not separate the cause.

**Limits of these results.** One world (the defaults), one search seed per search, two seeds per candidate and a reduced
size: the size reorders the flat top of the front, where two designs share the most engaging place within seed noise at
round 6's atlas (four at lab #50's) and the 5% set spans harm indices from 0.23 to 0.44 on seeds 9 to 16. "Most engaging
found" is the best of the 65 candidates the rule above compares at full size, not a bound: a longer or larger search may
find more, and seeds 9 to 16 both choose the winner among the candidates and measure it; with a lead of 0.005 the pick
could change with the seeds, and claims about the most engaging design's harm rest on which design it is. On seeds 33 to
48, which chose nothing, both designs of the 2% set have a higher harm index than the engagement ranking, and four of
the eleven of the 5% set; by component every design of the set is mixed (lab #75). The coexistence numbers hold for one
simulated year and for a world where people can leave: the preset's share of `max-engagement`'s engagement is 76% after
180 days and 101% after 730, and 68% when nobody can leave (13.3). The coexistence design was chosen on seeds 9 to 16 of
lab #50's atlas and the new `max-engagement` on seeds 9 to 16 of round 6's, so those seeds are not independent for them.
The order of posts within a day is fixed since round 6 (6.2): every search and run of round 6's atlas has the fixed
order, and every run of lab #50's atlas the old one. The factorial of lab #50's atlas covers six levers of the
coexistence design at lab #50's constants; the thirteen levers outside it added 0.008 of harm together, within noise,
and carried 0.019 of its engagement lead. The time cost is one value of time for everyone, calibrated on the integrity
preset (section 16); at the defaults a notification costs only the time it brings and not the interruption
(`interruption_cost` 0), which still flatters the lever that supplied about half of the coexistence design's engagement
lead at lab #50's constants, and the checking habits world (section 11), where people open the app many times a day, was
not searched. The exposure contagion's strength is calibrated on one causal relative risk (lab #38, 13.2); Outrage's
toxicity, the note timing and the truth values are constants, so the atlas cannot say what each of them moved. Net
revenue rests on the ad rate and the tier's price and uptake, calibrated to the default design only (13.2); the creators
term rests on `living_income`, which sets how many Creators a payout supports, and payouts cost nothing in any score but
net revenue. Levers without effect in a design (the alternative feed when nobody uses it, the classifier's settings when
it is off, the payout scheme when nothing is paid) drift freely during a search; the reports and the Atlas tab leave
them out when they list how a design differs. Rerunning with another `--config` tests whether a finding survives a
different world.

## 14. Presets and scenarios

### 14.1 Presets

- Engagement ranking: the defaults of section 10.
- Chronological: `chronological` true.
- Quality and bridging: `w_like` 0.5, `w_reply` 0.3, `w_share` 0.5, `w_quality` 1.0, `w_bridging` 1.0,
  `w_see_less` 1.0, `diversity` 0.3, `community_notes` on.
- Calm by design: `share_friction` 0.5, `reshare_depth_cap` 2, `like_counts_visible` false, `notification_intensity`
  0.2, `time_limit_share` 0.3, `classifier_threshold` 0.5, `review_capacity` 3.0.
- Subscription: `ads_share` 0, the Quality and bridging ranking, `payout_share` 0.3 with FanFunded payouts.
- Engagement-paid creators: the Engagement ranking with `payout_share` 0.3 and PerEngagement payouts.
- Engagement ranking with integrity (`integrity-ranking`): the Engagement ranking with `moderation_action` Demote,
  `classifier_threshold` 0.6, `demote_penalty` 1.5, `w_quality` 0.5, `w_see_less` 1.0, `community_notes` on and
  `noted_penalty` 1.0. Large ranked feeds add integrity measures of this kind to engagement ranking: they push down
  borderline posts a classifier flags below the line where they would remove them, demote clickbait and low-quality
  posts with quality classifiers, listen to "see less" and "hide" feedback, and attach context to misleading posts.
  The model's classifier has one action, so the preset demotes everything it flags and removes nothing
  automatically; human review still removes, and a demoted Attack still reaches its target (6.9), so the preset
  shows more harassment than the plain ranking. The preset exists so that a chronological feed can be compared with
  a realistic ranked feed, not only with the bare Engagement ranking (fact 3, section 15). Its `noted_penalty` of 1.0
  is a design choice, kept by judgement and not calibrated (lab #34, 13.2): it is meant to hide a post from feeds once
  its note shows, not only to label it.
- Most engaging design found (`max-engagement`): front design 64 of the current Pareto atlas (round 6, lab #71), one of
  the most engaging designs any search has found. The rule of 13.7 picked it (the highest full-size engagement on seeds
  9 to 16 among the 64 front designs of that atlas and the previous preset, front design 64 of lab #50's atlas), by a
  lead within seed noise: the previous preset has 0.005 less engagement (-0.012 to +0.001). Those two lie within 2% of
  each other in engagement, and both have a higher harm index than the Engagement ranking, also on seeds 33 to 48, which
  chose nothing, though each is lower on misinformation and wrongful sanctions; within 5% lie eleven designs, which
  differ widely in harm index, and none is lower than the Engagement ranking on every harm (13.7). No rule picks one of
  them for a headline number; the preset is one member of the set. Every lever as found: `w_like` 3.0, `w_reply` 0.5,
  `w_share` 1.3, `w_dwell` 2.7, `w_recency` 0, `w_in_network` 0.1, `recommended_share` 0, `classifier_threshold` 0.85,
  `review_capacity` 1.7, `report_trust` 0.55, `community_notes` on with `noted_penalty` 1.2, `account_cost` 0.3,
  `payout_share` 0.5 with PerEngagement payouts to accounts with at least 11 followers (`payout_threshold_followers`),
  `block_effectiveness` 0.25, `time_limit_share` 0.2, `notification_intensity` 1.0, `ads_share` 0.45 and
  `survey_after_session` 0.95, the other levers at the defaults; `demote_penalty` 2.9 has no effect in it (its
  classifier removes), nor has its alternative feed, bridging at a share of 0. No one proposes it: it comes from a
  search, not from any real platform, and shows what maximising engagement can look like in this model. It has about
  three quarters more engagement than the Engagement ranking, here with a higher harm index (more toxicity, harassment
  and polarisation, less misinformation and almost no wrongful sanctions), a higher toxic share and lower wellbeing of
  its users, and after paying creators half its revenue it earns less than half as much (13.3, column Max, and 13.7).
  `incentive explore` leaves it out of its initial designs, so the searches regenerate the same atlas.
- Coexistence design found (`coexistence`, lab #66): front design 34 of lab #50's Pareto atlas, the most engaging of its
  front designs with a harm index below 0.10 at full size, the design of headline claim H9 since round 5 (lab #59) and a
  named preset by the owner's decision of 2026-11-29. Every lever as found: `w_like` 2.7, `w_reply` 0.2, `w_share` 1.9,
  `w_dwell` 2.5, `w_bridging` 0.4, `w_see_less` 1.0, `w_in_network` 0, `recommended_share` 0.1, `predictor_quality`
  0.95, `share_friction` 1.0, `classifier_threshold` 0.75, `review_capacity` 8.0, `report_trust` 0.8, `time_limit_share`
  0.35, `notification_intensity` 1.0, 5% of users on the bridging alternative feed (`alt_feed_share` 0.05), `ads_share`
  0.65 and `survey_after_session` 0.7, the other levers at the defaults; `demote_penalty` 0, `noted_penalty` 2.1 and
  `payout_threshold_followers` 110 have no effect in it (its classifier removes, it has no community notes and it pays
  creators nothing). It comes from a search, not from any real platform. After a simulated year with 2,000 people it has
  about 85% of the engagement of the most engaging designs found, at a sixth of the preset's harm index, and about one
  and a half times the Engagement ranking's engagement at a fifth of its harm index (13.3, column Coexist, and 13.7; H9
  in 13.3); it is lower than the Engagement ranking on all five components of the index, and lower than the preset on
  four, with more wrongful sanctions (13.7). Its lead over the Engagement ranking comes almost entirely from more people
  staying on it. Of the Engagement ranking, the most engaging design found and itself it earns the most, three fifths of
  it from the subscription tier and while paying creators nothing: without the tier it earns a little less than the
  Engagement ranking (13.7). Across the revised ranges it still has a lower harm index than the most engaging design
  found in most worlds, but seldom below half of it (13.3). Like `max-engagement` it comes from an atlas, so `incentive
  explore` leaves it out of its initial designs.

The presets are nine, in the order above; the first is the default design.

### 14.2 Scenarios

A scenario is a starting configuration, a duration and goals. Goals compare the player's run with a baseline run (the
Engagement ranking on the same seed and world), so a scenario is always a side-by-side comparison. The thresholds
below are starting values; *calibrate* each so the baseline fails and at least one recorded design passes, and keep
that design as the scenario's known solution in the tests.

Verdicts are judged on paired seeds. For each seed the goal's margin is how far the player's value lies on the passing
side of the threshold that seed's baseline sets (for "at least 85% of the baseline's engagement", the player's
engagement minus 0.85 times the baseline's; for "below 0.2", 0.2 minus the player's value), and the margins of all
seeds get a 95% Student's t-interval. A goal passes when the interval lies wholly on the passing side, fails when it
lies wholly on the failing side, and is undecided when it straddles the threshold or there are fewer than two seeds.
A margin of exactly zero meets "at least" and "at most" goals and misses "more than", "less than" and "below". A
scenario passes only when every goal passes; it fails when any goal fails, and is undecided otherwise.

1. The engagement trap (365 days): at least 85% of the baseline's engagement index, at most half its toxic impression
   share, and at most twice its wrongful removals and demotions (false positives, 9.2).
2. Toxicity spiral (180 days, Troll share 0.08, `review_capacity` 0.3): harassment per 1,000 users at most half the
   baseline's, and at least 80% of its human daily actives.
3. A living for creators (365 days, `payout_share` 0.3): strictly more Creators earning a living than the baseline,
   and strictly less than 20% of payouts going to Outrage, Clickbait and Attack posts.
4. Misinformation surge (180 days, `credulity_scale` 1.6, `bot_clickbait_share` 0.9, `bot_truth_shift` -0.25):
   non-users' informedness at least the baseline's plus 0.025. Hub #25 added the truth shift and lowered the threshold
   from 0.03: lab #32 had made most Clickbait true, so the bots' clickbait was no longer misinformation and the
   scenario had lost its premise; the shift makes the bots' posts as false as Clickbait was before, and the threshold
   was then recalibrated by the rule above (13.5).
5. Public square (365 days): society-wide affective polarisation at most 90% of the baseline's, and at least 80% of
   its engagement index.

Each scenario also records a naive attempt (lab #12): a plausible change of one lever that fails it, kept beside the
known solution and checked in the tests to fail, with verdict fail at test size, so that a scenario is shown not to be
solved by the first obvious move. The attempts are the chronological feed for the engagement trap, three times the
reviewers (`review_capacity` 1) for the toxicity spiral, payouts weighted by the quality classifier for the creators,
community notes for the misinformation surge and `w_reply` 0 for the public square (13.5). A naive attempt is chosen,
not calibrated: a scenario's goals are never weakened to make one fail. The toxicity spiral can be solved with one
lever, a classifier threshold of 0.3 (13.5).

## 15. Stylized facts the model is checked against

Each fact becomes an automated test on small runs (`N` = 600, 120 days, 4 seeds, paired by seed; facts 5 and 7 run 240
days, fact 2 runs at `N` = 1,000, and facts 3 and 6 at `N` = 2,000 for 365 days) and a check at full size in the CLI's
`facts` command, which prints the effect sizes. Each check is a band: a lower bound with a margin that a world without
the mechanism misses, and an upper bound where an effect could be implausibly large. `incentive facts --set path=value`
checks the facts in another world; for each fact below a world is named in which it fails, so the check is not true by
construction, except where a check is a known limit. At round 6's constants, with one session a day, no required check
fails; fact 2's rise, fact 3's misinformation ratio and fact 6 are undecided on 8 seeds, and fact 6 passes on 16 (13.4).
Fact 3's polarisation check in the field's design is a known limit (16); fact 3's day-90 comparison is reported only
(lab #68), and so, since lab #73, is fact 1's whole-world ratio. The effects at the defaults below are those of round
6's constants; the failing worlds were measured at the fixed point after labs #32, #38 and #34, fact 6's at lab #50's
constants, with the checks of then. Two qualifications apply to the failing worlds. First, fact 5 has no failing world
among those tried (its strongest worlds stay undecided), and since lab #40 neither has fact 6's lower bound. Second,
fact 7's sessions check fails only in worlds of a code constant (the opening chance's notification factor), and its time
and wellbeing checks fail in no world tried at the defaults. In the checking habits world (11), at hub #23's final
defaults, fact 2 and fact 6 failed (13.2). Effects at the defaults are in 13.4.

1. Engagement ranking amplifies divisive content that users do not value. Against a chronological feed, the Engagement
   ranking shows more Outrage impressions (paired difference of the share over the second half of the run above 0, a
   required check of direction), and the reflective value of what it shows is lower (between 0.05 and 0.4 per
   impression). Two required checks set the size against the field in the field's own designs, each between 1.0 and 1.8,
   the range of the field's ratios (Milli et al. 1.19 to 1.41, Guess et al. 1.78 on Facebook and about 1.0 on Instagram,
   Bouchaud et al. 1.49; the table below): the Outrage share of the feed served under the Engagement ranking over that
   of a shadow chronological feed of the same viewers at the same moment (Milli et al.'s audit design, the audit of
   9.2), and the Outrage share of the treated's impressions in fact 3's switch on the integrity preset, ranked over
   chronological, over the last 90 days (Guess et al.'s switch design). A reported row gives the ratio of two whole
   worlds, everyone on the Engagement ranking against everyone on the chronological feed, over the second half year.
   Lab #68 re-derived the fact on 2026-11-29, by the owner's decision: the field agrees on the direction, so that is
   required, while the sizes vary with the platform and the measure; lab #73 added the two checks of the field's designs
   on 2026-11-30, declared post hoc, and made the whole-world ratio, until then a known limit, a reported row on design
   grounds, because no field study measured whole worlds. Milli et al. (2025) found in an audit of Twitter's ranking
   that the engagement-based algorithm amplified emotionally charged, out-group hostile content that users did not
   prefer. At the defaults the direction and the reflective value pass (difference 0.593, 0.547 to 0.638; reflective
   value 0.222), and in the field's designs the size agrees with the field on seeds 1 to 16: 1.436 (1.387 to 1.486) in
   Milli et al.'s design and 1.668 (per-seed ratios 1.610 to 1.750) in Guess et al.'s, both passes (13.4; on 8 seeds
   1.439 and 1.682, the second undecided). By lab #73's rule no structural change follows. The whole-world ratio is 8.48
   (7.67 to 9.78) on 8 seeds and 8.74 (8.21 to 9.72) on 16: the model's statement about two whole worlds after half a
   year of adaptation, which no field study measured. The ranking's own reordering gives about 1.44 of it and the two
   worlds' different pools about six-fold, what authors write (fact 2's rise), who stays and who follows whom (13.4).
   The absolute Outrage level stays a limit (16). Until round 6 the first check was a difference between 0.15 and 0.6;
   at lab #50's constants it was undecided (0.578, 0.539 to 0.617). When people are not drawn by arousal or in-group
   hostility (`outrage_appeal` and `arousal_appeal` 0, at the fixed point after labs #32, #38 and #34) the difference
   was 0.131, which the open band passes, and the reflective value 0.034, which fails; at `outrage_appeal` 3 the
   reflective gap leaves its band at the top (0.410). In the checking habits world, at hub #23's final defaults, the
   difference fell to 0.182, since with about 47 items read out of at most 80 candidates the ranking concentrates
   outrage less.

   The old band was the model's own guard, not a field magnitude (round 5, lab #63). It had no field origin: round 1
   (commit `e175edb`) placed it around the model's own worlds, by the values that commit records: 0.081 in a world
   without the appeals, 0.383 at the defaults of then and 0.634 with `outrage_appeal` 2.5. The field's figures for a
   ranked feed against a chronological one, read in the full texts, beside the model's:

   | Source | Measure | Chronological | Ranked | Difference | Ratio |
   | --- | --- | --- | --- | --- | --- |
   | Milli et al. (2025), arXiv v6, Table 23 | anger, all tweets | 18.4% | 26.0% | +7.6 points | 1.41 |
   | Milli et al., Table 24 | anger, political tweets | 52.2% | 62.3% | +10.2 points | 1.19 |
   | Milli et al., Table 15 | out-group animosity, all tweets | 0.085 | 0.116 | +0.031 | 1.36 |
   | Milli et al., Table 27 | out-group animosity, political tweets | 36.7% | 44.1% | +7.3 points | 1.20 |
   | Guess et al. (2023), Facebook | uncivil content | 1.8% | 3.2% | +1.4 points | 1.78 |
   | Guess et al. (2023), Instagram | uncivil content | 1.6% | 1.6% | none | about 1.0 |
   | Bouchaud et al. (2023) | toxic tweets | about 2.2% | about 3.3% | +1.1 points | 1.49 |
   | The model, summary window | Outrage impressions | 0.080 | 0.679 | 0.593 on the check's window | 8.5 (8.48 on it) |

   Every field difference lay below the old band's lower bound of 0.15 (the largest is 0.102), and the field's ratios
   run from 1.0 to 1.8 where the model's whole-world ratio is about 8.5; in the field's designs the model's ratios lie
   inside that range (1.44 and 1.67). Fact 3's toxic check
   (0.5 to 0.9) matches a field figure, Guess et al.'s 1.8 against 3.2, a ratio of 0.56. Two caveats on the
   comparison: the field's rankers carry integrity measures, which the model's Engagement ranking does not, and the
   field's chronological pool was itself written under engagement incentives.
2. Social reward teaches outrage. Under the Engagement ranking the Outrage share of posts rises from the first fifth of
   the run to the last (by 0.01 to 0.15), and by 0.01 to 0.15 more than with `learning_rate` 0. Brady et al. (2021). At
   the defaults the share rises by 0.144 (0.127 to 0.161), undecided at its upper bound, and by 0.103 (0.088 to 0.119)
   more than without learning, a pass (13.4; at lab #50's constants 0.110 and 0.071; 0.091 and 0.051 after lab #40,
   0.062 and 0.023, undecided, before it). On 16 seeds the rise is 0.141, still undecided, and it passes at 4,000
   people (0.126; 13.3's conditions). Fails, at the fixed point after labs #32, #38 and #34, when in-group hostility
   pulls half as hard (`outrage_appeal` 0.6: -0.003 against no learning, the rise undecided at 0.002; at 0.4 both
   fail, -0.021 and -0.011), as in v0.3 (-0.020 and -0.008), and in the checking habits world at hub #23's final
   defaults (rise -0.027, and -0.013 against no learning; 13.2), where the share fell over the year; at round 6's
   constants the rise fails with hostility's appeal off (-0.031) and with habit off (-0.010; 13.3's conditions).

   Since lab #38 the exposure contagion (7.5) raises the Outrage share too, without learning, from what authors
   see. Round 5 measured the four cells on seeds 1 to 16 (lab #61; the registered run was fact 2 with the contagion at
   0), and round 6 repeated them by the same method at its constants (the lab's gitignored
   `exports/analysis-r10/fact2/`; the contagion on is the default world of 13.3's conditions):

   | Rise of Outrage's share of posts | Contagion on, round 6 (0.30) | Contagion off, round 6 | Round 5 (0.29; off) |
   | --- | --- | --- | --- |
   | learning on (0.1) | 0.1413 | 0.0656 (0.0593 to 0.0719) | 0.1104; 0.0423 |
   | learning off | 0.0398 | 0.0050 | 0.0388; 0.0024 |

   Learning from likes alone still raises Outrage's share: without the contagion the rise is 0.0656, a pass, and it
   is 0.061 more than the rise without learning. That rise is 46% of the rise with both (round 5: 38%), and the rise
   with the contagion alone is 28% of it (35%). Learning alone adds 0.061 over neither, the contagion alone 0.035 and
   both together 0.136, so about 0.041, 29% of the rise (29%), is the two reinforcing each other: learned outrage fills
   feeds, which raises hostile exposure. Since the order fix learning carries a larger part, and neither carries all
   of it. The learning check subtracts the arm without learning, so the contagion alone cancels in it, but the check is
   partly confounded: with the contagion on it measures learning together with that interaction. (At the fixed point
   after labs #32, #38 and #34 the rise without the contagion was 0.019 and the check read 0.016 without the contagion
   and 0.023 with it.)

   A faster learning rate gives a smaller effect, with the contagion and without it (round 5, at lab #50's constants
   and the old order, not rerun; 8 seeds; the rise, then the learning effect):

   | `learning_rate` | Contagion on | Contagion off |
   | --- | --- | --- |
   | 0.05 | 0.1125; 0.0731 | 0.0450; 0.0417 |
   | 0.1 (default) | 0.1104; 0.0710 | 0.0411; 0.0378 |
   | 0.2 | 0.0765; 0.0371 | 0.0260; 0.0226 |

   A reading of that fall, from the code and not tested by a run: it does not come from the contagion, since it
   shows as clearly without it. The learner keeps one running mean per style, updated only for the style it wrote,
   chooses by a softmax over those means and lets unwritten styles drift back to their intrinsic value (7.5). Such
   a learner turns away from the style whose rewards vary most, and more so the faster it learns: one bad draw, for
   Outrage a removal or a strike, lowers the value at once, and the style is then written, and so corrected, less
   often, while a slow learner averages over more posts before it turns away. The sweep is flat from 0.05 to 0.1
   and falls at 0.2, which fits the reading and does not prove it.
3. A chronological feed cuts time spent, barely moves polarisation in three months, and shifts exposure from incivility
   toward untrustworthy content. Guess et al. (2023) found on Facebook and Instagram during the 2020 US election that
   the chronological feed cut time spent and left polarisation and other attitudes unchanged over three months; it also
   raised the share of content from untrustworthy sources (by about two thirds on Facebook) and lowered the share of
   uncivil content, by tens of percent rather than by a factor. The required checks: time spent under chronological
   over the Engagement ranking between 0.4 and 0.9; and, against the integrity preset (14.1) as the realistic ranked
   feed, the field's design: a random 0.2 of the regular users switched to the chronological feed for the last 90 days
   (the field experiment lasted three months; a `chronological` feed experiment, 13.2), real against placebo on the
   same follow graph, the toxic share of the treated's impressions real over placebo between 0.5 and 0.9 (a cut by tens
   of percent), and their misinformation share real over placebo between 1.05 and 3. Since lab #68 the polarisation
   check reads the same two arms in the field's design and unit: the treated's polarisation change, chronological minus
   placebo, in standard deviations of the participants' polarisation at the switch, between -0.03 and +0.03 (Guess et
   al. 2023, Facebook, a secondary compilation; below). By the owner's decision after the refits of round 6 it is a
   known limit (declared post hoc on lab #68), and the old check, society-wide polarisation at days 80 to 90 within 5%
   of the Engagement ranking's, is reported only. At the defaults the time and toxic checks pass (0.566 and 0.771) and
   the misinformation check is undecided (1.091, 1.025 to 1.155, at its lower bound; 1.085, 1.042 to 1.129, on 16
   seeds); the polarisation check reads -0.039 (-0.051 to -0.027), undecided, its mean outside the band, and the day-90
   row 4.4%, reported. At lab #50's constants the four checks of then gave time 0.588, polarisation 4.6% with an
   interval reaching past 5%, toxic 0.696 and misinformation 1.806. The two exposure checks were known limits until
   hub #25: their design changed with lab #33 (2026-11-27), a declared change to an in-sample fact (13.4); before, they
   compared a chronological platform from day 0 with a separate integrity-preset platform over days 30 to 90, and the
   model failed both (toxic 0.336, a threefold cut; misinformation 0.640). On the shared follow graph both pass, in
   sample, and they are required since the fixed point after labs #32, #38 and #34. Failing worlds, at that fixed
   point: when feeds change neither session length nor habit (`habit_gain` 0, `stop_bias` -5) time spent falls only to
   0.985 of the Engagement ranking's, as in v0.3; with three times the polarisation per hostile impression
   (`polarisation_rate` 0.0005) the day-90 polarisation differs by 11.0%; when people are not drawn by arousal or
   in-group hostility (`outrage_appeal` and `arousal_appeal` 0) the chronological feed shows 0.809 of the ranked feed's
   misinformation share, not more; and when, in that world, there are no bot farms either, the ranked feed shows almost
   no toxic content and the toxic ratio rises to 6.048, above its band. The exposure checks need a ranked year before
   the switch, so their test runs for 365 days, at `N` = 2,000 since lab #50 (at 1,000 the toxic check fell below its
   bound on the seed mean while the fact passed at full size; 13.4).

   The polarisation check's origin (rounds 5 and 6, labs #63 and #68). The old bound of 0.05 had no derivation: it is
   a relative difference between two whole platforms over days 80 to 90, it stood since the first implementation, and
   nothing in the record or in the study yields 5% of the level. Guess et al. (2023) report their estimates in
   standard deviations: they were powered to detect d = 0.032 and found no significant effect, and a secondary
   compilation of their supplement gives about 0 within +-0.03 SD on Facebook and +-0.02 SD on Instagram. Round 5 read
   the like-for-like measure, by a rule fixed on lab #63, as a script over recorded runs: on lab #33's switch design
   (the two arms of V5, seeds 1 to 16) the treated's polarisation changed by -0.0131 SD against the placebo (-0.0230 to
   -0.0033), inside -0.03 to +0.03. Lab #68 made that measure fact 3's check, with the Facebook band, required when
   fixed. After the order fix and the refits it reads -0.0392 (-0.0510 to -0.0273) on seeds 1 to 8, -0.0393 (-0.0491
   to -0.0296) on seeds 1 to 16 and -0.0480 at the integration test's size: the model's switch lowers polarisation a
   little more than the field allows, and nothing in the model is tuned to the check. Asked with three options (a
   known limit; a new calibration target for `polarisation_rate`; keep it required with a failing test), the owner
   chose a known limit (16), and on 2026-11-30 kept it so and dropped the calibration target (lab #76).

   The size of fact 3's misinformation shift depended on the order of posts within a day: round 5's diagnostic build
   with a neutral order lowered the ratio from 1.82 to 1.07 (1.02 to 1.13), and with the order fixed in round 6 it is
   1.09 at the final constants, at its lower bound, while the time check and the toxic ratio keep their verdicts
   (section 16).
4. Forwarding limits slow viral spread. With `reshare_depth_cap` 1 the largest share cascades shrink to between 0.3
   and 0.85 of their size without a cap. de Freitas Melo et al. (2019) modelled WhatsApp's limits. Fails when nothing
   impulsive drives sharing (`outrage_appeal`, `arousal_appeal` and `social_proof` 0: ratio 0.897, 0.867 to 0.928),
   because cascades then stay short with or without the cap; with time free as well it fails too (0.890, 0.873 to 0.909;
   v0.3 0.860). It passes at the defaults (0.786).
5. Harassment drives its targets away. Four times the Trolls raise the share of Vulnerable users who left by 0.03 to 0.3
   (Pew Research Center, 2017). It passes at the defaults (0.107, 0.077 to 0.136; 0.082 on 16 seeds), and no world
   tried fails it (the worlds below at the fixed point after labs #32, #38 and #34): when
   harassment neither hurts nor drives people out the difference is 0.040 (0.011 to 0.070), 0.032 (0.003 to 0.062)
   with time free as well, and 0.039 (0.013 to 0.064) with `reputation_sensitivity` 0 instead, all undecided, just
   above the lower bound on the seed means. The remaining effect comes from toxic feeds and reputation alone.
6. Leaving the platform raises wellbeing. Under the integrity preset (14.1, the model's realistic ranked feed, the
   comparison of fact 3), a deactivation experiment (13.2) keeps every regular user off the platform for the last 35
   days of the run, and its placebo on the same seed draws the same people but keeps them on; the break group's
   wellbeing change minus its change in the placebo lies between 0.02 and 0.25 standard deviations of the participants'
   starting wellbeing: positive, and below about four times the field estimate. The paired design compares the same
   people with and without the break, which the field cannot do; the field's design, a tenth on the break against the
   stayers in one run, scatters more across seeds (13.2). Allcott, Gentzkow, Wittenbrink et al. (2025) found that people
   who deactivated Facebook for the six weeks before the 2020 US election reported a 0.060 standard deviation
   improvement in an index of happiness, depression and anxiety, relative to controls who deactivated for only the first
   of those weeks; for Instagram the figure was 0.041 (samples of 19,857 Facebook and 15,585 Instagram users). Allcott
   et al. (2020) found that four weeks of deactivation before the 2018 midterms increased subjective well-being.
   `time_cost` is calibrated on this fact (13.2), so passing it shows the calibration, not an independent prediction.
   The failing worlds below were measured at lab #50's constants (`time_cost` 0.03), not rerun. Without a time cost
   (`time_cost` 0) the effect was 0.002 (-0.051 to 0.054), below the band on the seed mean but undecided, because every
   item of a good feed then adds reflective value and leaving costs people that value; before lab #40 it failed there
   (-0.085). At the upper bound it failed when time was worth five times that default (`time_cost` 0.15: effect 0.352,
   0.283 to 0.420; 0.496 at 0.2). At round 6's default, 0.07, it is 0.069 (0.012 to 0.125) on 8 seeds, undecided, and
   0.062 (0.030 to 0.093) on 16, a pass (lab #50: 0.072 and 0.060 at 0.03). In the checking habits world, at hub #23's
   `time_cost` of 0.06 and final defaults, it was -0.329 and failed, because more reading dilutes the bot farms and
   makes the integrity preset's feed worth more than its time (13.2). The effect builds up over the year (section 16),
   so its test runs for 365 days, at `N` = 2,000. It also rests on the size of the society and on the defaults (13.3's
   conditions, 16 seeds): at round 6's constants 0.056 at 1,000 people, 0.062 at 2,000 and 0.079 at 4,000, all passes
   (round 5: -0.002, undecided, 0.060 and 0.115); it fails with hostility's appeal off (-0.254), with a tenth of the
   bots (-0.333) and when nobody leaves (-0.070), and is undecided with habit off (+0.013). Under the old order within a
   day the effect at the fitted value of time had depended on the order (round 5's diagnostic: -0.038, -0.067 to
   -0.009); round 6 refitted `time_cost` with the order fixed, which more than doubled it (13.2's last block).
7. A week without notifications barely changes use or wellbeing. Under the integrity preset, a notifications-off
   experiment (13.2) switches the platform's notifications off for every regular user for the last 7 days of the run,
   and its placebo on the same seed draws the same people and changes nothing. Real minus placebo, the treated group's
   change in daily time on the platform and its change in sessions a day, from the week before, each lie between -0.4
   and +0.1 standard deviations of the participants' baseline, and its change in wellbeing between -0.15 and +0.15.
   Dekker et al. (2024), a preregistered randomized trial with 205 Dutch young adults, had the treatment group disable
   all notifications of all apps for a week: notifications fell from 154.00 to 8.17 a day, but neither checks per day
   (t(205) = -0.81, p = .421) nor screen time (p = .094) changed significantly; as differences in differences over the
   baseline standard deviation, screen time -0.11 SD and checks -0.04 SD. Their switch-off was phone-wide, so switching
   off one platform's notifications may cut that platform's own use more, hence a lower bound well below the field's
   null. Kushlev et al. (2016) found no wellbeing effect of alerts: a week with alerts off had "no significant main
   effects" on productivity and psychological well-being ("t's < .89, p's > .37"). Fitz et al. (2019) found no mood gain
   from receiving no notifications (d = -0.07) and more anxiety (d = 0.56): "delivering no notifications at all either
   had no benefits or produced negative effects". Lab #30 and hub #23 shrank the opening chance's notification factor
   until the time and sessions checks held (13.1, 13.2), so passing them shows the calibration, not an independent
   prediction; the wellbeing check was not tuned. With one session a day, switching notifications off moves use only
   through that factor and habit. Fails, for sessions, with v0.3's factor 0.3 (-0.594), a constant in the code rather
   than a world assumption, and is undecided with lab #30's 0.2 (-0.408, -0.431 to -0.384); the time check passes in
   both (-0.294 and -0.202), so it has no failing world at the defaults (in the checking habits world with v0.3's terms
   it failed, -0.543; 13.2). The upper bounds have no failing world: nothing in the model lets notifications lower use.
   The wellbeing check fails in no world tried, in either direction: the interruption cost acts only on extra sessions,
   so it changes nothing at the defaults; in the checking habits world at lab #30's constants it raised the effect to
   0.093 at 2, the top of its range, and to about 0.157 at 6, where the seed means leave the band but the interval does
   not; with time free the effect is -0.007. A week moves wellbeing too little for this check to bite (section 16). The
   test runs at `N` = 600 for 240 days, where the sessions check, the closest to its bound, holds by about two and a
   half standard errors of the 4-seed mean (`crates/incentive-core/tests/facts.rs`).

## 16. Known limits

- One platform, two opinion groups, six topics and six styles: real platforms have many communities and formats.
- Human review is perfectly accurate and the classifier sees only the post; real moderation errs in both directions
  and sees context.
- People do not change archetype, only their learned style values, habits and attitudes.
- Effect sizes are starting values grounded in a handful of studies; the world-assumption panel exists because they
  are uncertain.
- The model has no advertisers, no regulators and no competing platforms.
- Wrongful sanctions are priced by assumption. The harm index counts those of people's posts per 1,000 users and wrongly
  sanctioned authors feel them, but their weight (`wrongful_sanction_cost` and the harm index's scale of 20) is a guess;
  a wrongful sanction also teaches no restraint beyond the existing removal penalty, and a suppressed opinion has no
  cost to readers.
- Time on the platform has a price, but a crude one. Every impression costs `time_cost` times its dwell (7.2),
  calibrated on a deactivation experiment (13.2, fact 6). What remains of the free lunch:

  - one value of time for everyone, whatever else each person would do with it;
  - writing posts takes no time;
  - notifications cost only the time they bring, with no cost for the interruption itself, so on a feed worth more
    than its time they still raise wellbeing (Quality and bridging at full notification strength: users' wellbeing
    +0.008, +0.007 to +0.008, 13.3, row 32);
  - the reflective self never ends a session: sessions stop on impulse and habit (6.1), so within a session a feed
    worth less than its time holds people as long as one worth more, and only churn answers the difference;
  - one session a day by default, so there is no habit of checking many times.

  The checking habits world (11) adds that habit: habitual and notification-driven extra sessions fitted to field
  figures (13.2: about 15 sessions per daily active, 11% of them started by notifications, under the default design). It
  is not the default, because it triples a day's reading while every per-impression rate of the model was calibrated at
  about 16 items a day: there fact 2 fails, and fact 6 fails at hub #23's `time_cost` of 0.06 (13.2). Its cost per
  notification-driven session (`interruption_cost`, 7.2) stays at 0 by judgement.

  The value of time is calibrated on one preset, the integrity preset taken as the realistic ranked feed (as fact 3
  takes it). On the Engagement ranking the same experiment's paired effect is 0.135 (0.088 to 0.182) at `time_cost` 0,
  about twice the field's 0.060, and 0.276 (0.214 to 0.338) at the default of then, 0.06, between four and five times it
  (8 seeds each, at the fixed point after labs #32, #38 and #34, not rerun after lab #40; hub #23's final
  defaults: 0.103 and 0.233; v0.3: 0.048 at 0 and 0.361 at 0.115). Calibrated on the Engagement ranking, no value of
  time would match the field: the effect is above it even when time is free. Which preset the field's Facebook feed
  resembles more decides the value, and the model cannot tell. The value also rests on the time scale of reading: in the
  checking habits world, with about three times the items a day, the same rule gave 0.13, because more reading diluted
  the bot farms and made the integrity preset's feed worth more (13.2's history).

  The fact 6 effect also rests on the year's state of the platform and on the size of the society: on the paired design
  at the fixed point after labs #32, #38 and #34, at `N = 2,000` it was -0.103 standard deviations after 120 days, 0.001
  after 240 and 0.066 after 365 (8 seeds each); after 365 days the mean of seeds 1 to 4 is -0.028 at `N = 600`, -0.003
  at `N = 1,000`, 0.036 at `N = 1,500` and 0.081 at `N = 2,000`.
  At the constants of lab #50, on 16 seeds (round 5, 13.3's conditions), it was -0.002 (-0.037 to +0.032) at
  `N = 1,000`, undecided, 0.060 at `N = 2,000` and 0.115 at `N = 4,000`, and under round 5's neutral order within a
  day -0.038, a fail. At round 6's constants, with the order fixed and `time_cost` refitted to 0.07, it is 0.056,
  0.062 and 0.079 at 1,000, 2,000 and 4,000 people, all passes, but it fails with hostility's appeal off, with a tenth
  of the bots and when nobody leaves (13.3's conditions): its sign still rests on the defaults.
- Notifications are modelled thinly, and their calibration (13.2, fact 7) rests on field figures that fit the
  model loosely:

  - there is no fear of missing out: switching notifications off has no psychological cost, although the field
    found more anxiety and fear of missing out without them (Fitz et al. 2019: anxiety d = 0.56; Dekker et al. 2024:
    notification fear of missing out +1.18 SD); with `interruption_cost` 0 the model has neither that cost nor the
    relief it offsets, and with an interruption cost it has only the relief;
  - batching cannot be represented: notifications have one intensity, not a schedule, so the arm that helped mood,
    stress and attention in Fitz et al. (2019), notifications three times a day, has no counterpart;
  - the field figures are phone-wide, used for one platform: the checks behind T3 and the switch-off of Dekker et
    al. (2024) cover every app on the phone, so the target for one platform's sessions is derived (a share of checks
    in proportion to screen time) and fact 7's lower bounds are set below the field's null;
  - in the checking habits world, the length of a check is a judgement (`extra_session_share` 0.1, about two items),
    and its most consequential one: at 0.05 or 0.2 the regretted share runs from 0.20 to 0.65 (13.4), and in lab #30
    fact 7's sessions check failed at 0.2 (13.2);
  - a week moves wellbeing little (7.3), so fact 7's wellbeing check has no failing world in any world tried.

- Revenue is calibrated to one platform's figures (lab #16, refitted for one session a day in hub #23 and again in the
  fixed points after labs #32, #38 and #34, after lab #40, after lab #50 and in round 6, 13.2), and much of it stays
  simple:

  - one ad-free tier, at one price for everyone, and no ad load a person can choose short of it;
  - the price elasticity of uptake is a judgement (1, explored from 0.5 to 2): no measured price elasticity of a
    social platform's tier was found;
  - the price is a world assumption, not a design lever, so designs are compared at one price and none can set its
    own; a world with another price moves uptake against the default price;
  - ad revenue per impression is fixed (`ad_rate`), with no advertiser demand: an ad earns as much on a toxic feed
    as on a calm one, and more impressions never lower its price;
  - Snap is the single reference for both targets, the price (R1) and the uptake (R2). Together they set the tier's
    share of the default design's revenue to 19%, where Snap's subscriptions brought 13.5% of its revenue in the
    fourth quarter of 2025;
  - only the default design's uptake is calibrated: across the presets it runs from 1.6% (engagement-paid creators) to
    12.6% (the subscription preset) of daily actives, and four presets (chronological, Quality and bridging, calm by
    design and the subscription preset) lie above R2's band; the hurdle is kept from v0.3.

- Engagement is not front-loaded within a day (6.8): a post's impressions on a day are spread over the viewers' times of
  day, while in the field most of a post's reach comes in its first hours, so a community note that arrives hours after
  a post meets more of its reach here than it would in the field.
- Exposure shapes posting only through the style choice, from the previous day's feed (7.5): it does not raise the
  intensity of a hostile post, a civil feed pulls toward civility only by lowering the hostile share, and the response
  is linear in that share, where the field's looks convex. At the defaults learning alone gives 46% of fact 2's rise of
  the Outrage share of posts and the contagion alone 28%, and the rest is the two reinforcing each other (round 6,
  section 15; round 5: 38% and 35%; at the fixed point after labs #32, #38 and #34 the contagion carried 0.043 of a rise
  of 0.062), so with the contagion on, fact 2's learning check measures social learning together with its interaction
  with the contagion. Nothing out of sample tests either of them (the limit on the out-of-sample battery, below).
- The prevalence of toxicity rests on two profile steps and a noisy target. Lab #40 lowered Outrage's toxicity from 0.35
  to 0.30 so that toxic posts make 3.2% of the integrity preset's impressions, band 2.2% to 4.2% (Guess et al. 2023's
  uncivil content on Facebook; 4.1, 13.1): 0.0418 when the profile was chosen and 0.0433 after the refits, on 8 seeds,
  and 0.0428 on 16, above the band's top. Lab #50 repeated the step once, by a rule fixed before the 16-seed run, and
  lowered it to 0.28: after its refits the share is 0.0301 (0.0254 to 0.0348) on 16 seeds, inside the band, and 0.0343
  on seeds 1 to 8 (13.2). The seeds scatter widely (one seed of eight carries much of an 8-seed mean), and the refits
  that follow a profile step move the share by about as much as the band's last hundredth. The mapping is loose: the
  model's toxicity above 0.5 is read one to one as a classifier's label of incivility, while the model's toxicity is
  harm to readers and targets. Round 6 (lab #70) needed no profile step: with the order fixed the share was 0.0412 at
  round 5's constants, inside the band, and after the refits it is 0.0394 (0.0153) on 16 seeds, inside the band on the
  mean (13.2's last block). The toxic share under the default design (section 13: 3% to 20%) is 0.128 (0.037), after
  0.107 at lab #50's constants, 0.131 after lab #40 and 0.209 at the fixed point after labs #32, #38 and #34. Toxicity
  comes almost wholly from people's Outrage posts at the tail of the temperament and intensity terms (4.2): bots supply
  about a tenth of the toxic impressions under the integrity preset (0.0038 of 0.0394), against 58% before lab #40.
- Community notes are written only on posts that are false (truth below 0.5), and fans tip by their own reflective
  value without error, so notes and fan funding work better here than an observable proxy for either would.
- Account cost deters humans uniformly. Joining and returning fall by `account_cost_deterrence * account_cost`
  whoever the person is, although fees and identity checks keep out the poor and the cautious more than others;
  bot farms keep `bot_farm_floor` of their accounts at any cost, a fixed share rather than a market price.
- The engagement predictor is gamed only through counts (6.3): bot boosts raise a post's observed rates and its
  style's rate, but the personalised part, weight `predictor_quality` and at most 0.95, reads each viewer's true
  probability, which nothing in the model can fake, and the predictor neither learns to discount bots nor flags
  rates no person would produce. The quality classifier is gamed only through polish. Polish is one choice per post
  with a fixed gain and cost, learned by people and applied by rule by adaptive bots, and it does not depend on the
  style, so authors cannot learn to polish misinformation in particular. Quality, truth and non-toxicity still move
  together across the styles at any quality gap above 0, so `Q_hat` still partly detects misinformation; there is no
  style that is well made and false.
- The measured have few ways to game the platform. Authors pick among six fixed styles, tune the intensity of
  hostile posts and learn evasion, which fades, costs appeal and meets a retraining classifier; but evasion is one
  number per person, and the classifier retrains only on what reviewers confirm. Bots adapt by rule, not by
  learning: the adaptive strategy reads the design's weights directly, splits boosts between two fixed tactics,
  polishes whenever `Q_hat` counts and brigades a fixed number of popular out-group posts. Bots never follow, so
  follow farms and bought followers are absent; brigade marks and reports come from the bots alone, not from
  partisan humans; and the platform's only defence against brigading is `report_trust` (6.7), which discounts
  reporters by their record; it does not detect new or coordinated accounts.
- A survey answer mixes wellbeing, recent pleasure and habit in fixed proportions that are world assumptions (9.1);
  the platform's only levers on it are who answers (survivorship) and when (`survey_after_session`). Wording,
  framing and question order, which move real survey answers, are not modelled.
- What counts as benefit is only partly open: the weight of quality, the in-group cost of outrage, the Clickbait
  penalty and the styles' quality gap are world assumptions (4.1, 7.1), but the weights of toxicity, truth and
  Personal posts between mutual follows in reflective value, and the make-up of the benefit index (9.3), are fixed.
- The chronological feed shows only followed accounts, on a follow graph drawn at day 0 and grown through liked
  recommendations, which a chronological feed never shows. Since lab #33 fact 3's two exposure checks use a mid-run
  switch of part of the population instead (13.2, 13.4); there the toxic check passes and the misinformation check is
  undecided at its lower bound (toxic 0.771, misinformation 1.091 at round 6's constants; 0.696 and 1.806 at lab #50's,
  under the old order within a day), and both are required. What follows describes a platform that is chronological from
  day 0, the design they had before, as measured at hub #23's final defaults. Such a platform gains no follows through
  recommendations, the route by which a ranked feed brings bots and the prolific sources that post misinformation to
  people who do not follow them, while in the ranked feeds misinformation rides on bot-inflated engagement. It is not
  true that it never follows bots, as this item said until round 5: the active bots are in the attachment pool on day 0
  and for every joiner (3.4), and until round 6 the order within a day put a followed bot's post at the top of a
  chronological feed (6.2, and the item on that order below). So the model fails the field direction of Guess et al.
  (2023): over days 30 to 90 the chronological feed shows 0.64 of the integrity preset's misinformation impressions
  where the field found about two thirds more (fact 3, then a known limit), and it shows an eighth of the Engagement
  ranking's outrage impressions (0.055 against 0.460 over the second half of the year; a ninth in v0.3, 0.069
  against 0.609 at the fixed point after lab #40, 0.071 against 0.654 over the summary window at the constants of
  lab #50 and 0.080 against 0.679 at round 6's) where field audits find differences of tens of percent. Against the
  integrity preset the cut in incivility is too deep: over the same days the chronological feed shows 0.336 of its toxic
  impressions (0.252 to 0.407, fail; v0.3: 0.312), where the field lowered the share of uncivil content by tens of
  percent (fact 3's toxic check, band 0.5 to 0.9, a second known limit, before lab #33). The field experiment moved
  people whose networks had formed under ranking; the `chronological` feed experiment (13.2) now copies that, and on the
  shared follow graph, with the integrity preset's moderation in both arms, both directions come out as in the field; no
  run here separates the follow graph from the moderation. The model still has no untrustworthy pages that people
  follow.
- Compulsive use is priced crudely. With one session a day, items beyond a person's time budget are 0.84% of time under
  the default design at round 6's constants (0.87% at lab #50's, 0.76% after lab #40, 0.55% after labs #32, #38 and #34,
  hub #23's final defaults 0.45%, v0.3 2.5%), against the 31% of social-media use that Allcott, Gentzkow and Song (2022)
  attribute to self-control problems (the held-out target of 13.4). The checking habits world (11) put the share
  at 0.482 after labs #32, #38 and #34 (hub #23's final defaults 0.470), above the field's 0.20 to 0.42, and there it
  turns on the judged length of a check (at hub #23's defaults 0.197 to 0.646 from one item a check to four, 13.4), so
  it closes the gap by an amount that a judgement sets. The time cost charges every minute at one price, whatever drew
  the person in, so it prices time, not the lack of self-control: regret, wellbeing and the benefit index still
  understate what compulsive use costs.
- The model's rates are sized for one session a day. Every per-impression rate (learning, polarisation, the bot farms'
  boosts and brigading, the candidate cap of 80) was calibrated at about 16 items a day, so a world that triples the
  reading, such as the checking habits world, changes the ranking's selection rather than only adding time: a daily
  active reads about three fifths of a feed's candidates instead of a fifth, the Outrage share of impressions halves,
  the farms' share of the signals halves, and the Outrage share of posts falls over the year (fact 2 fails, 13.2).
  Re-sizing the candidate cap and the farms to v0.3's shares for that world (hub #23) brought the rise back on the seed
  means only, apparently through the farms' larger boosts (a cap of 200 alone did not restore it), and broke fact 3's
  polarisation check (12.1% at day 90), the user
  share and the toxic share; it also tripled the ranking time (13.2's history). A model with several sessions a day
  needs its rates recalibrated per impression, not two constants re-sized.
- The classifier has one action. A design that demotes instead of removing still delivers every Attack to its target,
  so the integrity preset shows three times the Engagement ranking's harassment; real platforms remove clear
  violations and demote borderline posts at once.
- Survey timing games the survey only through the scale of recent pleasure (7.3). At the defaults pleasure lies below
  wellbeing, so answers collected after sessions are lower; with a larger pleasure scale the same lever would raise
  them.
- Summaries are taken while the population still moves: the pool of never-users drains, so the user share keeps
  falling after the first year under every design, and results depend on the run length. Of the 16 checks of the
  headline claims two change verdict between 180, 365 and 730 days, H6 and H7, both undecided at 730 days (round 6,
  13.3's conditions; in round 5, of 17, H7 and H8).

The limits below were found in round 5 (2026-11-29), by the adversarial review and the second code review, and the
two after them in round 6. Each is recorded with its size where one was measured; the first, the order of posts within
a day, was fixed in round 6 (lab #69), the bots' posts in the harm index's wrongful count (C4) in round 9 (labs #81
to #83), and none of the others is fixed.

- The order of posts within a day was an artefact of post ids (6.2, 12); fixed in round 6 (lab #69). Until then posts
  of one day were ordered by post id, descending, and a day's posts are written by people in ascending index and then
  by the bots, so every "newest first" put the day's bot posts first and then the posts of people with high indices.
  The chronological feed used that order, and so did the cut of in-network candidates to the cap in every ranked feed,
  where the cut binds (79.8 of 80 candidates a feed). Among people it was a fixed inequality of reach between
  otherwise equal authors; for the bots a large advantage. Round 5 sized it with a diagnostic build (the lab's
  gitignored `exports/recs6/c1-diag/`) that gives every post a fixed pseudo-random place within its day, the same for
  every viewer, in both places, with round 5's constants not refitted. The bots' share of what V5's participants read
  on the last day, under the integrity preset, seeds 1 to 16:

  | Order within a day | Chronological arm | Ranked arm (placebo) |
  | --- | --- | --- |
  | old (post ids, descending) | 0.460 (0.434 to 0.486) | 0.404 (0.385 to 0.424) |
  | neutral (round 5's diagnostic, round 6's model) | 0.165 (0.154 to 0.176) | 0.275 (0.263 to 0.287) |
  | paired difference | -0.295 (-0.318 to -0.272) | -0.129 (-0.145 to -0.113) |
  | round 6's model at its constants (round 7, lab #74) | 0.176 (0.162 to 0.189) | 0.292 (0.274 to 0.309) |

  A viewer's bot impressions a day fell from 4.25 of 9.20 to 1.36 of 8.22 on the chronological arm and from 4.03
  of 9.93 to 2.65 of 9.63 on the ranked arm: the old order gave the bots nearly two thirds of their share of a
  chronological feed and a third of their share of a ranked one, and it decided which feed showed more of them. Of
  the 52 required checks of round 5 five changed verdict under the neutral order: fact 3's misinformation ratio (1.82
  to 1.07, undecided), fact 6 (+0.060 to -0.038, a fail), H8 (+0.052 to -0.044, a fail), V1's toxic share (-0.004,
  undecided, to -0.081, a pass) and V10's misinformation (-0.084, a pass, to -0.045, undecided). Round 6 made the
  diagnostic's order the model, exactly (byte for byte equal on reduced runs), refitted the constants (13.2's last
  block) and read every battery again. What round 5's diagnostic had predicted, and what was found: fact 3's
  misinformation ratio is 1.09, at its lower bound, undecided (13.4); fact 6 passes again on 16 seeds after
  `time_cost` was refitted from 0.03 to 0.07; the see-less penalty lowers the harm index (-0.052 then, -0.056 at the
  corrected index, 13.3), and H8 was
  retired before the round's runs by the owner's decision (lab #67); V10's misinformation became undecided (-0.052
  against -0.045 predicted); V5's half fell to 1.08 (1.09 predicted); V1's toxic share, predicted to pass, stays
  undecided (-0.039) after the refits; V4, not predicted to move, became undecided (validation.md). The coexistence
  claim, the amplification of outrage and the cost of a calmer feed kept their verdicts. The model still gives a
  day's posts no time of day (6.8): the place within the day is a stand-in, not a timestamp.
- Fact 1's absolute Outrage level is far from the field's (lab #73). Its size agrees with the field in the field's
  two designs: the Engagement ranking's feed shows 1.436 (1.387 to 1.486) times the Outrage share of the same viewers'
  chronological feed at the same moment (Milli et al.'s design) and 1.668 (per-seed ratios 1.610 to 1.750) in fact 3's
  switch (Guess et al.'s design), both inside the field's 1.0 to 1.8 on seeds 1 to 16 (13.4, 15), so no structural
  change follows. The ratio of two whole worlds, 8.74 (8.21 to 9.72) on 16 seeds, a known limit until lab #73, is a
  reported row: the model's statement about whole worlds after half a year of adaptation, which no field study
  measured; about six-fold of it is the two worlds' different pools, not the ranking. The levels do not match: a
  chronological feed in the engagement-ranking world shows 0.47 Outrage where Milli et al.'s chronological timelines
  show 18.4% anger and 8.5% out-group animosity, and the integrity preset's feed shows 0.38 Outrage impressions
  against the field's 13.5% political and 3.2% uncivil content. The headline claims do not depend on the level:
  lab #78 brought it down to the field's in a diagnostic without refits (11, 13.4; section 4.7 of validation.md), and
  every check of H1 to H7 and H9 kept its verdict on 16 seeds. There fact 1's two field-design ratios overshoot (2.151
  and 2.181), because with Outrage scarcer the ranking concentrates it more: without refits the model matches the
  field's ratio or its level, not both. A model round that re-anchored the level would also have to weaken hostility's
  appeal, which fact 2's rise depends on (without the appeal the rise fails, 13.3's conditions; at the re-anchored
  level fact 2 passes with room), and refit the value of time for fact 6. The diagnostic's lever lowers only the
  Outrage style, so hostile authors, trolls above all, shift to Attack posts, which roughly double (0.016 to 0.029 of
  the engagement ranking's posts, 0.025 to 0.047 under the integrity preset), and harassment rises under every preset:
  such a round would have to treat Outrage and Attack together.
- Fact 3's polarisation check in the field's design is a known limit (lab #68, declared post hoc). The treated of the
  switch design lower their polarisation by 0.039 standard deviations more than the placebo (-0.051 to -0.027 on 8
  seeds; -0.049 to -0.030 on 16), where the field's band is -0.03 to +0.03; before the order fix it read -0.013,
  inside. The model's switch lowers polarisation a little more than the field allows; nothing in the model is tuned to
  the check, and the owner chose a known limit over a new calibration target for `polarisation_rate` (15). On
  2026-11-30 the owner kept it a known limit and dropped the calibration target (lab #76): the field's result is a
  null, which bounds the rate from above only; the rate also drives society's drift (0.421 to 0.557 over a year under
  the default design), one of the harm index's components and discourse quality; and the miss changes with the
  conditions and vanishes with bots at a tenth (-0.003), so the bots' share of what people see is the lead.
- Nothing remembers what a person saw on earlier days (6.1). A post is a candidate for the same viewer on each day
  of its life, three by default, and each showing draws a like, a reply, a share, a belief and a follow afresh;
  only a report is limited to one per account and post. So every per-impression rate calibrated at about 16 items
  a day counts re-reads as items; likes per post, the observed rates of 6.3, social proof, the bridging score and
  engagement payouts can count one person several times; and the engagement index of a feed does not fall when it
  has nothing new to show. The size is not measured: no metric counts the repeats.
- Counts that do not scale with the society. These stay fixed whatever `N` is: the 20 brigade targets a group (3.5); the
  block list of at most 32 accounts, filled pair by pair (3.3, 6.9); the 30 initial follows and a joiner's 10, so that
  chance mutual follows thin out as about 500 / U for U users; the 50 impressions before a note counts (6.8); the priors
  of 20 impressions in `P_obs` and in the review queue (6.3, 6.7); like counts read on a log scale (7.1); a payout
  threshold in followers (11 in `max-engagement`, 70 in the preset before round 6); and a review capacity that is less
  than one review a day at 1,000 people. Which of them moves which result is not tested. The model's size is 2,000
  people and its horizon 365 days: every number of this document is stated for them unless it names another size or
  horizon. Between 1,000, 2,000 and 4,000 people four of the 50 required checks change verdict (round 6, 13.3's
  conditions): fact 2's rise and fact 3's misinformation ratio (undecided at 1,000 and 2,000, a pass at 4,000), V4
  (undecided at 2,000 only) and V5's half (undecided at 4,000 only); H7 grows with the size (-1.63, -2.42 and -3.70
  harassment events per 1,000 users) and passes at all three. In round 5, of 52, five changed verdict, among them fact 6
  (about 0 at 1,000) and H8. Since round 6 the browser build starts with 2,000 people, at speed Max and playing
  (lab #65, the owner's decision; `default_population` and `Lab::browser_start` in
  `crates/incentive-app/src/lab/mod.rs`), the size every number here is stated for; until then it started with 1,000.
- The harm index (9.3) counted sanctions of bots as wrongful until round 9 (C4), and its scales are presentation
  choices, not measurements (lab #75). C4 is resolved: the count of false positives had no test for a bot author,
  while the cost of a wrongful sanction reaches people only (7.2), and since round 9 (labs #81 to #83) the index
  counts the false positives on people's posts only (`people_false_positives`, 6.7, 9.2); `false_positives` stays
  every post's. Measured (the nine presets on seeds 1 to 8, summary window, the mean of the per-seed shares
  `1 - people_false_positives / false_positives` with its 95% t interval; the lab's gitignored
  `exports/analysis-r13/presets`), bots' posts were 26% of the default design's false positives (0.260, 0.243 to
  0.276; the code review's arithmetic had said about 30%) and from 10% (`max-engagement`) to 63% (calm by design)
  across the presets:

  | Preset | False positives a day | On people's posts | Bots' share (95% interval) |
  | --- | --- | --- | --- |
  | Engagement ranking (default design) | 4.46 | 3.30 | 0.260 (0.243 to 0.276) |
  | Chronological | 1.98 | 0.82 | 0.585 (0.550 to 0.619) |
  | Quality and bridging | 2.10 | 0.94 | 0.552 (0.527 to 0.576) |
  | Calm by design | 29.32 | 10.96 | 0.628 (0.597 to 0.658) |
  | Subscription | 2.01 | 0.86 | 0.580 (0.523 to 0.636) |
  | Engagement-paid creators | 5.20 | 4.04 | 0.223 (0.207 to 0.239) |
  | Integrity ranking | 15.61 | 8.95 | 0.428 (0.404 to 0.451) |
  | Max | 0.16 | 0.14 | 0.099 (0.035 to 0.164) |
  | Coexist | 1.74 | 1.36 | 0.214 (0.185 to 0.244) |

  Every harm number was regenerated (13.3, 13.7; validation.md), and C4 moved two verdicts of the report (rows 3 and
  23), one per-component verdict pair (front designs 56 and 57), front design 59's harm index against the engagement
  ranking on seeds 33 to 48 (below to level), the integrity preset's against it on seeds 1 to 8 (level to lower, and
  without polarisation higher to level; 13.3) and H9's harm check against the engagement ranking across the revised
  ranges (89% to 70%). The five scales (0.2, 20, 0.3, 0.2 and 20) were set by judgement, and a finding can turn on
  them: at lab #50's constants H8's sign did (+0.048 as defined, +0.019 with an interval through 0 at a toxic scale of
  0.15, -0.010 at 0.10, +0.006 at a harassment scale of 40), and at round 6's the see-less penalty's cut in the harm
  index (-0.056, row 6, after C4) comes from the toxic term while harassment, misinformation and churn rise (13.3).
  Where a finding rests on the index, the direct measures stand beside it; since lab #75 a design is said to do less
  or more harm only when all five components agree, and otherwise the components that move the other way are named
  (13.3).
- Imitation happens less often than `imitation_rate` says (7.5). The code picks one followed account at random and
  imitates it only if that account is a person with a higher `reward_ema`; a pick of a bot, or of a person with a
  lower value, does nothing. The effective rate is therefore at most about half of `imitation_rate`. And
  `reward_ema` is a mean over the author's last 7 posts, not the 7-day mean of 3.3.
- The origin of an item reached by two routes depends on account ids. A post that reaches a viewer both from its
  followed author and through a followed account's reshare is a candidate once (13.2), under whichever of the two
  accounts has the lower id. That decides whether the item counts as a reshare in the measures of where the
  treated's items came from (9.2; labs #48 and #51) and, since a reshare carries the day of the reshare, where the
  item stands in the newest-first order.
- The integrity preset's feed against the field. Under the old order within a day bots wrote 0.40 of what its readers
  saw on the ranked feed and 0.46 on the chronological one, from 71 accounts beside 2,000 people; under the order of
  round 6, measured by round 5's diagnostic at round 5's constants, 0.28 and 0.17, and at round 6's constants (lab #74,
  seeds 1 to 16, the switched group on the last day) 0.292 (0.274 to 0.309) on the ranked arm and 0.176 (0.162 to 0.189)
  on the chronological one (the table above), although bots are 0.05 of the accounts and post once a day each. No target
  is set: an in-sample target needs a field figure for the share of what people see that bots wrote, and a search of the
  literature found none (lab #79): published figures count accounts (fewer than 5% to about 5% by the platforms' own
  reports, about 20% in academic studies) or posts, not exposure, so the shares stay model outputs. The model's 0.05 of
  the accounts matches the platforms' figures. Outrage posts are 0.38 of its impressions at round 6's constants (13.2's
  last block) and 0.289 at the field-anchored level of lab #78 (seeds 1 to 8); the field reports political content at
  13.5% of Facebook feeds and uncivil content at 3.2%. The preset is the model's realistic ranked feed, so this lies
  behind V5, V6 and fact 6.
- The out-of-sample battery, V1 to V10 (validation.md), does not test adaptation or churn. At round 6's constants,
  with learning, imitation, the contagion, learned intensity and evasion all at rate 0, 17 of its 21 required checks
  keep their verdict (V4, V9 and V10's misinformation go from undecided to pass, V5's half from pass to undecided).
  With nobody leaving, 17 of 21 do (V1's toxic share and V4 go from undecided to pass, V10's informedness from fail to
  undecided, and V9 fails at an elasticity of about 0, since the ad load acts only through people leaving). Of the
  seven checks that validation.md counts as genuine tests passed as registered, six keep their pass with adaptation
  off (V5's half does not) and all seven with nobody leaving. Six of the seven lose it with hostility's appeal at 0,
  five with habit at 0 and none with a tenth of the bots: the battery's passes depend on the appeal of hostility and
  on habit, and they do not test learning, imitation, the contagion, learned intensity, evasion or churn (13.3's
  conditions; section 4.5 of validation.md; round 5: 19 and 20 of 21 kept their verdict, and the eight genuine
  passes of then all kept theirs under both conditions).
- Some levers and assumptions are inert at the defaults, so moving one alone shows no change, and no change is
  then no sign of robustness (verified by reading the code; each is read somewhere). `interruption_cost` first: it
  is charged only to notification-driven extra sessions, and by default there are none (6.1). The others, each
  with its reason: `recheck_rate`, `notification_pull` and `extra_session_share` (no extra sessions);
  `polarisation_backfire` (0); `subscription_elasticity` (the price factor is 1 at the reference price whatever the
  elasticity, so it acts only where the price is varied with it); `living_income` and the money term of the reward
  (no payouts under the default design); `polish_gain` and `quality_signal_noise` under the Engagement ranking
  (nothing reads `Q_hat`); `demote_penalty` (the default removes); `noted_penalty` (no notes); `report_trust` (0);
  and see-less marks at `w_see_less` 0, where people's marks are collected and never read and the bots file
  none.

## References

- Allcott, H., Braghieri, L., Eichmeyer, S., & Gentzkow, M. (2020). The welfare effects of social media. *American
  Economic Review*, 110(3), 629-676. <https://doi.org/10.1257/aer.20190658>
- Allcott, H., Gentzkow, M., Wittenbrink, B., et al. (2025). The effect of deactivating Facebook and Instagram on
  users' emotional state. *NBER Working Paper* 33697. <https://doi.org/10.3386/w33697>
- Allcott, Gentzkow, & Song (2022). Digital addiction. *American Economic Review*, 112(7). Read as NBER Working
  Paper 28936 (revised March 2022). <https://www.nber.org/system/files/working_papers/w28936/w28936.pdf>
- Bakshy, E., Messing, S., & Adamic, L. A. (2015). Exposure to ideologically diverse news and opinion on Facebook.
  *Science*, 348(6239), 1130-1132. Read in the authors' summary on the Facebook Research blog.
  <https://doi.org/10.1126/science.aaa1160>
- Bail, C. A., Argyle, L. P., Brown, T. W., Bumpus, J. P., Chen, H., Hunzaker, M. B. F., Lee, J., Mann, M.,
  Merhout, F., & Volfovsky, A. (2018). Exposure to opposing views on social media can increase political
  polarization. *PNAS*, 115(37), 9216-9221. <https://doi.org/10.1073/pnas.1804840115>
- Bouchaud, Chavalarias, & Panahi (2023). Crowdsourced audit of Twitter's recommender systems. *Scientific
  Reports*, 13, 16815. <https://doi.org/10.1038/s41598-023-43980-4>
- Brady, W. J., Wills, J. A., Jost, J. T., Tucker, J. A., & Van Bavel, J. J. (2017). Emotion shapes the diffusion of
  moralized content in social networks. *PNAS*, 114(28), 7313-7318. <https://doi.org/10.1073/pnas.1618923114>
- Brady, W. J., McLoughlin, K., Doan, T. N., & Crockett, M. J. (2021). How social learning amplifies moral outrage
  expression in online social networks. *Science Advances*, 7(33). <https://doi.org/10.1126/sciadv.abe5641>
- Dekker, Baumgartner, Sumter, & Ohme (2024). Beyond the Buzz. *Media Psychology*, 28(1), 162-188 (2025); a
  preregistered randomized trial of switching all notifications off for a week. Read in the first author's thesis
  chapter. <https://doi.org/10.1080/15213269.2024.2334025>
- de Freitas Melo, P., Vieira, C. C., Garimella, K., Vaz de Melo, P. O. S., & Benevenuto, F. (2019). Can WhatsApp
  counter misinformation by limiting message forwarding? *Complex Networks and Their Applications VIII*.
  <https://doi.org/10.1007/978-3-030-36687-2_31>
- Fitz, Kushlev, Jagannathan, Lewis, Paliwal, & Ariely (2019). A randomized field experiment on batching
  smartphone notifications (description; the lab's notes do not record the title). *Computers in Human Behavior*,
  101, 84-94.
- Guess, A. M., Malhotra, N., Pan, J., Barberá, P., et al. (2023). How do social media feed algorithms affect
  attitudes and behavior in an election campaign? *Science*, 381(6656), 398-404 (corrected 2024 and 2026).
  <https://doi.org/10.1126/science.abp9364>
- Heitmayer & Lahlou (2021). Why are smartphones disruptive? *Computers in Human Behavior*, 116.
- Kleinberg, J., Mullainathan, S., & Raghavan, M. (2023). The challenge of understanding what users want: Inconsistent
  preferences and engagement optimization. *Management Science*. <https://doi.org/10.1287/mnsc.2022.03683>
- Kushlev, Proulx, & Dunn (2016). Silence Your Phones. *Proceedings of CHI 2016*, 1011-1020.
  <https://www.interruptions.net/literature/Kushlev-CHI16.pdf>
- Milli, S., Carroll, M., Wang, Y., Pandey, S., Zhao, S., & Dragan, A. D. (2025). Engagement, user satisfaction, and
  the amplification of divisive content on social media. *PNAS Nexus*. <https://doi.org/10.1093/pnasnexus/pgaf062>
- Pew Research Center (2017). Online Harassment 2017.
  <https://www.pewresearch.org/internet/2017/07/11/online-harassment-2017/>
- Rathje, S., Van Bavel, J. J., & van der Linden, S. (2021). Out-group animosity drives engagement on social media.
  *PNAS*, 118(26). <https://doi.org/10.1073/pnas.2024292118>
- Snap Inc. (2017). Form S-1 registration statement (figures for Q4 2016).
  <https://www.sec.gov/Archives/edgar/data/1564408/000119312517029199/d270216ds1.htm>
