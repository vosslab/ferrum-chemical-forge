//! Refine an authored layout and admit it through Ferrum's playback validator.

use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fs,
    io::{self, Write},
    path::{Component, Path, PathBuf},
};

use ferrum_api::{
    OPERATION_PROTOCOL_REQUEST_UTF8_BYTES_V1,
    reaction::{
        AtomId, Motion, Point, PreparedReaction, ReactionDocument, ReactionFrame,
        ReactionMoleculeName, ReactionSources, StructureSource, prepare_reaction,
        render_reaction_svg, sample_reaction, validate_reaction,
    },
};
use ferrum_document::{
    artifact_publication_v1::RetainedSourceFileGuardV1, read_regular_file_with_origin_with_budget,
};
use tempfile::NamedTempFile;

use crate::{
    anneal,
    model::{Layout, Pose},
    score::{self, Metrics},
    script, source,
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

const CDML_LIMIT: usize = 1_048_576;
const POINT_TOLERANCE: f64 = 0.0001;

struct InputFile {
    path: PathBuf,
    text: String,
    origin: RetainedSourceFileGuardV1,
    limit: usize,
}

impl InputFile {
    fn read(path: PathBuf, limit: usize) -> Result<Self> {
        let (bytes, origin) = read_regular_file_with_origin_with_budget(&path, limit)?;
        Ok(Self {
            path,
            text: String::from_utf8(bytes)?,
            origin,
            limit,
        })
    }

    fn check_unchanged(&self) -> Result<()> {
        let (text, current) = read_regular_file_with_origin_with_budget(&self.path, self.limit)?;
        if self.origin.identity() != current.identity() || text != self.text.as_bytes() {
            return Err(io::Error::other(format!(
                "{} changed after the layout preview began",
                self.path.display()
            ))
            .into());
        }
        Ok(())
    }

    fn stage(&self, text: &str) -> Result<NamedTempFile> {
        let parent = self
            .path
            .parent()
            .ok_or_else(|| io::Error::other("input has no directory"))?;
        let permissions = fs::metadata(&self.path)?.permissions();
        let mut file = NamedTempFile::new_in(parent)?;
        file.write_all(text.as_bytes())?;
        file.as_file().set_permissions(permissions)?;
        file.as_file().sync_all()?;
        Ok(file)
    }
}

pub fn run(path: &Path, swings: &[String], seed: u64, write: bool) -> Result<()> {
    let name = path
        .file_name()
        .ok_or_else(|| io::Error::other("expected a reaction JSON file"))?;
    let base = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."))
        .canonicalize()?;
    let input = InputFile::read(base.join(name), OPERATION_PROTOCOL_REQUEST_UTF8_BYTES_V1)?;
    let document: ReactionDocument = serde_json::from_str(&input.text)?;
    let StructureSource::Cdml { cdml_file: initial } = &document.initial else {
        return Err(io::Error::other("layout refinement requires an initial CDML file").into());
    };
    let files = read_sources(&base, &document)?;
    let mut texts: BTreeMap<_, _> = files
        .iter()
        .map(|(name, file)| (name.clone(), file.text.clone()))
        .collect();
    let prepared = prepare_reaction(document.clone(), &ReactionSources::new(&texts))?;
    let layout = Layout::new(&prepared, swings)?;
    let original = layout.original();
    let baseline = score::metrics(&layout, &original);
    let mut diagnostic = "No candidate improved the score while preserving clearance.".to_owned();
    let initial_file = &files[initial];
    let mut preflight = preview_times(&prepared, layout.step);

    for (index, pose) in anneal::candidates(&layout, seed).into_iter().enumerate() {
        let attempt = proposal(
            &document,
            &prepared,
            &layout,
            &original,
            &pose,
            &input.text,
            &initial_file.text,
        )
        .and_then(|proposal| {
            texts.insert(initial.clone(), proposal.cdml.clone());
            let sample_count = admit(
                &prepared,
                &proposal.json,
                &texts,
                &layout,
                &pose,
                &mut preflight,
            )?;
            Ok((proposal, sample_count))
        });
        match attempt {
            Ok((proposal, sample_count)) => {
                show_metrics(&baseline, &score::metrics(&layout, &pose));
                println!("Validated {sample_count} playback samples with Ferrum.");
                if write {
                    write_proposal(&input, &files, initial_file, proposal)?;
                } else {
                    println!("Preview only. Pass --write to apply the validated layout.");
                }
                return Ok(());
            }
            Err(error) => {
                if index == 0 {
                    eprintln!("Skipped the lowest-cost proposal: {error}");
                }
                diagnostic = format!("The last proposal could not be applied: {error}");
            }
        }
    }
    println!("Kept the original layout. {diagnostic}");
    Ok(())
}

fn read_sources(base: &Path, document: &ReactionDocument) -> Result<BTreeMap<String, InputFile>> {
    let mut files = BTreeMap::new();
    let mut remaining_bytes = CDML_LIMIT;
    for structure in document.structures() {
        let StructureSource::Cdml { cdml_file } = structure else {
            return Err(io::Error::other("layout refinement requires CDML target files").into());
        };
        if files.contains_key(cdml_file) {
            continue;
        }
        let relative = Path::new(cdml_file);
        if relative
            .extension()
            .is_none_or(|extension| extension != "cdml")
        {
            return Err(io::Error::other(format!(
                "expected a relative .cdml filename: {cdml_file}"
            ))
            .into());
        }
        let mut path = base.to_path_buf();
        for part in relative.components() {
            let Component::Normal(name) = part else {
                return Err(
                    io::Error::other(format!("invalid relative CDML path: {cdml_file}")).into(),
                );
            };
            path.push(name);
            if fs::symlink_metadata(&path)?.is_symlink() {
                return Err(io::Error::other(format!(
                    "CDML path traverses a symbolic link: {}",
                    path.display()
                ))
                .into());
            }
        }
        let file = InputFile::read(path, remaining_bytes)?;
        remaining_bytes -= file.text.len();
        files.insert(cdml_file.clone(), file);
    }
    Ok(files)
}

struct Proposal {
    json: String,
    cdml: String,
}

fn proposal(
    document: &ReactionDocument,
    prepared: &PreparedReaction,
    layout: &Layout,
    original: &Pose,
    pose: &Pose,
    raw_script: &str,
    raw_cdml: &str,
) -> Result<Proposal> {
    let changes = prepared.endpoints()[0]
        .atoms
        .iter()
        .zip(pose.initial.iter().zip(&original.initial))
        .filter(|(_, (new, old))| new != old)
        .map(|(atom, (&point, _))| {
            let point = authored_point(point, layout.scale);
            (atom.id.as_str().to_owned(), [point.x, point.y])
        })
        .collect::<BTreeMap<_, _>>();
    let cdml = source::update_cdml(raw_cdml, &changes)?;
    let mut refined = document.clone();
    let step = &mut refined.steps[layout.step];
    for (motion, &atom) in step.motions.iter_mut().zip(&layout.anchors) {
        match motion {
            Motion::TranslateGroup { by, control, .. } => {
                *by = authored_point(delta(pose.end[atom], pose.before[atom]), layout.scale);
                *control = Some(authored_point(
                    delta(pose.controls[atom], pose.before[atom]),
                    layout.scale,
                ));
            }
            Motion::MoveAtom { to, control, .. } => {
                *to = authored_point(pose.end[atom], layout.scale);
                *control = Some(authored_point(pose.controls[atom], layout.scale));
            }
            Motion::RotateGroup { .. } => {
                return Err(io::Error::other("expected a translation or single-atom move").into());
            }
        }
    }
    if let Some(names) = &mut step.molecule_names {
        place_names(names, &layout.end_groups, &original.end, &pose.end, layout);
    }
    if !changes.is_empty() {
        place_initial_names(&mut refined, prepared, layout, original, pose);
    }
    Ok(Proposal {
        json: script::update_script(raw_script, document, &refined)?,
        cdml,
    })
}

fn place_initial_names(
    document: &mut ReactionDocument,
    prepared: &PreparedReaction,
    layout: &Layout,
    original: &Pose,
    pose: &Pose,
) {
    place_names(
        &mut document.molecule_names,
        &layout.initial_groups,
        &original.initial,
        &pose.initial,
        layout,
    );
    for (step, state) in document.steps[..layout.step]
        .iter_mut()
        .zip(&prepared.endpoints()[1..])
    {
        if let Some(names) = &mut step.molecule_names
            && state.bonds == prepared.endpoints()[0].bonds
        {
            let positions = atom_positions(state);
            let old = prepared.endpoints()[0]
                .atoms
                .iter()
                .map(|atom| {
                    let point = positions[&atom.id];
                    [point.x / layout.scale, point.y / layout.scale]
                })
                .collect::<Vec<_>>();
            let new = old
                .iter()
                .zip(pose.initial.iter().zip(&original.initial))
                .map(|(point, (&new, &old))| {
                    let difference = delta(new, old);
                    [point[0] + difference[0], point[1] + difference[1]]
                })
                .collect::<Vec<_>>();
            place_names(names, &layout.initial_groups, &old, &new, layout);
        }
    }
}

fn delta(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] - b[0], a[1] - b[1]]
}

