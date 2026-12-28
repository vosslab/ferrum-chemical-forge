//! Revision-bound complete coordinate replacement for one durable molecule.

use thiserror::Error;

use super::{DocumentObjectIdV1, DocumentStereoDepictionReportV1, Point3V1};
use crate::page_growth_v1::PageGrowthV1;

/// Immutable atom-order-aligned coordinates prepared from one document revision.
///
/// The source provenance is part of the value rather than a frontend convention.
/// A session accepts this update only while both its monotonic revision and content
/// digest still match, then validates the target molecule and exact atom count.
#[derive(Clone, Debug, PartialEq)]
pub struct MoleculeCoordinateUpdateV1 {
    source_revision: u64,
    source_digest: [u8; 32],
    molecule_id: DocumentObjectIdV1,
    positions: Vec<Point3V1>,
    stereo_depictions: Option<DocumentStereoDepictionReportV1>,
    page_growth: Option<PageGrowthV1>,
}

impl MoleculeCoordinateUpdateV1 {
    /// Construct one complete nonempty coordinate update.
    pub fn new(
        source_revision: u64,
        source_digest: [u8; 32],
        molecule_id: DocumentObjectIdV1,
        positions: Vec<Point3V1>,
    ) -> Result<Self, MoleculeCoordinateUpdateV1Error> {
        if positions.is_empty() {
            return Err(MoleculeCoordinateUpdateV1Error::Empty);
        }
        Ok(Self {
            source_revision,
            source_digest,
            molecule_id,
            positions,
            stereo_depictions: None,
            page_growth: None,
        })
    }

    /// Return the session revision whose chemistry facts were prepared.
    #[must_use]
    pub fn source_revision(&self) -> u64 {
        self.source_revision
    }

    /// Return the exact content digest whose chemistry facts were prepared.
    #[must_use]
    pub fn source_digest(&self) -> &[u8; 32] {
        &self.source_digest
    }

    /// Return the durable molecule selector used for preparation.
    #[must_use]
    pub fn molecule_id(&self) -> &DocumentObjectIdV1 {
        &self.molecule_id
    }

    /// Return replacement points in direct typed-atom source order.
    #[must_use]
    pub fn positions(&self) -> &[Point3V1] {
        &self.positions
    }

    /// Attach drawing facts recomputed for the replacement positions.
    ///
    /// Coordinate generation owns this value because a wedge/hash or E/Z carrier
    /// mark has meaning only relative to the ligand positions it accompanies.
    #[must_use]
    pub fn with_stereo_depictions(
        mut self,
        stereo_depictions: Option<DocumentStereoDepictionReportV1>,
    ) -> Self {
        self.stereo_depictions = stereo_depictions;
        self
    }

    /// Return the stereo drawing facts prepared with the replacement positions.
    #[must_use]
    pub fn stereo_depictions(&self) -> Option<&DocumentStereoDepictionReportV1> {
        self.stereo_depictions.as_ref()
    }

    pub(crate) fn with_page_growth(mut self, page_growth: Option<PageGrowthV1>) -> Self {
        self.page_growth = page_growth;
        self
    }

    pub(crate) const fn page_growth(&self) -> Option<PageGrowthV1> {
        self.page_growth
    }
}

/// Construction failure for a complete molecule coordinate update.
#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum MoleculeCoordinateUpdateV1Error {
    /// Coordinate generation cannot operate on an atomless molecule.
    #[error("molecule coordinate update requires at least one atom position")]
    Empty,
}
