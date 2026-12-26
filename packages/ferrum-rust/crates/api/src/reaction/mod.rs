//! Versioned reaction animation documents and owned frames.

mod arrows;
mod engine;
mod error;
mod export;
mod frames;
mod input;
mod inspect;
mod types;

pub use engine::{prepare_reaction, validate_reaction};
pub use error::ReactionError;
pub use export::{
    encode_reaction_webp, render_reaction_png, render_reaction_rgba, render_reaction_svg,
};
pub use frames::sample_reaction;
pub use inspect::{
    ReactionBondChange, ReactionChargeChange, ReactionInspection, ReactionStepInspection,
    inspect_reaction, reaction_schema,
};
pub use types::{
    ArrowSource, ArrowTarget, AtomId, BondRef, Edit, ElectronArrow, FrameAtom, FrameBond,
    FrameBounds, FrameMark, Highlight, HydrogenSide, Motion, Point, PreparedReaction,
    REACTION_SCHEMA_V1, ReactionCanvas, ReactionDocument, ReactionFrame, ReactionStep,
    ReactionTiming,
};
