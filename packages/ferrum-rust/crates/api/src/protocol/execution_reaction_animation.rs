//! Stateless reaction animation validation and inspection.

use super::{
    ChemistryRuntimeErrorV1, ChemistryRuntimeV1, ExecutionFailureV1, OperationProtocolOutcomeV1,
    ReactionAnimationRequestV2,
};
use crate::reaction::{
    ReactionDocument, ReactionError, ReactionResolver, ReactionSources, StructureSource,
    inspect_reaction, prepare_reaction, validate_reaction,
};

pub(super) fn execute_reaction_validate<R: ChemistryRuntimeV1>(
    request: ReactionAnimationRequestV2,
    runtime: &R,
    resolver: &dyn ReactionResolver,
) -> Result<OperationProtocolOutcomeV1, ExecutionFailureV1> {
    let prepared = prepare(request.reaction, runtime, resolver)?;
    validate_reaction(&prepared).map_err(reaction_failure)?;
    Ok(OperationProtocolOutcomeV1::ReactionValidate { valid: true })
}

pub(super) fn execute_reaction_inspect<R: ChemistryRuntimeV1>(
    request: ReactionAnimationRequestV2,
    runtime: &R,
    resolver: &dyn ReactionResolver,
) -> Result<OperationProtocolOutcomeV1, ExecutionFailureV1> {
    let prepared = prepare(request.reaction, runtime, resolver)?;
    Ok(OperationProtocolOutcomeV1::ReactionInspect {
        inspection: inspect_reaction(&prepared),
    })
}

fn prepare<R: ChemistryRuntimeV1>(
    reaction: ReactionDocument,
    runtime: &R,
    resolver: &dyn ReactionResolver,
) -> Result<crate::reaction::PreparedReaction, ExecutionFailureV1> {
    if requires_chemistry(&reaction) {
        return runtime
            .with_engine(|chemistry| {
                Ok(prepare_reaction(
                    reaction,
                    &ReactionSources::new(resolver).with_chemistry(chemistry),
                ))
            })
            .map_err(runtime_failure)?
            .map_err(reaction_failure);
    }
    prepare_reaction(reaction, &ReactionSources::new(resolver)).map_err(reaction_failure)
}

fn requires_chemistry(reaction: &ReactionDocument) -> bool {
    matches!(&reaction.initial, StructureSource::Smiles { .. })
        || reaction
            .steps
            .iter()
            .any(|step| matches!(&step.to, Some(StructureSource::Smiles { .. })))
}

fn runtime_failure(error: ChemistryRuntimeErrorV1) -> ExecutionFailureV1 {
    ExecutionFailureV1::chemistry_unavailable(error.to_string())
}

fn reaction_failure(error: ReactionError) -> ExecutionFailureV1 {
    match error {
        ReactionError::Invalid(_) => ExecutionFailureV1::document_invalid(error.to_string()),
        ReactionError::Render(_) | ReactionError::Encode(_) => {
            ExecutionFailureV1::render_failed(error.to_string())
        }
    }
}
