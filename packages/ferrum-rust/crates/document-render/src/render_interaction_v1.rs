//! Root and structure interaction from renderer evidence.
//!
//! The interaction session derives selections from a renderer observation and
//! binds them to the document revision and digest before authorizing changes.

use std::{
    collections::{HashMap, HashSet},
    ops::{Deref, DerefMut},
    sync::atomic::{AtomicU64, Ordering},
};

use ferrum_document::{
    CompleteDocumentIdentityFactsV1, DocumentFenceV1, DocumentObjectIdV1,
    DocumentRenderObservationV2, DocumentSession, DocumentSessionError,
    PresentationCreationGestureV1, PresentationGestureErrorV1, PresentationGestureKindV1,
    PresentationGesturePoint2V1, PresentationGestureSnapPolicyV1, PresentationGestureStyleV1,
    PresentationRecordKindV1, SessionOperationResultV1, TopLevelRootKindV1,
};
use ferrum_geometry::drawing_standard::BOND_LENGTH_PT;
use ferrum_render::{
    DocumentRenderContentV1, DocumentRenderOutcomeV1, PathOpV3, PresentationRenderPlanV1,
    PresentationRenderRootV1, RenderOp, ScenePathCommandV3, compose_document_render_plan_v1,
    measure_molecule_render_plan_bounds_v1, render_presentation_stack_v1,
};
use thiserror::Error;

const HIT_SLOP_PT_V1: f64 = 6.0;
pub(crate) const VIEW_HEX_GRID_SPACING_PT_V1: f64 = BOND_LENGTH_PT;
static NEXT_ORIGIN: AtomicU64 = AtomicU64::new(1);
static NEXT_CAPABILITY: AtomicU64 = AtomicU64::new(1);

/// Axis-aligned rectangle in scene points, derived from the renderer's depiction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RenderInteractionBoundsV1 {
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
}

impl RenderInteractionBoundsV1 {
    fn contains_point(self, x: f64, y: f64) -> bool {
        x >= self.left - HIT_SLOP_PT_V1
            && x <= self.right + HIT_SLOP_PT_V1
            && y >= self.top - HIT_SLOP_PT_V1
            && y <= self.bottom + HIT_SLOP_PT_V1
    }
    fn contained_by(self, other: Self) -> bool {
        self.left >= other.left
            && self.top >= other.top
            && self.right <= other.right
            && self.bottom <= other.bottom
    }
    fn translated(self, dx: f64, dy: f64) -> Self {
        Self {
            left: self.left + dx,
            top: self.top + dy,
            right: self.right + dx,
            bottom: self.bottom + dy,
        }
    }
    /// Return the minimum scene x coordinate.
    #[must_use]
    pub const fn left(self) -> f64 {
        self.left
    }
    /// Return the minimum scene y coordinate.
    #[must_use]
    pub const fn top(self) -> f64 {
        self.top
    }
    /// Return the maximum scene x coordinate.
    #[must_use]
    pub const fn right(self) -> f64 {
        self.right
    }
    /// Return the maximum scene y coordinate.
    #[must_use]
    pub const fn bottom(self) -> f64 {
        self.bottom
    }
}

/// One durable top-level root with renderer-issued bounds for interaction.
#[derive(Clone, Debug, PartialEq)]
pub struct RenderInteractionRootV1 {
    document_object_id: DocumentObjectIdV1,
    paint_order: u32,
    bounds: RenderInteractionBoundsV1,
    kind: TopLevelRootKindV1,
}
impl RenderInteractionRootV1 {
    /// Return the durable selector used to address the root in document operations.
    #[must_use]
    pub const fn document_object_id(&self) -> &DocumentObjectIdV1 {
        &self.document_object_id
    }
    /// Return the root's exact document-wide paint position.
    #[must_use]
    pub const fn paint_order(&self) -> u32 {
        self.paint_order
    }
    /// Return the bounds used by direct-root marquee and padded point hits.
    #[must_use]
    pub const fn bounds(&self) -> RenderInteractionBoundsV1 {
        self.bounds
    }
    /// Return the document root kind used when authorizing operations on this target.
    #[must_use]
    pub const fn kind(&self) -> TopLevelRootKindV1 {
        self.kind
    }
}

