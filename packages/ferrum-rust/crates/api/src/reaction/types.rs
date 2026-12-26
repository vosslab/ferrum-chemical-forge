//! Wire and frame types for reaction animation.

use std::fmt;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Schema identifier required by a version-one reaction document.
pub const REACTION_SCHEMA_V1: &str = "ferrum-reaction-v1";

/// A reaction animation script and the initial CDML snapshot it acts on.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReactionDocument {
    /// Version of this reaction document's wire format.
    #[schemars(extend("const" = REACTION_SCHEMA_V1))]
    pub schema: String,
    /// Complete starting document encoded as CDML text.
    pub document: String,
    /// Output canvas shared by every frame.
    #[serde(default)]
    pub canvas: ReactionCanvas,
    /// Playback and export settings.
    #[serde(default)]
    pub timing: ReactionTiming,
    /// Successive transitions applied in order.
    pub steps: Vec<ReactionStep>,
    /// Halos displayed throughout the reaction while their targets exist.
    #[serde(default)]
    pub highlights: Vec<Highlight>,
}

/// Pixel dimensions and background of the output canvas.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct ReactionCanvas {
    /// Canvas width in pixels.
    pub width: u32,
    /// Canvas height in pixels.
    pub height: u32,
    /// Opaque `#rgb` or `#rrggbb` background with at least 5.5:1 contrast against black.
    pub background: String,
}

impl Default for ReactionCanvas {
    fn default() -> Self {
        Self {
            width: 1280,
            height: 640,
            background: "#ffffff".to_owned(),
        }
    }
}

/// Frame rate and final hold for playback and export.
#[derive(Clone, Copy, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct ReactionTiming {
    /// Frames per second for animation export.
    pub fps: u32,
    /// Time to hold the final state after the last step ends, in milliseconds.
    pub end_hold_ms: u32,
}

impl Default for ReactionTiming {
    fn default() -> Self {
        Self {
            fps: 25,
            end_hold_ms: 1000,
        }
    }
}

/// Changes and overlays for one interval of the reaction timeline.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReactionStep {
    /// Length of this interval in milliseconds.
    pub duration_ms: u32,
    /// Graph changes committed at the end of this interval.
    #[serde(default)]
    pub edits: Vec<Edit>,
    /// Motion from the previous endpoint to the next.
    #[serde(default)]
    pub motions: Vec<Motion>,
    /// Additional halos from this step's start until its edits commit.
    #[serde(default)]
    pub highlights: Vec<Highlight>,
    /// Curved electron arrows from this step's start until its edits commit.
    #[serde(default)]
    pub arrows: Vec<ElectronArrow>,
}

/// Stable atom identity in the form `molecule_id/atom_id`.
#[derive(
    Clone, Debug, Deserialize, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(transparent)]
pub struct AtomId(
    /// The qualified CDML atom identifier.
    pub String,
);

impl AtomId {
    /// Borrow the qualified CDML atom identifier.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for AtomId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// The two atom identities of an undirected bond. Selectors accept either order.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct BondRef {
    /// One atom of the bond.
    pub a: AtomId,
    /// The other atom of the bond.
    pub b: AtomId,
}

/// A two-dimensional point or vector in document coordinates.
#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Point {
    /// Horizontal component.
    pub x: f64,
    /// Vertical component.
    pub y: f64,
}

/// A graph change to commit at a step boundary.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Edit {
    /// Remove an existing bond.
    BreakBond {
        /// Bond to remove.
        bond: BondRef,
    },
    /// Add a bond between two existing atoms.
    FormBond {
        /// Atom pair to connect.
        bond: BondRef,
        /// Bond order to create (1, 2, or 3).
        order: u8,
    },
    /// Set the order of an existing bond.
    SetBondOrder {
        /// Bond to update.
        bond: BondRef,
        /// Replacement bond order (1, 2, or 3).
        order: u8,
    },
    /// Set an atom's formal charge.
    SetCharge {
        /// Atom to update.
        atom: AtomId,
        /// Replacement formal charge in elementary charge units.
        charge: i32,
    },
}

/// Atom motion during a reaction step.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Motion {
    /// Move one atom to an absolute position.
    MoveAtom {
        /// Atom to move.
        atom: AtomId,
        /// Absolute destination in document coordinates.
        to: Point,
        /// Absolute quadratic Bézier control point. Omit for straight motion.
        control: Option<Point>,
    },
    /// Translate a group by the same displacement.
    TranslateGroup {
        /// Atoms to move together.
        atoms: Vec<AtomId>,
        /// Final displacement of each atom.
        by: Point,
        /// Quadratic Bézier control displacement from each start. Omit for straight motion.
        control: Option<Point>,
    },
    /// Rotate a group about a fixed point.
    RotateGroup {
        /// Atoms to rotate together.
        atoms: Vec<AtomId>,
        /// Fixed center in document coordinates.
        center: Point,
        /// Signed rotation angle in degrees.
        degrees: f64,
    },
}

