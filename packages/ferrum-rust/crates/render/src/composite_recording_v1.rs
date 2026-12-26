//! Owned paint-only recording of one authenticated document composite.
//!
//! This is an internal desktop seam, not a stable Ferrum wire, CLI, or binding API.

use thiserror::Error;

use crate::{
    BatchSpace, PositiveFinite, RenderPaintV3, RenderPoint, RenderProvenance, RenderTarget,
    RenderViewportV1,
};

mod recording_sink;

#[cfg(test)]
pub(crate) use recording_sink::RecordingSink;
pub use recording_sink::record_document_render_composite_v1;

/// Caller-owned structural limits for one composite recording.
///
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CompositeRecordingBudgetV1 {
    /// Maximum number of direct document roots recorded on the page.
    pub max_roots: usize,
    /// Maximum number of retained molecule batches and direct replacement groups combined.
    pub max_target_groups: usize,
    /// Maximum number of lexical and paint events retained.
    pub max_events: usize,
    /// Maximum number of retained path commands across all paint events.
    pub max_path_commands: usize,
    /// Maximum number of simultaneously saved transforms.
    pub max_transform_depth: usize,
    /// Maximum cumulative number of document text and text operation scopes opened.
    pub max_text_scopes: usize,
}

/// One resource that can reject a bounded recording.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CompositeRecordingResourceV1 {
    /// Direct document root scopes.
    Roots,
    /// Molecule batches and direct replacement groups.
    TargetGroups,
    /// All recorded scope, transform, and paint events.
    Events,
    /// Commands in paths retained for replay.
    PathCommands,
    /// Simultaneous levels of transform saving.
    TransformDepth,
    /// Cumulative document text and text operation scopes.
    TextScopes,
}

/// Typed recording failures; no partial record is returned.
#[derive(Debug, Error, Eq, PartialEq)]
pub enum CompositeRecordingErrorV1 {
    /// The measured work or paint index exceeded its integer representation.
    #[error("composite recording {resource:?} counter overflowed")]
    CounterOverflow {
        /// Resource being counted when the overflow occurred.
        resource: CompositeRecordingResourceV1,
    },
    /// A caller-supplied recording limit was exceeded.
    #[error("composite recording exceeded its {resource:?} budget")]
    BudgetExceeded {
        /// Resource whose measured use exceeded its budget.
        resource: CompositeRecordingResourceV1,
    },
    /// Storage could not be reserved for replay data.
    #[error("could not allocate composite recording storage for {resource:?}")]
    ResourceExhausted {
        /// Resource for which a reservation failed.
        resource: CompositeRecordingResourceV1,
    },
    /// Lowering failed to traverse the authenticated replacement composite.
    #[error("authenticated composite could not be lowered")]
    InvalidComposite,
    /// Lowering produced invalid geometry, glyphs, or scope transitions.
    #[error("composite recording stream violated its lexical grammar")]
    InvalidStream,
}

/// Private lowering context retained without inferring root content from paint.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CompositeRootKindV1 {
    /// A molecule root containing retained or replaced target groups.
    Molecule,
    /// A document text root with glyph outlines and optional background paint.
    Text,
    /// A document vector root with path or ellipse paint.
    Vector,
}

/// Explicit fill rule, including the nonzero rule used by non-vector paint.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CompositeFillRuleV1 {
    /// Fills regions with a nonzero signed winding count.
    NonZero,
    /// Fills regions with an odd crossing count.
    EvenOdd,
}

/// Explicit stroke cap.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CompositeLineCapV1 {
    /// Ends an open stroke at its endpoint.
    Butt,
    /// Extends an open stroke with a semicircular cap.
    Round,
}

/// Explicit stroke join.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CompositeLineJoinV1 {
    /// Extends adjoining stroke edges to their intersection, subject to the miter limit.
    Miter,
}

/// Owned explicit fill profile.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CompositeFillV1 {
    paint: RenderPaintV3,
    rule: CompositeFillRuleV1,
}

impl CompositeFillV1 {
    /// Returns the fill paint copied from the lowered primitive.
    #[must_use]
    pub const fn paint(&self) -> &RenderPaintV3 {
        &self.paint
    }
    /// Returns the rule for classifying the interior of the path.
    #[must_use]
    pub const fn rule(&self) -> CompositeFillRuleV1 {
        self.rule
    }
}

