//! Wire and frame types for reaction animation.

use std::{collections::BTreeMap, fmt};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Schema identifier required by a version-two reaction document.
pub const REACTION_SCHEMA_V2: &str = "ferrum-reaction-v2";

/// A reaction animation script and its initial chemical structure.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReactionDocument {
    /// Version of this reaction document's wire format.
    #[schemars(extend("const" = REACTION_SCHEMA_V2))]
    pub schema: String,
    /// Source for the initial structure. CDML stays in a separate file.
    pub initial: StructureSource,
    /// Connected groups drawn as bold abbreviations throughout playback.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub entities: Vec<ReactionEntity>,
    /// Molecule names visible from the initial pose until a step replaces them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub molecule_names: Vec<ReactionMoleculeName>,
    /// Output canvas shared by every frame.
    #[serde(default)]
    pub canvas: ReactionCanvas,
    /// Playback and export settings.
    #[serde(default)]
    pub timing: ReactionTiming,
    /// Successive transitions applied in order.
    pub steps: Vec<ReactionStep>,
    /// Regions and halos shown while their targets exist, including the final hold.
    #[serde(default)]
    pub highlights: Vec<Highlight>,
}

impl ReactionDocument {
    /// Initial and target structures in playback order, including repeated sources.
    pub fn structures(&self) -> impl Iterator<Item = &StructureSource> {
        std::iter::once(&self.initial).chain(self.steps.iter().filter_map(|step| step.to.as_ref()))
    }
}

/// A molecule name positioned independently of the chemical graph.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReactionMoleculeName {
    /// Text shown at the specified canvas position.
    pub text: String,
    /// Horizontal center of the molecule name in canvas points.
    pub x: f64,
    /// Text baseline in canvas points, measured from the top.
    pub y: f64,
    /// Font size in points.
    #[schemars(extend("exclusiveMinimum" = 0))]
    pub size: f64,
    /// Opaque foreground color in `#rgb` or `#rrggbb` notation.
    #[serde(default = "default_molecule_name_color")]
    pub color: String,
}

fn default_molecule_name_color() -> String {
    "#172e42".to_owned()
}

/// A display abbreviation attached to one persistent atom in the chemical graph.
///
/// The anchor and members must form a connected group at every endpoint.
/// Each atom can belong to only one group. The drawing hides members and
/// internal bonds, while the sampled graph keeps all original atoms and bonds.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReactionEntity {
    /// Bold label of 1 to 12 ASCII letters, digits or hyphens starting with a letter.
    /// The renderer adds the group's net formal charge as a superscript.
    #[schemars(regex(pattern = r"^[A-Za-z][A-Za-z0-9-]{0,11}$"))]
    pub label: String,
    /// Sole attachment site for bonds outside the group.
    pub anchor: AtomId,
    /// Additional atoms included in the abbreviation, excluding the anchor.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub members: Vec<AtomId>,
}

/// Canvas dimensions in points and background color. Raster export uses one pixel per point.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct ReactionCanvas {
    /// Canvas width in points.
    pub width: u32,
    /// Canvas height in points.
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

/// Changes, structure targets, and overlays for one interval of the reaction timeline.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReactionStep {
    /// Length of this interval in milliseconds.
    pub duration_ms: u32,
    /// Optional target structure at the end of this interval.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<StructureSource>,
    /// Persistent initial-to-target atom mapping for a targeted transition.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub atom_map: BTreeMap<AtomId, AtomId>,
    /// Timed atom paths that override generated trajectories.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub paths: Vec<AtomPath>,
    /// Choreography controls for generated motion and changing bonds.
    #[serde(default)]
    pub animation: Animation,
    /// Graph changes committed at the step's chemistry commit time.
    #[serde(default)]
    pub edits: Vec<Edit>,
    /// Replacement molecule names at the chemistry commit. An empty list clears them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub molecule_names: Option<Vec<ReactionMoleculeName>>,
    /// Motion from the previous endpoint to the next.
    #[serde(default)]
    pub motions: Vec<Motion>,
    /// Additional regions and halos from the start of this step up to its endpoint.
    #[serde(default)]
    pub highlights: Vec<Highlight>,
    /// Curved electron arrows shown while this step is active.
    #[serde(default)]
    pub arrows: Vec<ElectronArrow>,
}