/// Closed direct-root kinds accepted by the reaction-composer classifier.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReactionAuthoringChoiceKindV1 {
    /// A rendered molecular structure eligible for a molecule role.
    Molecule,
    /// A rendered arrow eligible for the reaction arrow role.
    Arrow,
    /// A rendered plus sign eligible for a separator role.
    Plus,
    /// A rendered text label eligible for a condition role.
    ConditionText,
}

/// Read-only availability of one renderer-admitted reaction member selector.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReactionAuthoringChoiceAvailabilityV1 {
    /// The root is available to select for a new reaction.
    Eligible,
    /// An existing reaction already refers to the root.
    AlreadyInReaction,
}

/// One durable, renderer-observed direct root usable by the reaction composer.
#[derive(Clone, Debug, PartialEq)]
pub struct ReactionAuthoringChoiceV1 {
    document_object_id: DocumentObjectIdV1,
    paint_order: u32,
    kind: ReactionAuthoringChoiceKindV1,
    availability: ReactionAuthoringChoiceAvailabilityV1,
    label: String,
    bounds: RenderInteractionBoundsV1,
}
impl ReactionAuthoringChoiceV1 {
    /// Return the durable selector to pass when naming a reaction member.
    #[must_use]
    pub const fn document_object_id(&self) -> &DocumentObjectIdV1 {
        &self.document_object_id
    }
    /// Return the position for ordering choices across all root kinds.
    #[must_use]
    pub const fn paint_order(&self) -> u32 {
        self.paint_order
    }
    /// Return the category used to determine supported reaction roles.
    #[must_use]
    pub const fn kind(&self) -> ReactionAuthoringChoiceKindV1 {
        self.kind
    }
    /// Return whether an existing reaction has already claimed this root.
    #[must_use]
    pub const fn availability(&self) -> ReactionAuthoringChoiceAvailabilityV1 {
        self.availability
    }
    /// Return the human-readable label issued for this kind of choice.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }
    /// Return the renderer-issued bounds for highlighting the candidate on the canvas.
    #[must_use]
    pub const fn bounds(&self) -> RenderInteractionBoundsV1 {
        self.bounds
    }
}

/// Why an apparently direct root is not a reaction-member selector.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReactionAuthoringExclusionReasonV1 {
    /// The root can be displayed but has no supported reaction member role.
    DisplayOnly,
    /// Renderer evidence cannot supply an authorable depiction for the root.
    Unrenderable,
    /// There is no durable semantic identity for the rendered object.
    MissingSemanticIdentity,
    /// The rendered depiction cannot be matched to a unique semantic root.
    AmbiguousSemanticIdentity,
    /// The rendered and semantic kinds disagree.
    KindMismatch,
}

/// Closed author recovery for an immutable reaction-composer exclusion.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReactionAuthoringExclusionRecoveryV1 {
    /// Select a supported member from the current observation.
    ChooseSupportedMember,
    /// Correct the document identity or depiction before trying again.
    RepairDocument,
}

/// Renderer-issued diagnostic with no mutation or selection capability.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReactionAuthoringExclusionV1 {
    diagnostic_key: String,
    reason: ReactionAuthoringExclusionReasonV1,
    recovery: ReactionAuthoringExclusionRecoveryV1,
    label: String,
}
impl ReactionAuthoringExclusionV1 {
    /// Return the diagnostic key for displaying or deduplicating the exclusion.
    #[must_use]
    pub fn diagnostic_key(&self) -> &str {
        &self.diagnostic_key
    }
    /// Return the classification explaining why the root cannot serve as a member.
    #[must_use]
    pub const fn reason(&self) -> ReactionAuthoringExclusionReasonV1 {
        self.reason
    }
    /// Return the action that addresses the exclusion.
    #[must_use]
    pub const fn recovery(&self) -> ReactionAuthoringExclusionRecoveryV1 {
        self.recovery
    }
    /// Return the user-visible explanation of the exclusion.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }
}

