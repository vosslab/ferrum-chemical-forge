//! One transient reaction frame lowered through Ferrum's native document renderer.

mod accents;
mod arrows;
mod highlights;
mod molecule;
mod molecule_names;

#[cfg(test)]
mod tests;

use thiserror::Error;

use ferrum_document_projection::DocumentObjectIdV1;

use crate::{
    AtomMarkRenderFacts, DocumentContentBoundsErrorV1, DocumentMoleculeRenderContentV1,
    DocumentRenderContentV1, DocumentRenderOutcomeV1, DocumentRenderPlanV1, DocumentRenderRootV1,
    DocumentVectorOpV1, DocumentVectorRootV1, PathCommandV1, RenderError, RenderIssueKind,
    RenderPaintV3, RenderPoint, RenderTarget, RenderViewportV1, Rgb24,
    fit_document_render_plan_to_content_v1,
};

pub use crate::glyph_metrics::HydrogenLabelSide as ReactionHydrogenSide;
pub use molecule::{ReactionHydrogenLayout, reaction_hydrogen_sides};
pub use molecule_names::ReactionSceneMoleculeName;

/// Geometry in points and chemistry facts for one transient frame.
#[derive(Clone, Debug, PartialEq)]
pub struct ReactionScene {
    /// Canvas width in points.
    pub width: u32,
    /// Canvas height in points.
    pub height: u32,
    /// Atom label font size in points, fixed for playback.
    pub label_size: f64,
    /// Opaque canvas background.
    pub background: Rgb24,
    /// Visible atoms, in source order.
    pub atoms: Vec<ReactionSceneAtom>,
    /// Visible bonds, in source order.
    pub bonds: Vec<ReactionSceneBond>,
    /// Opaque highlights painted beneath the molecule.
    pub highlights: Vec<ReactionSceneHighlight>,
    /// Mechanism arrows painted above the molecule.
    pub arrows: Vec<ReactionSceneArrow>,
    /// Canvas-anchored names painted after the molecular drawing.
    pub molecule_names: Vec<ReactionSceneMoleculeName>,
}

/// One atom in the active reaction frame.
#[derive(Clone, Debug, PartialEq)]
pub struct ReactionSceneAtom {
    /// Bold abbreviation for a group drawn at this atom's position. Direct
    /// scene callers supply the group charge and omit hidden members and bonds.
    pub entity: Option<String>,
    /// Fixed text attachment for playback. A standalone scene may infer it from its bonds.
    pub entity_attachment: Option<ReactionEntityAttachment>,
    /// Join bonds at a plain carbon vertex without any printed label or marks.
    pub skeletal: bool,
    /// Stable, unique scene ID supplied by the reaction evaluator.
    pub id: String,
    /// Exact Ferrum element symbol.
    pub element: String,
    /// Hydrogen count printed next to the element label.
    pub explicit_hydrogens: u8,
    /// Formal charge printed using Ferrum's normal atom label.
    pub formal_charge: i8,
    /// Source mass number, when specified.
    pub isotope_mass_number: Option<u16>,
    /// Core element ink center in canvas points.
    pub position: RenderPoint,
    /// Native atom-local mark facts in points.
    pub marks: Vec<AtomMarkRenderFacts>,
    /// Optional stable side for the hydrogen label during animation.
    pub hydrogen_side: Option<ReactionHydrogenSide>,
}

/// One supported bond in a transient scene.
#[derive(Clone, Debug, PartialEq)]
pub struct ReactionSceneBond {
    /// First scene atom ID.
    pub first: String,
    /// Second scene atom ID.
    pub second: String,
    /// Normal bond order, from 1 through 3.
    pub order: u8,
    /// Stereo and projection cues are mutually exclusive. Only the Haworth
    /// front stroke supports a transition between a single bond and no bond.
    pub style: Option<ReactionBondStyle>,
    /// Optional animated visual transition for this committed bond.
    ///
    /// The bond remains part of the chemical scene while this transition is
    /// drawn.  A zero order denotes the absent side of a formation or
    /// cleavage, while `progress` runs from zero through one.
    pub transition: Option<ReactionBondTransition>,
}

/// Which part of the entity name is centered on its chemical anchor.
#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    Eq,
    PartialEq,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum ReactionEntityAttachment {
    /// Center the entire name.
    #[default]
    Center,
    /// Center its first character.
    First,
    /// Center its last character.
    Last,
}

