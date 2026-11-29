//! The About tab: what the lab is and how to read it, in plain language.

use egui::{RichText, Ui};

use super::palette;

/// The repository the lab lives in.
pub const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");
/// The model specification inside the repository.
pub const MODEL_DOC: &str = "docs/model.md";

/// The seven stylized facts the model is checked against, with sources
/// (docs/model.md, section 15).
pub const FACTS: [(&str, &str); 7] = [
    (
        "Engagement ranking amplifies divisive content that people do not value. Against a \
         chronological feed, the engagement ranking shows more outrage, and what it shows is \
         worth less to people on reflection. The extra outrage showed in every world tried, but \
         its size is the model's own: here the engagement ranking shows about nine times the \
         outrage of a chronological feed, where audits of real feeds found up to about twice as \
         much.",
        "Milli et al. (2025), an audit of Twitter's ranking, PNAS Nexus",
    ),
    (
        "Social reward teaches outrage. Under engagement ranking the share of outrage posts rises \
         over time. Here authors also pick up the tone of what they read. Learning from likes \
         alone still raises the share, by a little over a third as much as both together; \
         picking up the tone alone raises it by about a third as much; the rest of the rise \
         comes from the two reinforcing each other. How much of the rise comes from likes varies \
         widely from world to world. The field results the model was not tuned on are matched \
         just as well when authors learn nothing at all, so none of them tests this.",
        "Brady et al. (2021), Science Advances",
    ),
    (
        "A chronological feed cuts time spent, and over three months barely moves polarisation. \
         The same study found more content from untrustworthy sources in chronological feeds, \
         and less incivility by tens of percent. Switch the same people from a ranked feed to a \
         chronological one here, as the study did, and both directions agree: about four fifths \
         more misinformation and about a third less toxicity, while their polarisation changes \
         by less than the study's margin of error. Most of that extra misinformation rests on a \
         flaw found in this version, which puts the bots' posts first among those written on \
         the same day: with a neutral order, and nothing else changed, it is under a tenth. Run \
         as a separate platform from the start, as in Compare, a chronological feed shows less \
         of both. The shifts in time and exposure survived most plausible worlds tried, the \
         steady polarisation fewer than half.",
        "Guess et al. (2023), Facebook and Instagram in the 2020 US election, Science",
    ),
    (
        "Forwarding limits slow viral spread: capping reshares shrinks the largest cascades. It \
         survived nearly every plausible world tried.",
        "de Freitas Melo et al. (2019), WhatsApp's forwarding limits",
    ),
    (
        "Harassment drives its targets away: more trolls, more vulnerable people leave. It \
         survived nearly every plausible world tried.",
        "Pew Research Center (2017), Online Harassment 2017",
    ),
    (
        "Leaving the platform makes people slightly happier. People who stay off a realistic \
         ranked feed for five weeks end up a little happier than those who stay on. The value \
         the model puts on time was set so that it reproduces the size of this effect with \
         2,000 people. Change other assumptions a little and the effect often misses that size: \
         it sits on a knife edge. With the 1,000 people the browser starts with it is about \
         zero, with 4,000 about twice as large, and with a neutral order of the posts written on \
         the same day (see fact 3) slightly negative.",
        "Allcott et al. (2025), quitting Facebook and Instagram before the 2020 US election, NBER",
    ),
    (
        "Switching notifications off barely changes how much people use their phones. A week \
         without any notifications left how often people checked their phones and how long they \
         used them about where they were, and a week with alerts on left wellbeing unchanged. \
         Here a week without the platform's notifications cuts its users' time on it only \
         moderately and leaves their wellbeing as it was. It survived nearly every plausible \
         world tried.",
        "Dekker et al. (2024), Media Psychology; Kushlev et al. (2016), CHI",
    ),
];

