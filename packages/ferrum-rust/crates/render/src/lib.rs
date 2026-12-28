//! Molecular depiction, document paint plans, and in-memory artifact export.
//!
//! Use [`compose_document_render_plan_v1`] to merge a resolved document observation
//! into a page plan. The SVG, PDF, and raster backends replay that plan into owned
//! artifacts with reports that retain the source provenance and root exclusions.
//!
//! # Example
//!
//! Lay out a plus sign at a scene position to preview its painted bounds.
//!
//! ```
//! use ferrum_render::{RenderError, RenderPoint, lower_standard_plus_preview_v1};
//!
//! let anchor = RenderPoint::new(120.0, 80.0)?;
//! let preview = lower_standard_plus_preview_v1(anchor)?;
//! let bounds = preview.roots()[0].bounds();
//! assert!(bounds.left() < anchor.x() && anchor.x() < bounds.right());
//! # Ok::<(), RenderError>(())
//! ```
//!
//! # V4 wire contract
//!
//! [`MoleculeRenderPlanV4`] transports completed batches and target issues from one
//! document observation. The decoder accepts `ferrum-render-plan-v4` with known
//! fields and variants. Each target has one outcome, either a [`RenderBatchV4`] or
//! a [`RenderIssue`]. Merge the two sorted outcome lists by their unique paint orders.
//!
//! Coordinates use finite scene units. Bond geometry is already in scene space.
//! Atom and compact-group operations use offsets from their batch's scene anchor.
//! The consuming renderer supplies the device transform and viewport clipping.
//! The checked coordinate types serialize zero as `0.0`.
//!
//! Replay each batch in strictly increasing `z` order using the supplied font,
//! geometry, and paint. Report a display failure if a batch cannot be replayed as
//! issued. Surface [`RenderIssueKind`] values as diagnostics for excluded targets.

mod atom_bond;
mod attached_compact_group_pose;
mod authored_direct_glycosidic_haworth;
mod bond_presentation_geometry;
mod bond_style;
mod compact_group;
mod complete_document_admission_v1;
mod composite_recording_v1;
mod direct_draw_stream_v1;
mod direct_glycosidic_haworth;
mod directed_stereo_bond;
mod document_artifact_v1;
mod document_bond_replacement_v1;
mod document_content_bounds_v1;
mod document_plan_v1;
mod document_precommit_overlay_v1;
mod document_vector_v1;
mod double_bond_carrier_mark;
mod draw_stream_molecule_v1;
mod draw_stream_v1;
mod error;
mod font_environment;
#[cfg(any(test, feature = "glyph_bond_raster_test_support"))]
#[doc(hidden)]
pub mod glyph_bond_raster;
mod glyph_metrics;
mod glyph_outline_support;
mod glyph_placement;
mod haworth;
mod haworth_front_bond;
mod local_render_policy;
mod model;
mod molecule_label_font_verification;
mod molecule_render_plan_v4;
mod pdf_backend;
mod png_backend;
mod presentation_path_v1;
mod reaction_scene;
mod render_batch;
mod render_paint_v3;
mod render_target;
mod scene_path_v3;
mod shape_ops;
mod standalone_text;
mod svg_backend;
mod verified_molecule_label_glyph_metrics;
mod document {
    pub(crate) mod condensed_hydroxymethyl;
    pub(crate) mod depiction_profile;
    pub(crate) mod depiction_profile_resolution;
    pub(crate) mod haworth_labels;
    pub(crate) mod observation;
    pub(crate) mod plan;
}
mod font {
    pub(crate) mod molecule_label;
}
mod presentation {
    pub(crate) mod path;
    pub(crate) mod plan;
    pub(crate) mod plus;
    pub(crate) mod text;
    pub(crate) mod vector;
}

