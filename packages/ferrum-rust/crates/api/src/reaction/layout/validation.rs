//! Validate the coordinates that a coordinate-only CDML edit will actually save.

use std::collections::BTreeMap;

use ferrum_geometry::Point2;

use super::{Point, ReactionError, ReactionFrame, input::MoleculeStereo, motion};

const COORDINATE_SCALE: f64 = 100_000.0;

fn saved_coordinate(source: f64, proposed: f64) -> f64 {
    let rounded = (proposed * COORDINATE_SCALE).round() / COORDINATE_SCALE;
    if (rounded - source).abs() <= 2.0 / COORDINATE_SCALE {
        source
    } else {
        rounded
    }
}

pub(super) fn finalize(
    frame: &ReactionFrame,
    points: &mut [Point],
    stereo: &[MoleculeStereo],
) -> Result<(), ReactionError> {
    let mut occupied = BTreeMap::new();
    for (atom, point) in frame.atoms.iter().zip(points.iter_mut()) {
        point.x = saved_coordinate(atom.position.x, point.x);
        point.y = saved_coordinate(atom.position.y, point.y);
        motion::check_canvas_position(*point, &frame.canvas, &atom.id)?;
        // The canvas admits only nonnegative coordinates. Normalize signed zero for the key.
        let key = ((point.x + 0.0).to_bits(), (point.y + 0.0).to_bits());
        if let Some(other) = occupied.insert(key, atom)
            && atom.position != other.position
        {
            return Err(ReactionError::Invalid(format!(
                "standardization would place {} and {} at the same point",
                other.id, atom.id
            )));
        }
    }
    for molecule in stereo {
        let atoms = &frame.atoms[molecule.atoms.clone()];
        let indices: BTreeMap<_, _> = atoms.iter().enumerate().map(|(i, a)| (&a.id, i)).collect();
        let edges: Vec<_> = frame.bonds[molecule.bonds.clone()]
            .iter()
            .map(|b| (indices[&b.bond.a], indices[&b.bond.b]))
            .collect();
        let page_point = |p: Point| Point2::new(p.x, p.y).expect("validated finite canvas point");
        let original: Vec<_> = atoms.iter().map(|a| page_point(a.position)).collect();
        let proposed: Vec<_> = points[molecule.atoms.clone()]
            .iter()
            .copied()
            .map(page_point)
            .collect();
        let id = &molecule.molecule_id;
        let preserved = molecule
            .semantics
            .preserves_depictions_on_page(
                molecule.depictions.as_ref(),
                &edges,
                &original,
                &proposed,
            )
            .map_err(|error| {
                ReactionError::Invalid(format!("standardized stereo geometry in {id}: {error}"))
            })?;
        if !preserved {
            return Err(ReactionError::Invalid(format!(
                "standardization would require changing an authored stereo mark in molecule {id}"
            )));
        }
    }
    Ok(())
}