/// Owned explicit stroke profile.
#[derive(Clone, Debug, PartialEq)]
pub struct CompositeStrokeV1 {
    paint: RenderPaintV3,
    width: PositiveFinite,
    cap: CompositeLineCapV1,
    join: CompositeLineJoinV1,
    miter_limit: f64,
}

impl CompositeStrokeV1 {
    /// Returns the outline paint copied from the lowered primitive.
    #[must_use]
    pub const fn paint(&self) -> &RenderPaintV3 {
        &self.paint
    }
    /// Returns the outline width in scene units.
    #[must_use]
    pub const fn width(&self) -> PositiveFinite {
        self.width
    }
    /// Returns the endpoint treatment for open strokes.
    #[must_use]
    pub const fn cap(&self) -> CompositeLineCapV1 {
        self.cap
    }
    /// Returns the join at consecutive stroke segments.
    #[must_use]
    pub const fn join(&self) -> CompositeLineJoinV1 {
        self.join
    }
    /// Returns the limit ratio used by the miter join.
    #[must_use]
    pub const fn miter_limit(&self) -> f64 {
        self.miter_limit
    }
}

/// Owned explicit path style.
#[derive(Clone, Debug, PartialEq)]
pub struct CompositeStyleV1 {
    fill: Option<CompositeFillV1>,
    stroke: Option<CompositeStrokeV1>,
}

impl CompositeStyleV1 {
    /// Returns the optional interior fill profile.
    #[must_use]
    pub const fn fill(&self) -> Option<&CompositeFillV1> {
        self.fill.as_ref()
    }
    /// Returns the optional outline profile.
    #[must_use]
    pub const fn stroke(&self) -> Option<&CompositeStrokeV1> {
        self.stroke.as_ref()
    }
}

/// The restricted path grammar consumable by a desktop painter.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CompositePathCommandV1 {
    /// Starts a new subpath at the supplied point.
    MoveTo(RenderPoint),
    /// Draws a straight segment from the current point to the supplied point.
    LineTo(RenderPoint),
    /// Draws a cubic Bezier segment from the current point.
    CubicTo {
        /// The first cubic control point.
        control_1: RenderPoint,
        /// The second cubic control point.
        control_2: RenderPoint,
        /// The endpoint of the cubic segment.
        end: RenderPoint,
    },
    /// Closes the current subpath to its first point.
    Close,
}

/// One paint-event category with its source-backed z fact when applicable.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CompositePaintKindV1 {
    /// Stroke lowered from a molecule line operation.
    MoleculeLine {
        /// Source operation's z order within its molecule batch.
        z: i32,
    },
    /// Paint lowered from a molecule scene path.
    MoleculePath {
        /// Source operation's z order within its molecule batch.
        z: i32,
    },
    /// Rectangle lowered from a molecule label mask.
    MoleculeMask {
        /// Source operation's z order within its molecule batch.
        z: i32,
    },
    /// Paint lowered from a molecule ellipse operation.
    MoleculeEllipse {
        /// Source operation's z order within its molecule batch.
        z: i32,
    },
    /// Glyph outline lowered from a molecule text operation.
    MoleculeText {
        /// Source operation's z order within its molecule batch.
        z: i32,
    },
    /// Background rectangle painted beneath a document text root.
    DocumentTextBackground,
    /// Path paint authored on a document vector root.
    DocumentVectorPath,
    /// Ellipse paint authored on a document vector root.
    DocumentVectorEllipse,
    /// Ordinary line paint from a selected direct Haworth replacement.
    DirectGlycosidicOrdinary,
    /// Front-edge stroke paint from a selected direct Haworth replacement.
    DirectGlycosidicQ1,
    /// Directed front-shoulder wedge from a selected direct Haworth replacement.
    DirectGlycosidicW1,
}

