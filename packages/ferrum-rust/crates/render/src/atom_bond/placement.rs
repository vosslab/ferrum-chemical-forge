//! Joint placement of attached hydrogen groups. A candidate is
//! fully typeset before scoring. No search move can change a glyph or bond.

use ferrum_core::{RecordId, RecordKind};
use std::collections::BTreeMap;

use super::atom::{BuiltAtomBatch, build_atom_batch};
use super::final_ink_collision::{EndpointLabelInkExclusions, LabelInkEnvelope};
use super::{
    AtomBondRenderRequest, AtomRenderTarget, BondInkClearance, BondRenderTarget,
    EndpointClipGeometry, PreparedMolecule, RenderEndpointGeometry, anneal,
    render_point_to_geometry, visible_atom_attachment_corridors,
};
use crate::glyph_metrics::{GlyphBounds, GlyphMetrics, HydrogenLabelSide as Side};
use crate::{
    RenderBatchContentV4, RenderBatchV4, RenderError, RenderIssueKind,
    VerifiedMoleculeLabelGlyphMetrics,
};

const SIDES: [Side; 4] = [Side::Right, Side::Left, Side::Above, Side::Below];
type Costs = [f64; SIDES.len()];
type PairCosts = [Costs; SIDES.len()];
type Selection = BTreeMap<String, Side>;

pub(super) struct AtomChoices<'a> {
    id: &'a str,
    movable: bool,
    labels: Vec<Option<Label<'a>>>,
}

pub(super) struct Label<'a> {
    id: &'a RecordId,
    pub(super) batch: RenderBatchV4,
    endpoint: EndpointLabelInkExclusions,
    envelope: LabelInkEnvelope,
    anchor: crate::RenderPoint,
    runs: Vec<GlyphBounds>,
    label_size: f64,
    cost: f64,
}

impl<'a> AtomChoices<'a> {
    pub(super) fn build(
        atom: &'a AtomRenderTarget,
        request: &AtomBondRenderRequest,
        metrics: &VerifiedMoleculeLabelGlyphMetrics,
    ) -> Result<Result<(Self, RenderEndpointGeometry), RenderIssueKind>, RenderError> {
        let corridors = visible_atom_attachment_corridors(atom, request)?;
        let clearance = request.normal_single_clip_policy.clearance();
        let font = atom.font.as_ref().unwrap_or(&request.font);
        let metrics = metrics.for_face(font.face())?;
        let movable = atom.label.explicit_hydrogens() > 0 && atom.hydrogen_side.is_none();
        let layout = match metrics.layout_atom_label(&atom.label, font) {
            Ok(layout) => layout,
            Err(error) => {
                return Ok(Err(RenderIssueKind::UnrenderableTarget {
                    reason: format!("atom label metrics unavailable: {error}"),
                }));
            }
        };
        let count = if movable { SIDES.len() } else { 1 };
        let mut labels = Vec::with_capacity(count);
        let mut endpoint = None;
        let mut failure = None;
        for &position in &SIDES[..count] {
            let side = if movable {
                Some(position)
            } else {
                atom.hydrogen_side
            };
            let built = match build_atom_batch(
                atom,
                font,
                clearance.gap(),
                &corridors,
                side,
                metrics,
                &layout,
            )? {
                Ok(built) => built,
                Err(issue) => {
                    labels.push(None);
                    failure = Some(issue);
                    continue;
                }
            };
            // The structural outline and mask are side-independent. The
            // attachment contract centers the element on the atom origin.
            if endpoint.is_none() {
                endpoint = Some(RenderEndpointGeometry {
                    kind: RecordKind::Atom,
                    position: render_point_to_geometry(atom.position)?,
                    clipping: EndpointClipGeometry::AtomLabelInk {
                        entity: font.face().is_entity_label(),
                        core_outline_support: built.core_outline_support.clone(),
                        label_mask_ink_bounds: built.mask,
                    },
                });
            }
            let mut cost = 0.0;
            if movable {
                // Prefer the side pointing away from the incident bonds.
                let approach = corridors.iter().map(|c| c.approach(position)).sum::<f64>();
                cost = approach.max(0.0);
                // Grazing corridors can push H away from its core.
                let core = built.attachment.core_element_ink_bounds();
                let first = usize::from(atom.label.isotope_mass_number().is_some());
                let last = first + usize::from(atom.label.explicit_hydrogens() > 1);
                let distance = match position {
                    Side::Right => built.non_core[first].min_x() - core.max_x(),
                    Side::Left => core.min_x() - built.non_core[last].max_x(),
                    Side::Above => core.min_y() - built.non_core[last].max_y(),
                    Side::Below => built.non_core[first].min_y() - core.max_y(),
                };
                let natural_gap = layout.non_core_run_ink_bounds()[first].min_x() - core.max_x();
                // A ring's reading direction is worth one natural inter-letter
                // gap. Collisions still disqualify the candidate altogether.
                if atom.preferred_side.is_some() && atom.preferred_side != side {
                    cost += natural_gap / font.size().get();
                }
                let excess = (distance - natural_gap) / font.size().get();
                // Ignore only arithmetic roundoff from the left translation.
                if excess > 8.0 * f64::EPSILON {
                    cost += excess;
                }
            }
            labels.push(Some(Label::new(
                atom,
                built,
                clearance,
                font.size().get(),
                cost,
            )?));
        }
        let Some(endpoint) = endpoint else {
            return Ok(Err(failure.expect("at least one layout was attempted")));
        };
        let id = atom.context.record_id().source_id().as_str();
        Ok(Ok((
            Self {
                id,
                movable,
                labels,
            },
            endpoint,
        )))
    }

