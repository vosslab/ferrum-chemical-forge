//! Electron-pair accounting and pose-relative arrow geometry.

use std::collections::{BTreeMap, BTreeSet};

use super::engine::{self, Graph};
use super::types::BondKey;
use super::{
    ArrowSource, ArrowTarget, AtomId, BondRef, ElectronArrow, Point, ReactionError, ReactionFrame,
    ReactionStep,
};

// Distinguish a meaningful direction from numerical noise in page coordinates.
const MINIMUM_DIRECTION_LENGTH: f64 = 1e-6;

#[derive(Clone, Copy, Debug)]
pub(super) struct ResolvedArrowGeometry {
    pub(super) start: Point,
    pub(super) control: Point,
    pub(super) end: Point,
    /// Unit direction of the quadratic at its untrimmed destination.
    pub(super) terminal_tangent: Point,
}

/// Resolve the visible arrows in authored order against the sampled pose.
pub(super) fn resolve_frame_arrows(
    frame: &ReactionFrame,
) -> Result<Vec<ResolvedArrowGeometry>, ReactionError> {
    if frame.arrows.is_empty() {
        return Ok(Vec::new());
    }
    let graph = Graph::new(frame)?;
    frame
        .arrows
        .iter()
        .enumerate()
        .map(|(index, arrow)| {
            resolve_geometry(&graph, arrow).map_err(|error| at_arrow(index, error))
        })
        .collect()
}

/// Check selectors and donor capacity for every arrow, then account for editing steps.
pub(super) fn validate_arrows(
    before: &ReactionFrame,
    product: Option<&ReactionFrame>,
    arrows: &[ElectronArrow],
) -> Result<(), ReactionError> {
    if arrows.is_empty() {
        return Ok(());
    }
    let graph = Graph::new(before)?;
    let mut changes = ElectronChanges::default();
    for (index, arrow) in arrows.iter().enumerate() {
        resolve_geometry(&graph, arrow).map_err(|error| at_arrow(index, error))?;
        changes
            .transfer(&graph, arrow)
            .map_err(|error| at_arrow(index, error))?;
    }
    changes.check_donor_capacity(&graph)?;
    if let Some(product) = product {
        changes.check_transition(&graph, product)?;
    }
    Ok(())
}

/// Remove each explicitly spent pair from the admitted next frame.
pub(super) fn consume_spent_marks(after: &mut ReactionFrame, step: &ReactionStep) {
    if step.edits.is_empty() {
        return;
    }
    let spent_marks: BTreeSet<_> = step
        .arrows
        .iter()
        .filter_map(|arrow| match &arrow.from {
            ArrowSource::Atom {
                atom,
                mark: Some(mark),
            } => Some((atom, mark)),
            ArrowSource::Atom { mark: None, .. } | ArrowSource::Bond { .. } => None,
        })
        .collect();
    if spent_marks.is_empty() {
        return;
    }
    for atom in &mut after.atoms {
        atom.marks
            .retain(|mark| !spent_marks.contains(&(&atom.id, &mark.id)));
    }
}

fn at_arrow(index: usize, error: ReactionError) -> ReactionError {
    match error {
        ReactionError::Invalid(message) => {
            ReactionError::Invalid(format!("electron arrow {}: {message}", index + 1))
        }
        other => other,
    }
}

fn resolve_geometry(
    graph: &Graph<'_>,
    arrow: &ElectronArrow,
) -> Result<ResolvedArrowGeometry, ReactionError> {
    let start = match &arrow.from {
        ArrowSource::Atom { atom, mark } => {
            let atom = &graph.frame.atoms[graph.atom_index(atom)?];
            match mark {
                None => atom.position,
                Some(mark) => {
                    let mark =
                        atom.marks
                            .iter()
                            .find(|item| item.id == *mark)
                            .ok_or_else(|| {
                                ReactionError::Invalid(format!(
                                    "unknown electron-pair mark {mark:?} on {}",
                                    atom.id,
                                ))
                            })?;
                    Point {
                        x: atom.position.x + mark.offset.x,
                        y: atom.position.y + mark.offset.y,
                    }
                }
            }
        }
        ArrowSource::Bond { bond } => bond_midpoint(graph, bond, false)?,
    };
    let end = match &arrow.to {
        ArrowTarget::Atom { atom } => graph.frame.atoms[graph.atom_index(atom)?].position,
        ArrowTarget::Bond { bond } => bond_midpoint(graph, bond, false)?,
        ArrowTarget::FormingBond { bond } => bond_midpoint(graph, bond, true)?,
    };
    resolved_curve(start, arrow.control, end)
}

