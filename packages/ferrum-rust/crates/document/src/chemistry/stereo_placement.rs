//! Resolve directed stereo ink after final placement in the y-down page frame.

use super::{
    DocumentDirectedBondDepictionV1, DocumentDoubleBondConfigurationV1, DocumentDoubleBondStereoV1,
    DocumentStereoLigandV1, DocumentTetrahedralParityV1, DocumentTetrahedralStereoV1,
};
use crate::DocumentBondPresentationV1;
use ferrum_geometry::Point2;

/// Why a configured center or double bond cannot be represented in the page frame.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum StereoPlacementError {
    /// The named ligands disagree with their configured E/Z relationship.
    ConflictingDoubleBondGeometry,
    /// The selected directed ligand is absent from the configured ordering.
    MissingDirectedLigand,
    /// A configured atom reference has no final page position.
    MissingPosition,
    /// The three opposite-face ligands have no visible page orientation.
    DegenerateFace,
}

impl DocumentDirectedBondDepictionV1 {
    /// Project one directed bond or explain why its page presentation is undefined.
    pub(super) fn project_on_page(
        self,
        centers: &[DocumentTetrahedralStereoV1],
        points: &[Point2],
    ) -> Result<Self, StereoPlacementError> {
        let (center, tip) = self.endpoints();
        // An ordinary hand-drawn wedge need not carry a chemical assignment.
        let Some(stereo) = centers.iter().find(|item| item.center() == center) else {
            return Ok(self);
        };
        let origin = points
            .get(center)
            .ok_or(StereoPlacementError::MissingPosition)?;
        let endpoint = points
            .get(tip)
            .ok_or(StereoPlacementError::MissingPosition)?;
        if origin == endpoint {
            return Err(StereoPlacementError::DegenerateFace);
        }
        let ligands = stereo.ligands();
        let directed = DocumentStereoLigandV1::Atom(tip);
        let slot = ligands
            .iter()
            .position(|ligand| *ligand == directed)
            .ok_or(StereoPlacementError::MissingDirectedLigand)?;
        // Move the directed ligand to the first slot. Every transposition
        // reverses parity. The other three define the face opposite that
        // ligand. An implicit site projects at the center, which matters
        // when both branches of a bridged ring lie on one side of it.
        let mut face = ligands
            .iter()
            .filter(|&&ligand| ligand != directed)
            .map(|ligand| match ligand {
                DocumentStereoLigandV1::Atom(index) => points.get(*index),
                DocumentStereoLigandV1::ExplicitHydrogen | DocumentStereoLigandV1::LonePair => {
                    points.get(center)
                }
            });
        let (Some(a), Some(b), Some(c)) = (
            face.next().flatten(),
            face.next().flatten(),
            face.next().flatten(),
        ) else {
            return Err(StereoPlacementError::MissingPosition);
        };
        let positive = orientation(*a, *b, *c).ok_or(StereoPlacementError::DegenerateFace)?;
        let clockwise = stereo.parity() == DocumentTetrahedralParityV1::Clockwise;
        let presentation = if positive == (clockwise ^ (slot % 2 != 0)) {
            DocumentBondPresentationV1::SolidWedge
        } else {
            DocumentBondPresentationV1::HashedWedge
        };
        Ok(Self::new(self.bond_index(), center, tip, presentation))
    }
}

/// Check the two named ligands of every configured double bond in the final page frame.
pub(super) fn validate_alkenes(
    configurations: &[DocumentDoubleBondStereoV1],
    edges: &[(usize, usize)],
    points: &[Point2],
) -> Result<(), StereoPlacementError> {
    let point = |index: usize| {
        points
            .get(index)
            .copied()
            .ok_or(StereoPlacementError::MissingPosition)
    };
    for stereo in configurations {
        let &(start, end) = edges
            .get(stereo.bond_index())
            .ok_or(StereoPlacementError::MissingPosition)?;
        let (first, second) = (point(start)?, point(end)?);
        let side = |index| {
            orientation(first, second, point(index)?).ok_or(StereoPlacementError::DegenerateFace)
        };
        let is_z = side(stereo.start_ligand())? == side(stereo.end_ligand())?;
        if is_z != (stereo.configuration() == DocumentDoubleBondConfigurationV1::Z) {
            return Err(StereoPlacementError::ConflictingDoubleBondGeometry);
        }
    }
    Ok(())
}

pub(super) fn orientation(origin: Point2, first: Point2, second: Point2) -> Option<bool> {
    let cross = (first.x() - origin.x()) * (second.y() - origin.y())
        - (first.y() - origin.y()) * (second.x() - origin.x());
    (cross.is_finite() && cross.abs() > f64::EPSILON).then_some(cross.is_sign_positive())
}