impl ReactionScene {
    /// Attachment preferred by this scene's visible external bonds. A detached
    /// label has no preference and may keep its placement from other poses.
    #[must_use]
    pub fn preferred_entity_attachment(
        &self,
        atom: &ReactionSceneAtom,
    ) -> Option<ReactionEntityAttachment> {
        let mut neighbors = self
            .bonds
            .iter()
            .filter(|bond| bond.has_ink())
            .filter_map(|bond| {
                if bond.first == atom.id {
                    Some(&bond.second)
                } else if bond.second == atom.id {
                    Some(&bond.first)
                } else {
                    None
                }
            });
        let neighbor = neighbors.next()?;
        if neighbors.next().is_some() {
            return Some(ReactionEntityAttachment::Center);
        }
        let other = self.atoms.iter().find(|other| &other.id == neighbor)?;
        let dx = other.position.x() - atom.position.x();
        let dy = other.position.y() - atom.position.y();
        Some(if dx == 0.0 || dx.abs() < dy.abs() {
            ReactionEntityAttachment::Center
        } else if dx < 0.0 {
            ReactionEntityAttachment::First
        } else {
            ReactionEntityAttachment::Last
        })
    }
}

impl ReactionSceneBond {
    fn has_ink(&self) -> bool {
        !self.transition.is_some_and(|change| {
            (change.from_order == 0 && change.progress == 0.0)
                || (change.to_order == 0 && change.progress == 1.0)
        })
    }
}

/// Special ink for a single bond. The first atom is the narrow end of a wedge.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReactionBondStyle {
    /// Filled stereochemical wedge.
    SolidWedge,
    /// Hashed stereochemical wedge.
    HashedWedge,
    /// Directed shoulder of a Haworth ring.
    HaworthFrontWedge,
    /// Broad front edge of a Haworth ring. Splitting and joining preserve its width.
    HaworthFrontStroke,
}

/// One time-varying normal-bond presentation.
///
/// This is presentation data only. The reaction evaluator remains the owner
/// of the chemically committed bond graph.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ReactionBondTransition {
    /// Bond order at the transition start. Zero means absent.
    pub from_order: u8,
    /// Bond order at the transition end. Zero means absent.
    pub to_order: u8,
    /// Normalized transition completion from zero through one.
    pub progress: f64,
}

/// A presentation layer anchored to visible atoms. Regions are painted first,
/// then accents, bond halos and atom halos, all beneath the molecule.
#[derive(Clone, Debug, PartialEq)]
pub enum ReactionSceneHighlight {
    /// A filled polygon beneath accents, halos and molecular ink.
    Region {
        /// The atom whose position defines the polygon origin.
        atom_id: String,
        /// Three to 32 ordered offsets in points from the origin. The polygon closes
        /// automatically and every vertex must lie on the canvas.
        offsets: Vec<[i32; 2]>,
        /// Opaque background fill.
        color: Rgb24,
    },
    /// A short-lived accent between two atoms, independent of bond presence.
    Accent {
        /// First scene atom ID.
        first: String,
        /// Second scene atom ID.
        second: String,
        /// Motion and elapsed fraction of the current phase.
        phase: ReactionAccent,
        /// Strength in the unit interval.
        intensity: f64,
        /// Visual style for the split and its accompanying join.
        blast: ReactionBlast,
    },
    /// Halo behind one atom label.
    Atom {
        /// Scene atom ID.
        atom_id: String,
        /// Opaque halo color.
        color: Rgb24,
    },
    /// Halo behind the issued bond lines.
    Bond {
        /// First scene atom ID.
        first: String,
        /// Second scene atom ID.
        second: String,
        /// Opaque halo color.
        color: Rgb24,
    },
}

/// Bond accent with normalized time within its phase.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ReactionAccent {
    /// A breaking bond scatters rays.
    Burst(f64),
    /// A rotating helix narrows into the forming stroke.
    Gather(f64),
    /// The connected bond glints once.
    Snap(f64),
}

/// Style of the transient visual cues for splitting and joining bonds.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ReactionBlast {
    /// Compact burst, helix, and glint.
    #[default]
    Burst,
    /// Forked lightning on cleavage and a brighter helix and glint on joining.
    Lightning,
    /// A fireball on cleavage and a brighter helix and glint on joining.
    Tnt,
}

/// One electron-pair arrow with exact quadratic control geometry.
#[derive(Clone, Debug, PartialEq)]
pub struct ReactionSceneArrow {
    /// Resolved source attachment before glyph clipping.
    pub start: RenderPoint,
    /// Authored quadratic control point.
    pub control: RenderPoint,
    /// Resolved destination attachment before glyph clipping.
    pub end: RenderPoint,
    /// Opaque shaft and head color.
    pub color: Rgb24,
}

