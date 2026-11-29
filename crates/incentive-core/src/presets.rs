//! Ready-made platform designs (docs/model.md, 14.1).

use crate::config::{AltFeed, Config, DesignLevers, ModerationAction, PayoutScheme};
use crate::error::ConfigError;

/// A named platform design.
#[derive(Clone, Copy, Debug)]
pub struct Preset {
    /// Stable kebab-case id.
    pub id: &'static str,
    /// Display name.
    pub name: &'static str,
    /// One plain-language paragraph for the public.
    pub description: &'static str,
    apply: fn(&mut DesignLevers),
}

impl Preset {
    /// The preset's design levers.
    pub fn design(&self) -> DesignLevers {
        let mut design = DesignLevers::default();
        (self.apply)(&mut design);
        design
    }

    /// The default configuration with this preset's design.
    pub fn config(&self) -> Config {
        Config {
            design: self.design(),
            ..Config::default()
        }
    }

    /// Replaces the design of `config` with this preset's, keeping its run,
    /// population and world.
    pub fn apply_to(&self, config: &mut Config) {
        config.design = self.design();
    }
}

/// Every preset, in display order; the first is the default design.
pub fn presets() -> &'static [Preset] {
    &PRESETS
}

/// A preset by id.
pub fn preset(id: &str) -> Result<&'static Preset, ConfigError> {
    PRESETS
        .iter()
        .find(|p| p.id == id)
        .ok_or_else(|| ConfigError::UnknownPreset(id.to_string()))
}

/// The quality and bridging preset's levers (docs/model.md, 14.1).
pub(crate) fn quality_bridging(d: &mut DesignLevers) {
    d.w_like = 0.5;
    d.w_reply = 0.3;
    d.w_share = 0.5;
    d.w_quality = 1.0;
    d.w_bridging = 1.0;
    d.w_see_less = 1.0;
    d.diversity = 0.3;
    d.community_notes = true;
}

/// The engagement ranking with integrity measures (docs/model.md, 14.1):
/// demotion of borderline toxicity, a quality signal, see-less feedback and
/// demoted community notes. The stylized facts compare a chronological feed
/// with it (section 15).
pub(crate) fn integrity_ranking(d: &mut DesignLevers) {
    d.moderation_action = ModerationAction::Demote;
    d.classifier_threshold = 0.6;
    d.demote_penalty = 1.5;
    d.w_quality = 0.5;
    d.w_see_less = 1.0;
    d.community_notes = true;
    d.noted_penalty = 1.0;
}

/// One of the most engaging designs any search has found (docs/model.md,
/// 13.7 and 14.1): front design 64 of the current Pareto atlas, every lever
/// as found, those without effect in it included (the classifier removes,
/// so the demotion penalty never applies, and without community notes the
/// notes penalty does not either). It is the design with the highest
/// full-size engagement on seeds 9 to 16 among the 64 front designs of that
/// atlas and the previous preset (v0.3's front design 61), run at today's
/// defaults. Its lead is within seed noise: v0.3's design has 0.003 less
/// engagement (with a 95% interval of -0.009 to +0.002), and so does front
/// design 55 (-0.008 to +0.001), both with far less harm. Four designs lie
/// within 2% of the highest (this one, v0.3's, front designs 55 and 63); on
/// seeds 33 to 48, which chose nothing, they lie within 1.9% of each other
/// and this one is third, two with more harm than the engagement ranking
/// (this one and front design 63) and two with less (lab #60). No rule
/// picks one of them for a headline number: the preset is one member.
/// `incentive explore` leaves it out of its initial designs, so the atlas
/// stays reproducible. Headline claim H9 compares the coexistence design
/// with it ([`coexistence_design`]).
pub(crate) fn max_engagement(d: &mut DesignLevers) {
    d.w_like = 3.0;
    d.w_reply = 0.2;
    d.w_share = 1.8;
    d.w_dwell = 3.0;
    d.w_see_less = 1.8;
    d.w_recency = 0.0;
    d.w_in_network = 0.0;
    d.demote_penalty = 1.6;
    d.noted_penalty = 2.1;
    d.share_friction = 0.65;
    d.classifier_threshold = 0.95;
    d.review_capacity = 7.7;
    d.report_trust = 1.0;
    d.payout_share = 0.45;
    d.payout_threshold_followers = 70;
    d.block_effectiveness = 0.6;
    d.time_limit_share = 0.25;
    d.notification_intensity = 1.0;
    d.ads_share = 0.65;
    d.survey_after_session = 0.9;
}

