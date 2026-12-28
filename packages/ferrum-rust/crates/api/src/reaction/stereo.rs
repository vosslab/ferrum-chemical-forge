//! Stereo relative to persistent identities. Only the drawing uses page coordinates.

use std::collections::BTreeMap;

use ferrum_document::{
    DocumentBondPresentationV1, DocumentDoubleBondConfigurationV1 as Configuration,
    DocumentStereoDepictionReportV1, DocumentStereoLigandV1 as Ligand,
    DocumentStereoSemanticReportV1, DocumentTetrahedralParityV1 as Parity,
};
use ferrum_geometry::Point2;
use ferrum_render::{ReactionBondStyle, ReactionSceneBond};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{
    AtomId, BondRef, FrameAtom, FrameBond, ReactionError, ReactionFrame, changes::StepChanges,
    engine::Graph,
};

/// One ligand, including sites that have no independently movable atom.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FrameLigand {
    /// An atom with its own persistent identity, including a tracked hydrogen.
    Atom(AtomId),
    /// A hydrogen written on the center's label.
    ExplicitHydrogen,
    /// The stereochemically active lone pair of a sulfoxide.
    LonePair,
}

/// Configuration relative to the four listed ligands.
#[derive(Clone, Copy, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TetrahedralParity {
    /// Clockwise for the supplied ligand order.
    Clockwise,
    /// Counterclockwise for the supplied ligand order.
    CounterClockwise,
}

/// Orientation of the two named ligands across a double bond.
#[derive(Clone, Copy, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AlkeneConfiguration {
    /// Ligands on opposite sides.
    E,
    /// Ligands on the same side.
    Z,
}

/// Configured chemistry of the active endpoint.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum FrameStereo {
    /// A center drawn with a wedge or hash toward an available ligand.
    Tetrahedral {
        /// Persistent identity of the stereocenter.
        center: AtomId,
        /// Ordered ligands. The first is the preferred wedge or hash carrier.
        ligands: [FrameLigand; 4],
        /// Configuration relative to that order.
        parity: TetrahedralParity,
    },
    /// One configured double bond with a reference ligand on each end.
    DoubleBond {
        /// The directed axis from a to b.
        bond: BondRef,
        /// Ligand attached to a.
        start_ligand: AtomId,
        /// Ligand attached to b.
        end_ligand: AtomId,
        /// Relationship of the two reference ligands.
        configuration: AlkeneConfiguration,
    },
}

/// Convert validated local indices before combining molecules or remapping keys.
pub(super) fn from_source(
    semantics: Option<&DocumentStereoSemanticReportV1>,
    depictions: Option<&DocumentStereoDepictionReportV1>,
    atoms: &[FrameAtom],
    bonds: &[FrameBond],
) -> Result<Vec<FrameStereo>, ReactionError> {
    if let Some(report) = depictions {
        for directed in report.directed_bonds() {
            if !semantics.is_some_and(|s| {
                s.tetrahedral()
                    .iter()
                    .any(|center| center.center() == directed.endpoints().0)
            }) {
                return Err(ReactionError::Invalid(
                    "a reaction wedge needs a configured tetrahedral center".into(),
                ));
            }
        }
    }
    let Some(semantics) = semantics else {
        return Ok(Vec::new());
    };
    let id = |index: usize| {
        atoms
            .get(index)
            .map(|atom| atom.id.clone())
            .ok_or_else(|| ReactionError::Invalid(format!("stereo refers to absent atom {index}")))
    };
    let mut descriptors = Vec::new();
    for item in semantics.tetrahedral() {
        let center = id(item.center())?;
        let [a, b, c, d] = item.ligands().map(|site| match site {
            Ligand::Atom(index) => id(index).map(FrameLigand::Atom),
            Ligand::ExplicitHydrogen => Ok(FrameLigand::ExplicitHydrogen),
            Ligand::LonePair => Ok(FrameLigand::LonePair),
        });
        let mut ligands = [a?, b?, c?, d?];
        if let Some(directed) = depictions.and_then(|report| {
            report
                .directed_bonds()
                .iter()
                .find(|bond| bond.endpoints().0 == item.center())
        }) {
            let tip = Ligand::Atom(directed.endpoints().1);
            let slot = item
                .ligands()
                .iter()
                .position(|site| *site == tip)
                .ok_or_else(|| {
                    ReactionError::Invalid(format!("wedge at {center} has no matching ligand"))
                })?;
            if slot != 0 {
                // Two swaps preserve parity while preferring the authored directed bond.
                ligands.swap(0, slot);
                ligands.swap(2, 3);
            }
        }
        descriptors.push(FrameStereo::Tetrahedral {
            center,
            ligands,
            parity: match item.parity() {
                Parity::Clockwise => TetrahedralParity::Clockwise,
                Parity::CounterClockwise => TetrahedralParity::CounterClockwise,
            },
        });
    }
    for item in semantics.double_bonds() {
        descriptors.push(FrameStereo::DoubleBond {
            bond: bonds
                .get(item.bond_index())
                .ok_or_else(|| {
                    ReactionError::Invalid("stereo refers to an absent double bond".into())
                })?
                .bond
                .clone(),
            start_ligand: id(item.start_ligand())?,
            end_ligand: id(item.end_ligand())?,
            configuration: match item.configuration() {
                Configuration::E => AlkeneConfiguration::E,
                Configuration::Z => AlkeneConfiguration::Z,
            },
        });
    }
    Ok(descriptors)
}

impl FrameStereo {
    fn site(&self) -> (&AtomId, &AtomId) {
        match self {
            Self::Tetrahedral { center, .. } => (center, center),
            Self::DoubleBond { bond, .. } => bond.key(),
        }
    }