impl ReactionStep {
    /// Return the step-relative millisecond at which chemistry commits.
    #[must_use]
    pub fn commit_ms(&self) -> u32 {
        self.animation
            .commit_ms
            .unwrap_or(match self.animation.style {
                AnimationStyle::Instant => self.duration_ms,
                AnimationStyle::Auto | AnimationStyle::Energetic | AnimationStyle::Smooth => {
                    self.duration_ms / 2
                }
            })
    }
}

/// One complete chemical drawing used by an animation endpoint.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(untagged, deny_unknown_fields)]
pub enum StructureSource {
    /// A CDML file relative to the animation script.
    Cdml {
        /// Relative path to an authored CDML drawing.
        cdml_file: String,
    },
    /// A SMILES string decoded by the trusted chemistry engine.
    Smiles {
        /// Chemical structure encoded as SMILES.
        smiles: String,
    },
}

/// One explicitly timed spatial route for a persistent atom.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AtomPath {
    /// Persistent atom identity to move.
    pub atom: AtomId,
    /// Ordered positions relative to this step's start.
    pub waypoints: Vec<Waypoint>,
}

/// One point on an authored atom route.
#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Waypoint {
    /// Milliseconds after this step starts.
    pub at_ms: u32,
    /// Absolute horizontal coordinate in points.
    pub x: f64,
    /// Absolute vertical coordinate in points.
    pub y: f64,
}

/// Visual behavior around a changing chemical structure.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AnimationStyle {
    /// Select energetic chemistry or smooth position-only motion during preparation.
    #[default]
    Auto,
    /// Compression and release with a burst on cleavage and a rotating ice
    /// helix on formation. Order changes alone have no accent.
    Energetic,
    /// Smooth endpoint interpolation without reaction effects.
    Smooth,
    /// Movement and chemistry occur at the step endpoint.
    Instant,
}

/// Presentation style for the primary break and join of an energetic step.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BlastStyle {
    /// Compact break burst and ordinary join helix.
    #[default]
    Burst,
    /// Forked lightning burst and a larger join helix.
    Lightning,
    /// Cartoon explosion and a larger join helix.
    Tnt,
}

impl BlastStyle {
    fn is_burst(&self) -> bool {
        *self == Self::Burst
    }
}

/// Per-step controls for automatically generated choreography.
#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Animation {
    /// Generated reaction motion style.
    pub style: AnimationStyle,
    /// Strength from 0 to 1, defaulting to 1. Zero suppresses energetic
    /// fragment offsets and accents while retaining the stroke easing.
    #[schemars(extend("minimum" = 0.0, "maximum" = 1.0))]
    pub intensity: f64,
    /// Optional dramatic style for the primary break and join.
    #[serde(skip_serializing_if = "BlastStyle::is_burst")]
    pub blast: BlastStyle,
    /// Optional step-relative chemistry commit time.
    pub commit_ms: Option<u32>,
}

impl Default for Animation {
    fn default() -> Self {
        Self {
            style: AnimationStyle::Auto,
            intensity: 1.0,
            blast: BlastStyle::default(),
            commit_ms: None,
        }
    }
}

impl Animation {
    pub(super) fn uses_dramatic_blast(self) -> bool {
        self.style == AnimationStyle::Energetic && self.intensity > 0.0 && !self.blast.is_burst()
    }

