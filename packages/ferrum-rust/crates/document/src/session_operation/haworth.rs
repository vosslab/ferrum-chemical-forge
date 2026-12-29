//! Closed semantic intent for Haworth molecule authoring.

use ferrum_domain::haworth::{
    DirectGlycosidicHaworthAuthoringReceiptV1, StandaloneDGlucoseHaworthRecipeV1,
};

use crate::Point3V1;

/// One document-owned Haworth creation request.
///
/// The variants retain only chemistry facts validated by their source routes and
/// the resolved page anchor. Identity allocation, renderer admission, and
/// mutation remain owned by the generic session transition lifecycle.
#[derive(Clone, Debug, PartialEq)]
pub enum CreateHaworthMolecule {
    /// A validated two-ring direct-glycosidic Haworth source.
    DirectGlycosidic(Box<DirectGlycosidicHaworthPayload>),
    /// One supported standalone D-glucose Haworth recipe.
    StandaloneDGlucose {
        /// Validated stereochemical recipe for the standalone ring.
        recipe: StandaloneDGlucoseHaworthRecipeV1,
        /// Document position of the placed Haworth drawing.
        anchor: Point3V1,
    },
}

/// The direct-glycosidic inputs retained by a Haworth-create operation.
///
/// This payload is boxed at the enum boundary because a validated receipt is
/// substantially larger than the other Haworth authoring variants.
#[derive(Clone, Debug, PartialEq)]
pub struct DirectGlycosidicHaworthPayload {
    receipt: DirectGlycosidicHaworthAuthoringReceiptV1,
    anchor: Point3V1,
}

impl DirectGlycosidicHaworthPayload {
    fn new(receipt: DirectGlycosidicHaworthAuthoringReceiptV1, anchor: Point3V1) -> Self {
        Self { receipt, anchor }
    }

    pub(crate) fn into_parts(self) -> (DirectGlycosidicHaworthAuthoringReceiptV1, Point3V1) {
        (self.receipt, self.anchor)
    }
}

impl CreateHaworthMolecule {
    /// Create an intent using the validated direct-glycosidic receipt and document anchor.
    #[must_use]
    pub fn direct_glycosidic(
        receipt: DirectGlycosidicHaworthAuthoringReceiptV1,
        anchor: Point3V1,
    ) -> Self {
        Self::DirectGlycosidic(Box::new(DirectGlycosidicHaworthPayload::new(
            receipt, anchor,
        )))
    }

    /// Create an intent for one D-glucose Haworth drawing at the resolved anchor.
    #[must_use]
    pub const fn standalone_d_glucose(
        recipe: StandaloneDGlucoseHaworthRecipeV1,
        anchor: Point3V1,
    ) -> Self {
        Self::StandaloneDGlucose { recipe, anchor }
    }
}