fn bond_midpoint(graph: &Graph<'_>, bond: &BondRef, forming: bool) -> Result<Point, ReactionError> {
    let BondRef { a, b } = bond;
    if a == b {
        return Err(ReactionError::Invalid(format!(
            "bond endpoint repeats atom {a}"
        )));
    }
    let a_position = graph.frame.atoms[graph.atom_index(a)?].position;
    let b_position = graph.frame.atoms[graph.atom_index(b)?].position;
    match (forming, graph.existing_bond_order(bond).is_some()) {
        (true, true) => {
            return Err(ReactionError::Invalid(format!(
                "forming bond {a}--{b} already exists at step start"
            )));
        }
        (false, false) => {
            return Err(ReactionError::Invalid(format!(
                "bond {a}--{b} does not exist at step start"
            )));
        }
        _ => {}
    }
    Ok(Point {
        x: a_position.x.midpoint(b_position.x),
        y: a_position.y.midpoint(b_position.y),
    })
}

fn resolved_curve(
    start: Point,
    control: Point,
    end: Point,
) -> Result<ResolvedArrowGeometry, ReactionError> {
    let chord_x = end.x - start.x;
    let chord_y = end.y - start.y;
    let chord_length = chord_x.hypot(chord_y);
    if !chord_length.is_finite() || chord_length < MINIMUM_DIRECTION_LENGTH {
        return Err(ReactionError::Invalid(
            "electron arrow endpoints need a finite, nonzero span".into(),
        ));
    }
    let tangent_x = end.x - control.x;
    let tangent_y = end.y - control.y;
    let tangent_length = tangent_x.hypot(tangent_y);
    if !tangent_length.is_finite() || tangent_length < MINIMUM_DIRECTION_LENGTH {
        return Err(ReactionError::Invalid(
            "control and destination need a finite, nonzero separation".into(),
        ));
    }
    let geometry = ResolvedArrowGeometry {
        start,
        control,
        end,
        terminal_tangent: Point {
            x: tangent_x / tangent_length,
            y: tangent_y / tangent_length,
        },
    };
    let direction = geometry.terminal_tangent;
    let control_distance =
        (direction.x * (chord_y / chord_length) - direction.y * (chord_x / chord_length)).abs()
            * tangent_length;
    if !control_distance.is_finite() || control_distance < MINIMUM_DIRECTION_LENGTH {
        return Err(ReactionError::Invalid(
            "control point must be off the endpoint line".into(),
        ));
    }
    Ok(geometry)
}

fn bond_orders(frame: &ReactionFrame) -> BTreeMap<BondKey<'_>, u8> {
    frame
        .bonds
        .iter()
        .map(|bond| (bond.bond.key(), bond.order))
        .collect()
}

#[derive(Default)]
struct ElectronChanges<'a> {
    bond_delta: BTreeMap<BondKey<'a>, i32>,
    charge_delta: BTreeMap<&'a AtomId, i32>,
    bond_donations: BTreeMap<BondKey<'a>, u32>,
    atom_donations: BTreeMap<&'a AtomId, u32>,
    used_marks: BTreeSet<(&'a AtomId, &'a str)>,
}

impl<'a> ElectronChanges<'a> {
    fn transfer(
        &mut self,
        graph: &Graph<'_>,
        arrow: &'a ElectronArrow,
    ) -> Result<(), ReactionError> {
        match &arrow.from {
            ArrowSource::Atom { atom, mark } => {
                if let Some(mark) = mark
                    && !self.used_marks.insert((atom, mark))
                {
                    return Err(ReactionError::Invalid(format!(
                        "electron-pair mark {mark:?} on {atom} supplies more than one arrow"
                    )));
                }
                *self.atom_donations.entry(atom).or_default() += 1;
                *self.charge_delta.entry(atom).or_default() += 2;
            }
            ArrowSource::Bond { bond } => {
                let key = bond.key();
                let donations = self.bond_donations.entry(key).or_default();
                *donations += 1;
                let order = graph.existing_bond_order(bond).unwrap_or(0);
                if *donations > u32::from(order) {
                    let (a, b) = key;
                    return Err(ReactionError::Invalid(format!(
                        "bond {a}--{b} supplies more electron pairs than its starting order"
                    )));
                }
                self.adjust_bond(key, -1);
            }
        }
        match &arrow.to {
            ArrowTarget::Atom { atom } => {
                *self.charge_delta.entry(atom).or_default() -= 2;
            }
            ArrowTarget::Bond { bond } | ArrowTarget::FormingBond { bond } => {
                self.adjust_bond(bond.key(), 1);
            }
        }
        Ok(())
    }

