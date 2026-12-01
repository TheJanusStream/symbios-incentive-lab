//! `incentive explore remeasure`: every design of atlas files measured again
//! without a new search (lab #81). A search optimises the harm index, so a
//! new search after a correction of a metric could change the designs it
//! finds; re-measuring keeps them and renews only their metrics.
//!
//! Each design runs again with its file's own base configuration (run
//! settings, population, world) on the file's own seeds, through the same
//! evaluation the searches use ([`super::evaluate_designs`]), so it gets
//! exactly the metrics a search run now would give it; a design with
//! confirmed metrics runs again on the file's confirmation seeds. The
//! designs' levers, the front's membership and order, the generations and
//! their proxy values, and the search's settings stay as found, except the
//! note in [`ExploreSettings::remeasured`]; a front design may therefore be
//! dominated now, and the report counts those.
//!
//! A map is the exception (lab #81's amendment): its axes are metrics, so
//! every elite is placed in the cell its new metrics fall in, by the map's
//! own grid ([`incentive_core::MapGrid::cell_of`]), and where two land in one cell the higher
//! benefit index, the map's fitness, keeps it, as in MAP-Elites itself; the
//! other is dropped. The report counts the moved elites and lists the
//! dropped ones.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::Instant;

use incentive_core::{
    AtlasDesign, AtlasMetrics, DesignLevers, ExploreSettings, GoodhartAtlas, MapAtlas, MapCell,
    MetricId, ParetoAtlas, atlas::round4,
};

use super::{evaluate_designs, tables, write_atlas};
use crate::error::CliError;
use crate::report;

/// An atlas file of any of the three kinds.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum AtlasFile {
    /// A MAP-Elites map.
    Map(MapAtlas),
    /// A Pareto front.
    Pareto(ParetoAtlas),
    /// A Goodhart search.
    Goodhart(GoodhartAtlas),
}

impl AtlasFile {
    /// Parses an atlas file by the mode its settings name.
    pub(super) fn parse(text: &str) -> Result<Self, CliError> {
        let bad = |message: String| CliError::Explore(message);
        let value: serde_json::Value =
            serde_json::from_str(text).map_err(|e| bad(format!("not an atlas file: {e}")))?;
        let mode = value
            .get("settings")
            .and_then(|s| s.get("mode"))
            .and_then(|m| m.as_str())
            .unwrap_or_default()
            .to_string();
        let parse = |e: serde_json::Error| bad(format!("not a {mode} atlas: {e}"));
        Ok(match mode.as_str() {
            "map" => Self::Map(serde_json::from_value(value).map_err(parse)?),
            "pareto" => Self::Pareto(serde_json::from_value(value).map_err(parse)?),
            "goodhart" => Self::Goodhart(serde_json::from_value(value).map_err(parse)?),
            other => return Err(bad(format!("unknown atlas mode {other:?}"))),
        })
    }

    pub(super) fn settings(&self) -> &ExploreSettings {
        match self {
            Self::Map(a) => &a.settings,
            Self::Pareto(a) => &a.settings,
            Self::Goodhart(a) => &a.settings,
        }
    }

    fn settings_mut(&mut self) -> &mut ExploreSettings {
        match self {
            Self::Map(a) => &mut a.settings,
            Self::Pareto(a) => &mut a.settings,
            Self::Goodhart(a) => &mut a.settings,
        }
    }

    /// Every stored design in file order: the map's elites by cell, the
    /// front, or each generation's best.
    pub(super) fn designs(&self) -> Vec<&AtlasDesign> {
        match self {
            Self::Map(a) => a.cells.iter().map(|c| &c.elite).collect(),
            Self::Pareto(a) => a.front.iter().collect(),
            Self::Goodhart(a) => a.generations.iter().map(|g| &g.best).collect(),
        }
    }

    /// [`AtlasFile::designs`], mutable, in the same order.
    fn designs_mut(&mut self) -> Vec<&mut AtlasDesign> {
        match self {
            Self::Map(a) => a.cells.iter_mut().map(|c| &mut c.elite).collect(),
            Self::Pareto(a) => a.front.iter_mut().collect(),
            Self::Goodhart(a) => a.generations.iter_mut().map(|g| &mut g.best).collect(),
        }
    }

    /// Writes the file as the searches write it: compact JSON and a newline.
    pub(super) fn write(&self, path: &Path) -> Result<(), CliError> {
        match self {
            Self::Map(a) => write_atlas(path, a),
            Self::Pareto(a) => write_atlas(path, a),
            Self::Goodhart(a) => write_atlas(path, a),
        }
    }