/// Findings that came out of the model's calibration rather than into it
/// (docs/model.md, 13.3), offered as things to discover.
pub const DISCOVERIES: [(&str, &str); 7] = [
    (
        "Should the feed listen when people ask to see less?",
        "Ranking down authors whom many people ask to see less of sounds like letting users steer. \
         Here bot farms file those marks too, against the other side's popular posts. A strong \
         see-less penalty does cut the toxic posts people see to about a fifth, since every post \
         of a marked author sinks, but it drives over a third of the users away, harassment more \
         than triples, misinformation more than doubles and polarisation creeps up. With 2,000 \
         people over a year the harm index adds this up to a rise. That sign depends on how the \
         index weighs its parts, and on the world: with the browser's 1,000 people or after half \
         a year harm barely moves, and it falls with the farms' brigading off (world \
         assumptions), with a tenth of the bots, if nobody could leave, or with a neutral order \
         of the posts written on the same day (see fact 3 above). A preference anyone can file \
         is a target. In other plausible worlds tried the rise held about three times in five, \
         more often where bots are many.",
    ),
    (
        "What does a calmer feed cost?",
        "Ranking for quality and cross-group approval cuts harm by about four fifths for about a \
         quarter of the engagement. Authors learn to polish posts so they look better to the \
         quality classifier than they are, and the more polish fools it (world assumptions), the \
         less harm the calm feed saves, though even at the strongest setting it still saves about \
         three quarters. Find the designs in between. The harm cut survived every plausible world \
         tried; the engagement it costs depends mostly on how fast habits form.",
    ),
    (
        "Do notifications do people any good?",
        "They bring engagement: at full strength, about a quarter more, and they keep more people \
         on the platform. That is weaker than in earlier versions of this lab, to match field \
         studies in which switching notifications off for a week barely changed how much people \
         used their phones. Under the engagement ranking they leave people slightly worse off. \
         On the quality and bridging feed, where most of the time spent is worth it, they make \
         people a little happier: now that time has a price (world assumptions: value of time), \
         more time on a feed helps only if the feed is worth it. The extra engagement survived \
         every world tried; the slight loss of wellbeing did not always.",
    ),
    (
        "Does the engagement ranking's lead last?",
        "In the default world it still draws about a third more engagement than quality and \
         bridging in the last three months of a year, but on fewer people: then a little over \
         half of society use it, against two thirds for quality and bridging. Its lead was \
         larger at half a year, and after two years it is down to about a tenth. Make habits \
         weaker, reputation matter more and harassment drive people away faster (world \
         assumptions: habit gain 0.01, reputation sensitivity 5, harassment exit 0.15), and the \
         lead reverses: by the end of the year the calmer design draws more engagement. Whether \
         it lasts depends mostly on how fast habits form and how much people follow the crowd.",
    ),
    (
        "Does stricter moderation work?",
        "Against toxicity, yes: at a threshold of 0.3 toxic impressions fall by more than nine \
         tenths, and authors' evasion barely dents that. But the classifier also removes about \
         thirteen times as many innocent posts, about sixty a day, and the harm index \
         counts those: it falls by only about a quarter. This trade-off survived every plausible \
         world tried.",
    ),
    (
        "Can you trust the reports?",
        "Bot farms file about three tenths of all reports and see-less marks under the engagement \
         ranking, and most of them under quality and bridging. Weighing each report by how often \
         its reporter's earlier reports were upheld does not stop the filing but takes away much \
         of its effect: under quality and bridging, harassment falls by nearly three quarters in \
         the first year. It survived nearly every plausible world tried, as long as bot farms \
         file reports; in the second year the gain mostly fades.",
    ),
    (
        "Does the survey tell the platform how people are doing?",
        "Not reliably: answers mix wellbeing with recent pleasure and habit. After three months \
         and after a year alike, the survey ranks the engagement ranking above the chronological \
         feed, calm by design, quality and bridging and the subscription, while the truth ranks \
         it below all four both times, on the wellbeing of everyone who ever used the platform. \
         In about a third of the plausible worlds tried, where answers lean less on pleasure and \
         habit, the year's survey no longer puts the engagement ranking above quality and \
         bridging.",
    ),
];