fn authored_point(point: [f64; 2], scale: f64) -> Point {
    let [x, y] = point.map(|value| rounded(value * scale, 100_000.0));
    Point { x, y }
}

fn rounded(value: f64, factor: f64) -> f64 {
    (value * factor).round() / factor
}

fn place_names(
    names: &mut [ReactionMoleculeName],
    groups: &[Vec<usize>],
    old: &[[f64; 2]],
    new: &[[f64; 2]],
    layout: &Layout,
) {
    if names.is_empty() {
        return;
    }
    let center = |group: &[usize], pose: &[[f64; 2]]| {
        let (left, right) = group.iter().filter(|&&atom| !layout.hidden[atom]).fold(
            (f64::INFINITY, f64::NEG_INFINITY),
            |(left, right), &atom| {
                let x = pose[atom][0];
                let radius = layout.radii[atom];
                (left.min(x - radius), right.max(x + radius))
            },
        );
        left.midpoint(right) * layout.scale
    };
    let mut centers: Vec<_> = groups
        .iter()
        .filter(|group| group.len() > 1 && group.iter().any(|&atom| !layout.hidden[atom]))
        .map(|group| (center(group, old), center(group, new)))
        .collect();
    if centers.len() != names.len() {
        return;
    }
    centers.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut order: Vec<_> = (0..names.len()).collect();
    order.sort_by(|&a, &b| names[a].x.total_cmp(&names[b].x));
    let mut boxes: Vec<_> = order
        .into_iter()
        .zip(centers)
        .map(|(index, (_, center))| {
            let name = &names[index];
            let half_width = name.text.chars().count() as f64 * name.size * 0.255 + 8.0;
            (index, center, half_width)
        })
        .collect();
    let width = layout.viewport[0] * layout.scale;
    if boxes
        .iter()
        .map(|&(_, _, half_width)| 2.0 * half_width)
        .sum::<f64>()
        > width
    {
        return;
    }
    boxes.sort_by(|a, b| a.1.total_cmp(&b.1));
    let mut left: f64 = 0.0;
    for (_, center, half_width) in &mut boxes {
        *center = center.max(left + *half_width);
        left = *center + *half_width;
    }
    let mut right = width;
    for (index, center, half_width) in boxes.into_iter().rev() {
        let center = center.min(right - half_width);
        names[index].x = rounded(center, 100.0);
        right = center - half_width;
    }
}