    /// The readable report of the file, as the search prints it.
    fn print(&self, seconds: f32) -> Result<(), CliError> {
        match self {
            Self::Map(a) => tables::print_map(a, seconds),
            Self::Pareto(a) => tables::print_pareto(a, seconds),
            Self::Goodhart(a) => tables::print_goodhart(a, seconds),
        }
    }
}

/// How one kept metric moved across a file's designs.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct MetricChange {
    /// The metric.
    pub id: MetricId,
    /// Designs whose value changed (a value appearing or vanishing counts).
    pub changed: usize,
    /// The largest absolute change among the designs with both values.
    pub largest: f32,
    /// The mean change, new minus old, over the designs with both values.
    pub mean: f32,
}

/// What a re-measurement did to one file.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Remeasurement {
    /// Designs stored in the file.
    pub designs: usize,
    /// Distinct designs among them (each simulated once).
    pub distinct: usize,
    /// Changes of the search's metrics, one row per kept metric.
    pub metrics: Vec<MetricChange>,
    /// Designs with confirmed metrics measured again.
    pub confirmed_designs: usize,
    /// Changes of the confirmed metrics; empty without confirmation.
    pub confirmed: Vec<MetricChange>,
    /// Goodhart: generations whose proxy, measured again, differs from the
    /// stored one (which is kept).
    pub proxy_changed: Option<usize>,
    /// Map: how its elites were placed in the cells of their new metrics.
    pub rebinned: Option<Rebinned>,
    /// Pareto: front designs that another front design now dominates.
    pub dominated: Option<usize>,
}

/// What placing a map's elites in the cells of their new metrics did.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Rebinned {
    /// Kept elites that now sit in another cell than before.
    pub moved: usize,
    /// Each dropped elite: its old cell, the cell it fell in, its benefit
    /// index, and the benefit index of the elite that kept that cell.
    pub dropped: Vec<Dropped>,
}

/// An elite that lost the cell its new metrics fall in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Dropped {
    /// Its cell before, `(x, y)`.
    pub from: (u32, u32),
    /// The cell its new metrics fall in.
    pub to: (u32, u32),
    /// Its benefit index.
    pub benefit: f32,
    /// The benefit index of the elite that kept the cell.
    pub kept_benefit: f32,
}

/// Places every elite of `map` in the cell its metrics fall in, by the map's
/// grid. Where several land in one cell, the highest benefit index keeps it;
/// on a tie the elite already in that cell, then the first in file order,
/// as MAP-Elites replaces an elite only by a strictly fitter one. The cells
/// end up by column then row, the order the search writes.
pub(super) fn rebin(map: &mut MapAtlas) -> Rebinned {
    /// An elite with its old cell and the cell its metrics fall in.
    struct Placed {
        to: (u32, u32),
        from: (u32, u32),
        elite: AtlasDesign,
    }
    let grid = map.grid;
    let placed: Vec<Placed> = map
        .cells
        .drain(..)
        .map(|c| {
            let m = c.elite.metrics;
            Placed {
                to: grid.cell_of(m.engagement_index, m.harm_index),
                from: (c.x, c.y),
                elite: c.elite,
            }
        })
        .collect();
    let mut winner: BTreeMap<(u32, u32), usize> = BTreeMap::new();
    for (i, p) in placed.iter().enumerate() {
        let wins = match winner.get(&p.to) {
            None => true,
            Some(&j) => {
                let held = &placed[j];
                let (b, h) = (
                    p.elite.metrics.benefit_index,
                    held.elite.metrics.benefit_index,
                );
                b > h || (b == h && p.from == p.to && held.from != p.to)
            }
        };
        if wins {
            winner.insert(p.to, i);
        }
    }
    let kept: BTreeSet<usize> = winner.values().copied().collect();
    let mut rebinned = Rebinned {
        moved: 0,
        dropped: Vec::new(),
    };
    for (i, p) in placed.iter().enumerate() {
        if kept.contains(&i) {
            if p.from != p.to {
                rebinned.moved += 1;
            }
        } else {
            let holder = winner.get(&p.to).map(|&j| &placed[j].elite);
            rebinned.dropped.push(Dropped {
                from: p.from,
                to: p.to,
                benefit: p.elite.metrics.benefit_index,
                kept_benefit: holder.map_or(f32::NAN, |h| h.metrics.benefit_index),
            });
        }
    }
    map.cells = winner
        .into_iter()
        .map(|((x, y), i)| MapCell {
            x,
            y,
            elite: placed[i].elite.clone(),
        })
        .collect();
    rebinned
}