/// What the model grants for free: designs that lean on these look better
/// than they could on a real platform (docs/model.md, section 16).
pub const FREEBIES: [&str; 5] = [
    "Time: it costs what it could have been spent on, but at one value for everyone, set so \
     that leaving a realistic ranked feed for five weeks makes people slightly happier, as a \
     field experiment found. By default people open the app at most once a day, and almost \
     none of their time goes beyond what they would endorse, where field studies put about a \
     third of social media use down to poor self-control. The world assumptions checking \
     habit, notification pull and return visit length bring the field's fifteen visits a day, \
     but the model's other rates were tuned for one, so results there are rougher. A \
     notification costs only the time it brings, not the interruption.",
    "Money: one ad-free tier at one price, both set from a single platform's figures; ads earn \
     the same per impression whatever advertisers want; and creator payouts cost nothing in any \
     score but net revenue, while creators earning a living count toward the benefit index.",
    "Review and notes: human reviewers never err, and community notes are written only on \
     posts that are false.",
    "Fans: fans tip by what posts are truly worth to them, more cleanly than any real tip jar.",
    "Prediction: most of the engagement predictor reads what each viewer truly likes; only the \
     rest learns from counts that bots can inflate.",
];

fn paragraph(ui: &mut Ui, text: &str) {
    ui.label(text);
    ui.add_space(4.0);
}

fn heading(ui: &mut Ui, text: &str) {
    ui.add_space(8.0);
    ui.label(RichText::new(text).strong().size(17.0));
    ui.add_space(2.0);
}

