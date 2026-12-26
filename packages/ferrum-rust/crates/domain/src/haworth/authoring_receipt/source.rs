//! Source-profile admission and receipt construction for direct Haworth authoring.

use std::collections::BTreeSet;

use ferrum_core::Molecule;

use crate::haworth::{
    DirectGlycosidicHaworthBondStyleV1, DirectGlycosidicHaworthFragmentRequestV1,
    DirectGlycosidicHaworthTopologyV1, HaworthError, HaworthPoint,
    assemble_direct_glycosidic_haworth_fragment_v1, direct_glycosidic_haworth_depiction_spec_v1,
};

use super::{
    DirectGlycosidicHaworthAuthoringAtomElementV1, DirectGlycosidicHaworthAuthoringReceiptV1,
    DirectGlycosidicHaworthSelectedAtomFactV1, DirectGlycosidicHaworthSelectedBondFactV1,
};

pub(super) fn bounds(
    points: impl Iterator<Item = HaworthPoint>,
) -> Result<[HaworthPoint; 2], HaworthError> {
    let mut points = points;
    let first = points.next().ok_or(HaworthError::InvalidSpec(
        "durable Haworth receipt has no coordinates",
    ))?;
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (first.x, first.y, first.x, first.y);
    for point in points {
        min_x = min_x.min(point.x);
        min_y = min_y.min(point.y);
        max_x = max_x.max(point.x);
        max_y = max_y.max(point.y);
    }
    Ok([
        HaworthPoint { x: min_x, y: min_y },
        HaworthPoint { x: max_x, y: max_y },
    ])
}

pub(super) fn direct_glycosidic_haworth_authoring_receipt_v1(
    molecule: &Molecule,
    classification: DirectGlycosidicHaworthTopologyV1,
    local_scale: f64,
) -> Result<DirectGlycosidicHaworthAuthoringReceiptV1, HaworthError> {
    if !local_scale.is_finite() || local_scale <= 0.0 {
        return Err(HaworthError::InvalidSpec(
            "scale must be finite and positive",
        ));
    }
    let reconstructed = DirectGlycosidicHaworthTopologyV1::classify(
        molecule,
        [
            classification.rings()[0].topology().clone(),
            classification.rings()[1].topology().clone(),
        ],
        classification.bridge().atom().clone(),
        classification.bridge().bonds().clone(),
    )
    .map_err(|_| HaworthError::StaleTopology("classification does not match molecule snapshot"))?;
    if reconstructed != classification {
        return Err(HaworthError::StaleTopology(
            "classification does not match molecule snapshot",
        ));
    }
    validate_closed_source_profile(molecule, &classification)?;

    let fragment = assemble_direct_glycosidic_haworth_fragment_v1(
        &DirectGlycosidicHaworthFragmentRequestV1 {
            topology: classification.clone(),
            scale: local_scale,
        },
    )?;
    let spec = direct_glycosidic_haworth_depiction_spec_v1(&fragment)?;
    let mut atoms_in_canonical_order = Vec::new();
    for ring in classification.rings() {
        for vertex in ring.topology().vertices() {
            let source = molecule
                .atoms()
                .iter()
                .find(|atom| atom.identity() == &vertex.atom)
                .ok_or(HaworthError::StaleTopology("selected atom is absent"))?;
            let element = exact_authoring_element(source.element())?;
            let local = *spec
                .coordinates()
                .get(&vertex.atom)
                .ok_or(HaworthError::InvalidSpec(
                    "depiction spec is missing selected atom coordinate",
                ))?;
            atoms_in_canonical_order.push(DirectGlycosidicHaworthSelectedAtomFactV1 {
                source_atom_identity: vertex.atom.clone(),
                element,
                local,
            });
        }
    }
    let bridge = classification.bridge().atom();
    let source = molecule
        .atoms()
        .iter()
        .find(|atom| atom.identity() == bridge)
        .ok_or(HaworthError::StaleTopology("bridge atom is absent"))?;
    atoms_in_canonical_order.push(DirectGlycosidicHaworthSelectedAtomFactV1 {
        source_atom_identity: bridge.clone(),
        element: exact_authoring_element(source.element())?,
        local: *spec
            .coordinates()
            .get(bridge)
            .ok_or(HaworthError::InvalidSpec(
                "depiction spec is missing bridge coordinate",
            ))?,
    });

    let mut bonds_in_canonical_order = Vec::new();
    for ring in spec.rings() {
        for bond in ring.bonds_in_canonical_cycle_order() {
            let fact = spec
                .ring_bonds()
                .get(bond)
                .ok_or(HaworthError::InvalidSpec(
                    "depiction spec is missing selected ring bond",
                ))?;
            bonds_in_canonical_order.push(DirectGlycosidicHaworthSelectedBondFactV1 {
                source_bond_identity: bond.clone(),
                endpoints: fact.endpoints().clone(),
                token: fact.style(),
                haworth_position: Some(fact.haworth_position()),
            });
        }
    }
    for bond in classification.bridge().bonds() {
        let fact = spec
            .bridge_bonds()
            .get(bond)
            .ok_or(HaworthError::InvalidSpec(
                "depiction spec is missing selected bridge bond",
            ))?;
        bonds_in_canonical_order.push(DirectGlycosidicHaworthSelectedBondFactV1 {
            source_bond_identity: bond.clone(),
            endpoints: fact.endpoints().clone(),
            token: DirectGlycosidicHaworthBondStyleV1::N1,
            haworth_position: None,
        });
    }
    Ok(DirectGlycosidicHaworthAuthoringReceiptV1 {
        atoms_in_canonical_order,
        bonds_in_canonical_order,
        bounds: spec.bounds(),
        local_scale,
        source_spec: spec,
    })
}