    /// Rename the references together, retaining the order that defines parity.
    pub(super) fn remap(&mut self, map: &BTreeMap<AtomId, AtomId>) {
        let replace = |id: &mut AtomId| *id = map[id].clone();
        match self {
            Self::Tetrahedral {
                center, ligands, ..
            } => {
                replace(center);
                for ligand in ligands {
                    if let FrameLigand::Atom(id) = ligand {
                        replace(id);
                    }
                }
            }
            Self::DoubleBond {
                bond,
                start_ligand,
                end_ligand,
                ..
            } => {
                replace(&mut bond.a);
                replace(&mut bond.b);
                replace(start_ligand);
                replace(end_ligand);
            }
        }
    }
}

// An edit cannot assign a new stereocenter. Local changes invalidate the old
// assignment. A mapped structure can supply an explicit replacement.
pub(super) fn discard_changed(frame: &mut ReactionFrame, changes: &StepChanges) {
    let changed = changes.affected_atoms();
    frame.stereo.retain(|item| {
        let (a, b) = item.site();
        !changed.contains(a) && !changed.contains(b)
    });
}

pub(super) fn inherit_unchanged(
    before: &ReactionFrame,
    target: &mut ReactionFrame,
    changes: &StepChanges,
) {
    let changed = changes.affected_atoms();
    for item in &before.stereo {
        let (a, b) = item.site();
        if !changed.contains(a)
            && !changed.contains(b)
            && !target.stereo.iter().any(|other| other.site() == (a, b))
        {
            target.stereo.push(item.clone());
        }
    }
}

/// Evaluate the visible stereochemistry against the actual sampled coordinates.
pub(super) fn project(
    frame: &ReactionFrame,
    bonds: &mut [ReactionSceneBond],
) -> Result<(), ReactionError> {
    if frame.stereo.is_empty() {
        return Ok(());
    }
    let graph = Graph::new(frame)?;
    let position = |id: &AtomId| {
        let p = frame.atoms[graph.atom_index(id)?].position;
        Point2::new(p.x, p.y).map_err(|error| ReactionError::Invalid(error.to_string()))
    };
    'sites: for descriptor in &frame.stereo {
        match descriptor {
            FrameStereo::DoubleBond {
                bond,
                start_ligand,
                end_ligand,
                configuration,
            } => {
                let expected = match configuration {
                    AlkeneConfiguration::E => Configuration::E,
                    AlkeneConfiguration::Z => Configuration::Z,
                };
                let visible = Configuration::on_page(
                    position(&bond.a)?,
                    position(&bond.b)?,
                    position(start_ligand)?,
                    position(end_ligand)?,
                );
                if visible != Some(expected) || graph.existing_bond_order(bond) != Some(2) {
                    return Err(ReactionError::Invalid(format!(
                        "bond {}-{} at {} ms does not show its {expected:?} configuration",
                        bond.a, bond.b, frame.at_ms
                    )));
                }
            }
            FrameStereo::Tetrahedral {
                center,
                ligands,
                parity,
            } => {
                let parity = match parity {
                    TetrahedralParity::Clockwise => Parity::Clockwise,
                    TetrahedralParity::CounterClockwise => Parity::CounterClockwise,
                };
                let mut points = [position(center)?; 4];
                let mut carriers = [None; 4];
                for (slot, ligand) in ligands.iter().enumerate() {
                    if let FrameLigand::Atom(id) = ligand {
                        points[slot] = position(id)?;
                        carriers[slot] = Some(graph.bond_index(&BondRef {
                            a: center.clone(),
                            b: id.clone(),
                        })?);
                    }
                }
                // The near edge and substituent directions already depict
                // these centers. A second tetrahedral wedge would conflict.
                if carriers
                    .iter()
                    .flatten()
                    .any(|&i| frame.bonds[i].haworth.is_some())
                {
                    continue;
                }
                // Changing the number of lanes keeps a ligand connected.
                // Only a split or incomplete attachment interrupts the site.
                if carriers.iter().flatten().any(|&index| {
                    bonds[index].transition.is_some_and(|change| {
                        (change.to_order == 0 && change.progress > 0.0)
                            || (change.from_order == 0 && change.progress < 1.0)
                    })
                }) {
                    continue;
                }
                for (slot, index) in carriers.into_iter().enumerate() {
                    let Some(index) = index else { continue };
                    let bond = &mut bonds[index];
                    if bond.order != 1 || bond.style.is_some() {
                        continue;
                    }
                    let mut face = points;
                    face[slot..].rotate_left(1);
                    let [a, b, c, _] = face;
                    let style = match parity.presentation_on_page(slot, [a, b, c]) {
                        Some(DocumentBondPresentationV1::SolidWedge) => {
                            ReactionBondStyle::SolidWedge
                        }
                        Some(DocumentBondPresentationV1::HashedWedge) => {
                            ReactionBondStyle::HashedWedge
                        }
                        _ => continue,
                    };
                    // Never replace the carrier's changing lanes or move
                    // its wedge to another ligand.
                    if bond
                        .transition
                        .is_some_and(|change| change.progress > 0.0 && change.progress < 1.0)
                    {
                        continue 'sites;
                    }
                    bond.style = Some(style);
                    bond.transition = None;
                    if bond.first != center.as_str() {
                        std::mem::swap(&mut bond.first, &mut bond.second);
                    }
                    continue 'sites;
                }
                return Err(ReactionError::Invalid(format!(
                    "no intact bond can show the configuration at {center} at {} ms",
                    frame.at_ms
                )));
            }
        }
    }
    Ok(())
}