/// One owned lexical event. RenderPaintV3 primitives carry monotonic `paint_index`.
#[derive(Clone, Debug, PartialEq)]
pub enum CompositeRecordingEventV1 {
    /// Opens the recording's only page before any root scopes.
    PageBegin {
        /// Page extents in document scene coordinates.
        viewport: RenderViewportV1,
        /// Revision and digest shared by the established plan and direct replacement.
        provenance: RenderProvenance,
    },
    /// Opens a direct root in document paint order.
    RootBegin {
        /// Durable identity of the painted document root.
        document_object_id: ferrum_document_projection::DocumentObjectIdV1,
        /// Root's position in the authenticated document paint sequence.
        paint_order: u32,
        /// Lowered root kind supplied by the draw stream.
        kind: CompositeRootKindV1,
    },
    /// Closes the current root after all of its nested scopes and transforms.
    RootEnd,
    /// Opens one retained or replaced target group in a molecule root.
    TargetBegin {
        /// Durable target of a retained batch. A direct replacement group carries no target.
        target: Option<RenderTarget>,
        /// Batch coordinate frame. Direct replacement groups use scene coordinates.
        space: Option<BatchSpace>,
        /// Whether the group carries direct Haworth replacement paint.
        direct: bool,
    },
    /// Closes the current molecule target group and its local paint scope.
    TargetEnd,
    /// Opens the text scope within a document text root.
    DocumentTextBegin,
    /// Closes the document text scope after its glyph operations.
    DocumentTextEnd,
    /// Opens a text operation within a document text or molecule target scope.
    TextOperationBegin {
        /// Source text operation's z order within its containing scope.
        z: i32,
        /// Paint shared by the operation's subsequently emitted glyph outlines.
        paint: RenderPaintV3,
    },
    /// Closes the text operation after its last glyph outline.
    TextOperationEnd,
    /// Pushes the current transform onto the replay stack.
    Save,
    /// Adds a translation inside the currently saved transform scope.
    Translate {
        /// Translation offset in scene units.
        point: RenderPoint,
    },
    /// Pops the transform saved most recently.
    Restore,
    /// Paints a rectangle in the active coordinate frame.
    FillRect {
        /// Top-left corner in the active coordinate frame.
        origin: RenderPoint,
        /// Horizontal extent in scene units.
        width: PositiveFinite,
        /// Vertical extent in scene units.
        height: PositiveFinite,
        /// Solid interior paint.
        paint: RenderPaintV3,
        /// Lowered operation that supplied the rectangle.
        kind: CompositePaintKindV1,
        /// Zero-based paint order among all recorded primitives.
        paint_index: u64,
    },
    /// Paints an explicit path in the active coordinate frame.
    Path {
        /// Commands defining subpaths in replay order.
        commands: Vec<CompositePathCommandV1>,
        /// Fill and outline profiles to apply to the path.
        style: CompositeStyleV1,
        /// Lowered operation that supplied the path.
        kind: CompositePaintKindV1,
        /// Zero-based paint order among all recorded primitives.
        paint_index: u64,
    },
    /// Paints an ellipse in the active coordinate frame.
    Ellipse {
        /// Center in the active coordinate frame.
        center: RenderPoint,
        /// Radius along the ellipse's local x axis, in scene units.
        radius_x: PositiveFinite,
        /// Radius along the ellipse's local y axis, in scene units.
        radius_y: PositiveFinite,
        /// Rotation of the ellipse about its center, in scene degrees.
        rotation_degrees: f64,
        /// Fill and outline profiles to apply to the ellipse.
        style: CompositeStyleV1,
        /// Lowered operation that supplied the ellipse.
        kind: CompositePaintKindV1,
        /// Zero-based paint order among all recorded primitives.
        paint_index: u64,
    },
    /// Closes the page after all root scopes have ended.
    PageEnd,
}

/// Owned whole-document paint recording for one exact authenticated composite.
#[derive(Clone, Debug, PartialEq)]
pub struct CompositeRecordingV1 {
    provenance: RenderProvenance,
    events: Vec<CompositeRecordingEventV1>,
}

impl CompositeRecordingV1 {
    /// Returns the authenticated source revision and digest of the recording.
    #[must_use]
    pub const fn provenance(&self) -> RenderProvenance {
        self.provenance
    }
    /// Returns lexical and paint events in replay order, including the page delimiters.
    #[must_use]
    pub fn events(&self) -> &[CompositeRecordingEventV1] {
        &self.events
    }
}