fn validate_closed_source_profile(
    molecule: &Molecule,
    classification: &DirectGlycosidicHaworthTopologyV1,
) -> Result<(), HaworthError> {
    if molecule.name().is_some()
        || !molecule.groups().is_empty()
        || !molecule.texts().is_empty()
        || !molecule.queries().is_empty()
    {
        return Err(HaworthError::UnsupportedTopology(
            "closed authoring source cannot contain molecule metadata or non-atom vertices",
        ));
    }
    let selected_atoms: BTreeSet<_> = classification
        .rings()
        .iter()
        .flat_map(|ring| {
            ring.topology()
                .vertices()
                .iter()
                .map(|vertex| vertex.atom.clone())
        })
        .chain(std::iter::once(classification.bridge().atom().clone()))
        .collect();
    let selected_bonds: BTreeSet<_> = classification
        .rings()
        .iter()
        .flat_map(|ring| ring.topology().bond_ids().iter().cloned())
        .chain(classification.bridge().bonds().iter().cloned())
        .collect();
    if molecule.atoms().len() != selected_atoms.len()
        || molecule.bonds().len() != selected_bonds.len()
        || molecule
            .atoms()
            .iter()
            .map(|atom| atom.identity())
            .collect::<BTreeSet<_>>()
            != selected_atoms.iter().collect()
        || molecule
            .bonds()
            .iter()
            .map(|bond| bond.identity())
            .collect::<BTreeSet<_>>()
            != selected_bonds.iter().collect()
    {
        return Err(HaworthError::UnsupportedTopology(
            "closed authoring source must contain exactly selected atoms and bonds",
        ));
    }
    if molecule.atoms().iter().any(|atom| {
        atom.formal_charge().is_some()
            || atom.isotope().is_some()
            || atom.explicit_hydrogens().is_some()
            || atom.valence().is_some()
            || atom.multiplicity().is_some()
            || atom.free_sites().is_some()
            || !matches!(atom.element(), Some("C" | "O"))
    }) {
        return Err(HaworthError::UnsupportedTopology(
            "closed authoring source cannot contain optional atom chemistry",
        ));
    }
    if molecule
        .bonds()
        .iter()
        .any(|bond| bond.source_type().is_some() || bond.style().is_some())
    {
        return Err(HaworthError::UnsupportedTopology(
            "closed authoring source cannot contain bond type or style facts",
        ));
    }
    Ok(())
}

fn exact_authoring_element(
    element: Option<&str>,
) -> Result<DirectGlycosidicHaworthAuthoringAtomElementV1, HaworthError> {
    match element {
        Some("C") => Ok(DirectGlycosidicHaworthAuthoringAtomElementV1::Carbon),
        Some("O") => Ok(DirectGlycosidicHaworthAuthoringAtomElementV1::Oxygen),
        _ => Err(HaworthError::UnsupportedTopology(
            "closed authoring source atoms must be exact C or O",
        )),
    }
}