/// Every metric an atlas keeps, in display order: [`AtlasMetrics::IDS`],
/// then the benefit components not among them.
fn kept_metrics() -> Vec<MetricId> {
    let mut ids = AtlasMetrics::IDS.to_vec();
    for id in AtlasMetrics::BENEFIT_COMPONENTS {
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    ids
}

/// Whether two stored values are the same, missing values alike.
fn same(a: f32, b: f32) -> bool {
    a == b || (a.is_nan() && b.is_nan())
}

/// How each kept metric moved from `old` to `new` (paired by position).
fn changes(old: &[AtlasMetrics], new: &[AtlasMetrics]) -> Vec<MetricChange> {
    kept_metrics()
        .into_iter()
        .map(|id| {
            let mut change = MetricChange {
                id,
                changed: 0,
                largest: 0.0,
                mean: 0.0,
            };
            let mut paired = 0usize;
            let mut total = 0.0f64;
            for (o, n) in old.iter().zip(new) {
                let (a, b) = (o.get(id).unwrap_or(f32::NAN), n.get(id).unwrap_or(f32::NAN));
                if same(a, b) {
                    if a.is_finite() {
                        paired += 1;
                    }
                    continue;
                }
                change.changed += 1;
                if a.is_finite() && b.is_finite() {
                    paired += 1;
                    total += f64::from(b - a);
                    change.largest = change.largest.max((b - a).abs());
                }
            }
            if paired > 0 {
                change.mean = (total / paired as f64) as f32;
            }
            change
        })
        .collect()
}

/// Whether `a` dominates `b` on the front's objectives: engagement up, harm
/// down, benefit up.
fn dominates(a: &AtlasMetrics, b: &AtlasMetrics) -> bool {
    let no_worse = a.engagement_index >= b.engagement_index
        && a.harm_index <= b.harm_index
        && a.benefit_index >= b.benefit_index;
    let better = a.engagement_index > b.engagement_index
        || a.harm_index < b.harm_index
        || a.benefit_index > b.benefit_index;
    no_worse && better
}

/// Measures every design of `atlas` again with the file's own settings and
/// seeds, and its confirmed metrics on the confirmation seeds, and records
/// `note` in the settings. A map's elites are then placed in the cells of
/// their new metrics ([`rebin`]); everything else (levers, the front's
/// membership and order, the generations) is left as it is.
pub(super) fn remeasure(atlas: &mut AtlasFile, note: &str) -> Result<Remeasurement, CliError> {
    let settings = atlas.settings().clone();
    if settings.seeds.is_empty() {
        return Err(CliError::Explore(
            "the file names no seeds to measure on".into(),
        ));
    }
    let old: Vec<AtlasDesign> = atlas.designs().into_iter().cloned().collect();
    let levers: Vec<&DesignLevers> = old.iter().map(|d| &d.design).collect();
    let (evaluated, distinct) = evaluate_designs(
        &settings.base,
        &settings.seeds,
        &levers,
        "a re-measurement run",
    )?;
    // A confirmation without seeds is not shown by the app or the tables;
    // such metrics are left as stored.
    let to_confirm: Vec<usize> = if settings.confirm_seeds.is_empty() {
        Vec::new()
    } else {
        (0..old.len())
            .filter(|&i| old[i].confirmed.is_some())
            .collect()
    };
    let confirm_levers: Vec<&DesignLevers> = to_confirm.iter().map(|&i| levers[i]).collect();
    let confirmed = if confirm_levers.is_empty() {
        Vec::new()
    } else {
        evaluate_designs(
            &settings.base,
            &settings.confirm_seeds,
            &confirm_levers,
            "a confirmation run",
        )?
        .0
    };
    let proxy_changed = match &*atlas {
        AtlasFile::Goodhart(g) => {
            let id = MetricId::from_key(&g.proxy)
                .ok_or_else(|| CliError::UnknownMetric(g.proxy.clone()))?;
            Some(
                g.generations
                    .iter()
                    .zip(&evaluated)
                    .filter(|(r, e)| !same(r.proxy, round4(e.summary.get(id))))
                    .count(),
            )
        }
        _ => None,
    };
    {
        let mut designs = atlas.designs_mut();
        for (d, e) in designs.iter_mut().zip(&evaluated) {
            d.metrics = e.metrics;
        }
        for (&i, e) in to_confirm.iter().zip(&confirmed) {
            if let Some(d) = designs.get_mut(i) {
                d.confirmed = Some(e.metrics);
            }
        }
    }
    let s = atlas.settings_mut();
    // An earlier note is kept, and the same note is not repeated.
    s.remeasured = Some(match &s.remeasured {
        Some(earlier) if earlier.ends_with(note) => earlier.clone(),
        Some(earlier) => format!("{earlier} {note}"),
        None => note.to_string(),
    });
    let new: Vec<&AtlasDesign> = atlas.designs();
    let old_metrics: Vec<AtlasMetrics> = old.iter().map(|d| d.metrics).collect();
    let new_metrics: Vec<AtlasMetrics> = new.iter().map(|d| d.metrics).collect();
    let pick = |designs: &[AtlasMetrics]| -> Vec<AtlasMetrics> {
        to_confirm.iter().map(|&i| designs[i]).collect()
    };
    let old_confirmed: Vec<AtlasMetrics> = old
        .iter()
        .map(|d| d.confirmed.unwrap_or(d.metrics))
        .collect();
    let new_confirmed: Vec<AtlasMetrics> = new
        .iter()
        .map(|d| d.confirmed.unwrap_or(d.metrics))
        .collect();
    let dominated = match &*atlas {
        AtlasFile::Pareto(p) => Some(
            p.front
                .iter()
                .filter(|b| p.front.iter().any(|a| dominates(&a.metrics, &b.metrics)))
                .count(),
        ),
        _ => None,
    };
    let mut remeasurement = Remeasurement {
        designs: old.len(),
        distinct,
        metrics: changes(&old_metrics, &new_metrics),
        confirmed_designs: to_confirm.len(),
        confirmed: if to_confirm.is_empty() {
            Vec::new()
        } else {
            changes(&pick(&old_confirmed), &pick(&new_confirmed))
        },
        proxy_changed,
        rebinned: None,
        dominated,
    };
    // Last, once the changes are paired by position: the map's cells.
    if let AtlasFile::Map(m) = atlas {
        remeasurement.rebinned = Some(rebin(m));
    }
    Ok(remeasurement)
}

/// The table of how each kept metric moved.
fn change_table(rows: &[MetricChange], designs: usize) -> String {
    let rows: Vec<Vec<String>> = rows
        .iter()
        .map(|c| {
            vec![
                c.id.info().key.to_string(),
                format!("{} of {designs}", c.changed),
                format!("{:.4}", c.largest),
                format!("{:+.4}", c.mean),
            ]
        })
        .collect();
    report::table(
        &["metric", "changed", "largest change", "mean change"],
        &rows,
    )
}

/// What changed in one file, before its usual report.
fn print_changes(file: &Path, atlas: &AtlasFile, r: &Remeasurement) -> Result<(), CliError> {
    let s = atlas.settings();
    outln!(
        "{}: {} atlas, {} designs ({} distinct) measured again on seeds {:?} (N = {}, {} days)",
        file.display(),
        s.mode,
        r.designs,
        r.distinct,
        s.seeds,
        s.population,
        s.days
    );
    outln!("\nThe search's metrics, new minus stored:\n");
    out!("{}", change_table(&r.metrics, r.designs));
    if !r.confirmed.is_empty() {
        outln!(
            "\nThe confirmed metrics ({} designs on seeds {:?}), new minus stored:\n",
            r.confirmed_designs,
            s.confirm_seeds
        );
        out!("{}", change_table(&r.confirmed, r.confirmed_designs));
    }
    if let Some(b) = &r.rebinned {
        outln!(
            "\nThe elites placed in the cells of their new metrics: {} of {} moved to another \
             cell, {} dropped where a higher benefit index took the cell.",
            b.moved,
            r.designs,
            b.dropped.len()
        );
        for d in &b.dropped {
            outln!(
                "  dropped: the elite of cell {},{} (benefit {:.4}) fell in cell {},{}, kept by \
                 benefit {:.4}",
                d.from.0,
                d.from.1,
                d.benefit,
                d.to.0,
                d.to.1,
                d.kept_benefit
            );
        }
    }
    if let Some(n) = r.dominated {
        outln!(
            "\n{n} of {} front designs are now dominated by another front design; the front is \
             kept as found.",
            r.designs
        );
    }
    if let Some(n) = r.proxy_changed {
        outln!(
            "\n{n} of {} generations' proxy values differ when measured again; the stored values \
             are kept.",
            r.designs
        );
    }
    outln!("");
    Ok(())
}

/// `explore remeasure`: measures every design of each file again and writes
/// the file under its own name into `out` (default
/// `exports/explore-remeasure`). Every file is read and parsed before any
/// run, and two inputs with the same name are refused.
pub fn remeasure_files(files: &[PathBuf], out: Option<&Path>, note: &str) -> Result<(), CliError> {
    let note = note.trim();
    if note.is_empty() {
        return Err(CliError::Explore("--note must not be empty".into()));
    }
    let mut names = BTreeSet::new();
    let mut atlases = Vec::with_capacity(files.len());
    for file in files {
        let name = file
            .file_name()
            .ok_or_else(|| CliError::Explore(format!("{} names no file", file.display())))?;
        if !names.insert(name.to_owned()) {
            return Err(CliError::Explore(format!(
                "two input files are named {}; they would overwrite each other",
                name.to_string_lossy()
            )));
        }
        let text = std::fs::read_to_string(file).map_err(|source| CliError::Io {
            path: file.clone(),
            source,
        })?;
        let atlas = AtlasFile::parse(&text)
            .map_err(|e| CliError::Explore(format!("{}: {e}", file.display())))?;
        atlases.push((file, name.to_owned(), atlas));
    }
    let dir = out.map_or_else(
        || report::default_out("explore-remeasure"),
        Path::to_path_buf,
    );
    report::ensure_dir(&dir)?;
    for (file, name, mut atlas) in atlases {
        let started = Instant::now();
        let r = remeasure(&mut atlas, note)?;
        print_changes(file, &atlas, &r)?;
        atlas.print(started.elapsed().as_secs_f32())?;
        let path = dir.join(&name);
        atlas.write(&path)?;
        outln!("\nwrote {}", path.display());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::{goodhart, map, pareto};
    use super::*;
    use crate::cli::{REMEASURE_NOTE, SearchOptions};
    use incentive_core::{Config, MapGrid, Simulation};

    const FILES: [&str; 3] = ["map.json", "pareto.json", "goodhart-engagement_index.json"];

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "incentive-remeasure-test-{}-{name}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    fn read(path: &Path) -> String {
        std::fs::read_to_string(path).unwrap_or_default()
    }

    /// Runs the three tiny searches in a world with `bot_share` and returns
    /// the folder that holds their files. The map's grid is the finest
    /// allowed, so that a small change of the harm index moves elites.
    fn tiny_atlas(name: &str, bot_share: f32) -> PathBuf {
        let dir = scratch(name);
        std::fs::create_dir_all(&dir).expect("a scratch folder");
        let mut config = Config::default();
        config.population.bot_share = bot_share;
        let path = dir.join("world.json");
        std::fs::write(&path, config.to_json_pretty()).expect("the world written");
        let options = SearchOptions {
            config: Some(path),
            seed: 5,
            seeds: 2,
            population: 80,
            days: 12,
            generations: Some(2),
            batch: Some(6),
            mutation_rate: 0.15,
            confirm_seeds: "3".into(),
            out: Some(dir.clone()),
        };
        map(&options, 64, 12).expect("map runs");
        pareto(&options).expect("pareto runs");
        goodhart(&options, "engagement_index").expect("goodhart runs");
        dir
    }

    /// A file's text, as the searches write it, with the settings'
    /// re-measurement note taken out.
    fn without_note(atlas: &AtlasFile) -> String {
        let mut atlas = atlas.clone();
        atlas.settings_mut().remeasured = None;
        let text = match &atlas {
            AtlasFile::Map(a) => serde_json::to_string(a),
            AtlasFile::Pareto(a) => serde_json::to_string(a),
            AtlasFile::Goodhart(a) => serde_json::to_string(a),
        };
        text.expect("serialises") + "\n"
    }

    #[test]
    fn remeasuring_without_bots_reproduces_every_stored_metric() {
        let dir = tiny_atlas("no-bots", 0.0);
        let out = dir.join("remeasured");
        let files: Vec<PathBuf> = FILES.iter().map(|f| dir.join(f)).collect();
        remeasure_files(&files, Some(&out), REMEASURE_NOTE).expect("re-measures");
        for file in FILES {
            let old_text = read(&dir.join(file));
            let new_text = read(&out.join(file));
            assert!(!old_text.is_empty() && !new_text.is_empty(), "{file}");
            let new = AtlasFile::parse(&new_text).expect("the written file parses");
            assert_eq!(
                new.settings().remeasured.as_deref(),
                Some(REMEASURE_NOTE),
                "{file}"
            );
            assert!(AtlasFile::parse(&old_text).is_ok_and(|a| a.settings().remeasured.is_none()));
            // Byte for byte the file the search wrote, but for the note.
            assert_eq!(without_note(&new), old_text, "{file}");
            assert!(new.designs().iter().all(|d| d.confirmed.is_some()));
        }
        // The app's own parser takes the written files too.
        let typed = (
            serde_json::from_str::<MapAtlas>(&read(&out.join(FILES[0]))),
            serde_json::from_str::<ParetoAtlas>(&read(&out.join(FILES[1]))),
            serde_json::from_str::<GoodhartAtlas>(&read(&out.join(FILES[2]))),
        );
        assert!(typed.0.is_ok() && typed.1.is_ok() && typed.2.is_ok());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The harm index of a design as the model before lab #81 measured it:
    /// wrongful sanctions over every post's false positives. Each day's
    /// index moves by the fifth component's change, then the summary window
    /// and the seeds are averaged and rounded as the atlas stores them.
    fn harm_on_every_post(settings: &ExploreSettings, seeds: &[u64], design: &DesignLevers) -> f32 {
        let mut per_seed = Vec::new();
        for &seed in seeds {
            let mut config = settings.base.clone();
            config.design = design.clone();
            config.run.seed = seed;
            let mut sim = Simulation::new(config).expect("a valid design");
            sim.run_to_end();
            let population = sim.population() as f32;
            let history = sim.history();
            let window = &history[history.len() - sim.summary_days()..];
            let days: Vec<f64> = window
                .iter()
                .map(|m| {
                    let users = (m.get(MetricId::UserShare) * population).round();
                    let every = if users > 0.0 {
                        1000.0 * m.get(MetricId::FalsePositives) / users
                    } else {
                        0.0
                    };
                    let people = m.get(MetricId::WrongfulPer1000);
                    let moved = ((every / 20.0).min(1.0) - (people / 20.0).min(1.0)) / 5.0;
                    f64::from(m.get(MetricId::HarmIndex) + moved)
                })
                .collect();
            per_seed.push(days.iter().sum::<f64>() / days.len() as f64);
        }
        round4((per_seed.iter().sum::<f64>() / per_seed.len() as f64) as f32)
    }

    #[test]
    fn remeasuring_with_bots_changes_only_the_harm_index() {
        let dir = tiny_atlas("bots", 0.15);
        let mut lowered = 0;
        for file in FILES {
            let now = AtlasFile::parse(&read(&dir.join(file))).expect("parses");
            let settings = now.settings().clone();
            // The file as the model before lab #81 would have written it.
            let mut old = now.clone();
            for d in old.designs_mut() {
                d.metrics.harm_index = harm_on_every_post(&settings, &settings.seeds, &d.design);
                if let Some(c) = d.confirmed.as_mut() {
                    c.harm_index =
                        harm_on_every_post(&settings, &settings.confirm_seeds, &d.design);
                }
            }
            // An old map's cells follow its old metrics.
            if let AtlasFile::Map(m) = &mut old {
                rebin(m);
            }
            let mut new = old.clone();
            let r = remeasure(&mut new, "lab #81").expect("re-measures");
            assert_eq!(new.settings().remeasured.as_deref(), Some("lab #81"));
            match (&new, &old) {
                (AtlasFile::Map(a), AtlasFile::Map(b)) => {
                    // The app's check: every elite lies in the cell of its
                    // metrics, one elite a cell, by column then row.
                    for cell in &a.cells {
                        let m = cell.elite.metrics;
                        assert_eq!(
                            a.grid.cell_of(m.engagement_index, m.harm_index),
                            (cell.x, cell.y)
                        );
                    }
                    assert!(
                        a.cells
                            .windows(2)
                            .all(|w| (w[0].x, w[0].y) < (w[1].x, w[1].y))
                    );
                    let rebinned = r.rebinned.clone().expect("a map is re-binned");
                    // On the fine grid of the tiny map some elites change cells.
                    assert!(
                        rebinned.moved + rebinned.dropped.len() > 0,
                        "no elite moved"
                    );
                    assert_eq!(a.cells.len() + rebinned.dropped.len(), b.cells.len());
                    for d in &rebinned.dropped {
                        assert!(d.benefit <= d.kept_benefit, "{d:?}");
                    }
                    assert_eq!(a.grid, b.grid);
                }
                (AtlasFile::Goodhart(a), AtlasFile::Goodhart(b)) => {
                    let gens = |g: &GoodhartAtlas| {
                        g.generations
                            .iter()
                            .map(|r| (r.generation, r.proxy))
                            .collect::<Vec<_>>()
                    };
                    assert_eq!(gens(a), gens(b));
                    assert_eq!(r.proxy_changed, Some(0));
                }
                (AtlasFile::Pareto(a), AtlasFile::Pareto(b)) => {
                    assert_eq!(a.front.len(), b.front.len());
                    assert!(r.dominated.is_some());
                }
                _ => panic!("{file} changed its kind"),
            }
            if !matches!(new, AtlasFile::Map(_)) {
                // Designs, order, membership and generations as found.
                let mut kept = new.clone();
                kept.settings_mut().remeasured = None;
                for (k, n) in kept.designs_mut().into_iter().zip(now.designs()) {
                    k.metrics = n.metrics;
                    k.confirmed = n.confirmed;
                }
                assert_eq!(without_note(&kept), without_note(&now), "{file}");
            }
            // Only the harm index moves, down or not at all, to the value a
            // search gives the design now; each kept design keeps its levers.
            let find = |atlas: &AtlasFile, d: &AtlasDesign| -> AtlasDesign {
                atlas
                    .designs()
                    .into_iter()
                    .find(|x| x.design == d.design)
                    .cloned()
                    .expect("a stored design")
            };
            for n in new.designs() {
                let (o, x) = (find(&old, n), find(&now, n));
                let pairs = [
                    (Some(n.metrics), Some(o.metrics), Some(x.metrics)),
                    (n.confirmed, o.confirmed, x.confirmed),
                ];
                for (n, o, x) in pairs {
                    let (Some(n), Some(o), Some(x)) = (n, o, x) else {
                        panic!("{file}: a confirmed design lost its confirmation");
                    };
                    for id in kept_metrics() {
                        let (a, b) = (n.get(id).unwrap_or(0.0), o.get(id).unwrap_or(0.0));
                        if id != MetricId::HarmIndex {
                            assert!(same(a, b), "{file}: {} moved", id.info().key);
                        }
                    }
                    assert_eq!(n.harm_index, x.harm_index, "{file}");
                    assert!(n.harm_index <= o.harm_index + 1e-4, "{file}");
                    if n.harm_index < o.harm_index {
                        lowered += 1;
                    }
                }
            }
            for row in r.metrics.iter().chain(&r.confirmed) {
                if row.id != MetricId::HarmIndex {
                    assert_eq!(row.changed, 0, "{file}: {:?}", row.id);
                }
            }
            // The written file parses back to the same atlas.
            let out = dir.join("written");
            std::fs::create_dir_all(&out).expect("a scratch folder");
            new.write(&out.join(file)).expect("written");
            let back = AtlasFile::parse(&read(&out.join(file))).expect("parses back");
            assert_eq!(without_note(&back), without_note(&new), "{file}");
            assert_eq!(back.settings().remeasured, new.settings().remeasured);
        }
        assert!(lowered > 0, "no design's harm index moved with bots");
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn metrics(engagement: f32, harm: f32, benefit: f32) -> AtlasMetrics {
        AtlasMetrics {
            engagement_index: engagement,
            harm_index: harm,
            benefit_index: benefit,
            toxic_share: 0.05,
            wellbeing_ever_users: 0.6,
            creators_living: 0.0,
            polarisation_society: 0.4,
            user_share: 0.7,
            survey_satisfaction: 0.7,
            informedness_society: 0.5,
            meaningful_per_user: 1.0,
            discourse_quality: 0.6,
        }
    }

    fn cell(x: u32, y: u32, w_reply: f32, m: AtlasMetrics) -> MapCell {
        MapCell {
            x,
            y,
            elite: AtlasDesign {
                design: DesignLevers {
                    w_reply,
                    ..DesignLevers::default()
                },
                metrics: m,
                confirmed: None,
            },
        }
    }

    /// Two elites falling in one cell: the higher benefit index keeps it,
    /// the incumbent on a tie, and the cells end by column then row.
    #[test]
    fn colliding_elites_keep_the_higher_benefit_index() {
        let grid = MapGrid {
            resolution: 4,
            engagement: [0.0, 0.4],
            harm: [0.0, 0.4],
        };
        let mut map = MapAtlas {
            settings: settings_for("map"),
            grid,
            cells: vec![
                // Stays in 1,1 but loses it to the elite falling from 1,2.
                cell(1, 1, 0.1, metrics(0.15, 0.15, 0.5)),
                // Its harm fell from row 2 into row 1, with more benefit.
                cell(1, 2, 0.2, metrics(0.15, 0.18, 0.6)),
                // Stays.
                cell(2, 2, 0.3, metrics(0.25, 0.25, 0.4)),
                // Moves from 3,3 down to the empty 3,2.
                cell(3, 3, 0.4, metrics(0.35, 0.29, 0.3)),
                // A tie: the incumbent of 0,0 keeps it against 0,1's elite.
                cell(0, 0, 0.5, metrics(0.05, 0.05, 0.45)),
                cell(0, 1, 0.6, metrics(0.05, 0.09, 0.45)),
            ],
        };
        let r = rebin(&mut map);
        let placed: Vec<(u32, u32, f32)> = map
            .cells
            .iter()
            .map(|c| (c.x, c.y, c.elite.design.w_reply))
            .collect();
        assert_eq!(placed, [(0, 0, 0.5), (1, 1, 0.2), (2, 2, 0.3), (3, 2, 0.4)]);
        assert_eq!(r.moved, 2);
        assert_eq!(
            r.dropped,
            [
                Dropped {
                    from: (1, 1),
                    to: (1, 1),
                    benefit: 0.5,
                    kept_benefit: 0.6
                },
                Dropped {
                    from: (0, 1),
                    to: (0, 0),
                    benefit: 0.45,
                    kept_benefit: 0.45
                },
            ]
        );
        // Levers and metrics travel with their elite.
        let moved = map.cell(3, 2).expect("filled");
        assert_eq!(moved.elite.metrics, metrics(0.35, 0.29, 0.3));
        for c in &map.cells {
            let m = c.elite.metrics;
            assert_eq!(grid.cell_of(m.engagement_index, m.harm_index), (c.x, c.y));
        }
        // A consistent map is left exactly as it is.
        let before = map.clone();
        let again = rebin(&mut map);
        assert_eq!(map, before);
        assert_eq!((again.moved, again.dropped.len()), (0, 0));
    }

    fn settings_for(mode: &str) -> ExploreSettings {
        ExploreSettings {
            mode: mode.into(),
            seed: 1,
            seeds: Vec::new(),
            population: 80,
            days: 12,
            generations: 1,
            batch: 1,
            initial: 1,
            mutation_rate: 0.1,
            evaluations: 0,
            runs: 0,
            world: "defaults".into(),
            command: String::new(),
            base: Config::default(),
            confirm_seeds: Vec::new(),
            remeasured: None,
        }
    }

    #[test]
    fn a_new_note_is_appended_and_bad_inputs_are_refused() {
        let mut settings = settings_for("pareto");
        let empty = |settings: &ExploreSettings| {
            AtlasFile::Pareto(ParetoAtlas {
                settings: settings.clone(),
                front: Vec::new(),
            })
        };
        assert!(remeasure(&mut empty(&settings), "x").is_err(), "no seeds");
        settings.seeds = vec![1];
        settings.remeasured = Some("first.".into());
        let mut atlas = empty(&settings);
        let r = remeasure(&mut atlas, "second.").expect("an empty front");
        assert_eq!(r.designs, 0);
        assert_eq!(
            atlas.settings().remeasured.as_deref(),
            Some("first. second.")
        );
        assert!(remeasure(&mut atlas, "second.").is_ok());
        assert_eq!(
            atlas.settings().remeasured.as_deref(),
            Some("first. second.")
        );
        assert!(AtlasFile::parse("{}").is_err());
        assert!(AtlasFile::parse(r#"{"settings":{"mode":"other"}}"#).is_err());
        let same_name = [PathBuf::from("a/map.json"), PathBuf::from("b/map.json")];
        assert!(remeasure_files(&same_name, None, REMEASURE_NOTE).is_err());
        assert!(remeasure_files(&[PathBuf::from("x.json")], None, " ").is_err());
    }
}