    pub(super) fn diagnostic_label(self) -> Label<'a> {
        self.labels
            .into_iter()
            .flatten()
            .next()
            .expect("admitted atom")
    }

    pub(super) fn select(mut self, selection: &Selection) -> Label<'a> {
        let selected = if self.movable {
            let side = selection[self.id];
            SIDES
                .iter()
                .position(|candidate| *candidate == side)
                .expect("known side")
        } else {
            0
        };
        self.labels[selected]
            .take()
            .expect("solver only selects admitted labels")
    }
}

impl<'a> Label<'a> {
    fn new(
        atom: &'a AtomRenderTarget,
        built: BuiltAtomBatch,
        clearance: BondInkClearance,
        label_size: f64,
        cost: f64,
    ) -> Result<Self, RenderError> {
        let endpoint = EndpointLabelInkExclusions::from_local_bounds(
            &built.non_core,
            atom.position,
            clearance.decoration_gap()?,
        )
        .map_err(RenderError::InvalidRequest)?;
        let envelope =
            LabelInkEnvelope::from_local_bounds(built.bounds, atom.position, clearance.gap())
                .map_err(RenderError::InvalidRequest)?;
        let mut runs = built.non_core;
        runs.push(built.attachment.core_element_ink_bounds());

        Ok(Self {
            id: atom.context.record_id(),
            batch: built.batch,
            endpoint,
            envelope,
            anchor: atom.position,
            runs,
            label_size,
            cost,
        })
    }

    pub(super) fn bond_conflict(
        &self,
        bond: &BondRenderTarget,
        batch: &RenderBatchV4,
    ) -> Result<Option<&'static str>, RenderError> {
        let RenderBatchContentV4::Bond(content) = batch.content() else {
            return Err(RenderError::InvalidRequest(
                "expected closed bond content".to_owned(),
            ));
        };
        let (first, second) = bond.endpoints();
        let (overlap, reason) = if self.id == first || self.id == second {
            (
                self.endpoint.intersects(content),
                "bond final ink intersects endpoint atom-label decoration",
            )
        } else {
            (
                self.envelope.intersects(content),
                "bond final ink intersects a non-endpoint atom label",
            )
        };
        Ok(overlap
            .map_err(RenderError::InvalidRequest)?
            .then_some(reason))
    }

    // Fixed annotations can be close to an atom by design. Only score
    // collisions with the movable runs, leaving the source marks in place.
    fn annotation_cost(&self, obstacles: &[(crate::RenderPoint, GlyphBounds)]) -> f64 {
        let mut cost = 0.0;
        for (anchor, bounds) in obstacles {
            let dx = anchor.x() - self.anchor.x();
            let dy = anchor.y() - self.anchor.y();
            if self.runs[..self.runs.len() - 1].iter().any(|r| {
                r.max_x() > dx + bounds.min_x()
                    && r.min_x() < dx + bounds.max_x()
                    && r.max_y() > dy + bounds.min_y()
                    && r.min_y() < dy + bounds.max_y()
            }) {
                cost += 1.0;
            }
        }
        cost
    }

    fn crowding(&self, other: &Self) -> f64 {
        // Keep whitespace under a superscript usable. Beyond one label size
        // the neighboring labels no longer compete for local space.
        let reach = self.label_size.max(other.label_size);
        let mut closest = reach;
        let x = other.anchor.x() - self.anchor.x();
        let y = other.anchor.y() - self.anchor.y();
        for left in &self.runs {
            for right in &other.runs {
                let dx = (left.min_x() - right.max_x() - x).max(right.min_x() - left.max_x() + x);
                let dy = (left.min_y() - right.max_y() - y).max(right.min_y() - left.max_y() + y);
                if dx < 0.0 && dy < 0.0 {
                    return f64::INFINITY;
                }
                if dx < closest && dy < closest {
                    closest = closest.min(dx.max(0.0).hypot(dy.max(0.0)));
                }
            }
        }
        (1.0 - closest / reach).powi(2)
    }
}