/// A frame could not be represented as a complete native render plan.
#[derive(Debug, Error)]
pub enum ReactionSceneError {
    /// An input identity, bond order, or canvas extent is invalid.
    #[error("invalid reaction scene: {0}")]
    InvalidScene(String),
    /// Native atom or bond lowering could not produce complete ink.
    #[error("reaction target {target} cannot be rendered: {issue:?}")]
    MoleculeIssue {
        /// Atom ID or pair of endpoint IDs.
        target: String,
        /// Original native render diagnostic.
        issue: RenderIssueKind,
    },
    /// Visible label runs for two atoms intersect.
    #[error("reaction atom labels {first} and {second} overlap")]
    AtomLabelOverlap {
        /// First atom ID in source order.
        first: String,
        /// Second atom ID in source order.
        second: String,
    },
    /// An arrow could not fit around atom-label ink.
    #[error("reaction arrow {index} cannot be rendered: {reason}")]
    ArrowGeometry {
        /// Zero-based request index.
        index: usize,
        /// Reason visible arrow geometry cannot fit.
        reason: String,
    },
    /// A complete scene cannot fit its fixed canvas.
    #[error("reaction scene ink extends beyond the fixed {width}x{height} canvas")]
    OutsideCanvas {
        /// Fixed canvas width in points.
        width: u32,
        /// Fixed canvas height in points.
        height: u32,
    },
    /// The native draw stream could not measure painted ink.
    #[error(transparent)]
    Bounds(#[from] DocumentContentBoundsErrorV1),
    /// The native renderer could not construct a validated operation.
    #[error(transparent)]
    Render(#[from] RenderError),
}

/// Compose one complete scene for the ordinary Ferrum SVG and raster sinks.
///
/// The canvas is in points and rasterizes at one pixel per point. The background,
/// highlights, native molecule, arrows, and molecule names paint in that order. Invalid geometry
/// returns a diagnostic before a sink can publish a partial frame.
pub fn render_reaction_scene(
    scene: &ReactionScene,
) -> Result<DocumentRenderPlanV1, ReactionSceneError> {
    let width = f64::from(scene.width);
    let height = f64::from(scene.height);
    let page = RenderViewportV1::new(0.0, 0.0, width, height)?;
    let metrics = molecule::scene_glyph_metrics()?;
    let depiction = molecule::DepictionProfile::new(scene.label_size)?;
    let molecule = molecule::depict_molecule(scene, &depiction, metrics)?;

    let highlights = highlights::lower_highlights(scene, &molecule)?;
    let arrows = arrows::lower_arrows(&scene.arrows, &molecule, metrics, scene.label_size)?;

    let mut outcomes = vec![vector_root(0, background(scene, page)?)?];
    if !highlights.is_empty() {
        outcomes.push(vector_root(1, highlights)?);
    }
    outcomes.push(DocumentRenderOutcomeV1::Root(DocumentRenderRootV1::new(
        RenderTarget::document_object(object_id(2)),
        2,
        DocumentRenderContentV1::Molecule(DocumentMoleculeRenderContentV1::new(
            molecule,
            Vec::new(),
        )),
    )));
    if !arrows.is_empty() {
        outcomes.push(vector_root(3, arrows)?);
    }
    for (index, name) in scene.molecule_names.iter().enumerate() {
        outcomes.push(molecule_names::name_root(index, name)?);
    }
    let plan = DocumentRenderPlanV1::new(depiction.provenance, page, outcomes)?;
    if fit_document_render_plan_to_content_v1(&plan)?.page() != page {
        return Err(ReactionSceneError::OutsideCanvas {
            width: scene.width,
            height: scene.height,
        });
    }
    Ok(plan)
}

fn object_id(sequence: u128) -> DocumentObjectIdV1 {
    DocumentObjectIdV1::from_entropy_bytes(sequence.to_be_bytes())
}

fn invalid_scene<T>(message: String) -> Result<T, ReactionSceneError> {
    Err(ReactionSceneError::InvalidScene(message))
}

fn vector_root(
    order: u32,
    operations: Vec<DocumentVectorOpV1>,
) -> Result<DocumentRenderOutcomeV1, RenderError> {
    Ok(DocumentRenderOutcomeV1::Root(DocumentRenderRootV1::new(
        RenderTarget::document_object(object_id(u128::from(order))),
        order,
        DocumentRenderContentV1::Vector(DocumentVectorRootV1::new(operations)?),
    )))
}

fn background(
    scene: &ReactionScene,
    page: RenderViewportV1,
) -> Result<Vec<DocumentVectorOpV1>, RenderError> {
    Ok(vec![DocumentVectorOpV1::path(
        vec![
            PathCommandV1::MoveTo(RenderPoint::new(0.0, 0.0)?),
            PathCommandV1::LineTo(RenderPoint::new(page.width(), 0.0)?),
            PathCommandV1::LineTo(RenderPoint::new(page.width(), page.height())?),
            PathCommandV1::LineTo(RenderPoint::new(0.0, page.height())?),
            PathCommandV1::Close,
        ],
        None,
        Some(RenderPaintV3::authored_rgb24(scene.background.clone())),
    )?])
}