    pub(super) fn resolve_default_style(&mut self, changes_chemistry: bool) {
        if self.style == AnimationStyle::Auto {
            self.style = if changes_chemistry {
                AnimationStyle::Energetic
            } else {
                AnimationStyle::Smooth
            };
        }
    }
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

pub(super) type BondKey<'a> = (&'a AtomId, &'a AtomId);

impl BondRef {
    /// Match connectivity without changing the endpoints of a directed drawing.
    pub(super) fn key(&self) -> BondKey<'_> {
        ((&self.a).min(&self.b), (&self.a).max(&self.b))
    }
}

/// A two-dimensional point or vector in points.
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
        /// Absolute destination in points.
        to: Point,
        /// Absolute quadratic Bézier control point. Omit for straight motion.
        control: Option<Point>,
    },
    /// Translate a group by the same displacement.
    TranslateGroup {
        /// Explicit atoms, or one anchor selecting its conserved fragment.
        atoms: MotionAtoms,
        /// Final displacement of each atom.
        by: Point,
        /// Quadratic Bézier control displacement from each start. Omit for straight motion.
        control: Option<Point>,
    },
    /// Rotate a group about a fixed point.
    RotateGroup {
        /// Explicit atoms, or one anchor selecting its conserved fragment.
        atoms: MotionAtoms,
        /// Fixed center in points.
        center: Point,
        /// Signed rotation angle in degrees.
        degrees: f64,
    },
}

/// An explicit motion group or the retained fragment containing one atom.
///
/// A fragment is expanded during reaction preparation using bonds that exist at
/// both ends of the step. The stored prepared step therefore retains only
/// explicit atom identities for sampling and validation.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(untagged, deny_unknown_fields)]
pub enum MotionAtoms {
    /// Atoms selected directly by their persistent identifiers.
    Atoms(Vec<AtomId>),
    /// The conserved bonded fragment containing this persistent atom.
    Fragment {
        /// An atom in the fragment to move.
        fragment: AtomId,
    },
}

impl From<Vec<AtomId>> for MotionAtoms {
    fn from(atoms: Vec<AtomId>) -> Self {
        Self::Atoms(atoms)
    }
}

impl MotionAtoms {
    /// Return the resolved atoms when this selection is explicit.
    #[must_use]
    pub(super) fn explicit(&self) -> Option<&[AtomId]> {
        match self {
            Self::Atoms(atoms) => Some(atoms),
            Self::Fragment { .. } => None,
        }
    }
}

/// A colored region or halo behind the chemical drawing.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Highlight {
    /// A closed polygon that translates with its anchor without rotating.
    /// All vertices must stay on the canvas. Regions are drawn behind accents and halos.
    Region {
        /// Visible anchor, which can be an entity anchor but cannot be a hidden member.
        atom: AtomId,
        /// Ordered list of 3 to 32 integer offsets `[dx, dy]` in points from the atom.
        /// Positive values point right and down.
        #[schemars(length(min = 3, max = 32))]
        offsets: Vec<[i32; 2]>,
        /// Opaque `#rgb` or `#rrggbb` fill with at least 5.5:1 contrast against black.
        color: String,
    },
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
    /// Absolute quadratic Bézier control point in points.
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
    /// Position in points.
    pub position: Point,
    /// Electron-pair marks attached to this atom.
    pub marks: Vec<FrameMark>,
    /// Side on which to draw the attached hydrogen label, when present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hydrogen_side: Option<HydrogenSide>,
    /// Fixed part of an entity name centered at this atom throughout playback.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entity_attachment: Option<ferrum_render::ReactionEntityAttachment>,
}

/// Placement of an attached hydrogen label relative to the element symbol.
#[derive(Clone, Copy, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum HydrogenSide {
    /// Place the label to the left of the element symbol.
    Left,
    /// Place the label to the right of the element symbol.
    Right,
    /// Place the label above the element symbol.
    Above,
    /// Place the label below the element symbol.
    Below,
}

/// An electron-pair mark attached to an atom.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct FrameMark {
    /// Stable identifier local to the atom.
    pub id: String,
    /// Displacement from the atom center in points.
    pub offset: Point,
    /// Mark size in points.
    pub size: f64,
    /// Mark stroke width in points.
    pub stroke_width: f64,
    /// Draw the pair as two dots.
    pub dotted: bool,
}

