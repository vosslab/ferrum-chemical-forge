//! Versioned reaction animation documents and owned frames.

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
mod mapping;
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
pub use frames::sample_reaction;
pub use inspect::{ReactionInspection, ReactionStepInspection, inspect_reaction, reaction_schema};
pub use sources::{ReactionResolver, ReactionSources};
pub use stereo::{AlkeneConfiguration, FrameLigand, FrameStereo, TetrahedralParity};
pub use types::{
    AccentPhase, Animation, AnimationStyle, ArrowSource, ArrowTarget, AtomId, AtomPath, BondAccent,
    BondRef, BondTransition, Edit, ElectronArrow, FrameAtom, FrameBond, FrameBounds, FrameMark,
    HaworthEdge, Highlight, HydrogenSide, Motion, MotionAtoms, Point, PreparedReaction,
    REACTION_SCHEMA_V2, ReactionCanvas, ReactionDocument, ReactionEntity, ReactionFrame,
    ReactionStep, ReactionTiming, StructureSource, Waypoint,
};
