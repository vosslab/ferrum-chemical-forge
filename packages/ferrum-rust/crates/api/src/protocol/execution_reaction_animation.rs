//! Stateless reaction animation validation and inspection.

use super::{ExecutionFailureV1, OperationProtocolOutcomeV1, ReactionAnimationRequestV1};
use crate::reaction::{ReactionError, inspect_reaction, prepare_reaction, validate_reaction};

pub(super) fn execute_reaction_validate(
    request: ReactionAnimationRequestV1,
) -> Result<OperationProtocolOutcomeV1, ExecutionFailureV1> {
    let prepared = prepare_reaction(request.reaction).map_err(reaction_failure)?;
    validate_reaction(&prepared).map_err(reaction_failure)?;
    Ok(OperationProtocolOutcomeV1::ReactionValidate { valid: true })
}

pub(super) fn execute_reaction_inspect(
    request: ReactionAnimationRequestV1,
) -> Result<OperationProtocolOutcomeV1, ExecutionFailureV1> {
    let prepared = prepare_reaction(request.reaction).map_err(reaction_failure)?;
    Ok(OperationProtocolOutcomeV1::ReactionInspect {
        inspection: inspect_reaction(&prepared),
    })
}

fn reaction_failure(error: ReactionError) -> ExecutionFailureV1 {
    match error {
        ReactionError::Invalid(_) => ExecutionFailureV1::document_invalid(error.to_string()),
        ReactionError::Render(_) | ReactionError::Encode(_) => {
            ExecutionFailureV1::render_failed(error.to_string())
        }
    }
}