/// Immutable Rust-issued reaction-authoring facts carried by one direct-root observation.
///
/// This is deliberately not a selection, gesture, receipt, candidate, or
/// transaction. Its enclosing direct-root observation owns the session and
/// document fence that make these display facts current.
#[derive(Clone, Debug)]
pub struct ReactionAuthoringObservationV1 {
    choices: Vec<ReactionAuthoringChoiceV1>,
    exclusions: Vec<ReactionAuthoringExclusionV1>,
}
impl ReactionAuthoringObservationV1 {
    /// Borrow renderer-admitted choices in document-wide paint order, including roots
    /// already used by reactions.
    #[must_use]
    pub fn choices(&self) -> &[ReactionAuthoringChoiceV1] {
        &self.choices
    }
    /// Borrow diagnostics for roots lacking a supported, unambiguous member selector.
    #[must_use]
    pub fn exclusions(&self) -> &[ReactionAuthoringExclusionV1] {
        &self.exclusions
    }
}

/// How a query combines its matches with the previous fenced selection.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RenderInteractionModifierV1 {
    /// Discard the previous selection and use the query's matches.
    Replace,
    /// Remove matched items already selected and add the remaining matches.
    Toggle,
}
/// Point, marquee, durable-root, or clear query over an issued root observation.
#[derive(Clone, Debug, PartialEq)]
pub enum RenderInteractionQueryV1 {
    /// Match rendered roots whose padded scene bounds contain the point.
    Point {
        /// Finite scene x coordinate of the pointer in points.
        x: f64,
        /// Finite scene y coordinate of the pointer in points.
        y: f64,
        /// How to combine matching roots with the previous selection.
        modifier: RenderInteractionModifierV1,
    },
    /// Match roots whose complete rendered bounds lie within a normalized rectangle.
    Marquee {
        /// Finite minimum scene x coordinate.
        left: f64,
        /// Finite minimum scene y coordinate.
        top: f64,
        /// Finite maximum scene x coordinate.
        right: f64,
        /// Finite maximum scene y coordinate.
        bottom: f64,
        /// How to combine contained roots with the previous selection.
        modifier: RenderInteractionModifierV1,
    },
    /// Resolve a known authorable root or diagnostic key without fallback geometry.
    Root {
        /// Durable ID of a root in the current observation or its exclusions.
        document_object_id: DocumentObjectIdV1,
        /// How to combine this root with the previous selection.
        modifier: RenderInteractionModifierV1,
    },
    /// Issue an empty selection without performing a geometry hit test.
    Clear,
}
/// Axis constraint applied to the translation delta after grid snapping.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RenderInteractionAxisV1 {
    /// Allow movement along both scene axes.
    Free,
    /// Keep horizontal displacement and clear the vertical component.
    Horizontal,
    /// Keep vertical displacement and clear the horizontal component.
    Vertical,
}
/// Closed View-level grid policy captured by one opaque translation gesture.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RenderInteractionGridSnapPolicyV1 {
    /// Use the unsnapped pointer displacement.
    Free,
    /// Snap the translated selection using the view's hexagonal grid.
    ViewHexGrid,
}
/// Axis and view-grid constraints captured when a root translation begins.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RenderInteractionSnapV1 {
    axis: RenderInteractionAxisV1,
    grid_policy: RenderInteractionGridSnapPolicyV1,
}
impl RenderInteractionSnapV1 {
    /// Allow displacement on both axes without grid snapping.
    #[must_use]
    pub const fn free() -> Self {
        Self {
            axis: RenderInteractionAxisV1::Free,
            grid_policy: RenderInteractionGridSnapPolicyV1::Free,
        }
    }
    /// Set the axis constraint with grid snapping disabled.
    #[must_use]
    pub const fn new(axis: RenderInteractionAxisV1) -> Self {
        Self {
            axis,
            grid_policy: RenderInteractionGridSnapPolicyV1::Free,
        }
    }
    /// Set the grid policy while allowing both axes to change.
    #[must_use]
    pub const fn with_grid(grid_policy: RenderInteractionGridSnapPolicyV1) -> Self {
        Self {
            axis: RenderInteractionAxisV1::Free,
            grid_policy,
        }
    }
    /// Set both the axis constraint and the view-grid policy.
    #[must_use]
    pub const fn with_grid_policy(
        axis: RenderInteractionAxisV1,
        grid_policy: RenderInteractionGridSnapPolicyV1,
    ) -> Self {
        Self { axis, grid_policy }
    }
}