/// Depth cue on an edge of a projected Haworth ring.
#[derive(Clone, Copy, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum HaworthEdge {
    /// Ordinary rear ring edge.
    Back,
    /// Shoulder directed from its narrow end toward the foreground.
    FrontWedge,
    /// Heavy single bond nearest the viewer. It can split or join at the center.
    FrontStroke,
}

/// Bond facts owned by a reaction frame.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct FrameBond {
    /// Atoms connected by this bond.
    pub bond: BondRef,
    /// Bond order at this instant.
    pub order: u8,
    /// Ring depth is independent of chemical stereochemistry.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub haworth: Option<HaworthEdge>,
}

/// Visible transition state for one bond during an active reaction step.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct BondTransition {
    /// Persistent atom pair whose visible stroke is changing.
    pub bond: BondRef,
    /// Bond order before the chemistry commit, or zero for a forming bond.
    pub from_order: u8,
    /// Bond order after the chemistry commit, or zero for a breaking bond.
    pub to_order: u8,
    /// Normalized transition progress from zero through one.
    pub progress: f64,
}

/// A brief visual cue at the midpoint of two atoms, even after their bond is gone.
///
/// Sampling generates these cues for energetic breaks and joins. The phase
/// follows the visible stroke, which can lead or lag the chemistry commit
/// during hydrogen transfer. Look up both IDs in the frame's atoms.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct BondAccent {
    /// Persistent endpoints of the changing bond.
    pub bond: BondRef,
    /// Direction and shape of the cue.
    pub phase: AccentPhase,
    /// Style of the break burst or join helix.
    #[serde(default, skip_serializing_if = "BlastStyle::is_burst")]
    pub blast: BlastStyle,
    /// Fraction of this phase elapsed, from zero to one. The opening flash
    /// stays at zero until the old stroke disappears.
    pub progress: f64,
    /// Effective strength, from zero to one. Lightning and TNT grow with the
    /// opening gap before reaching the authored strength.
    pub intensity: f64,
}

/// Presentation phases of energetic bond changes.
#[derive(Clone, Copy, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AccentPhase {
    /// Outward burst on a break. Lightning and TNT start in the opening gap.
    Burst,
    /// A pale helix tightens along the approaching atoms' axis. It can
    /// precede the bond's appearance in the committed graph.
    Gather,
    /// Glint on the connected stroke.
    Snap,
}

/// Axis-aligned bounds in points.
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
    /// Abbreviations for display. Atoms and bonds retain their original chemistry.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub entities: Vec<ReactionEntity>,
    /// Molecule names visible at this timestamp.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub molecule_names: Vec<ReactionMoleculeName>,
    /// Elapsed time since the reaction began, in milliseconds.
    pub at_ms: u32,
    /// Canvas for rendering the frame.
    pub canvas: ReactionCanvas,
    /// Atom label font size in points, fixed for the whole reaction.
    #[schemars(extend("exclusiveMinimum" = 0))]
    pub label_size: f64,
    /// Atoms present in the frame.
    pub atoms: Vec<FrameAtom>,
    /// Bonds present in the frame.
    pub bonds: Vec<FrameBond>,
    /// Configured centers and alkenes, relative to persistent atom IDs.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stereo: Vec<super::FrameStereo>,
    /// Temporary visual geometry for changing bonds.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub transitions: Vec<BondTransition>,
    /// Presentation cues, separate from chemical bonds and authored highlights.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub accents: Vec<BondAccent>,
    /// Regions and halos active at this timestamp, in document then step order.
    pub highlights: Vec<Highlight>,
    /// Electron arrows visible in the frame.
    pub arrows: Vec<ElectronArrow>,
    /// Tight bounds of the atom centers in points.
    pub bounds: FrameBounds,
}

