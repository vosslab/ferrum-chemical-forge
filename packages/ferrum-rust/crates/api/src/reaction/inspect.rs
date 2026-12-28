//! Read-only facts derived from a prepared reaction timeline.

use schemars::{JsonSchema, schema_for};
use serde::Serialize;

use super::{
    AnimationStyle, ElectronArrow, FrameBounds, Highlight, PreparedReaction, REACTION_SCHEMA_V2,
    ReactionBondChange, ReactionCanvas, ReactionChargeChange, ReactionDocument, ReactionFrame,
    ReactionTiming,
};

/// The authored reaction's admitted states, step changes, and playback settings.
#[derive(Clone, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReactionInspection {
    /// Schema identifier of the admitted reaction.
    #[schemars(extend("const" = REACTION_SCHEMA_V2))]
    pub schema: &'static str,
    /// Fixed output canvas shared by the timeline.
    pub canvas: ReactionCanvas,
    /// Authored frame rate and final hold.
    pub timing: ReactionTiming,
    /// Total playback duration including the final hold, in milliseconds.
    pub duration_ms: u32,
    /// Union of atom position bounds at the initial state and each step end.
    pub bounds: FrameBounds,
    /// Highlights authored for the whole timeline.
    pub highlights: Vec<Highlight>,
    /// Initial state before any step commits or overlays are sampled.
    pub initial: ReactionFrame,
    /// Steps in the order they commit.
    pub steps: Vec<ReactionStepInspection>,
}

/// Changes and presentation associated with a step of the admitted timeline.
#[derive(Clone, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReactionStepInspection {
    /// Zero-based index of the step in the authored reaction.
    pub index: usize,
    /// Start of the step's active interval, inclusive.
    pub start_ms: u32,
    /// End of the step's active interval.
    pub end_ms: u32,
    /// Absolute timestamp when the step's chemical graph commits.
    pub commit_ms: u32,
    /// Visual behavior selected for the step.
    pub style: AnimationStyle,
    /// Prepared endpoint after this step's movement and chemistry complete.
    pub state: ReactionFrame,
    /// Net bond changes sorted by their undirected atom pairs.
    pub bond_changes: Vec<ReactionBondChange>,
    /// Net formal charge changes in atom identity order.
    pub charge_changes: Vec<ReactionChargeChange>,
    /// Extra highlights authored for the active interval.
    pub highlights: Vec<Highlight>,
    /// Electron arrows authored for the active interval.
    pub arrows: Vec<ElectronArrow>,
}

/// Generate the authored reaction JSON Schema from the Rust input contract.
#[must_use]
pub fn reaction_schema() -> serde_json::Value {
    schema_for!(ReactionDocument).into()
}

/// Inspect the initial and committed states of an already prepared reaction.
///
/// Bounds cover the reported atom positions at step endpoints. To inspect an
/// intermediate pose or a step's visible overlays, sample a frame at its timestamp.
#[must_use]
pub fn inspect_reaction(prepared: &PreparedReaction) -> ReactionInspection {
    let endpoints = prepared.endpoints();
    let initial = endpoints[0].clone();
    let mut bounds = initial.bounds;
    let steps = prepared
        .input()
        .steps
        .iter()
        .zip(endpoints.windows(2))
        .enumerate()
        .map(|(index, (step, states))| {
            let changes = &prepared.steps[index].changes;
            let previous = &states[0];
            let state = &states[1];
            bounds.min.x = bounds.min.x.min(state.bounds.min.x);
            bounds.min.y = bounds.min.y.min(state.bounds.min.y);
            bounds.max.x = bounds.max.x.max(state.bounds.max.x);
            bounds.max.y = bounds.max.y.max(state.bounds.max.y);
            ReactionStepInspection {
                index,
                start_ms: previous.at_ms,
                end_ms: state.at_ms,
                commit_ms: previous.at_ms + step.commit_ms(),
                style: step.animation.style,
                state: state.clone(),
                bond_changes: changes.bonds.clone(),
                charge_changes: changes.charges.clone(),
                highlights: step.highlights.clone(),
                arrows: step.arrows.clone(),
            }
        })
        .collect();
    ReactionInspection {
        schema: REACTION_SCHEMA_V2,
        canvas: prepared.input().canvas.clone(),
        timing: prepared.input().timing,
        duration_ms: prepared.duration_ms(),
        bounds,
        highlights: prepared.input().highlights.clone(),
        initial,
        steps,
    }
}