/// A colored halo on an atom or bond.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Highlight {
    /// Highlight an atom.
    Atom {
        /// Atom to highlight.
        atom: AtomId,
        /// Opaque `#rgb` or `#rrggbb` color with at least 5.5:1 contrast against black.
        color: String,
    },
    /// Highlight a bond.
    Bond {
        /// Bond to highlight.
        bond: BondRef,
        /// Opaque `#rgb` or `#rrggbb` color with at least 5.5:1 contrast against black.
        color: String,
    },
}

/// Starting anchor of a curved electron arrow.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ArrowSource {
    /// Start at an atom or an electron-pair mark on it.
    Atom {
        /// Atom bearing the source.
        atom: AtomId,
        /// Local electron-pair mark ID, when the arrow starts at a specific mark.
        mark: Option<String>,
    },
    /// Start at an existing bond.
    Bond {
        /// Bond supplying the electron pair.
        bond: BondRef,
    },
}

/// Ending anchor of a curved electron arrow.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ArrowTarget {
    /// End at an atom.
    Atom {
        /// Atom receiving the electron pair.
        atom: AtomId,
    },
    /// End at an existing bond.
    Bond {
        /// Bond receiving the electron pair.
        bond: BondRef,
    },
    /// End between two atoms whose bond forms during this step.
    FormingBond {
        /// Atom pair that receives the electron pair.
        bond: BondRef,
    },
}

/// A curved arrow showing electron flow in a reaction step.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ElectronArrow {
    /// Starting anchor.
    pub from: ArrowSource,
    /// Ending anchor.
    pub to: ArrowTarget,
    /// Absolute quadratic Bézier control point in document coordinates.
    pub control: Point,
}

/// Atom facts owned by a reaction frame.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct FrameAtom {
    /// Identity that persists through the reaction.
    pub id: AtomId,
    /// Element symbol.
    pub element: String,
    /// Explicit count of hydrogens represented by an attached label, when specified.
    pub explicit_hydrogens: Option<u32>,
    /// Formal charge in elementary charge units.
    pub charge: i32,
    /// Isotope mass number, when specified.
    pub isotope: Option<u32>,
    /// Position in document coordinates.
    pub position: Point,
    /// Electron-pair marks attached to this atom.
    pub marks: Vec<FrameMark>,
    /// Side on which to draw the attached hydrogen label, when present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hydrogen_side: Option<HydrogenSide>,
}

/// Placement of an attached hydrogen label relative to the element symbol.
#[derive(Clone, Copy, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum HydrogenSide {
    /// Place the label to the left of the element symbol.
    Left,
    /// Place the label to the right of the element symbol.
    Right,
}

/// An electron-pair mark attached to an atom.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct FrameMark {
    /// Stable identifier local to the atom.
    pub id: String,
    /// Displacement from the atom center, in document coordinates.
    pub offset: Point,
    /// Mark size in document units.
    pub size: f64,
    /// Mark stroke width in document units.
    pub stroke_width: f64,
    /// Draw the pair as two dots.
    pub dotted: bool,
}

/// Bond facts owned by a reaction frame.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct FrameBond {
    /// Atoms connected by this bond.
    pub bond: BondRef,
    /// Bond order at this instant.
    pub order: u8,
}

/// Axis-aligned bounds in document coordinates.
#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct FrameBounds {
    /// Minimum horizontal and vertical coordinates.
    pub min: Point,
    /// Maximum horizontal and vertical coordinates.
    pub max: Point,
}

/// An owned reaction state at one point on the timeline.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReactionFrame {
    /// Elapsed time since the reaction began, in milliseconds.
    pub at_ms: u32,
    /// Canvas for rendering the frame.
    pub canvas: ReactionCanvas,
    /// Atoms present in the frame.
    pub atoms: Vec<FrameAtom>,
    /// Bonds present in the frame.
    pub bonds: Vec<FrameBond>,
    /// Halos visible in the frame.
    pub highlights: Vec<Highlight>,
    /// Electron arrows visible in the frame.
    pub arrows: Vec<ElectronArrow>,
    /// Tight bounds of the atom centers in document coordinates.
    pub bounds: FrameBounds,
}

/// A validated reaction and its states at the start and after each step.
#[derive(Clone, Debug, PartialEq)]
pub struct PreparedReaction {
    pub(crate) input: ReactionDocument,
    pub(crate) endpoints: Vec<ReactionFrame>,
}

impl PreparedReaction {
    /// Borrow the admitted reaction document with normalized colors.
    #[must_use]
    pub fn input(&self) -> &ReactionDocument {
        &self.input
    }

    /// Borrow the initial frame followed by the frame after each step.
    #[must_use]
    pub fn endpoints(&self) -> &[ReactionFrame] {
        &self.endpoints
    }

    /// Return the total playback time in milliseconds, including the final hold.
    #[must_use]
    pub fn duration_ms(&self) -> u32 {
        let last_endpoint_ms = self.endpoints.last().map_or(0, |frame| frame.at_ms);
        last_endpoint_ms + self.input.timing.end_hold_ms
    }
}