/// Merge frame penalties by stable atom ID. Only coupled labels retain a
/// pair matrix. Neither scene graphs nor glyph paths survive a frame.
#[derive(Default)]
pub(crate) struct HydrogenLayout {
    ids: BTreeMap<String, usize>,
    costs: Vec<Costs>,
    pairs: BTreeMap<(usize, usize), PairCosts>,
    frames: usize,
}

impl HydrogenLayout {
    fn index(&mut self, id: &str) -> usize {
        if let Some(index) = self.ids.get(id) {
            return *index;
        }
        let index = self.costs.len();
        self.costs.push(Costs::default());
        self.ids.insert(id.to_owned(), index);
        index
    }

    pub(crate) fn pin(&mut self, id: &str, side: Side) {
        let index = self.index(id);
        for (cost, candidate) in self.costs[index].iter_mut().zip(SIDES) {
            if candidate != side {
                *cost = f64::INFINITY;
            }
        }
    }

    pub(crate) fn observe(
        &mut self,
        molecule: &PreparedMolecule<'_>,
        canvas: Option<(u32, u32)>,
    ) -> Result<(), RenderError> {
        if !molecule.atoms.iter().any(|a| a.movable) {
            return Ok(());
        }
        self.frames += 1;
        let mut obstacles = Vec::new();
        for group in &molecule.request.compact_group_endpoints {
            obstacles.push((
                crate::RenderPoint::new(0.0, 0.0)?,
                group.label_ink_exclusion().scene_bounds()?,
            ));
        }
        for atom in &molecule.atoms {
            let label = atom.labels.iter().flatten().next().expect("admitted label");
            let RenderBatchContentV4::Atom(content) = label.batch.content() else {
                unreachable!("expected atom batch")
            };
            for op in content.decorations() {
                obstacles.push((label.anchor, annotation_bounds(op, molecule.metrics)?));
            }
        }
        for atom in molecule.atoms.iter().filter(|a| a.movable) {
            let index = self.index(atom.id);
            for (side, candidate) in atom.labels.iter().enumerate() {
                let cost = &mut self.costs[index][side];
                let Some(label) = candidate else {
                    *cost = f64::INFINITY;
                    continue;
                };
                if let Some((w, h)) = canvas
                    && label.runs.iter().any(|r| {
                        label.anchor.x() + r.min_x() < 0.0
                            || label.anchor.y() + r.min_y() < 0.0
                            || label.anchor.x() + r.max_x() > f64::from(w)
                            || label.anchor.y() + r.max_y() > f64::from(h)
                    })
                {
                    *cost = f64::INFINITY;
                    continue;
                }
                *cost += label.cost + label.annotation_cost(&obstacles);
                for (bond, batch) in &molecule.bonds {
                    if label.bond_conflict(bond, batch)?.is_some() {
                        *cost = f64::INFINITY;
                        break;
                    }
                }
            }
            for other in &molecule.atoms {
                // Stable pair orientation even when the keyframe reorders atoms.
                if other.movable && atom.id >= other.id {
                    continue;
                }
                let mut matrix = PairCosts::default();
                for (side, candidate) in atom.labels.iter().enumerate() {
                    let Some(label) = candidate else { continue };
                    for (j, neighbor) in other.labels.iter().enumerate() {
                        if let Some(neighbor) = neighbor {
                            matrix[side][j] = label.crowding(neighbor);
                        }
                    }
                }
                if !other.movable {
                    for (cost, row) in self.costs[index].iter_mut().zip(matrix) {
                        *cost += row[0];
                    }
                } else if matrix != PairCosts::default() {
                    let second = self.index(other.id);
                    let pair = self.pairs.entry((index, second)).or_default();
                    for (value, add) in pair.iter_mut().flatten().zip(matrix.into_iter().flatten())
                    {
                        *value += add;
                    }
                }
            }
        }
        Ok(())
    }

