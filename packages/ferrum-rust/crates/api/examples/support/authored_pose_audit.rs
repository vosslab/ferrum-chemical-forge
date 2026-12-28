//! Check initial and explicit target CDML poses used by the reaction galleries.

use std::{collections::BTreeMap, path::Path};

use ferrum_api::reaction::{AtomId, PreparedReaction, ReactionFrame, StructureSource};
use ferrum_geometry::drawing_standard::bond_to_label_ratio_range;
use serde::Serialize;

#[derive(Default, Serialize)]
pub(super) struct AuthoredBondRatios {
    heavy: Option<RatioSpread>,
    to_hydrogen: Option<RatioSpread>,
    haworth_ring_edges: usize,
}

#[derive(Serialize)]
struct RatioSpread {
    count: usize,
    min: f64,
    max: f64,
}

impl RatioSpread {
    fn record(spread: &mut Option<Self>, ratio: f64) {
        let spread = spread.get_or_insert(Self {
            count: 0,
            min: ratio,
            max: ratio,
        });
        spread.count += 1;
        spread.min = spread.min.min(ratio);
        spread.max = spread.max.max(ratio);
    }
}

pub(super) fn audit_authored_poses(
    name: &str,
    input: &Path,
    prepared: &PreparedReaction,
) -> (AuthoredBondRatios, usize) {
    let document = prepared.input();
    let steps = document.steps.iter().zip(&prepared.endpoints()[1..]);
    let targets =
        steps.filter_map(|(step, frame)| Some((step.to.as_ref()?, frame, Some(&step.atom_map))));
    let initial = (&document.initial, &prepared.endpoints()[0], None);
    let mut ratios = AuthoredBondRatios::default();
    let mut outliers = 0;
    for (source, frame, atom_map) in std::iter::once(initial).chain(targets) {
        if let StructureSource::Cdml { cdml_file } = source {
            outliers += audit_frame(name, &input.join(cdml_file), frame, atom_map, &mut ratios);
        }
    }
    (ratios, outliers)
}

fn audit_frame(
    name: &str,
    source: &Path,
    frame: &ReactionFrame,
    atom_map: Option<&BTreeMap<AtomId, AtomId>>,
    ratios: &mut AuthoredBondRatios,
) -> usize {
    // Center subtraction, distance and division may move a boundary value by roundoff.
    const ROUNDING_TOLERANCE: f64 = 1e-9;
    let source_atom = |id| atom_map.and_then(|map| map.get(id)).unwrap_or(id);
    let mut outliers = 0;
    ratios.haworth_ring_edges += frame
        .bonds
        .iter()
        .filter(|bond| bond.haworth.is_some())
        .count();
    for (bond, length, to_hydrogen) in frame.measured_bonds() {
        let ratio = length / frame.label_size;
        let (min, max) = bond_to_label_ratio_range(to_hydrogen);
        if !(min - ROUNDING_TOLERANCE..=max + ROUNDING_TOLERANCE).contains(&ratio) {
            eprintln!(
                "{name}: {} atoms {} to {}: bond-to-label ratio {ratio:.6}, expected {min:.3} to {max:.3}",
                source.display(),
                source_atom(&bond.a),
                source_atom(&bond.b),
            );
            outliers += 1;
        }
        let spread = if to_hydrogen {
            &mut ratios.to_hydrogen
        } else {
            &mut ratios.heavy
        };
        RatioSpread::record(spread, ratio);
    }
    outliers
}