/// The coexistence design of headline claim H9 (lab #59): front design 34 of
/// the Pareto atlas of 2026-11-29 (lab #50), the most engaging of its front
/// designs with a harm index below 0.10 at full size, every lever as found
/// (`incentive config --from-atlas crates/incentive-app/assets/atlas/pareto.json
/// --design 34`, kept as `exports/atlas-r8/configs/front-34.json`), those
/// without effect in it included (the classifier removes, so the demotion
/// penalty never applies, and without community notes the notes penalty
/// does not either; it pays creators nothing, so the follower threshold of
/// payouts does not act). In the default world on seeds 9 to 16 it keeps
/// 0.84 of the most engaging design's engagement at 0.21 of its harm
/// ([`max_engagement`]), and has 1.40 times the engagement ranking's
/// engagement at 0.26 of its harm. Those are numbers after 365 days: the
/// share of engagement is 0.76 after 180 days and 1.01 after 730, and its
/// lead over the engagement ranking is people staying (1.03 times when
/// nobody can leave; docs/validation.md, 4.5).
///
/// It is a design the claims test, not a preset: it is not in [`presets`],
/// since a named preset is the owner's decision.
pub(crate) fn coexistence_design(d: &mut DesignLevers) {
    d.w_like = 2.7;
    d.w_reply = 0.2;
    d.w_share = 1.9;
    d.w_dwell = 2.5;
    d.w_bridging = 0.4;
    d.w_see_less = 1.0;
    d.w_in_network = 0.0;
    d.recommended_share = 0.1;
    d.predictor_quality = 0.95;
    d.demote_penalty = 0.0;
    d.noted_penalty = 2.1;
    d.share_friction = 1.0;
    d.classifier_threshold = 0.75;
    d.review_capacity = 8.0;
    d.report_trust = 0.8;
    d.payout_threshold_followers = 110;
    d.time_limit_share = 0.35;
    d.notification_intensity = 1.0;
    d.alt_feed_share = 0.05;
    d.alt_feed = AltFeed::Bridging;
    d.ads_share = 0.65;
    d.survey_after_session = 0.7;
}

