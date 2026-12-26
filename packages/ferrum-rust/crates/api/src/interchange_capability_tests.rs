use ferrum_chemistry::InterchangeFormatV1;

use super::{ConversionInputCapabilityV1, InterchangeCapabilityResolverV1};
use crate::InterchangeOperationV1;

#[test]
fn every_current_public_input_and_output_route_has_one_descriptor_and_policy() {
    assert_eq!(
        InterchangeCapabilityResolverV1::validate_exact_join(),
        Ok(())
    );
    for input in InterchangeCapabilityResolverV1::input_capabilities() {
        for alias in input.aliases() {
            assert_eq!(
                InterchangeCapabilityResolverV1::input_capabilities()
                    .filter(|candidate| candidate.aliases().contains(alias))
                    .count(),
                1,
                "{alias} is advertised by one input capability"
            );
            assert_eq!(
                InterchangeCapabilityResolverV1::lookup_input_alias(alias)
                    .expect("current public input alias")
                    .protocol_format(),
                input.protocol_format()
            );
        }
        for suffix in input.suffixes() {
            assert_eq!(
                InterchangeCapabilityResolverV1::input_capabilities()
                    .filter(|candidate| candidate.suffixes().contains(suffix))
                    .count(),
                1,
                "{suffix} is advertised by one input capability"
            );
            assert_eq!(
                InterchangeCapabilityResolverV1::lookup_input_suffix(suffix)
                    .expect("current public input suffix")
                    .protocol_format(),
                input.protocol_format()
            );
        }
    }
    for output in InterchangeCapabilityResolverV1::output_descriptors() {
        for alias in output.aliases() {
            assert_eq!(
                InterchangeCapabilityResolverV1::lookup_output_alias(alias)
                    .expect("current public output alias")
                    .format_id(),
                output.format_id()
            );
        }
    }
    let sdf = InterchangeCapabilityResolverV1::lookup_input_alias("sdf_v2000")
        .expect("SDF V2000 capability");
    assert_eq!(sdf.protocol_format(), InterchangeFormatV1::SdfV2000);
    assert!(sdf.aliases().contains(&"sdf_v2000"));
}

#[test]
fn operation_eligibility_keeps_cdxml_out_of_conversion_without_narrowing_cml_or_sdf() {
    for format in [
        InterchangeFormatV1::CmlSimpleMolecule,
        InterchangeFormatV1::SdfV2000,
    ] {
        assert!(
            InterchangeCapabilityResolverV1::lookup_input_for_operation(
                format,
                InterchangeOperationV1::ChemistryConvert,
            )
            .is_ok()
        );
    }
    let refusal = InterchangeCapabilityResolverV1::lookup_input_for_operation(
        InterchangeFormatV1::CdxmlSimpleMolecule,
        InterchangeOperationV1::ChemistryConvert,
    )
    .expect_err("CDXML is document-import-only");
    assert_eq!(
        refusal.requested_operation(),
        InterchangeOperationV1::ChemistryConvert
    );
    assert_eq!(
        refusal.supported_operations(),
        &[InterchangeOperationV1::DocumentImportNew]
    );
}

#[test]
fn native_and_cml_suffixes_share_the_resolver() {
    assert_eq!(
        InterchangeCapabilityResolverV1::lookup_input_suffix(".smi")
            .expect("SMILES suffix")
            .protocol_format(),
        InterchangeFormatV1::Smiles
    );
    assert_eq!(
        InterchangeCapabilityResolverV1::lookup_input_suffix(".cml")
            .expect("CML suffix")
            .protocol_format(),
        InterchangeFormatV1::CmlSimpleMolecule
    );
}

#[test]
fn cdxml_is_a_document_import_only_capability() {
    let from_alias = InterchangeCapabilityResolverV1::lookup_input_alias("cdxml")
        .expect("CDXML alias resolves through the shared resolver");
    let cdxml = InterchangeCapabilityResolverV1::lookup_input_suffix(".cdxml")
        .expect("CDXML suffix resolves through the shared resolver");
    assert_eq!(
        cdxml.protocol_format(),
        InterchangeFormatV1::CdxmlSimpleMolecule
    );
    assert_eq!(from_alias.protocol_format(), cdxml.protocol_format());
    assert_eq!(cdxml.conversion_profile(), None);
    assert!(
        InterchangeCapabilityResolverV1::lookup_output_format(cdxml.protocol_format()).is_none()
    );
}