/// Atom and bond source facts plus their render-plan builder.
pub use atom_bond::{
    AtomBondRenderRequest, AtomLabelFacts, AtomLabelFontProfile, AtomMarkRenderFacts,
    AtomMarkRenderKind, AtomNumberLabelFacts, AtomRenderTarget, BondInkClearance, BondRenderTarget,
    TargetVisibility,
};
/// Renderer-owned placement result for attached compact-group labels.
pub use attached_compact_group_pose::{
    AttachedCompactGroupPlacementDispositionV1, AttachedCompactGroupPoseErrorV2,
    ResolvedAttachedCompactGroupPoseV1,
};
/// In-process-only renderer profile for durable committed direct Haworth facts.
pub use authored_direct_glycosidic_haworth::{
    AuthoredDirectGlycosidicHaworthRenderPlanV1, AuthoredDirectGlycosidicHaworthRenderRequestV1,
    lower_authored_direct_glycosidic_haworth_v1,
};
/// Closed bond-style vocabulary shared by renderer lowerers.
pub use bond_style::BondStyle;
/// Closed compact-group label primitives issued from typed document projections.
pub use compact_group::{CompactGroupBondEndpointV1, CompactGroupRenderPrimitiveV1};
/// Pure lowering and classification for complete-document render admission.
pub use complete_document_admission_v1::{
    AcceptedCompleteRenderPresentationV1, AcceptedCompleteRenderRootV1, AcceptedCompleteRenderV1,
    AcceptedRenderOverlayRequestV1, AcceptedRenderOverlayTargetKindV1,
    AcceptedRenderOverlayTargetV1, COMPLETE_DOCUMENT_RENDERER_SCHEMA_V1,
    CompleteDocumentAdmissionErrorV1, admit_complete_document_render_v1,
    classify_document_render_roots_v1,
};
/// Internal desktop paint recording of an authenticated whole-document composite.
pub use composite_recording_v1::{
    CompositeFillRuleV1, CompositeFillV1, CompositeLineCapV1, CompositeLineJoinV1,
    CompositePaintKindV1, CompositePathCommandV1, CompositeRecordingBudgetV1,
    CompositeRecordingErrorV1, CompositeRecordingEventV1, CompositeRecordingResourceV1,
    CompositeRecordingV1, CompositeRootKindV1, CompositeStrokeV1, CompositeStyleV1,
    record_document_render_composite_v1,
};
/// In-process-only renderer profile for accepted direct glycosidic Haworth facts.
pub use direct_glycosidic_haworth::{
    DirectGlycosidicHaworthRenderPlanV1, DirectGlycosidicHaworthRenderRequestV1,
    lower_direct_glycosidic_haworth_v1,
};
/// Immutable document projection resolver, render plans, and byte sinks.
pub use document::depiction_profile::{
    AtomLabelModeV1, DEPICTION_PROFILE_SCHEMA_V1, DEPICTION_RESOLUTION_SCHEMA_V1, DepictionError,
    DepictionIssueCodeV1, DepictionIssueV1, DepictionProfileV1, DepictionResolutionV1,
    DepictionSuppressionV1, DirectGlycosidicHaworthStyleV1, MoleculeMemberDepictionIssueV1,
    render_document_projection_v1, resolve_attached_compact_group_pose_v2,
    resolve_direct_glycosidic_haworth_style_v1,
};
pub use document::observation::{
    DocumentMoleculeRenderPlanV4, MoleculeRenderRootV1, RESOLVED_DOCUMENT_RENDER_SCHEMA_V2,
    RenderDocumentProvenanceV1, ResolvedDocumentRenderErrorV2, ResolvedDocumentRenderV2,
    ResolvedDocumentRenderWireV2, resolve_document_render_v2,
};
pub use document::plan::{DocumentRenderPlanCompositionError, compose_document_render_plan_v1};
/// Renderer-neutral receipt for a completed whole-page artifact.
pub use document_artifact_v1::{DocumentRenderArtifactV1, DocumentRenderReportV1};
/// Checked in-process selective replacement of one molecule's bond outcomes.
pub use document_bond_replacement_v1::{
    DocumentBondReplacementErrorV1, DocumentRenderCompositeV1, compose_document_bond_replacement_v1,
};
/// Conservative content fitting over the shared lowered document draw stream.
pub use document_content_bounds_v1::{
    DocumentContentBoundsErrorV1, MoleculeContentBoundsV1, fit_document_render_plan_to_content_v1,
    measure_molecule_render_plan_bounds_v1,
};
/// Renderer-neutral whole-page document composition model.
pub use document_plan_v1::{
    DocumentMoleculeRenderContentV1, DocumentRenderContentV1, DocumentRenderExclusionV1,
    DocumentRenderOutcomeV1, DocumentRenderPlanV1, DocumentRenderRootV1, DocumentTextLayoutV1,
    DocumentTextOpV1, RenderViewportV1,
};
/// Immutable identifier-free precommit paint data for accepted document mutations.
pub use document_precommit_overlay_v1::{
    DocumentPrecommitOverlayV1, DocumentPrecommitPaintPrimitiveV1,
};
/// Checked generic vector operations for direct document roots.
pub use document_vector_v1::{
    DocumentVectorOpV1, DocumentVectorRootV1, PathCommandV1, StrokeV1, VectorFillRuleV1,
    VectorStrokeLineCapV1, VectorStrokeLineJoinV1,
};
/// Explicit, durable E/Z carrier-mark operation facts.
pub use double_bond_carrier_mark::{DoubleBondCarrierMarkDirectionV1, DoubleBondCarrierMarkOp};
/// Rendering errors and explicit target diagnostics.
pub use error::{RenderError, RenderIssue, RenderIssueKind};
pub use font::molecule_label::{VerifiedMoleculeLabelFont, verified_molecule_label_font};
/// Verified immutable font resources selected for renderer roles.
pub use font_environment::{FerrumFontEnvironment, FontAssetDescriptor};
/// Exact finite visible-ink bounds shared by compact-group render consumers.
pub use glyph_metrics::GlyphBounds;
/// Closed Atkinson Hyperlegible Next glyph identifiers, positions, and script roles.
pub use glyph_placement::{GlyphPlacement, TextScript};
/// Haworth fragment lowering into the closed V1 render-plan grammar.
pub use haworth::{HaworthRenderRequest, lower_haworth_fragment};
/// Source-owned V2 geometry for detached Haworth q1/w1 previews.
pub use haworth_front_bond::build_haworth_front_preview_ops;
pub use local_render_policy::{
    LOCAL_PDF_COMPLETED_BYTES_V1, LOCAL_PDF_DRAW_PATH_COMMANDS_V1, LOCAL_PDF_PLAN_ITEMS_V1,
    LOCAL_PNG_ENCODED_BYTES_V1, LOCAL_PNG_RAW_RGBA_BYTES_V1, LOCAL_SVG_COMPLETED_BYTES_V1,
    local_pdf_render_request_v1, local_png_render_request_v1,
};
/// Validated render-plan model and canonical JSON boundary.
pub use model::{
    FontFace, LineOp, MaskOp, PositiveFinite, RenderOp, RenderPoint, RenderProvenance,
    RenderRevision, RenderSchemaVersion, TextOp, TextRun,
};
pub use molecule_render_plan_v4::MoleculeRenderPlanV4;
/// In-memory, outline-only vector PDF V1 lowering with explicit caller-owned limits.
pub use pdf_backend::{
    PdfComplexityResourceV1, PdfDocumentV1, PdfOutputBudgetV1, PdfPlanComplexityBudgetV1,
    PdfRenderComplexityObservationV1, PdfRenderError, PdfRenderRequestV1,
    render_document_plan_to_pdf_v1,
};
/// Bounded, in-memory PNG and straight RGBA8 lowering with caller-owned output limits.
pub use png_backend::{
    PngBackgroundV1, PngDocumentV1, PngOutputBudgetV1, PngPixelSizeV1, PngRenderError,
    PngRenderRequestV1, render_document_plan_to_png_v1, render_document_plan_to_rgba_v1,
};
pub use presentation::path::{
    PresentationPathCompositionErrorV1, lower_presentation_points_path_v1,
    lower_presentation_polyline_path_v1,
};
/// Pure renderer-owned plan for one immutable presentation stack.
pub use presentation::plan::{
    PRESENTATION_PREVIEW_RENDER_PLAN_SCHEMA_V1, PRESENTATION_RENDER_PLAN_SCHEMA_V1,
    PresentationPreviewRenderPlanV1, PresentationPreviewRenderRootV1, PresentationRenderBoundsV1,
    PresentationRenderPlanV1, PresentationRenderRootV1, lower_arrow_preview_v1,
    lower_standard_plus_preview_v1, render_presentation_stack_v1,
};
pub use presentation::plus::{DocumentPlusRenderV1, PresentationTextBoundsV1};
/// Renderer-owned geometry for interactive curved terminal-arrow previews.
pub use presentation::text::DocumentTextRenderV1;
#[doc(hidden)]
pub use presentation::vector::lower_presentation_vector_v1;
/// Toolkit-neutral lowering of authored control paths into frozen cubic commands.
pub use presentation_path_v1::{
    PathKindV1, PresentationPathErrorV1, PresentationPathV1, lower_authored_control_path_v1,
};
/// Transient reaction frames lowered through the native document render stream.
pub use reaction_scene::{
    ReactionAccent, ReactionBlast, ReactionBondStyle, ReactionBondTransition,
    ReactionEntityAttachment, ReactionHydrogenLayout, ReactionHydrogenSide, ReactionScene,
    ReactionSceneArrow, ReactionSceneAtom, ReactionSceneBond, ReactionSceneError,
    ReactionSceneHighlight, ReactionSceneMoleculeName, reaction_hydrogen_sides,
    render_reaction_scene,
};
/// Closed V4 atom, compact-group, and bond render contracts.
pub use render_batch::{
    AtomDecorationRenderOpV1, AtomLabelRenderV1, AtomRenderBatchV1, BatchSpace,
    BondAttachmentAxisV1, BondRenderBatchV1, BondRenderOpV1, CompactGroupRenderBatchV1,
    CompactGroupRenderOpV1, InkBoundsV1, RenderBatchContentV4, RenderBatchV4, RenderDisplayLayerV1,
};
/// Tagged V3 paint values and Rust-owned headless export colors.
pub use render_paint_v3::{
    DocumentContentPaintRoleV1, DocumentExportPaletteV1, ElementSymbolV1, RenderPaintV3, Rgb24,
};
/// Stable visual and durable document identity for one render-plan target.
pub use render_target::RenderTarget;
/// Neutral V3 path facts shared by molecule render-plan consumers.
pub use scene_path_v3::{PathOpV3, ScenePathCommandV3, ScenePathStrokeV3};
pub use shape_ops::EllipseOp;
/// Exact fixed-content text layout issued by the verified Atkinson Hyperlegible Next renderer.
pub use standalone_text::{
    CenteredTextLayout, PresentationGlyphRun, PresentationTextLayout, PresentationTextOp,
    PresentationTextSourceRun,
};
/// In-memory SVG V1 lowering for one validated molecule render plan.
pub use svg_backend::{
    SvgDocumentV1, SvgOutputBudgetV1, SvgRenderError, SvgViewportV1,
    render_direct_glycosidic_haworth_to_svg_v1, render_document_plan_to_svg_v1,
    render_document_plan_to_svg_with_budget_v1, render_plan_to_svg_v1,
};
/// Pure-Rust TrueType design metrics using the verified Atkinson Hyperlegible Next face.
pub use verified_molecule_label_glyph_metrics::{
    FontBaselineMetrics, GlyphRunMetrics, VerifiedMoleculeLabelGlyphMetrics,
};

#[cfg(test)]
mod tests;
