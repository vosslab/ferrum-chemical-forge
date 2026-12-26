//! Operation protocol execution and runtime selection for CLI verbs.

use crate::InterchangeCapabilityResolverV1;
use crate::cli::engine_bundle;
use crate::protocol::{
    OperationProtocolEnvelopeV1, OperationProtocolOperationV1, OperationProtocolRequestV1,
    ProtocolRequestSchemaV1, execute_operation_v1, execute_operation_with_runtime_v1,
};

use super::VerbCliError;

pub(crate) fn execute(
    operation: OperationProtocolOperationV1,
) -> Result<OperationProtocolEnvelopeV1, VerbCliError> {
    let request = OperationProtocolRequestV1 {
        schema: ProtocolRequestSchemaV1::V1,
        request_id: "ferrum-cli".to_owned(),
        operation,
    };
    let json = serde_json::to_string(&request)?;
    let envelope = if operation_requires_chemistry(&request.operation) {
        match engine_bundle::active_runtime() {
            Ok(runtime) => execute_operation_with_runtime_v1(&json, &runtime)?,
            // The no-runtime executor intentionally turns this into a typed,
            // completed chemistry_unavailable response rather than a transport
            // failure.  It also keeps the first four verbs independent of an
            // optional native bundle.
            Err(_) => execute_operation_v1(&json)?,
        }
    } else {
        execute_operation_v1(&json)?
    };
    Ok(envelope)
}

#[cfg(test)]
pub(crate) fn execute_with_runtime_for_test<R: crate::protocol::runtime::ChemistryRuntimeV1>(
    operation: OperationProtocolOperationV1,
    runtime: &R,
) -> Result<OperationProtocolEnvelopeV1, VerbCliError> {
    let request = OperationProtocolRequestV1 {
        schema: ProtocolRequestSchemaV1::V1,
        request_id: "ferrum-cli".to_owned(),
        operation,
    };
    let json = serde_json::to_string(&request)?;
    Ok(execute_operation_with_runtime_v1(&json, runtime)?)
}

fn operation_requires_chemistry(operation: &OperationProtocolOperationV1) -> bool {
    match operation {
        OperationProtocolOperationV1::ChemistryConvert(request) => {
            let input = InterchangeCapabilityResolverV1::lookup_input_for_operation(
                request.input.format,
                crate::InterchangeOperationV1::ChemistryConvert,
            )
            .ok();
            let output =
                InterchangeCapabilityResolverV1::lookup_output_format(request.output_format);
            input.zip(output).is_none_or(|(input, output)| {
                InterchangeCapabilityResolverV1::resolve_execution_profile(input, output)
                    .requires_chemistry_runtime()
            })
        }
        OperationProtocolOperationV1::InspectInterchangeGraph(request) => {
            match InterchangeCapabilityResolverV1::lookup_input_format(request.input.format)
                .and_then(|capability| capability.graph_inspection_profile())
            {
                Some(crate::InterchangeGraphInspectionProfileV1::CmlSimpleMolecule) | None => false,
                Some(crate::InterchangeGraphInspectionProfileV1::SdfNativeSemantic) => true,
            }
        }
        OperationProtocolOperationV1::GenerateCoordinates(_)
        | OperationProtocolOperationV1::DocumentMoleculeReport(_) => true,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use ferrum_document::InterchangeFormatV1;

    use super::operation_requires_chemistry;
    use crate::protocol::{
        ChemistryConvertInputV1, ChemistryConvertRequestV1, InspectInterchangeGraphInputV1,
        InspectInterchangeGraphRequestV1, OperationProtocolOperationV1,
    };

    fn conversion_operation(
        input_format: InterchangeFormatV1,
        output_format: InterchangeFormatV1,
    ) -> OperationProtocolOperationV1 {
        OperationProtocolOperationV1::ChemistryConvert(ChemistryConvertRequestV1 {
            input: ChemistryConvertInputV1 {
                format: input_format,
                text: String::new(),
            },
            output_format,
        })
    }

    #[test]
    fn conversion_runtime_routing_uses_the_capability_join() {
        assert!(!operation_requires_chemistry(&conversion_operation(
            InterchangeFormatV1::CmlSimpleMolecule,
            InterchangeFormatV1::CmlSimpleMolecule,
        )));
        assert!(operation_requires_chemistry(&conversion_operation(
            InterchangeFormatV1::CmlSimpleMolecule,
            InterchangeFormatV1::Smiles,
        )));
    }

    #[test]
    fn cml_graph_inspection_explicitly_uses_the_runtime_free_route() {
        let operation = OperationProtocolOperationV1::InspectInterchangeGraph(
            InspectInterchangeGraphRequestV1 {
                input: InspectInterchangeGraphInputV1 {
                    format: InterchangeFormatV1::CmlSimpleMolecule,
                    text: String::new(),
                },
            },
        );
        assert!(!operation_requires_chemistry(&operation));
    }
}