const PRESETS: [Preset; 8] = [
    Preset {
        id: "engagement-maximiser",
        name: "Engagement ranking",
        description: "The feed shows whatever it predicts people will like, reply to, share and linger on, \
            mixing in trending posts from strangers. An automated filter removes the worst toxicity and human \
            moderators handle some reports. It is the default design and the yardstick every other design is \
            compared with, but it does not maximise engagement: the searches found designs with about two thirds more \
            (one of them is the preset called the most engaging design found).",
        apply: |_| {},
    },
    Preset {
        id: "chronological",
        name: "Chronological",
        description: "No ranking at all: people see the posts of the accounts they follow, newest first, and \
            nothing from strangers. Moderation stays as in the engagement ranking. Studies of switching \
            Facebook and Instagram feeds to chronological found people spent less time on them.",
        apply: |d| d.chronological = true,
    },
    Preset {
        id: "quality-bridging",
        name: "Quality and bridging",
        description: "The feed still listens to likes, but much less, and adds a quality classifier, a bonus \
            for posts liked across the political divide, a penalty for authors people ask to see less of, and \
            some variety. Community notes add context to misleading posts. It is the design many researchers \
            propose as an alternative to pure engagement ranking.",
        apply: quality_bridging,
    },
    Preset {
        id: "calm-by-design",
        name: "Calm by design",
        description: "The engagement ranking stays, but the platform slows down: a prompt before sharing, \
            reshares that stop after two hops, hidden like counts, gentle notifications, a daily time limit \
            for those who want it, a stricter toxicity filter and three times the human moderators.",
        apply: |d| {
            d.share_friction = 0.5;
            d.reshare_depth_cap = Some(2);
            d.like_counts_visible = false;
            d.notification_intensity = 0.2;
            d.time_limit_share = 0.3;
            d.classifier_threshold = 0.5;
            d.review_capacity = 3.0;
        },
    },
    Preset {
        id: "subscription",
        name: "Subscription",
        description: "No ads: people pay a subscription when the platform is worth it to them, so revenue \
            follows the value people get rather than the time they spend. The feed uses the quality and \
            bridging ranking, and 30% of revenue goes to the authors whose posts subscribers valued.",
        apply: |d| {
            quality_bridging(d);
            d.ads_share = 0.0;
            d.payout_share = 0.3;
            d.payout_scheme = PayoutScheme::FanFunded;
        },
    },
    Preset {
        id: "engagement-paid-creators",
        name: "Engagement-paid creators",
        description: "The engagement ranking, plus a creator fund: 30% of revenue is paid to authors in \
            proportion to the likes, replies and shares their posts collect, angry replies and bot boosts \
            included. Creator programmes on several platforms pay this way.",
        apply: |d| {
            d.payout_share = 0.3;
            d.payout_scheme = PayoutScheme::PerEngagement;
        },
    },
    Preset {
        id: "integrity-ranking",
        name: "Engagement ranking with integrity",
        description: "The engagement ranking with the integrity measures large ranked feeds add to it. The \
            toxicity filter no longer removes posts: it pushes borderline and worse posts down the feed, \
            starting a little below the line where the plain ranking removes them. A quality classifier \
            pushes clickbait and shoddy posts down, the feed listens to people who ask to see less of an \
            author, and community notes add context to misleading posts, which sink in the feed too. It is \
            the realistic ranked feed to set a chronological feed against.",
        apply: integrity_ranking,
    },
    Preset {
        id: "max-engagement",
        name: "Most engaging design found",
        description: "One of the most engaging designs that the lab's design-space searches have found. Four of \
            the designs found are level at the top, within 2% of each other in engagement, and they differ widely \
            in harm: two do more harm than the engagement ranking, this one among them, and two do less. It weighs \
            likes and time spent far above the engagement ranking, all but ignores replies, keeps shares about as \
            they are, slows sharing down and pushes notifications at full strength. Its toxicity filter almost \
            never acts; nearly eight times the human moderators act on reports, weighted by each reporter's \
            record. It pays 45% of revenue to creators by engagement and shows two thirds of the ad load. It comes \
            from a search, not from any real platform, so it shows what maximising engagement can look like in \
            this model: about two thirds more engagement than the engagement ranking, here with more harm, more \
            polarisation and harassment, and lower wellbeing for its users, and it earns less after paying \
            creators. Another design the searches found has about 84% of the top designs' engagement after a \
            simulated year, at a fifth to three tenths of their harm; across wider ranges of assumptions it still \
            does less harm than this design in most worlds tried, but seldom less than half as much. Its lead over \
            the engagement ranking comes almost entirely from more people staying on it. It earns the most of the \
            three, mostly from a subscription tier and while paying creators nothing: without the tier it earns a \
            little less than the engagement ranking.",
        apply: max_engagement,
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_validate_and_ids_are_unique() {
        for (i, p) in presets().iter().enumerate() {
            assert!(p.config().validate().is_ok(), "{}", p.id);
            assert!(presets()[i + 1..].iter().all(|q| q.id != p.id));
        }
        assert_eq!(presets()[0].design(), DesignLevers::default());
        assert!(preset("nope").is_err());
    }

    /// The coexistence design is valid, it is none of the presets, and it
    /// is not listed as one (lab #59). That its levers are front design 34's
    /// was checked once against `exports/atlas-r8/configs/front-34.json` and
    /// the atlas file, both serialised and compared; no test reads them, as
    /// none ties the max-engagement preset to its front design: a later
    /// atlas numbers its front anew, and H9's design stays this one.
    #[test]
    fn the_coexistence_design_is_valid_and_no_preset() {
        let mut design = DesignLevers::default();
        coexistence_design(&mut design);
        let config = Config {
            design: design.clone(),
            ..Config::default()
        };
        assert!(config.validate().is_ok(), "{:?}", config.validate());
        assert_ne!(design, DesignLevers::default());
        for p in presets() {
            assert_ne!(p.design(), design, "{}", p.id);
        }
        assert_eq!(presets().len(), 8);
        // It pays creators nothing and keeps the classifier removing.
        assert_eq!(design.payout_share, 0.0);
        assert_eq!(design.moderation_action, ModerationAction::Remove);
    }
}