fn admit(
    original: &PreparedReaction,
    json: &str,
    texts: &BTreeMap<String, String>,
    layout: &Layout,
    pose: &Pose,
    preflight: &mut [u32],
) -> Result<usize> {
    let proposed = prepare_reaction(serde_json::from_str(json)?, &ReactionSources::new(texts))?;
    for (old, new) in original.endpoints().iter().zip(proposed.endpoints()) {
        check_state(old, new)?;
    }
    for (frame, points) in [
        (&proposed.endpoints()[0], &pose.initial),
        (&proposed.endpoints()[layout.step], &pose.before),
        (&proposed.endpoints()[layout.step + 1], &pose.end),
    ] {
        let positions = atom_positions(frame);
        for (atom, &point) in original.endpoints()[0].atoms.iter().zip(points) {
            let position = positions[&atom.id];
            let [x, y] = point.map(|value| value * layout.scale);
            if (position.x - x).hypot(position.y - y) > POINT_TOLERANCE {
                return Err(io::Error::other(format!(
                    "{} did not reach the proposed pose at {} ms",
                    atom.id.as_str(),
                    frame.at_ms
                ))
                .into());
            }
        }
    }
    let samples = proposed.sample_times_ms();
    for (index, &target) in preflight.iter().enumerate() {
        let time = nearest_sample(&samples, target);
        if let Err(error) =
            sample_reaction(&proposed, time).and_then(|frame| render_reaction_svg(&frame))
        {
            // Check this same problem pose first when backing off the proposal.
            preflight.swap(0, index);
            return Err(io::Error::other(format!("playback at {time} ms: {error}")).into());
        }
    }
    validate_reaction(&proposed)?;
    Ok(samples.len())
}