/// Session-issued, snapshot-bound set of direct-root targets, exclusions, and
/// reaction member facts.
#[derive(Clone, Debug)]
pub struct RenderInteractionObservationV1 {
    origin: u64,
    capability: u64,
    fence: DocumentFenceV1,
    roots: Vec<RenderInteractionRootV1>,
    exclusions: Vec<RenderInteractionExclusionV1>,
    reaction_authoring: ReactionAuthoringObservationV1,
}

/// Why a durable root cannot become an authoring target.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RenderInteractionExclusionReasonV1 {
    /// A retained depiction lacks an authorable renderer plan.
    UnrenderableDepiction,
    /// Compatible source records cannot be associated with a unique authorable root.
    AmbiguousRootIdentifier,
    /// The presentation root is visible but cannot become a translation target.
    DisplayOnly,
}

/// Revision-bound diagnostic for one known but non-authorable durable root.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RenderInteractionExclusionV1 {
    document_object_id: DocumentObjectIdV1,
    reason: RenderInteractionExclusionReasonV1,
}
impl RenderInteractionExclusionV1 {
    /// Return the durable root referenced by this diagnostic.
    #[must_use]
    pub const fn document_object_id(&self) -> &DocumentObjectIdV1 {
        &self.document_object_id
    }
    /// Return the reason a query cannot select this root for authoring.
    #[must_use]
    pub const fn reason(&self) -> RenderInteractionExclusionReasonV1 {
        self.reason
    }
}
impl RenderInteractionObservationV1 {
    /// Return the revision and digest needed to correlate the canvas observation.
    #[must_use]
    pub const fn fence(&self) -> DocumentFenceV1 {
        self.fence
    }
    /// Borrow the roots with renderer-backed geometry admitted for selection.
    #[must_use]
    pub fn roots(&self) -> &[RenderInteractionRootV1] {
        &self.roots
    }
    /// Durable roots that are known but cannot become authoring targets.
    #[must_use]
    pub fn exclusions(&self) -> &[RenderInteractionExclusionV1] {
        &self.exclusions
    }
    /// Rust-classified role candidates for the renderer-admitted direct roots.
    #[must_use]
    pub const fn reaction_authoring(&self) -> &ReactionAuthoringObservationV1 {
        &self.reaction_authoring
    }
}

/// Session-issued root selection bound to the observation's revision and digest.
#[derive(Clone, Debug)]
pub struct RenderInteractionSelectionV1 {
    origin: u64,
    fence: DocumentFenceV1,
    roots: Vec<RenderInteractionRootV1>,
}

/// Closed target grammar for direct, render-issued molecular children.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StructureTargetKindV1 {
    /// A structural atom target selected around its rendered anchor.
    Atom,
    /// A bond target selected from its rendered segments or stereo envelope.
    Bond,
    /// A first-class compact-group label derived by the Rust renderer.
    CompactGroup,
}

