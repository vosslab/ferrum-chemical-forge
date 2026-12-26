//! Immutable CDML snapshot facts for document and renderer consumers.
//!
//! [`DocumentProjectionV1`] combines molecule, paper, and presentation facts
//! with source revision and digest. [`DocumentObjectIdV1`] identifies a durable
//! record. [`ProjectionLocalObjectKeyV1`] identifies a layout or preview object
//! within a projection. The owning document issues these facts and the renderer
//! uses them to build display geometry.
//!
//! To capture an authored box shape, normalize its corners in scene points.
//!
//! ```
//! use ferrum_document_projection::PresentationBoundsV1;
//!
//! let bounds = PresentationBoundsV1::from_corners(12.0, 30.0, 4.0, 10.0)?;
//! assert_eq!((bounds.left(), bounds.top()), (4.0, 10.0));
//! # Ok::<(), ferrum_document_projection::PresentationStackProjectionV1Error>(())
//! ```

mod document;
mod geometry;
mod identity;
mod issue;
mod molecule;
mod paper;
mod presentation;
mod style;

pub use document::{
    DOCUMENT_PROJECTION_SCHEMA_V1, DocumentDirectRootKindV1, DocumentDirectRootV1,
    DocumentProjectionProvenanceV1, DocumentProjectionV1, DocumentProjectionV1Error,
};
pub use geometry::{NonZeroFiniteV1, Point3V1, ProjectionError};
pub use identity::{
    DocumentLocationKindV1, DocumentLocationV1, DocumentLocationV1Error, DocumentObjectIdV1,
    DocumentObjectIdV1Error, ProjectionLocalObjectKeyV1, ProjectionLocalObjectKeyV1Error,
};
pub use issue::{ProjectionIssueCodeV1, ProjectionIssueV1, ProjectionIssueV1Error};
pub use molecule::{
    AtomMarkKindV1, AtomMarkProjectionV1, AtomProjectionV1, BondEndpointKindV1, BondEndpointV1,
    BondProjectionV1, CompactGroupAttachmentV1, CompactGroupCatalogKeyV1, CompactGroupProjectionV1,
    CompactGroupV1, CompactGroupV1Error, DirectMoleculeGraphAtomFact, DirectMoleculeGraphAtomInput,
    DirectMoleculeGraphBondFact, DirectMoleculeGraphEndpoint, DirectMoleculeGraphFacts,
    DirectMoleculeGraphFactsError, DocumentHaworthPositionV1, DoubleBondCarrierMarkProjectionV1,
    DoubleBondCarrierMarkProjectionV1Error, DoubleBondCarrierMarkV1, MoleculeProjectionChildrenV1,
    MoleculeProjectionV1, MoleculeProjectionV1Error, NonAtomVertexFact, NonAtomVertexKindV1,
    NonAtomVertexProjectionV1,
};
pub use paper::{
    PAPER_LAYOUT_PROJECTION_SCHEMA_V1, PaperAttributeTokensV1, PaperAttributesV1,
    PaperLayoutFactsV1, PaperLayoutProjectionV1, PaperOrientationV1, PaperPageIssueV1, PaperPageV1,
    ViewportAttributesV1,
};
pub use presentation::{
    ArrowHeadShapeV1, ArrowPathV1, ArrowProjectionKindV1, ArrowProjectionV1,
    ArrowProjectionV1Error, BoxShapeProjectionV1, BracketPairProjectionV1,
    CurvedTerminalArrowKindV1, PRESENTATION_STACK_PROJECTION_SCHEMA_V1, PlusProjectionV1,
    PolygonPathV1, PolygonProjectionV1, PolylinePathV1, PolylineProjectionV1,
    PresentationArrowPreviewRequestV1, PresentationBoundsV1, PresentationBracketStyleV1,
    PresentationFactProvenanceV1, PresentationFillV1, PresentationFontFaceV1, PresentationFontV1,
    PresentationProjectionIssueCodeV1, PresentationProjectionIssueV1, PresentationRecordKindV1,
    PresentationRootProjectionV1, PresentationStackEntryV1, PresentationStackProjectionV1,
    PresentationStackProjectionV1Error, PresentationStrokeV1, PresentationTargetV1,
    PresentationTextFontV1, PresentationTextRunV1, PresentationTextStyleV1, TextProjectionV1,
};
pub use style::{
    DrawingStandardV1, FontFactsV1, PositiveFiniteV1, PresentationLengthUnitV1,
    PresentationLengthV1, Rgb24V1, RichTextV1, TransparentOrRgb24V1, VisibilityV1,
};