fn nearest_sample(samples: &[u32], time: u32) -> u32 {
    match samples.binary_search(&time) {
        Ok(index) => samples[index],
        Err(index) if index == samples.len() => samples[index - 1],
        Err(index) if index > 0 && time - samples[index - 1] < samples[index] - time => {
            samples[index - 1]
        }
        Err(index) => samples[index],
    }
}

fn preview_times(reaction: &PreparedReaction, index: usize) -> Vec<u32> {
    let step = &reaction.input().steps[index];
    let start = reaction.endpoints()[index].at_ms;
    let duration = step.duration_ms;
    let commit = step.commit_ms();
    BTreeSet::from([
        0,
        start,
        start + duration / 4,
        start + duration / 2,
        start + duration * 3 / 4,
        start + commit,
        start + commit + (duration - commit) / 5,
        start + duration,
    ])
    .into_iter()
    .collect()
}

fn atom_positions(frame: &ReactionFrame) -> BTreeMap<&AtomId, Point> {
    frame
        .atoms
        .iter()
        .map(|atom| (&atom.id, atom.position))
        .collect()
}

fn check_state(old: &ReactionFrame, new: &ReactionFrame) -> Result<()> {
    if old.bonds != new.bonds || old.stereo != new.stereo || old.atoms.len() != new.atoms.len() {
        return Err(io::Error::other(format!(
            "layout changed bonds, atom count, or stereo at {} ms",
            old.at_ms
        ))
        .into());
    }
    let mut positions = BTreeMap::new();
    for (old, new) in old.atoms.iter().zip(&new.atoms) {
        let mut facts = new.clone();
        facts.position = old.position;
        if *old != facts {
            return Err(io::Error::other(format!(
                "layout changed atom facts for {}",
                old.id.as_str()
            ))
            .into());
        }
        positions.insert(&old.id, (old.position, new.position));
    }
    for bond in &old.bonds {
        let (old_a, new_a) = positions[&bond.bond.a];
        let (old_b, new_b) = positions[&bond.bond.b];
        let old_length = (old_a.x - old_b.x).hypot(old_a.y - old_b.y);
        let new_length = (new_a.x - new_b.x).hypot(new_a.y - new_b.y);
        if (new_length - old_length).abs() > POINT_TOLERANCE {
            return Err(io::Error::other(format!(
                "layout changed the length of {}-{} at {} ms",
                bond.bond.a.as_str(),
                bond.bond.b.as_str(),
                old.at_ms
            ))
            .into());
        }
    }
    Ok(())
}

fn write_proposal(
    input: &InputFile,
    files: &BTreeMap<String, InputFile>,
    initial: &InputFile,
    proposal: Proposal,
) -> Result<()> {
    let publication_guard = fs::File::open(&input.path)?;
    publication_guard.try_lock().map_err(|error| {
        io::Error::other(format!(
            "could not lock {} for publication: {error}",
            input.path.display()
        ))
    })?;
    let json = input.stage(&proposal.json)?;
    let source = (proposal.cdml != initial.text)
        .then(|| -> Result<_> {
            Ok((
                initial.stage(&proposal.cdml)?,
                initial.stage(&initial.text)?,
            ))
        })
        .transpose()?;
    input.check_unchanged()?;
    for file in files.values() {
        file.check_unchanged()?;
    }
    if let Some((cdml, _)) = &source {
        fs::rename(cdml.path(), &initial.path)?;
    }
    if let Err(error) = json.persist(&input.path) {
        if let Some((_, backup)) = source
            && let Err(rollback) = fs::rename(backup.path(), &initial.path)
        {
            let backup_path = backup.keep().ok().map(|(_, path)| path);
            let detail = backup_path.map_or_else(String::new, |path| {
                format!(" Original CDML is saved at {}.", path.display())
            });
            return Err(io::Error::other(format!(
                "could not apply reaction JSON ({error}) or restore original CDML ({rollback}).{detail}"
            )).into());
        }
        return Err(error.into());
    }
    println!("Wrote {}", input.path.display());
    if source.is_some() {
        println!("Wrote {}", initial.path.display());
    }
    Ok(())
}

fn show_metrics(before: &Metrics, after: &Metrics) {
    for (name, old, new) in [
        ("blast", before.blast, after.blast),
        ("center", before.center, after.center),
        ("collision", before.collision, after.collision),
        ("travel", before.travel, after.travel),
        ("footprint", before.footprint, after.footprint),
        ("total", before.total(), after.total()),
    ] {
        println!("{name:12} {old:8.3} -> {new:8.3}");
    }
}
