//! Closed document-owned requests for supported geometry repair.

use std::collections::HashSet;

use thiserror::Error;

use super::PersistentId;

/// Geometry repair kinds with an implemented lossless document adapter.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GeometryRepairKindV1 {
    /// Move positions to the hexagonal grid anchored at the document origin.
    SnapToHexGrid,
    /// Straighten terminal bonds.
    StraightenBonds,
    /// Adjust bond lengths toward the requested spacing.
    NormalizeBondLengths,
    /// Adjust local bond angles to supported geometric norms.
    NormalizeBondAngles,
    /// Regularize a supported single-ring structure.
    NormalizeRings,
}

/// One validated multi-molecule geometry-repair request.
#[derive(Clone, Debug, PartialEq)]
pub struct GeometryRepairV1 {
    molecule_ids: Vec<PersistentId>,
    kind: GeometryRepairKindV1,
    target_spacing_points: f64,
}

impl GeometryRepairV1 {
    /// Validate the durable molecule selectors and point spacing for one repair action.
    ///
    /// # Errors
    ///
    /// Rejects an empty selection, invalid or repeated IDs, and non-finite or non-positive spacing.
    pub fn new(
        molecule_ids: Vec<String>,
        kind: GeometryRepairKindV1,
        target_spacing_points: f64,
    ) -> Result<Self, GeometryRepairV1Error> {
        if molecule_ids.is_empty() {
            return Err(GeometryRepairV1Error::EmptyMolecules);
        }
        let molecule_ids = molecule_ids
            .into_iter()
            .map(|id| PersistentId::new(id).map_err(|_| GeometryRepairV1Error::InvalidMoleculeId))
            .collect::<Result<Vec<_>, _>>()?;
        let mut unique = HashSet::with_capacity(molecule_ids.len());
        if molecule_ids.iter().any(|id| !unique.insert(id.clone())) {
            return Err(GeometryRepairV1Error::DuplicateMolecule);
        }
        if !target_spacing_points.is_finite() || target_spacing_points <= 0.0 {
            return Err(GeometryRepairV1Error::InvalidTargetSpacing);
        }
        Ok(Self {
            molecule_ids,
            kind,
            target_spacing_points,
        })
    }

    /// Persistent IDs of the molecules selected for repair, in request order.
    #[must_use]
    pub fn molecule_ids(&self) -> &[PersistentId] {
        &self.molecule_ids
    }

    /// Repair action applied to the selected molecules.
    #[must_use]
    pub const fn kind(&self) -> GeometryRepairKindV1 {
        self.kind
    }

    /// Positive finite spacing in document points, used by grid, length, and ring repairs.
    #[must_use]
    pub const fn target_spacing_points(&self) -> f64 {
        self.target_spacing_points
    }
}

/// Invalid geometry-repair intent rejected before document lookup.
#[derive(Clone, Debug, Error, Eq, PartialEq)]
pub enum GeometryRepairV1Error {
    /// No molecule IDs were supplied.
    #[error("geometry repair requires at least one durable molecule")]
    EmptyMolecules,
    /// One selector failed persistent-ID validation.
    #[error("geometry repair requires valid persistent molecule IDs")]
    InvalidMoleculeId,
    /// A persistent molecule ID occurs more than once.
    #[error("geometry repair molecule IDs must be unique")]
    DuplicateMolecule,
    /// The requested spacing is non-finite or not greater than zero.
    #[error("geometry repair target spacing must be finite and greater than zero")]
    InvalidTargetSpacing,
}
