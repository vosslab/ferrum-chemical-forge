//! Versioned reaction animation documents and owned frames.
//!
//! Prepare a [`ReactionDocument`] once with [`prepare_reaction`]. Use
//! [`inspect_reaction`] for committed states, [`sample_reaction`] for visible
//! changes within a step and [`validate_reaction`] to check every export pose.
//!
//! - [`ReactionEntity`] abbreviates a connected group without changing its atoms.
//! - [`ReactionMoleculeName`] displays a name at a fixed position until the next replacement.
//! - [`Highlight::Region`] carries a polygon with a visible atom.
//! - [`HaworthEdge`] preserves ring depth independently of stereochemistry.
//! - [`BondTransition`] describes the stroke. [`BondAccent`] describes a
//!   short-lived cue. Use [`ReactionFrame::bonds`] for connectivity.
//!
//! # Example
//!
//! Sample the HCl example from this checkout. At 805 ms the burst still
//! identifies both atoms even though the bond has disappeared.
//!
//! ```
//! use std::{fs, path::Path};
//! use ferrum_api::reaction::{
//!     AccentPhase, ReactionDocument, ReactionError, ReactionSources,
//!     prepare_reaction, sample_reaction,
//! };
//!
//! let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../examples/reactions");
//! let input: ReactionDocument = serde_json::from_slice(&fs::read(examples.join("hcl_cleavage.json"))?)?;
//! let read = |name: &str| fs::read_to_string(examples.join(name))
//!     .map_err(|error| ReactionError::Invalid(error.to_string()));
//! let plan = prepare_reaction(input, &ReactionSources::new(&read))?;
//! let frame = sample_reaction(&plan, 805)?;
//! assert!(frame.bonds.is_empty());
//! assert_eq!(frame.accents[0].phase, AccentPhase::Burst);
//! assert_eq!(frame.accents[0].progress, 0.25);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

mod arrows;
mod changes;
mod choreography;
mod effects;
mod engine;
mod entities;
mod error;
mod export;
mod frames;
mod input;
mod inspect;
mod layout;
mod mapping;
mod molecule_names;
mod motion;
mod scene;
mod sources;
mod stereo;
mod trajectory;
mod types;

pub use changes::{ReactionBondChange, ReactionChargeChange};
pub use engine::{prepare_reaction, validate_reaction};
pub use error::ReactionError;
pub use export::{
    encode_reaction_webp, render_reaction_png, render_reaction_rgba, render_reaction_svg,
};
pub use ferrum_render::ReactionEntityAttachment;
pub use frames::sample_reaction;
pub use inspect::{ReactionInspection, ReactionStepInspection, inspect_reaction, reaction_schema};
pub use layout::standardize_reaction_pose;
pub use sources::{ReactionResolver, ReactionSources};
pub use stereo::{AlkeneConfiguration, FrameLigand, FrameStereo, TetrahedralParity};
pub use types::{
    AccentPhase, Animation, AnimationStyle, ArrowSource, ArrowTarget, AtomId, AtomPath, BlastStyle,
    BondAccent, BondRef, BondTransition, Edit, ElectronArrow, FrameAtom, FrameBond, FrameBounds,
    FrameMark, HaworthEdge, Highlight, HydrogenSide, Motion, MotionAtoms, Point, PreparedReaction,
    REACTION_SCHEMA_V2, ReactionCanvas, ReactionDocument, ReactionEntity, ReactionFrame,
    ReactionMoleculeName, ReactionStep, ReactionTiming, StructureSource, Waypoint,
};