/// One exact child hit envelope derived by Rust from the fenced document projection.
#[derive(Clone, Debug, PartialEq)]
pub struct StructureInteractionTargetV1 {
    molecule_object_id: DocumentObjectIdV1,
    object_id: DocumentObjectIdV1,
    source_order: u32,
    kind: StructureTargetKindV1,
    bounds: RenderInteractionBoundsV1,
    geometry: StructureInteractionGeometryV1,
}
#[derive(Clone, Debug, PartialEq)]
enum StructureInteractionGeometryV1 {
    Atom {
        x: f64,
        y: f64,
    },
    Bond {
        segments: Vec<StructureSegmentV1>,
        hit_slop: f64,
    },
    /// Bounds of one directed stereo primitive lowered by the Rust renderer.
    DirectedStereoBondEnvelope,
    CompactGroup,
}
#[derive(Clone, Copy, Debug, PartialEq)]
struct StructureSegmentV1 {
    start_x: f64,
    start_y: f64,
    end_x: f64,
    end_y: f64,
    stroke_radius: f64,
}
impl StructureInteractionTargetV1 {
    pub(crate) const fn source_order(&self) -> u32 {
        self.source_order
    }
    /// Return the durable root ID of the molecule that owns the target.
    #[must_use]
    pub const fn molecule_object_id(&self) -> &DocumentObjectIdV1 {
        &self.molecule_object_id
    }
    /// Return the durable child ID for document operations.
    #[must_use]
    pub const fn object_id(&self) -> &DocumentObjectIdV1 {
        &self.object_id
    }
    /// Return the child category that determines hit testing and available edits.
    #[must_use]
    pub const fn kind(&self) -> StructureTargetKindV1 {
        self.kind
    }
    /// Return the issued scene bounds for highlighting the target.
    #[must_use]
    pub const fn bounds(&self) -> RenderInteractionBoundsV1 {
        self.bounds
    }
    fn hit(&self, x: f64, y: f64) -> bool {
        match &self.geometry {
            StructureInteractionGeometryV1::Atom { x: ax, y: ay } => {
                (x - ax).hypot(y - ay) <= HIT_SLOP_PT_V1
            }
            StructureInteractionGeometryV1::Bond { segments, hit_slop } => {
                segments.iter().any(|segment| {
                    segment_distance(x, y, *segment) <= hit_slop.max(segment.stroke_radius)
                })
            }
            StructureInteractionGeometryV1::DirectedStereoBondEnvelope => {
                self.bounds.contains_point(x, y)
            }
            StructureInteractionGeometryV1::CompactGroup => self.bounds.contains_point(x, y),
        }
    }
    fn fully_contained_by(&self, rectangle: RenderInteractionBoundsV1) -> bool {
        match &self.geometry {
            StructureInteractionGeometryV1::Atom { x, y } => {
                rectangle.left <= *x
                    && *x <= rectangle.right
                    && rectangle.top <= *y
                    && *y <= rectangle.bottom
            }
            StructureInteractionGeometryV1::Bond { segments, .. } => {
                segments.iter().all(|segment| {
                    rectangle.left + segment.stroke_radius <= segment.start_x
                        && segment.start_x <= rectangle.right - segment.stroke_radius
                        && rectangle.top + segment.stroke_radius <= segment.start_y
                        && segment.start_y <= rectangle.bottom - segment.stroke_radius
                        && rectangle.left + segment.stroke_radius <= segment.end_x
                        && segment.end_x <= rectangle.right - segment.stroke_radius
                        && rectangle.top + segment.stroke_radius <= segment.end_y
                        && segment.end_y <= rectangle.bottom - segment.stroke_radius
                })
            }
            StructureInteractionGeometryV1::DirectedStereoBondEnvelope => {
                self.bounds.contained_by(rectangle)
            }
            StructureInteractionGeometryV1::CompactGroup => self.bounds.contained_by(rectangle),
        }
    }
}

/// Opaque observation of renderable atom, bond, and compact-group targets.
#[derive(Clone, Debug)]
pub struct StructureInteractionObservationV1 {
    origin: u64,
    capability: u64,
    fence: DocumentFenceV1,
    targets: Vec<StructureInteractionTargetV1>,
}
impl StructureInteractionObservationV1 {
    /// Return the source snapshot fence for matching this observation to the canvas.
    #[must_use]
    pub const fn fence(&self) -> DocumentFenceV1 {
        self.fence
    }
    /// Borrow the targets in renderer source order.
    #[must_use]
    pub fn targets(&self) -> &[StructureInteractionTargetV1] {
        &self.targets
    }
}

