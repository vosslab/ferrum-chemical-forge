//! Validation and label-direction facts for graph-preserving `CH2OH` display.

use ferrum_core::{BondOrder, BondStyle};
use ferrum_document_projection::{
    AtomProjectionV1, BondEndpointKindV1, BondProjectionV1, DocumentObjectIdV1,
    MoleculeProjectionV1,
};

use crate::glyph_metrics::HydrogenLabelSide;

const SAME_BASELINE_TOLERANCE: f64 = 0.001;

/// One accepted graph bond represented by adjacent atom labels.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct CondensedHydroxymethylV1 {
    carbon: DocumentObjectIdV1,
    oxygen: DocumentObjectIdV1,
    side: HydrogenLabelSide,
}

impl CondensedHydroxymethylV1 {
    /// Return the methylene atom that retains its atom-local label batch.
    pub(super) const fn carbon(&self) -> &DocumentObjectIdV1 {
        &self.carbon
    }

    /// Return the hydroxyl oxygen that retains its atom-local label batch.
    pub(super) const fn oxygen(&self) -> &DocumentObjectIdV1 {
        &self.oxygen
    }

    /// Return the forced hydrogen direction for both labels.
    pub(super) const fn side(&self) -> HydrogenLabelSide {
        self.side
    }
}

/// Validate one explicitly marked terminal hydroxymethyl bond.
///
/// The marker is display intent only. Both source atoms remain ordinary
/// render targets, preserving their durable identities and source order. The
/// accepted internal C--O bond is represented by adjacency of the two labels.
pub(super) fn validate_condensed_hydroxymethyl(
    molecule: &MoleculeProjectionV1,
    bond: &BondProjectionV1,
) -> Result<CondensedHydroxymethylV1, &'static str> {
    if bond.order() != Some(BondOrder::Single) || bond.style() != Some(&BondStyle::Normal) {
        return Err("condensed hydroxymethyl requires a normal single C-O bond");
    }
    let (first_id, second_id) = atom_endpoints(bond)?;
    let first = atom(molecule, first_id)?;
    let second = atom(molecule, second_id)?;
    let (carbon, oxygen) = match (first.element(), second.element()) {
        (Some("C"), Some("O")) => (first, second),
        (Some("O"), Some("C")) => (second, first),
        _ => return Err("condensed hydroxymethyl requires one carbon and one oxygen"),
    };
    if !is_neutral_unadorned(carbon) || !is_neutral_unadorned(oxygen) {
        return Err("condensed hydroxymethyl atoms must be neutral and unadorned");
    }
    if carbon.explicit_hydrogens() != Some(2) || oxygen.explicit_hydrogens() != Some(1) {
        return Err("condensed hydroxymethyl requires authored C H2 and O H counts");
    }
    if incident_atom_bonds(molecule, carbon.document_object_id()) != 2
        || incident_atom_bonds(molecule, oxygen.document_object_id()) != 1
    {
        return Err("condensed hydroxymethyl requires terminal CH2OH connectivity");
    }
    let exterior = molecule
        .bonds()
        .iter()
        .find(|candidate| {
            candidate.document_object_id() != bond.document_object_id()
                && candidate.start().kind() == BondEndpointKindV1::Atom
                && candidate.end().kind() == BondEndpointKindV1::Atom
                && (candidate.start().object_id() == Some(carbon.document_object_id())
                    || candidate.end().object_id() == Some(carbon.document_object_id()))
        })
        .ok_or("condensed hydroxymethyl carbon has no exterior bond")?;
    // Presentation of the exterior bond is independent. It may carry stereochemistry.
    if exterior.order() != Some(BondOrder::Single) || exterior.is_condensed_hydroxymethyl() {
        return Err("condensed hydroxymethyl requires one single exterior C bond");
    }
    let carbon_point = carbon.position();
    let oxygen_point = oxygen.position();
    let dx = oxygen_point.x() - carbon_point.x();
    if !dx.is_finite()
        || !carbon_point.y().is_finite()
        || !oxygen_point.y().is_finite()
        || dx.abs() <= f64::EPSILON
        || (oxygen_point.y() - carbon_point.y()).abs() > SAME_BASELINE_TOLERANCE
    {
        return Err("condensed hydroxymethyl requires distinct same-baseline atom positions");
    }
    Ok(CondensedHydroxymethylV1 {
        carbon: carbon.document_object_id().clone(),
        oxygen: oxygen.document_object_id().clone(),
        side: if dx.is_sign_positive() {
            HydrogenLabelSide::Right
        } else {
            HydrogenLabelSide::Left
        },
    })
}

pub(super) fn atom_endpoints(
    bond: &BondProjectionV1,
) -> Result<(&DocumentObjectIdV1, &DocumentObjectIdV1), &'static str> {
    if bond.start().kind() != BondEndpointKindV1::Atom
        || bond.end().kind() != BondEndpointKindV1::Atom
    {
        return Err("condensed hydroxymethyl requires atom endpoints");
    }
    let first = bond
        .start()
        .object_id()
        .ok_or("condensed hydroxymethyl start atom has no durable identity")?;
    let second = bond
        .end()
        .object_id()
        .ok_or("condensed hydroxymethyl end atom has no durable identity")?;
    Ok((first, second))
}

fn atom<'a>(
    molecule: &'a MoleculeProjectionV1,
    id: &DocumentObjectIdV1,
) -> Result<&'a AtomProjectionV1, &'static str> {
    molecule
        .atoms()
        .iter()
        .find(|atom| atom.document_object_id() == id)
        .ok_or("condensed hydroxymethyl atom is absent from its molecule")
}