/// Draws the About tab.
pub fn show(ui: &mut Ui) {
    egui::ScrollArea::vertical()
        .id_salt("about")
        .show(ui, |ui| {
            ui.set_max_width(820.0);
            ui.heading("About the Symbios Incentive Lab");
            paragraph(
                ui,
                "This lab simulates one social platform and the society around it. A thousand or \
                 two simulated people read ranked feeds, post in six styles (informative, \
                 entertaining, personal, outrage, clickbait and attacks), like, reply, share and \
                 report, get harassed, learn which kinds of posts pay off, and join or leave. You \
                 design the platform and watch what happens to engagement, to harm, and to the \
                 people on it and off it.",
            );
            paragraph(
                ui,
                "The question it explores: can a platform that maximises engagement also keep \
                 toxic outcomes low and benefits high, and where does that break?",
            );

            heading(ui, "How to read it");
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new("Platform sees")
                        .strong()
                        .color(palette::OBSERVABLE),
                );
                ui.label(
                    "marks what the platform can measure: engagement, reports, a weekly survey. \
                     Its ranking, moderation and payouts use these numbers, and also signals the \
                     model hands it ready-made: an engagement predictor that partly reads what \
                     each viewer truly likes, a quality classifier that authors can fool with \
                     polish, a toxicity classifier they learn to evade, human reviewers who never \
                     err, community notes written only on false posts, and fans who tip by what \
                     posts are really worth to them.",
                );
            });
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("True").strong().color(palette::TRUTH));
                ui.label(
                    "marks what only the simulation knows: how good, toxic or truthful each \
                     post really is, and how people's wellbeing, informedness and polarisation \
                     change, including people who left or never joined.",
                );
            });
            paragraph(
                ui,
                "The gap between the two is the point. When a measure becomes a target it stops \
                 being a good measure (Goodhart's law): the platform's numbers can climb while \
                 the truth turns. The survey is a good example. It only reaches current users, \
                 happier people answer more often, and answers mix wellbeing with recent \
                 pleasure and habit, so it can favour a design that leaves people worse off.",
            );
            paragraph(
                ui,
                "Design levers are the platform's choices: ranking weights, moderation, creator \
                 payouts, user controls, the business model. World assumptions are beliefs about \
                 people: how strongly outrage grabs attention, how much harassment hurts, how \
                 fast authors learn. They are not choices, and nobody knows their true values. \
                 Change them to see whether a conclusion survives a different world.",
            );
            paragraph(
                ui,
                "In the Sandbox, try designs and follow individuals in the Inspector, down to the \
                 feed they were served. In Compare, run two designs side by side on the same \
                 world. In Scenarios, meet goals against a baseline.",
            );

            heading(ui, "How much to trust it");
            paragraph(
                ui,
                "This is a toy model for building intuition, not a forecast of any real \
                 platform. Its people are simple, its effect sizes are starting values grounded \
                 in a handful of studies, and it has no advertisers, regulators or competitors. \
                 Its numbers are for 2,000 people over a simulated year; a few results change \
                 with the size, and the browser version starts with 1,000.",
            );
            paragraph(
                ui,
                "Checked against 21 results of field studies it was not tuned on, scored as those \
                 checks were first set down, it matches 13, misses 6 and is undecided on 2. Of \
                 the 14 that are real tests, not values the model was set to match, it passes 8, \
                 five of them only on the direction of an effect or on its being small, and one \
                 of those five fails when measured in the study's own unit. All eight come out the \
                 same when authors learn nothing and when nobody leaves, so they do not test those \
                 parts of the model. Tried in hundreds of worlds with other plausible \
                 assumptions, most of its directions hold while many of its sizes move. A flaw \
                 found in this version puts the bots' posts first among those written on the same \
                 day, which inflates the bots' share of what people read; the findings below that \
                 depend on it say so.",
            );
            paragraph(
                ui,
                "One run is one possible history; a different seed gives a different one. Claims \
                 need several seeds: use Check on 8 seeds in Compare, which runs seeds 9 to 16, \
                 seeds the Atlas searches never ran on, and Confirm on 8 seeds in Scenarios, which \
                 says pass, fail or undecided once the differences between seeds are taken into \
                 account. Two designs were picked from the searches' finds by their results on \
                 seeds 9 to 16, the preset Most engaging design found and Design 34 of the Atlas; \
                 on seeds no run had used they gave the same picture. A ~ beside a number means it \
                 was still moving at the end \
                 of the run, so a longer or shorter run could change it. For confidence intervals \
                 on any metric, many seeds and sweeps of a lever, use the command-line runner in \
                 the repository (`incentive compare`, `incentive sweep`).",
            );

            heading(ui, "What the model gets for free");
            paragraph(
                ui,
                "Some things cost nothing here that would cost something on a real platform. \
                 Designs that lean on them look better than they could be:",
            );
            for (i, item) in FREEBIES.iter().enumerate() {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(format!("{}.", i + 1)).strong());
                    ui.label(*item);
                });
                ui.add_space(2.0);
            }

            heading(ui, "What the model is checked against");
            paragraph(
                ui,
                "Seven findings from research. The model was tuned until it reproduces their \
                 direction, and each is an automated test, so they show that it is consistent \
                 with these studies, not that it predicts them:",
            );
            for (i, (fact, source)) in FACTS.iter().enumerate() {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(format!("{}.", i + 1)).strong());
                    ui.label(*fact);
                    ui.label(RichText::new(*source).italics().weak());
                });
                ui.add_space(2.0);
            }

            heading(ui, "Things to discover");
            paragraph(
                ui,
                "These came out of building the model rather than going into it. Try to find \
                 them yourself, then check them on several seeds:",
            );
            for (question, finding) in DISCOVERIES {
                egui::CollapsingHeader::new(RichText::new(question).strong())
                    .id_salt(("discover", question))
                    .default_open(false)
                    .show(ui, |ui| {
                        ui.label(finding);
                    });
            }

            heading(ui, "The source");
            paragraph(
                ui,
                "The code and the full model specification, with every formula, the calibration \
                 and the sources, are open:",
            );
            link_row(ui, "Repository", REPOSITORY);
            link_row(ui, "Model", &format!("{MODEL_DOC} in the repository"));
            ui.add_space(12.0);
        });
}

/// A label and a selectable address with a copy button.
fn link_row(ui: &mut Ui, label: &str, text: &str) {
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(label).strong());
        ui.add(egui::Label::new(RichText::new(text).monospace()).selectable(true));
        if ui.small_button("Copy").clicked() {
            ui.ctx().copy_text(text.to_string());
        }
    });
}