    fn adjust_bond(&mut self, (a, b): BondKey<'a>, change: i32) {
        // Each atom is assigned one electron from a shared pair.
        *self.bond_delta.entry((a, b)).or_default() += change;
        *self.charge_delta.entry(a).or_default() -= change;
        *self.charge_delta.entry(b).or_default() -= change;
    }

    fn check_donor_capacity(&self, graph: &Graph<'_>) -> Result<(), ReactionError> {
        for (donor, pairs) in &self.atom_donations {
            let index = graph.atom_index(donor)?;
            let atom = &graph.frame.atoms[index];
            let bond_order = graph.bond_orders[index];
            let electrons = engine::nonbonding_electrons(atom, bond_order)?.ok_or_else(|| {
                ReactionError::Invalid(format!(
                    "atom {donor} is outside the supported electron-pair donor model"
                ))
            })?;
            if electrons < 2 * i64::from(*pairs) {
                return Err(ReactionError::Invalid(format!(
                    "atom {donor} supplies more electron pairs than it has at step start"
                )));
            }
        }
        Ok(())
    }

    fn check_transition(
        &self,
        before: &Graph<'_>,
        after: &ReactionFrame,
    ) -> Result<(), ReactionError> {
        let before_bond_orders = bond_orders(before.frame);
        let after_bond_orders = bond_orders(after);
        let compared_bonds: BTreeSet<_> = before_bond_orders
            .keys()
            .chain(after_bond_orders.keys())
            .chain(self.bond_delta.keys())
            .collect();
        for &(a, b) in compared_bonds {
            let key = (a, b);
            let initial = i32::from(before_bond_orders.get(&key).copied().unwrap_or(0));
            let final_order = i32::from(after_bond_orders.get(&key).copied().unwrap_or(0));
            let claimed_delta = self.bond_delta.get(&key).copied().unwrap_or(0);
            if final_order - initial != claimed_delta {
                return Err(ReactionError::Invalid(format!(
                    "electron arrows predict bond order {} for {a}--{b}, edits give {final_order}",
                    initial + claimed_delta
                )));
            }
        }
        for atom in &after.atoms {
            let initial = i64::from(before.frame.atoms[before.atom_index(&atom.id)?].charge);
            let claimed_delta = i64::from(self.charge_delta.get(&atom.id).copied().unwrap_or(0));
            if i64::from(atom.charge) - initial != claimed_delta {
                return Err(ReactionError::Invalid(format!(
                    "electron arrows predict charge {} for {}, edits give {}",
                    initial + claimed_delta,
                    atom.id,
                    atom.charge
                )));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Edit, FrameAtom, FrameBond, FrameBounds, FrameMark, ReactionCanvas};
    use super::*;

    fn point(x: f64, y: f64) -> Point {
        Point { x, y }
    }

    fn atom(id: &str, element: &str, hydrogen_count: u32, position: Point) -> FrameAtom {
        FrameAtom {
            id: AtomId(id.into()),
            element: element.into(),
            explicit_hydrogens: Some(hydrogen_count),
            charge: 0,
            isotope: None,
            position,
            marks: Vec::new(),
            hydrogen_side: None,
            entity_attachment: None,
        }
    }

    fn hydration_addition() -> (ReactionFrame, ReactionFrame, ReactionStep) {
        let carbon = atom("carbonyl/c", "C", 2, point(120.0, 100.0));
        let oxygen = atom("carbonyl/o", "O", 0, point(160.0, 100.0));
        let mut water = atom("water/o", "O", 2, point(100.0, 150.0));
        water.marks.push(FrameMark {
            id: "electronpair:0".into(),
            offset: point(6.0, -8.0),
            size: 4.0,
            stroke_width: 1.0,
            dotted: false,
        });
        let carbonyl_bond = BondRef {
            a: carbon.id.clone(),
            b: oxygen.id.clone(),
        };
        let new_bond = BondRef {
            a: water.id.clone(),
            b: carbon.id.clone(),
        };
        let step = ReactionStep {
            duration_ms: 300,
            edits: vec![
                Edit::SetBondOrder {
                    bond: carbonyl_bond.clone(),
                    order: 1,
                },
                Edit::FormBond {
                    bond: new_bond.clone(),
                    order: 1,
                },
                Edit::SetCharge {
                    atom: oxygen.id.clone(),
                    charge: -1,
                },
                Edit::SetCharge {
                    atom: water.id.clone(),
                    charge: 1,
                },
            ],
            motions: Vec::new(),
            highlights: Vec::new(),
            arrows: vec![
                ElectronArrow {
                    from: ArrowSource::Atom {
                        atom: water.id.clone(),
                        mark: Some("electronpair:0".into()),
                    },
                    to: ArrowTarget::FormingBond {
                        bond: new_bond.clone(),
                    },
                    control: point(100.0, 113.0),
                },
                ElectronArrow {
                    from: ArrowSource::Bond {
                        bond: BondRef {
                            a: oxygen.id.clone(),
                            b: carbon.id.clone(),
                        },
                    },
                    to: ArrowTarget::Atom {
                        atom: oxygen.id.clone(),
                    },
                    control: point(150.0, 86.0),
                },
            ],
            ..ReactionStep::default()
        };
        let before = ReactionFrame {
            at_ms: 0,
            label_size: ferrum_geometry::drawing_standard::LABEL_SIZE_PT,
            canvas: ReactionCanvas::default(),
            atoms: vec![carbon, oxygen, water],
            bonds: vec![FrameBond {
                haworth: None,
                bond: carbonyl_bond,
                order: 2,
            }],
            stereo: Vec::new(),
            transitions: Vec::new(),
            entities: Vec::new(),
            molecule_names: Vec::new(),
            accents: Vec::new(),
            highlights: Vec::new(),
            arrows: Vec::new(),
            bounds: FrameBounds {
                min: point(100.0, 100.0),
                max: point(160.0, 150.0),
            },
        };
        let mut after = before.clone();
        after.at_ms = step.duration_ms;
        after.atoms[1].charge = -1;
        after.atoms[2].charge = 1;
        after.bonds[0].order = 1;
        after.bonds.push(FrameBond {
            haworth: None,
            bond: new_bond,
            order: 1,
        });
        (before, after, step)
    }

    #[test]
    fn carbonyl_addition_checks_both_bond_and_charge_changes() {
        let (before, mut after, step) = hydration_addition();
        validate_arrows(&before, Some(&after), &step.arrows).unwrap();

        after.atoms[2].charge = 0;
        let error = validate_arrows(&before, Some(&after), &step.arrows).unwrap_err();
        assert!(error.to_string().contains("predict charge 1 for water/o"));

        after.atoms[2].charge = 1;
        after.bonds[0].order = 2;
        let error = validate_arrows(&before, Some(&after), &step.arrows).unwrap_err();
        assert!(
            error
                .to_string()
                .contains("predict bond order 1 for carbonyl/c--carbonyl/o")
        );
    }

    #[test]
    fn attached_arrow_resolves_mark_and_bond_midpoints_in_each_pose() {
        let (mut frame, _, step) = hydration_addition();
        frame.arrows = step.arrows;
        let geometry = resolve_frame_arrows(&frame).unwrap();
        assert_eq!(geometry[0].start, point(106.0, 142.0));
        assert_eq!(geometry[0].control, point(100.0, 113.0));
        assert_eq!(geometry[0].end, point(110.0, 125.0));
        assert_eq!(geometry[1].start, point(140.0, 100.0));
        assert_eq!(geometry[1].end, point(160.0, 100.0));
        let tangent = geometry[1].terminal_tangent;
        assert!((tangent.x.hypot(tangent.y) - 1.0).abs() < 1e-10);
        assert!((tangent.y / tangent.x - 1.4).abs() < 1e-10);
        assert!(tangent.x > 0.0);

        frame.atoms[2].position = point(112.0, 160.0);
        frame.atoms[2].marks[0].offset = point(8.0, 6.0);
        let moved = resolve_frame_arrows(&frame).unwrap();
        assert_eq!(moved[0].start, point(120.0, 166.0));
        assert_eq!(moved[0].end, point(116.0, 130.0));
        assert_eq!(moved[0].control, geometry[0].control);
    }

    #[test]
    fn only_admitted_electron_transfer_consumes_a_named_mark() {
        let (before, mut after, mut step) = hydration_addition();
        let original_mark = before.atoms[2].marks[0].clone();
        after.atoms[2].marks.push(FrameMark {
            id: "electronpair:1".into(),
            ..original_mark
        });
        validate_arrows(&before, Some(&after), &step.arrows).unwrap();
        consume_spent_marks(&mut after, &step);
        assert_eq!(after.atoms[2].marks.len(), 1);
        assert_eq!(after.atoms[2].marks[0].id, "electronpair:1");
        assert_eq!(before.atoms[2].marks[0].id, "electronpair:0");

        let mut annotation = before.clone();
        step.edits.clear();
        validate_arrows(&before, None, &step.arrows).unwrap();
        consume_spent_marks(&mut annotation, &step);
        assert_eq!(annotation, before);
    }

    #[test]
    fn transient_arrows_enforce_donor_capacity_and_preserve_marks() {
        let (before, _, mut step) = hydration_addition();
        step.edits.clear();
        validate_arrows(&before, None, &step.arrows).unwrap();

        let mut annotation = before.clone();
        consume_spent_marks(&mut annotation, &step);
        assert_eq!(annotation, before);

        step.arrows = vec![ElectronArrow {
            from: ArrowSource::Atom {
                atom: before.atoms[0].id.clone(),
                mark: None,
            },
            to: ArrowTarget::Atom {
                atom: before.atoms[1].id.clone(),
            },
            control: point(140.0, 80.0),
        }];
        let error = validate_arrows(&before, None, &step.arrows).unwrap_err();
        assert!(
            error
                .to_string()
                .contains("atom carbonyl/c supplies more electron pairs")
        );

        let (_, _, mut step) = hydration_addition();
        step.edits.clear();
        step.arrows = vec![step.arrows[0].clone(), step.arrows[0].clone()];
        let error = validate_arrows(&before, None, &step.arrows).unwrap_err();
        assert!(error.to_string().contains("supplies more than one arrow"));
    }

    #[test]
    fn invalid_arrow_selectors_and_curves_get_arrow_context() {
        let (before, after, mut step) = hydration_addition();
        let ArrowSource::Atom { mark, .. } = &mut step.arrows[0].from else {
            panic!("fixture must start at a mark");
        };
        *mark = Some("missing".into());
        let error = validate_arrows(&before, Some(&after), &step.arrows).unwrap_err();
        assert!(
            error
                .to_string()
                .contains("arrow 1: unknown electron-pair mark")
        );

        let (_, _, mut step) = hydration_addition();
        step.arrows[0].to = ArrowTarget::FormingBond {
            bond: before.bonds[0].bond.clone(),
        };
        let error = validate_arrows(&before, Some(&after), &step.arrows).unwrap_err();
        assert!(error.to_string().contains("already exists at step start"));

        let (_, _, mut step) = hydration_addition();
        step.arrows[1].control = point(150.0, 100.0);
        let error = validate_arrows(&before, Some(&after), &step.arrows).unwrap_err();
        assert!(
            error
                .to_string()
                .contains("arrow 2: control point must be off the endpoint line")
        );
    }

    #[test]
    fn duplicate_mark_cannot_supply_two_pairs_and_net_edits_can_omit_arrows() {
        let (before, after, mut step) = hydration_addition();
        step.arrows.push(step.arrows[0].clone());
        let error = validate_arrows(&before, Some(&after), &step.arrows).unwrap_err();
        assert!(error.to_string().contains("supplies more than one arrow"));

        step.arrows.clear();
        validate_arrows(&before, Some(&after), &step.arrows).unwrap();
    }

    #[test]
    fn arrows_cannot_spend_pairs_the_starting_graph_does_not_supply() {
        let (before, after, mut step) = hydration_addition();
        let carbon = before.atoms[0].id.clone();
        let oxygen = before.atoms[1].id.clone();
        step.arrows.push(ElectronArrow {
            from: ArrowSource::Atom {
                atom: carbon,
                mark: None,
            },
            to: ArrowTarget::Atom { atom: oxygen },
            control: point(135.0, 80.0),
        });
        let error = validate_arrows(&before, Some(&after), &step.arrows).unwrap_err();
        assert!(
            error
                .to_string()
                .contains("atom carbonyl/c supplies more electron pairs")
        );

        let (_, _, mut step) = hydration_addition();
        step.arrows
            .extend([step.arrows[1].clone(), step.arrows[1].clone()]);
        let error = validate_arrows(&before, Some(&after), &step.arrows).unwrap_err();
        assert!(
            error
                .to_string()
                .contains("supplies more electron pairs than its starting order")
        );
    }
}