/// Point, marquee, or clear query over an issued structural observation.
#[derive(Clone, Debug, PartialEq)]
pub enum StructureInteractionQueryV1 {
    /// Hit-test a scene point. Atom and compact-group hits take priority over bonds.
    Point {
        /// Finite scene x coordinate of the pointer in points.
        x: f64,
        /// Finite scene y coordinate of the pointer in points.
        y: f64,
        /// How to combine matched child targets with the previous selection.
        modifier: RenderInteractionModifierV1,
    },
    /// Match structural targets fully contained by the normalized rectangle.
    Marquee {
        /// Finite minimum scene x coordinate.
        left: f64,
        /// Finite minimum scene y coordinate.
        top: f64,
        /// Finite maximum scene x coordinate.
        right: f64,
        /// Finite maximum scene y coordinate.
        bottom: f64,
        /// How to combine contained child targets with the previous selection.
        modifier: RenderInteractionModifierV1,
    },
    /// Issue an empty structure selection without hit testing.
    Clear,
}

/// Opaque, one-molecule selection.  IDs are never caller-constructed at this boundary.
#[derive(Clone, Debug)]
pub struct StructureInteractionSelectionV1 {
    origin: u64,
    capability: u64,
    fence: DocumentFenceV1,
    targets: Vec<StructureInteractionTargetV1>,
}
impl StructureInteractionSelectionV1 {
    /// Return the snapshot fence under which the selected IDs are valid.
    #[must_use]
    pub const fn fence(&self) -> DocumentFenceV1 {
        self.fence
    }
    /// Borrow selected children in their renderer source order.
    #[must_use]
    pub fn targets(&self) -> &[StructureInteractionTargetV1] {
        &self.targets
    }
    /// Return whether there are no child targets to act on.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.targets.is_empty()
    }
}

/// Authoritative receipt for the one atomic direct-structure deletion.
#[derive(Clone, Debug)]
pub struct CommittedStructureDeletionV1 {
    result: SessionOperationResultV1,
    removed_atom_count: usize,
    removed_bond_count: usize,
    removed_compact_group_count: usize,
}
impl CommittedStructureDeletionV1 {
    /// Borrow the document operation result and updated observation.
    #[must_use]
    pub fn result(&self) -> &SessionOperationResultV1 {
        &self.result
    }
    /// Return the actual count of removed atoms.
    #[must_use]
    pub const fn removed_atom_count(&self) -> usize {
        self.removed_atom_count
    }
    /// Return the actual count of removed bonds, including bonds removed with a child.
    #[must_use]
    pub const fn removed_bond_count(&self) -> usize {
        self.removed_bond_count
    }
    /// Return the count of compact groups removed by this operation.
    #[must_use]
    pub const fn removed_compact_group_count(&self) -> usize {
        self.removed_compact_group_count
    }
}
impl RenderInteractionSelectionV1 {
    /// Borrow renderer-issued facts for the selected direct roots.
    #[must_use]
    pub fn roots(&self) -> &[RenderInteractionRootV1] {
        &self.roots
    }
    /// Return whether no top-level roots are selected.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.roots.is_empty()
    }
}

/// One-use root translation gesture with the captured selection, press, and snap policy.
#[derive(Debug)]
pub struct RenderInteractionTranslationGestureV1 {
    origin: u64,
    authoring_capability: ferrum_document::AuthoringCapabilityV1,
    selection: RenderInteractionSelectionV1,
    press_x: f64,
    press_y: f64,
    snap: RenderInteractionSnapV1,
}
/// Constrained scene displacement and translated bounds for drawing a drag overlay.
#[derive(Clone, Debug)]
pub struct RenderInteractionTranslationPreviewV1 {
    dx: f64,
    dy: f64,
    bounds: Vec<RenderInteractionBoundsV1>,
}
impl RenderInteractionTranslationPreviewV1 {
    /// Return the applied horizontal displacement in scene points.
    #[must_use]
    pub const fn dx(&self) -> f64 {
        self.dx
    }
    /// Return the applied vertical displacement in scene points.
    #[must_use]
    pub const fn dy(&self) -> f64 {
        self.dy
    }
    /// Borrow translated bounds in the order of the gesture's captured roots.
    #[must_use]
    pub fn bounds(&self) -> &[RenderInteractionBoundsV1] {
        &self.bounds
    }
}
/// Document operation result and source selection for a completed root translation.
#[derive(Clone, Debug)]
pub struct CommittedRenderInteractionTranslationV1 {
    changed: bool,
    result: SessionOperationResultV1,
    selection: RenderInteractionSelectionV1,
}
impl CommittedRenderInteractionTranslationV1 {
    /// Return whether the resolved translation has nonzero displacement.
    #[must_use]
    pub const fn changed(&self) -> bool {
        self.changed
    }
    /// Borrow the document result carrying the committed operation's observation.
    #[must_use]
    pub fn result(&self) -> &SessionOperationResultV1 {
        &self.result
    }
    /// Borrow the original fenced selection captured before applying the displacement.
    #[must_use]
    pub fn selection(&self) -> &RenderInteractionSelectionV1 {
        &self.selection
    }
}