fn is_neutral_unadorned(atom: &AtomProjectionV1) -> bool {
    atom.formal_charge().unwrap_or_default() == 0
        && atom.isotope().is_none()
        && atom.label_text().is_none()
        && atom.marks().is_empty()
}

fn incident_atom_bonds(molecule: &MoleculeProjectionV1, atom: &DocumentObjectIdV1) -> usize {
    molecule
        .bonds()
        .iter()
        .filter(|bond| {
            bond.start().kind() == BondEndpointKindV1::Atom
                && bond.end().kind() == BondEndpointKindV1::Atom
                && (bond.start().object_id() == Some(atom) || bond.end().object_id() == Some(atom))
        })
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use ferrum_document_projection::{
        BondEndpointV1, MoleculeProjectionChildrenV1, Point3V1, ProjectionLocalObjectKeyV1,
    };

    fn id(byte: u8) -> DocumentObjectIdV1 {
        DocumentObjectIdV1::from_entropy_bytes([byte; 16])
    }

    fn atom(byte: u8, element: &str, x: f64, hydrogens: u16, order: u32) -> AtomProjectionV1 {
        AtomProjectionV1::new(
            id(byte),
            ProjectionLocalObjectKeyV1::from_path_components(&[u32::from(byte)])
                .expect("atom projection key"),
            Some(format!("a{byte}")),
            order,
            Some(element.to_owned()),
            Point3V1::new(x, 0.0, 0.0).expect("finite atom position"),
            None,
            None,
            Some(hydrogens),
            None,
            None,
            None,
            None,
            None,
            Vec::new(),
            None,
            None,
            None,
            None,
            None,
        )
    }

    fn bond(
        byte: u8,
        start: &AtomProjectionV1,
        end: &AtomProjectionV1,
        condensed: bool,
        order: u32,
    ) -> BondProjectionV1 {
        BondProjectionV1::new(
            id(byte),
            ProjectionLocalObjectKeyV1::from_path_components(&[u32::from(byte)])
                .expect("bond projection key"),
            Some(format!("b{byte}")),
            order,
            BondEndpointV1::resolved(
                start.source_id().expect("authored start atom").to_owned(),
                start.document_object_id().clone(),
                BondEndpointKindV1::Atom,
            )
            .expect("atom endpoint"),
            BondEndpointV1::resolved(
                end.source_id().expect("authored end atom").to_owned(),
                end.document_object_id().clone(),
                BondEndpointKindV1::Atom,
            )
            .expect("atom endpoint"),
            Some("n1".to_owned()),
            Some(BondOrder::Single),
            Some(BondStyle::Normal),
            None,
            condensed,
            None,
            None,
            None,
            None,
            None,
        )
    }

    fn molecule(
        atoms: Vec<AtomProjectionV1>,
        bonds: Vec<BondProjectionV1>,
    ) -> MoleculeProjectionV1 {
        MoleculeProjectionV1::try_new(
            id(1),
            ProjectionLocalObjectKeyV1::from_path_components(&[1]).expect("molecule key"),
            Some("molecule".to_owned()),
            None,
            MoleculeProjectionChildrenV1 {
                atoms,
                compact_groups: Vec::new(),
                non_atom_vertices: Vec::new(),
                bonds,
            },
        )
        .expect("valid molecule")
    }

    #[test]
    fn accepts_terminal_hydroxymethyl_on_either_extent_side() {
        let ring = atom(2, "C", -35.0, 0, 1);
        let carbon = atom(3, "C", 0.0, 2, 2);
        let oxygen = atom(4, "O", 23.0, 1, 3);
        let internal = bond(5, &carbon, &oxygen, true, 6);
        let graph = molecule(
            vec![ring.clone(), carbon.clone(), oxygen.clone()],
            vec![bond(6, &ring, &carbon, false, 4), internal.clone()],
        );
        let right = validate_condensed_hydroxymethyl(&graph, &internal).expect("right label");
        assert_eq!(right.carbon(), carbon.document_object_id());
        assert_eq!(right.oxygen(), oxygen.document_object_id());
        assert_eq!(right.side(), HydrogenLabelSide::Right);

        let left_oxygen = atom(7, "O", -23.0, 1, 3);
        let left_internal = bond(8, &carbon, &left_oxygen, true, 5);
        let left_graph = molecule(
            vec![ring.clone(), carbon.clone(), left_oxygen],
            vec![bond(9, &ring, &carbon, false, 4), left_internal.clone()],
        );
        assert_eq!(
            validate_condensed_hydroxymethyl(&left_graph, &left_internal)
                .expect("left label")
                .side(),
            HydrogenLabelSide::Left
        );
    }

    #[test]
    fn rejects_a_nonterminal_marker() {
        let ring = atom(2, "C", -35.0, 0, 1);
        let carbon = atom(3, "C", 0.0, 2, 2);
        let oxygen = atom(4, "O", 23.0, 1, 3);
        let extra = atom(7, "C", 45.0, 0, 4);
        let internal = bond(5, &carbon, &oxygen, true, 6);
        let graph = molecule(
            vec![ring.clone(), carbon.clone(), oxygen.clone(), extra.clone()],
            vec![
                bond(6, &ring, &carbon, false, 5),
                internal.clone(),
                bond(8, &oxygen, &extra, false, 7),
            ],
        );
        assert_eq!(
            validate_condensed_hydroxymethyl(&graph, &internal),
            Err("condensed hydroxymethyl requires terminal CH2OH connectivity")
        );
    }
}