    pub(crate) fn blocked_atom(&self) -> Option<&str> {
        self.ids.iter().find_map(|(id, &i)| {
            self.costs[i]
                .iter()
                .all(|cost| !cost.is_finite())
                .then_some(id.as_str())
        })
    }

    pub(crate) fn solve(&self) -> Option<Selection> {
        // Preserve shared baselines when possible. A horizontal placement
        // can be individually safe but collide with a neighbor's only side.
        self.choose_sides(false).or_else(|| self.choose_sides(true))
    }

    fn choose_sides(&self, allow_mixed: bool) -> Option<Selection> {
        let count = self.frames.max(1) as f64;
        let axes = self
            .costs
            .iter()
            .map(|row| match (row[0].is_finite(), row[1].is_finite()) {
                (false, false) => [2, 3],
                (true, false) | (false, true) if allow_mixed => {
                    let horizontal = usize::from(row[1].is_finite());
                    let vertical = 2 + usize::from(row[3] < row[2]);
                    [horizontal, vertical]
                }
                _ => [0, 1],
            })
            .collect::<Vec<_>>();
        let costs = self
            .costs
            .iter()
            .zip(&axes)
            .map(|(row, axis)| axis.map(|i| row[i] / count))
            .collect::<Vec<_>>();
        let pairs = self
            .pairs
            .iter()
            .filter_map(|(&(a, b), matrix)| {
                let pair = axes[a].map(|i| axes[b].map(|j| matrix[i][j] / count));
                (pair != [[0.0; 2]; 2]).then_some((a, b, pair))
            })
            .collect::<Vec<_>>();
        let picked = anneal::solve(&costs, &pairs)?;
        Some(
            self.ids
                .iter()
                .map(|(id, &i)| (id.clone(), SIDES[axes[i][picked[i]]]))
                .collect(),
        )
    }
}

/// Local ink of fixed annotations, taken from the emitted operations.
fn annotation_bounds(
    op: &crate::AtomDecorationRenderOpV1,
    metrics: &VerifiedMoleculeLabelGlyphMetrics,
) -> Result<GlyphBounds, RenderError> {
    use crate::AtomDecorationRenderOpV1 as Decoration;
    match op {
        Decoration::Text(text) => {
            metrics.run_ink_bounds_at(text.origin(), text.size(), &text.runs()[0])
        }
        Decoration::Ellipse(ellipse) => {
            let (sin, cos) = ellipse.rotation_degrees().to_radians().sin_cos();
            let x = ellipse.radius_x().get();
            let y = ellipse.radius_y().get();
            let pad = ellipse
                .stroke_width()
                .map_or(0.0, |width| width.get() / 2.0);
            let dx = (x * cos).hypot(y * sin) + pad;
            let dy = (x * sin).hypot(y * cos) + pad;
            let center = ellipse.center();
            GlyphBounds::new(
                center.x() - dx,
                center.y() - dy,
                center.x() + dx,
                center.y() + dy,
            )
        }
        Decoration::Line(line) => {
            let pad = line.width().get() / 2.0;
            let (a, b) = (line.start(), line.end());
            GlyphBounds::new(
                a.x().min(b.x()) - pad,
                a.y().min(b.y()) - pad,
                a.x().max(b.x()) + pad,
                a.y().max(b.y()) + pad,
            )
        }
    }
}