/// Failure obtaining render evidence, resolving interaction, or committing an edit.
#[derive(Debug, Error, Eq, PartialEq)]
pub enum RenderInteractionErrorV1 {
    /// The document revision differs from the observation's revision.
    #[error("interaction observation is stale; refresh and restart")]
    StaleRevision,
    /// The current document digest differs from the observation's digest.
    #[error("interaction observation digest is stale; refresh and restart")]
    StaleDigest,
    /// The handle was issued by a different interaction session.
    #[error("interaction handle belongs to another session")]
    ForeignSession,
    /// The selection facts could not be validated against the requested operation.
    #[error("interaction selection is no longer current")]
    SelectionChanged,
    /// The operation requires at least one selected target.
    #[error("a selected renderable root is required")]
    EmptySelection,
    /// A pointer coordinate or computed grid displacement is nonfinite.
    #[error("pointer coordinates must be finite")]
    NonFinitePoint,
    /// The marquee contains nonfinite or reversed extents.
    #[error("marquee bounds must be finite and normalized")]
    InvalidRectangle,
    /// The requested durable root is absent from this observation.
    #[error("the named interaction root is not part of this observation")]
    NoTarget,
    /// A retained root has no renderer plan usable for authoring.
    #[error("one or more molecule roots are preserved but have no authorable render plan")]
    UnrenderableDepiction,
    /// Source identities do not resolve to a unique authorable root.
    #[error("the named molecule root is ambiguous in compatible CDML")]
    AmbiguousRootIdentifier,
    /// The requested presentation root is display-only.
    #[error("the named presentation root is display-only and cannot be moved")]
    DisplayOnly,
    /// The required observation, render plan, or geometry could not be obtained.
    #[error("could not obtain a coherent render-backed interaction observation")]
    Observation,
    /// The document session could not provide a snapshot or rejected the transaction.
    #[error("the document session rejected the authorized interaction commit")]
    SessionConflict,
    /// The renderer rejected the prospective translated document.
    #[error("the renderer rejected the prospective interaction document state")]
    RendererAdmission,
    /// The proposed structural deletion cannot produce an admitted depiction.
    #[error("the prospective structural deletion cannot be rendered")]
    UnrenderableCandidate,
    /// The selected children span multiple top-level molecules.
    #[error("structural selection cannot span more than one direct molecule")]
    CrossMoleculeSelection,
    /// The requested structural target could not be admitted for deletion.
    #[error("a structural target no longer belongs to the observed molecule")]
    UnsupportedTarget,
    /// Compact-group deletion requires exactly one selected compact group and no other targets.
    #[error("select exactly one compact group without atoms or bonds before deleting it")]
    InvalidCompactGroupDeletionSelection,
    /// The selected compact group's attachment topology failed deletion validation.
    #[error("the compact group deletion topology requires document repair before retry")]
    InvalidCompactGroupDeletionTopology,
}

/// Owns the live document session and issues renderer-backed interaction handles.
#[derive(Debug)]
pub struct RenderInteractionSessionV1 {
    session: DocumentSession,
    origin: u64,
}

#[path = "render_interaction_helpers_v1.rs"]
mod render_interaction_helpers_v1;
#[path = "render_interaction_session_v1.rs"]
mod render_interaction_session_v1;
#[path = "root_translation_interaction_v1.rs"]
mod root_translation_interaction_v1;

use render_interaction_helpers_v1::*;

#[cfg(test)]
#[path = "render_interaction_tests_v1.rs"]
mod render_interaction_tests_v1;
