//! Input shared by the read-only reaction animation operations.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::reaction::ReactionDocument;

/// A reaction animation document submitted to the stateless protocol.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReactionAnimationRequestV1 {
    /// The complete authored reaction to prepare.
    pub reaction: ReactionDocument,
}