#[test]
fn every_input_capability_exposes_a_complete_and_valid_discovery_contract() {
    for capability in InterchangeCapabilityResolverV1::input_capabilities() {
        assert!(
            !capability.format_id().is_empty(),
            "every capability has a stable format identity"
        );
        assert!(
            !capability.profile_id().is_empty(),
            "every capability has a versioned profile identity"
        );
        assert_eq!(
            InterchangeCapabilityResolverV1::input_capabilities()
                .filter(|candidate| {
                    candidate.format_id() == capability.format_id()
                        && candidate.profile_id() == capability.profile_id()
                })
                .count(),
            1,
            "{} has a unique identity/profile pair",
            capability.canonical_name()
        );
        assert!(
            !capability.canonical_name().is_empty(),
            "every capability has a canonical name"
        );
        assert!(
            !capability.aliases().is_empty(),
            "{} has at least one public alias",
            capability.canonical_name()
        );
        assert!(
            !capability.operations().is_empty(),
            "{} declares an admitted operation",
            capability.canonical_name()
        );
        assert!(
            capability.max_source_bytes() > 0,
            "{} has a usable source limit",
            capability.canonical_name()
        );
        assert!(
            capability.aliases().iter().all(|alias| !alias.is_empty()),
            "{} has valid aliases",
            capability.canonical_name()
        );
        assert!(
            capability
                .suffixes()
                .iter()
                .all(|suffix| suffix.starts_with('.')),
            "{} has valid suffixes",
            capability.canonical_name()
        );
        match capability {
            ConversionInputCapabilityV1::Interchange(descriptor) => {
                assert_eq!(
                    capability.max_response_bytes(),
                    Some(descriptor.limits().max_response_bytes()),
                    "{} preserves its input response policy",
                    capability.canonical_name()
                );
            }
            ConversionInputCapabilityV1::Native(_) => {
                assert_eq!(
                    capability.max_response_bytes(),
                    None,
                    "{} explicitly has no input-owned response envelope",
                    capability.canonical_name()
                );
            }
        }
    }
}

#[test]
fn resolver_declares_runtime_free_cml_and_runtime_backed_sdf_inspection_profiles() {
    let cml = InterchangeCapabilityResolverV1::lookup_input_alias("cml2")
        .expect("CML2 resolves through the shared resolver");
    let sdf = InterchangeCapabilityResolverV1::lookup_input_alias("sdf")
        .expect("SDF resolves through the shared resolver");
    assert_eq!(
        cml.graph_inspection_profile(),
        Some(super::InterchangeGraphInspectionProfileV1::CmlSimpleMolecule)
    );
    assert_eq!(
        sdf.graph_inspection_profile(),
        Some(super::InterchangeGraphInspectionProfileV1::SdfNativeSemantic)
    );
    let cml_profile = cml.graph_inspection_profile().expect("CML profile");
    let sdf_profile = sdf.graph_inspection_profile().expect("SDF profile");
    assert_eq!(
        cml_profile.runtime_requirement(),
        super::InterchangeRuntimeRequirementV1::RuntimeFree
    );
    assert_eq!(
        sdf_profile.runtime_requirement(),
        super::InterchangeRuntimeRequirementV1::RuntimeRequired
    );
    assert_eq!(
        sdf_profile.fact_coverage().record_source_id,
        crate::protocol::InspectGraphFactCoverageStatusV1::Unsupported
    );
    assert_eq!(
        sdf_profile.fact_coverage().formal_charge,
        crate::protocol::InspectGraphFactCoverageStatusV1::Known
    );
    assert_eq!(
        sdf_profile.fact_coverage().isotope,
        crate::protocol::InspectGraphFactCoverageStatusV1::UnknownWhenOmitted
    );
}