impl ReactionFrame {
    /// Return each measurable bond, its center-to-center length in points, and
    /// whether it connects to hydrogen. Haworth ring edges are excluded.
    pub fn measured_bonds(&self) -> impl Iterator<Item = (&BondRef, f64, bool)> {
        let atoms: BTreeMap<_, _> = self.atoms.iter().map(|atom| (&atom.id, atom)).collect();
        self.bonds
            .iter()
            .filter(|bond| bond.haworth.is_none())
            .filter_map(move |bond| {
                let a = atoms.get(&bond.bond.a)?;
                let b = atoms.get(&bond.bond.b)?;
                let length = (a.position.x - b.position.x).hypot(a.position.y - b.position.y);
                let to_hydrogen = a.element == "H" || b.element == "H";
                length
                    .is_finite()
                    .then_some((&bond.bond, length, to_hydrogen))
            })
    }
}

/// The trajectory and net chemistry for one interval between endpoints.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct PreparedStep {
    pub(super) trajectory: super::trajectory::Trajectory,
    pub(super) changes: super::changes::StepChanges,
    /// Timings in the same order as the step's bond changes.
    pub(super) accents: Vec<Option<super::choreography::AccentTiming>>,
}

impl PreparedStep {
    pub(super) fn new(
        before: &ReactionFrame,
        after: &ReactionFrame,
        step: &ReactionStep,
        changes: super::changes::StepChanges,
    ) -> Result<Self, super::ReactionError> {
        let trajectory = super::trajectory::prepare(before, after, step, &changes.bonds)?;
        let accents =
            super::choreography::prepare_accents(before, step, &changes.bonds, &trajectory);
        Ok(Self {
            trajectory,
            changes,
            accents,
        })
    }
}

/// A validated reaction and its states at the start and after each step.
#[derive(Clone, Debug, PartialEq)]
pub struct PreparedReaction {
    pub(crate) input: ReactionDocument,
    pub(super) label_size: f64,
    pub(crate) endpoints: Vec<ReactionFrame>,
    pub(super) steps: Vec<PreparedStep>,
}

impl PreparedReaction {
    /// Return the atom label font size in points shared by all frames.
    #[must_use]
    pub fn label_size(&self) -> f64 {
        self.label_size
    }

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

    /// Return animation sample times with exact step boundaries, chemistry commits,
    /// and authored waypoints plus optional generated choreography and accent landmarks.
    #[must_use]
    pub fn sample_times_ms(&self) -> Vec<u32> {
        super::engine::animation_timestamps(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn v2_document_accepts_external_cdml_and_defaults_choreography() {
        let document: ReactionDocument = serde_json::from_str(
            r#"{"schema":"ferrum-reaction-v2","initial":{"cdml_file":"inputs/start.cdml"},"steps":[{"duration_ms":1000}]}"#,
        )
        .expect("v2 reaction document");
        assert_eq!(document.schema, REACTION_SCHEMA_V2);
        assert_eq!(document.steps[0].animation, Animation::default());
        assert_eq!(document.steps[0].commit_ms(), 500);
    }

    #[test]
    fn automatic_style_round_trips_without_hidden_state() {
        let animation = Animation::default();
        let json = serde_json::to_string(&animation).expect("animation serializes");
        assert!(json.contains("\"auto\""));
        assert!(!json.contains("\"blast\""));
        let restored: Animation = serde_json::from_str(&json).expect("animation deserializes");
        assert_eq!(restored, animation);
    }

    #[test]
    fn instant_choreography_commits_at_the_endpoint() {
        let step = ReactionStep {
            duration_ms: 240,
            animation: Animation {
                style: AnimationStyle::Instant,
                ..Animation::default()
            },
            ..ReactionStep::default()
        };
        assert_eq!(step.commit_ms(), 240);
    }

    #[test]
    fn source_rejects_embedded_cdml() {
        let source = serde_json::from_str::<StructureSource>(
            r#"{"document":"<cdml xmlns=\\"urn:ferrum:cdml\\"/>"}"#,
        );
        assert!(source.is_err());
    }
}
