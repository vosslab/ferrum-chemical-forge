//! Closed Rust-owned interchange registry and transport foundations.
//!
//! This module intentionally has no XML parser, document transaction, CLI
//! command, PyO3 receipt, or Qt dependency.  It freezes the values those later
//! layers must join rather than allowing each adapter to maintain its own
//! format table.

use ferrum_chemistry::{
    CDXML_SIMPLE_MOLECULE_IMPORT_FORMAT_ID_V1 as CHEMISTRY_CDXML_FORMAT_ID_V1,
    CDXML_SIMPLE_MOLECULE_IMPORT_MAX_SOURCE_BYTES_V1,
    CDXML_SIMPLE_MOLECULE_IMPORT_PROFILE_ID_V1 as CHEMISTRY_CDXML_PROFILE_ID_V1,
    CML_SIMPLE_MOLECULE_IMPORT_PROFILE_ID_V1, SDF_MAX_INPUT_BYTES,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Exact CML profile selected by the static format descriptor.
pub const CML_SIMPLE_MOLECULE_IMPORT_PROFILE_V1: &str = CML_SIMPLE_MOLECULE_IMPORT_PROFILE_ID_V1;
/// Exact API format identifier selected by the static format descriptor.
pub const CML_SIMPLE_MOLECULE_IMPORT_FORMAT_V1: &str = "cml_simple_molecule_import_v1";
/// Exact API format identifier selected by the Rust-owned CDXML descriptor.
pub const CDXML_SIMPLE_MOLECULE_IMPORT_FORMAT_V1: &str = CHEMISTRY_CDXML_FORMAT_ID_V1;
/// Exact CDXML profile selected by the static format descriptor.
pub const CDXML_SIMPLE_MOLECULE_IMPORT_PROFILE_V1: &str = CHEMISTRY_CDXML_PROFILE_ID_V1;
/// Exact API format identifier selected by the SDF V1 descriptor.
pub const SDF_IMPORT_FORMAT_V1: &str = "sdf_v1";
/// Exact SDF profile selected by the static format descriptor.
pub const SDF_IMPORT_PROFILE_V1: &str = "sdf_v1";
/// API-owned source cap for the CML simple-molecule import profile.
const CML_IMPORT_MAX_SOURCE_BYTES_V1: usize = 1_048_576;
const INTERCHANGE_IMPORT_MAX_RESPONSE_BYTES_V1: usize = 1_048_576;

/// Closed operations advertised by a Ferrum interchange descriptor.
#[derive(Clone, Copy, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum InterchangeOperationV1 {
    /// Decode the source and convert its molecular records to another interchange format.
    ChemistryConvert,
    /// Create a new Ferrum document from the source records.
    DocumentImportNew,
}

/// Typed refusal issued when a known input does not admit one requested operation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InterchangeOperationRefusalV1 {
    requested_operation: InterchangeOperationV1,
    supported_operations: &'static [InterchangeOperationV1],
}

impl InterchangeOperationRefusalV1 {
    /// Record the requested operation and the options the resolved descriptor supports.
    #[must_use]
    pub const fn new(
        requested_operation: InterchangeOperationV1,
        supported_operations: &'static [InterchangeOperationV1],
    ) -> Self {
        Self {
            requested_operation,
            supported_operations,
        }
    }

    /// Return the operation the caller requested from the descriptor.
    #[must_use]
    pub const fn requested_operation(self) -> InterchangeOperationV1 {
        self.requested_operation
    }

    /// Return the operations advertised by the resolved input descriptor.
    #[must_use]
    pub const fn supported_operations(self) -> &'static [InterchangeOperationV1] {
        self.supported_operations
    }

    /// Return the CLI guidance for the refused operation.
    #[must_use]
    pub const fn recovery_message(self) -> &'static str {
        match self.requested_operation {
            InterchangeOperationV1::ChemistryConvert => {
                "this source creates a new document; use ferrum open"
            }
            InterchangeOperationV1::DocumentImportNew => {
                "this source is not available for opening a new document"
            }
        }
    }
}

/// Closed compression policy.  interchange import never implicitly decompresses input.
#[derive(Clone, Copy, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum InterchangeCompressionPolicyV1 {
    /// Require uncompressed source bytes at ingress.
    Forbidden,
}

/// Closed loss policy.  This profile refuses any fact it cannot represent.
#[derive(Clone, Copy, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum InterchangeSemanticLossPolicyV1 {
    /// Refuse a source containing semantic facts the profile cannot represent.
    RejectUnrepresentedSemantics,
}

/// Closed native decoder selected by one static interchange descriptor.
///
/// This is deliberately not a string or callback. The API exhaustively owns
/// every enabled decoder, so adapters cannot invent a format branch.
#[derive(Clone, Copy, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum InterchangeDecoderKeyV1 {
    /// Decode the supported CML and CML2 simple-molecule subset.
    CmlSimpleMolecule,
    /// Decode the supported ChemDraw XML simple-molecule subset.
    CdxmlSimpleMolecule,
    /// Decode a bounded Structure Data File through the native chemistry runtime.
    Sdf,
}

/// Whether a closed interchange capability needs the native chemistry runtime.
#[derive(Clone, Copy, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum InterchangeRuntimeRequirementV1 {
    /// The capability can execute without loading the native chemistry runtime.
    RuntimeFree,
    /// The capability needs an admitted native chemistry runtime.
    RuntimeRequired,
}

impl InterchangeRuntimeRequirementV1 {
    /// Return whether the resolved capability needs the native chemistry runtime.
    #[must_use]
    pub const fn requires_chemistry_runtime(self) -> bool {
        matches!(self, Self::RuntimeRequired)
    }
}

/// Conversion facts selected by one closed input capability.
#[derive(Clone, Copy, Debug, Eq, JsonSchema, PartialEq, Serialize)]
pub struct ConversionInputProfileV1 {
    max_source_bytes: usize,
    runtime_requirement: InterchangeRuntimeRequirementV1,
}

impl ConversionInputProfileV1 {
    /// Pair a decoder's source byte ceiling with its runtime requirement.
    #[must_use]
    pub const fn new(
        max_source_bytes: usize,
        runtime_requirement: InterchangeRuntimeRequirementV1,
    ) -> Self {
        Self {
            max_source_bytes,
            runtime_requirement,
        }
    }

    /// Return the input byte ceiling imposed by this conversion profile.
    #[must_use]
    pub const fn max_source_bytes(self) -> usize {
        self.max_source_bytes
    }

    /// Return whether decoding this input requires the native chemistry runtime.
    #[must_use]
    pub const fn runtime_requirement(self) -> InterchangeRuntimeRequirementV1 {
        self.runtime_requirement
    }
}

/// Resolved execution facts for one conversion request.
#[derive(Clone, Copy, Debug, Eq, JsonSchema, PartialEq, Serialize)]
pub struct ConversionExecutionProfileV1 {
    max_source_bytes: usize,
    runtime_requirement: InterchangeRuntimeRequirementV1,
}

impl ConversionExecutionProfileV1 {
    /// Keep the input's byte ceiling and require the runtime if either end needs it.
    #[must_use]
    pub const fn join(
        input: ConversionInputProfileV1,
        output_requirement: InterchangeRuntimeRequirementV1,
    ) -> Self {
        let runtime_requirement = match (input.runtime_requirement(), output_requirement) {
            (
                InterchangeRuntimeRequirementV1::RuntimeFree,
                InterchangeRuntimeRequirementV1::RuntimeFree,
            ) => InterchangeRuntimeRequirementV1::RuntimeFree,
            _ => InterchangeRuntimeRequirementV1::RuntimeRequired,
        };
        Self {
            max_source_bytes: input.max_source_bytes(),
            runtime_requirement,
        }
    }

    /// Return the source byte ceiling that applies before this conversion executes.
    #[must_use]
    pub const fn max_source_bytes(self) -> usize {
        self.max_source_bytes
    }

    /// Return whether decoding or encoding requires the native chemistry runtime.
    #[must_use]
    pub const fn requires_chemistry_runtime(self) -> bool {
        self.runtime_requirement.requires_chemistry_runtime()
    }
}

/// Source and final-response bounds selected by an interchange descriptor.
#[derive(Clone, Copy, Debug, Eq, JsonSchema, PartialEq, Serialize)]
pub struct InterchangeImportLimitsV1 {
    max_source_bytes: usize,
    max_response_bytes: usize,
}

impl InterchangeImportLimitsV1 {
    /// Set the separate bounds for source text and the complete import response.
    #[must_use]
    pub const fn new(max_source_bytes: usize, max_response_bytes: usize) -> Self {
        Self {
            max_source_bytes,
            max_response_bytes,
        }
    }

    /// Return the maximum source ingress size in bytes.
    #[must_use]
    pub const fn max_source_bytes(self) -> usize {
        self.max_source_bytes
    }

    /// Return the maximum complete response size in bytes.
    #[must_use]
    pub const fn max_response_bytes(self) -> usize {
        self.max_response_bytes
    }
}

/// One static descriptor consumed by CLI and Qt surfaces.
#[derive(Debug, JsonSchema, Serialize)]
pub struct InterchangeFormatDescriptorV1 {
    canonical_name: &'static str,
    display_name: &'static str,
    format_id: &'static str,
    profile_id: &'static str,
    input_aliases: &'static [&'static str],
    input_suffixes: &'static [&'static str],
    operations: &'static [InterchangeOperationV1],
    output_suffixes: &'static [&'static str],
    compression: InterchangeCompressionPolicyV1,
    semantic_loss_policy: InterchangeSemanticLossPolicyV1,
    decoder: InterchangeDecoderKeyV1,
    #[serde(skip)]
    #[schemars(skip)]
    graph_inspection_profile: Option<crate::InterchangeGraphInspectionProfileV1>,
    limits: InterchangeImportLimitsV1,
    conversion_profile: Option<ConversionInputProfileV1>,
}

impl InterchangeFormatDescriptorV1 {
    /// Return the primary lower-case registry name for the format.
    #[must_use]
    pub const fn canonical_name(&self) -> &'static str {
        self.canonical_name
    }

    /// Return the human-readable name for CLI and desktop format lists.
    #[must_use]
    pub const fn display_name(&self) -> &'static str {
        self.display_name
    }
    /// Return the exact public identifier for this interchange format.
    #[must_use]
    pub const fn format_id(&self) -> &'static str {
        self.format_id
    }
    /// Return the exact profile identity used to admit and interpret the source.
    #[must_use]
    pub const fn profile_id(&self) -> &'static str {
        self.profile_id
    }
    /// Return the accepted lower-case aliases for explicit input selection.
    #[must_use]
    pub const fn input_aliases(&self) -> &'static [&'static str] {
        self.input_aliases
    }
    /// Return the dotted lower-case extensions advertised for this input.
    #[must_use]
    pub const fn input_suffixes(&self) -> &'static [&'static str] {
        self.input_suffixes
    }
    /// Return the supported operations for this input format.
    #[must_use]
    pub const fn operations(&self) -> &'static [InterchangeOperationV1] {
        self.operations
    }
    /// Return whether this descriptor admits the requested operation.
    #[must_use]
    pub fn supports_operation(&self, operation: InterchangeOperationV1) -> bool {
        self.operations.contains(&operation)
    }
    /// Return the output suffixes declared by this descriptor, if any.
    #[must_use]
    pub const fn output_suffixes(&self) -> &'static [&'static str] {
        self.output_suffixes
    }
    /// Return the policy the transport must apply to compressed input.
    #[must_use]
    pub const fn compression(&self) -> InterchangeCompressionPolicyV1 {
        self.compression
    }
    /// Return how the decoder handles source facts outside its profile.
    #[must_use]
    pub const fn semantic_loss_policy(&self) -> InterchangeSemanticLossPolicyV1 {
        self.semantic_loss_policy
    }
    /// Return the registered decoder to use for this descriptor.
    #[must_use]
    pub const fn decoder(&self) -> InterchangeDecoderKeyV1 {
        self.decoder
    }
    /// Return the explicitly admitted decoded-graph inspection profile.
    #[must_use]
    pub const fn graph_inspection_profile(
        &self,
    ) -> Option<crate::InterchangeGraphInspectionProfileV1> {
        self.graph_inspection_profile
    }
    /// Return maximum sizes for source ingress and the final import response.
    #[must_use]
    pub const fn limits(&self) -> InterchangeImportLimitsV1 {
        self.limits
    }
    /// Return the conversion input profile when conversion is supported.
    #[must_use]
    pub const fn conversion_profile(&self) -> Option<ConversionInputProfileV1> {
        self.conversion_profile
    }
}

const CML_EXPECTED_INPUT_ALIASES_V1: [&str; 3] = ["cml", "cml1", "cml2"];
const CML_EXPECTED_INPUT_SUFFIXES_V1: [&str; 1] = [".cml"];
const CDXML_EXPECTED_INPUT_ALIASES_V1: [&str; 1] = ["cdxml"];
const CDXML_EXPECTED_INPUT_SUFFIXES_V1: [&str; 1] = [".cdxml"];
const NO_OUTPUT_SUFFIXES_V1: [&str; 0] = [];
const DOCUMENT_IMPORT_NEW_OPERATIONS_V1: [InterchangeOperationV1; 1] =
    [InterchangeOperationV1::DocumentImportNew];
const DOCUMENT_IMPORT_AND_CHEMISTRY_CONVERT_OPERATIONS_V1: [InterchangeOperationV1; 2] = [
    InterchangeOperationV1::DocumentImportNew,
    InterchangeOperationV1::ChemistryConvert,
];
const CML_DESCRIPTOR_V1: InterchangeFormatDescriptorV1 = InterchangeFormatDescriptorV1 {
    canonical_name: "cml",
    display_name: "Chemical Markup Language (CML/CML2)",
    format_id: CML_SIMPLE_MOLECULE_IMPORT_FORMAT_V1,
    profile_id: CML_SIMPLE_MOLECULE_IMPORT_PROFILE_V1,
    input_aliases: &CML_EXPECTED_INPUT_ALIASES_V1,
    input_suffixes: &CML_EXPECTED_INPUT_SUFFIXES_V1,
    operations: &DOCUMENT_IMPORT_AND_CHEMISTRY_CONVERT_OPERATIONS_V1,
    output_suffixes: &NO_OUTPUT_SUFFIXES_V1,
    compression: InterchangeCompressionPolicyV1::Forbidden,
    semantic_loss_policy: InterchangeSemanticLossPolicyV1::RejectUnrepresentedSemantics,
    decoder: InterchangeDecoderKeyV1::CmlSimpleMolecule,
    graph_inspection_profile: Some(crate::InterchangeGraphInspectionProfileV1::CmlSimpleMolecule),
    limits: InterchangeImportLimitsV1::new(
        CML_IMPORT_MAX_SOURCE_BYTES_V1,
        INTERCHANGE_IMPORT_MAX_RESPONSE_BYTES_V1,
    ),
    conversion_profile: Some(ConversionInputProfileV1::new(
        CML_IMPORT_MAX_SOURCE_BYTES_V1,
        InterchangeRuntimeRequirementV1::RuntimeFree,
    )),
};
const CDXML_DESCRIPTOR_V1: InterchangeFormatDescriptorV1 = InterchangeFormatDescriptorV1 {
    canonical_name: "cdxml",
    display_name: "ChemDraw XML (CDXML)",
    format_id: CDXML_SIMPLE_MOLECULE_IMPORT_FORMAT_V1,
    profile_id: CDXML_SIMPLE_MOLECULE_IMPORT_PROFILE_V1,
    input_aliases: &CDXML_EXPECTED_INPUT_ALIASES_V1,
    input_suffixes: &CDXML_EXPECTED_INPUT_SUFFIXES_V1,
    operations: &DOCUMENT_IMPORT_NEW_OPERATIONS_V1,
    output_suffixes: &NO_OUTPUT_SUFFIXES_V1,
    compression: InterchangeCompressionPolicyV1::Forbidden,
    semantic_loss_policy: InterchangeSemanticLossPolicyV1::RejectUnrepresentedSemantics,
    decoder: InterchangeDecoderKeyV1::CdxmlSimpleMolecule,
    graph_inspection_profile: None,
    limits: InterchangeImportLimitsV1::new(
        CDXML_SIMPLE_MOLECULE_IMPORT_MAX_SOURCE_BYTES_V1,
        INTERCHANGE_IMPORT_MAX_RESPONSE_BYTES_V1,
    ),
    conversion_profile: None,
};
const SDF_EXPECTED_INPUT_ALIASES_V1: [&str; 2] = ["sdf", "sd"];
const SDF_EXPECTED_INPUT_SUFFIXES_V1: [&str; 2] = [".sdf", ".sd"];
const SDF_DESCRIPTOR_V1: InterchangeFormatDescriptorV1 = InterchangeFormatDescriptorV1 {
    canonical_name: "sdf",
    display_name: "Structure Data File (SDF)",
    format_id: SDF_IMPORT_FORMAT_V1,
    profile_id: SDF_IMPORT_PROFILE_V1,
    input_aliases: &SDF_EXPECTED_INPUT_ALIASES_V1,
    input_suffixes: &SDF_EXPECTED_INPUT_SUFFIXES_V1,
    operations: &DOCUMENT_IMPORT_AND_CHEMISTRY_CONVERT_OPERATIONS_V1,
    output_suffixes: &NO_OUTPUT_SUFFIXES_V1,
    compression: InterchangeCompressionPolicyV1::Forbidden,
    semantic_loss_policy: InterchangeSemanticLossPolicyV1::RejectUnrepresentedSemantics,
    decoder: InterchangeDecoderKeyV1::Sdf,
    graph_inspection_profile: Some(crate::InterchangeGraphInspectionProfileV1::SdfNativeSemantic),
    limits: InterchangeImportLimitsV1::new(
        SDF_MAX_INPUT_BYTES,
        INTERCHANGE_IMPORT_MAX_RESPONSE_BYTES_V1,
    ),
    conversion_profile: Some(ConversionInputProfileV1::new(
        SDF_MAX_INPUT_BYTES,
        InterchangeRuntimeRequirementV1::RuntimeRequired,
    )),
};

/// The sole static API-owned interchange registry.
pub struct InterchangeFormatRegistryV1;

impl InterchangeFormatRegistryV1 {
    /// Return every enabled descriptor in deterministic API order.
    #[must_use]
    pub const fn descriptors() -> &'static [InterchangeFormatDescriptorV1] {
        // File/Open handles compare descriptor addresses across catalog snapshots.
        static DESCRIPTORS: [InterchangeFormatDescriptorV1; 3] =
            [CML_DESCRIPTOR_V1, CDXML_DESCRIPTOR_V1, SDF_DESCRIPTOR_V1];
        &DESCRIPTORS
    }

    /// Resolve one exact lower-case input alias without guessing or suffix fallback.
    ///
    /// # Errors
    ///
    /// Returns `FormatAliasUnsupported` if the registry does not list the alias.
    pub fn lookup_input_alias(
        alias: &str,
    ) -> Result<&'static InterchangeFormatDescriptorV1, InterchangeImportRefusalV1> {
        Self::descriptors()
            .iter()
            .find(|descriptor| descriptor.input_aliases.contains(&alias))
            .ok_or_else(|| {
                InterchangeImportRefusalV1::for_reason(
                    InterchangeImportRefusalReasonV1::FormatAliasUnsupported,
                )
            })
    }

    /// Resolve one exact lower-case suffix without filename inference.
    ///
    /// # Errors
    ///
    /// Returns `FormatAliasUnsupported` if the registry does not list the suffix.
    pub fn lookup_input_suffix(
        suffix: &str,
    ) -> Result<&'static InterchangeFormatDescriptorV1, InterchangeImportRefusalV1> {
        Self::descriptors()
            .iter()
            .find(|descriptor| descriptor.input_suffixes.contains(&suffix))
            .ok_or_else(|| {
                InterchangeImportRefusalV1::for_reason(
                    InterchangeImportRefusalReasonV1::FormatAliasUnsupported,
                )
            })
    }

    /// Prove the API descriptor exactly joins the chemistry profile and document targets.
    ///
    /// # Errors
    ///
    /// Returns `InternalFailure` if any descriptor disagrees with its owner contract.
    pub fn validate_exact_join() -> Result<(), InterchangeImportRefusalV1> {
        let document_import_and_chemistry_convert = [
            InterchangeOperationV1::DocumentImportNew,
            InterchangeOperationV1::ChemistryConvert,
        ];
        let document_import_only = [InterchangeOperationV1::DocumentImportNew];
        if CML_DESCRIPTOR_V1.display_name == "Chemical Markup Language (CML/CML2)"
            && CML_DESCRIPTOR_V1.format_id == CML_SIMPLE_MOLECULE_IMPORT_FORMAT_V1
            && CML_DESCRIPTOR_V1.profile_id == CML_SIMPLE_MOLECULE_IMPORT_PROFILE_ID_V1
            && CML_DESCRIPTOR_V1.input_aliases == CML_EXPECTED_INPUT_ALIASES_V1
            && CML_DESCRIPTOR_V1.input_suffixes == CML_EXPECTED_INPUT_SUFFIXES_V1
            && CML_DESCRIPTOR_V1.operations == document_import_and_chemistry_convert
            && CML_DESCRIPTOR_V1.output_suffixes == NO_OUTPUT_SUFFIXES_V1
            && CDXML_DESCRIPTOR_V1.display_name == "ChemDraw XML (CDXML)"
            && CDXML_DESCRIPTOR_V1.format_id == CHEMISTRY_CDXML_FORMAT_ID_V1
            && CDXML_DESCRIPTOR_V1.profile_id == CHEMISTRY_CDXML_PROFILE_ID_V1
            && CDXML_DESCRIPTOR_V1.input_aliases == CDXML_EXPECTED_INPUT_ALIASES_V1
            && CDXML_DESCRIPTOR_V1.input_suffixes == CDXML_EXPECTED_INPUT_SUFFIXES_V1
            && CDXML_DESCRIPTOR_V1.operations == document_import_only
            && CDXML_DESCRIPTOR_V1.output_suffixes == NO_OUTPUT_SUFFIXES_V1
            && SDF_DESCRIPTOR_V1.format_id == SDF_IMPORT_FORMAT_V1
            && SDF_DESCRIPTOR_V1.profile_id == SDF_IMPORT_PROFILE_V1
            && SDF_DESCRIPTOR_V1.input_aliases == SDF_EXPECTED_INPUT_ALIASES_V1
            && SDF_DESCRIPTOR_V1.input_suffixes == SDF_EXPECTED_INPUT_SUFFIXES_V1
            && SDF_DESCRIPTOR_V1.operations == document_import_and_chemistry_convert
            && SDF_DESCRIPTOR_V1.output_suffixes == NO_OUTPUT_SUFFIXES_V1
            && CML_DESCRIPTOR_V1.compression == InterchangeCompressionPolicyV1::Forbidden
            && SDF_DESCRIPTOR_V1.compression == InterchangeCompressionPolicyV1::Forbidden
            && CDXML_DESCRIPTOR_V1.compression == InterchangeCompressionPolicyV1::Forbidden
            && CML_DESCRIPTOR_V1.semantic_loss_policy
                == InterchangeSemanticLossPolicyV1::RejectUnrepresentedSemantics
            && SDF_DESCRIPTOR_V1.semantic_loss_policy
                == InterchangeSemanticLossPolicyV1::RejectUnrepresentedSemantics
            && CDXML_DESCRIPTOR_V1.semantic_loss_policy
                == InterchangeSemanticLossPolicyV1::RejectUnrepresentedSemantics
            && CML_DESCRIPTOR_V1.decoder == InterchangeDecoderKeyV1::CmlSimpleMolecule
            && CDXML_DESCRIPTOR_V1.decoder == InterchangeDecoderKeyV1::CdxmlSimpleMolecule
            && SDF_DESCRIPTOR_V1.decoder == InterchangeDecoderKeyV1::Sdf
            && CML_DESCRIPTOR_V1.graph_inspection_profile
                == Some(crate::InterchangeGraphInspectionProfileV1::CmlSimpleMolecule)
            && SDF_DESCRIPTOR_V1.graph_inspection_profile
                == Some(crate::InterchangeGraphInspectionProfileV1::SdfNativeSemantic)
            && CDXML_DESCRIPTOR_V1.graph_inspection_profile.is_none()
            && CML_DESCRIPTOR_V1.limits.max_source_bytes == CML_IMPORT_MAX_SOURCE_BYTES_V1
            && SDF_DESCRIPTOR_V1.limits.max_source_bytes == SDF_MAX_INPUT_BYTES
            && CDXML_DESCRIPTOR_V1.limits.max_source_bytes
                == CDXML_SIMPLE_MOLECULE_IMPORT_MAX_SOURCE_BYTES_V1
            && CML_DESCRIPTOR_V1.limits.max_response_bytes
                == INTERCHANGE_IMPORT_MAX_RESPONSE_BYTES_V1
            && SDF_DESCRIPTOR_V1.limits.max_response_bytes
                == INTERCHANGE_IMPORT_MAX_RESPONSE_BYTES_V1
            && CDXML_DESCRIPTOR_V1.limits.max_response_bytes
                == INTERCHANGE_IMPORT_MAX_RESPONSE_BYTES_V1
            && CML_DESCRIPTOR_V1.conversion_profile.is_some_and(|profile| {
                profile.max_source_bytes == CML_DESCRIPTOR_V1.limits.max_source_bytes
                    && profile.runtime_requirement == InterchangeRuntimeRequirementV1::RuntimeFree
            })
            && SDF_DESCRIPTOR_V1.conversion_profile.is_some_and(|profile| {
                profile.max_source_bytes == SDF_DESCRIPTOR_V1.limits.max_source_bytes
                    && profile.runtime_requirement
                        == InterchangeRuntimeRequirementV1::RuntimeRequired
            })
            && CDXML_DESCRIPTOR_V1.conversion_profile.is_none()
        {
            Ok(())
        } else {
            Err(InterchangeImportRefusalV1::for_reason(
                InterchangeImportRefusalReasonV1::InternalFailure,
            ))
        }
    }
}

/// Closed refusal categories for interchange import.
#[derive(Clone, Copy, Debug, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum InterchangeImportRefusalCategoryV1 {
    /// The source could not be decoded or its graph did not validate.
    ConversionFailed,
    /// The source's syntax, profile, facts, or requested direction are outside support.
    ConversionUnsupported,
    /// A source, structure, or response budget was exceeded.
    ResourceLimit,
    /// The decoded candidate could not become an admitted Ferrum document.
    DocumentAdmissionFailed,
    /// The destination fence or live receipt cannot authorize the operation.
    StaleDocument,
    /// The required native chemistry capability is unavailable.
    ChemistryUnavailable,
}

/// Closed recovery instruction paired exactly with one refusal category.
#[derive(Clone, Copy, Debug, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum InterchangeImportRecoveryV1 {
    /// Provide source data in a valid supported interchange format.
    ChooseSupportedFormat,
    /// Remove unsupported input features or choose a supported profile and direction.
    RemoveUnsupportedFeatures,
    /// Reduce the source or requested result to fit the applicable bounds.
    ReduceInput,
    /// Retry document admission or report a persistent problem.
    RetryOrReportProblem,
    /// Refresh the live document or receipt before retrying.
    ReopenOrRetry,
    /// Supply the native chemistry runtime required by this profile.
    InstallChemistryRuntime,
}

/// Every interchange failure and resource reason, with no free-text variant.
#[derive(Clone, Copy, Debug, Eq, JsonSchema, PartialEq, Serialize)]
#[allow(clippy::enum_variant_names)]
#[serde(rename_all = "snake_case")]
pub enum InterchangeImportRefusalReasonV1 {
    /// The source bytes do not decode as UTF-8.
    InvalidUtf8,
    /// The source is not well-formed XML.
    InvalidXml,
    /// The XML declaration is malformed or declares an unsupported encoding or version.
    InvalidXmlDeclaration,
    /// The source contains text in a position requiring structure.
    UnexpectedXmlText,
    /// The source contains an XML node outside the admitted structure.
    UnexpectedXmlNode,
    /// An authored scalar value does not parse in the profile.
    InvalidScalar,
    /// A coordinate has an invalid lexical representation.
    InvalidCoordinate,
    /// A coordinate evaluates to an infinity or NaN.
    CoordinateNotFinite,
    /// A finite coordinate exceeds the profile's allowed range.
    CoordinateOutOfRange,
    /// Source identifiers repeat where the profile requires unique IDs.
    DuplicateSourceId,
    /// Two source atoms have the same ID in a molecule.
    DuplicateAtomId,
    /// A bond references an atom that is absent from the source record.
    DanglingBond,
    /// A bond references the same atom at both ends.
    SelfBond,
    /// More than one bond addresses the same pair of atoms.
    DuplicateBond,
    /// The decoded record cannot form a valid molecular graph.
    InvalidGraph,
    /// The source contains no importable molecular records.
    EmptyDocument,
    /// An XML namespace is outside the selected profile.
    NamespaceUnsupported,
    /// The source root element is outside the selected profile.
    RootUnsupported,
    /// The source does not satisfy the declared import profile.
    ProfileMismatch,
    /// An attribute is outside the profile's supported vocabulary.
    AttributeUnsupported,
    /// A packed array attribute cannot be represented by this profile.
    ArrayAttributeUnsupported,
    /// The decoder found a source fact that this profile cannot preserve.
    UnrepresentedSemanticFact,
    /// The source declares an XML document type.
    DtdForbidden,
    /// The source uses a forbidden XML entity.
    EntityForbidden,
    /// The source references a resource outside the supplied bytes.
    ExternalResourceForbidden,
    /// The source requests XML inclusion through XInclude.
    XincludeForbidden,
    /// The source requests an XML stylesheet.
    StylesheetForbidden,
    /// The transport detected compressed source content.
    CompressionForbidden,
    /// No registered descriptor matches the requested input alias or suffix.
    FormatAliasUnsupported,
    /// The resolved format does not admit the requested input or output direction.
    DirectionUnsupported,
    /// The source exceeds the byte limit for ingress.
    InputBytesLimit,
    /// XML text exceeds the decoder's text byte budget.
    XmlTextBytesLimit,
    /// The declaration exceeds the XML profile's declaration budget.
    XmlDeclarationLimit,
    /// XML comments exceed the decoder's comment byte budget.
    CommentBytesLimit,
    /// Processing instruction data exceed the decoder's byte budget.
    PiBytesLimit,
    /// The document exceeds the allowed number of XML elements.
    XmlElementLimit,
    /// XML nesting exceeds the maximum permitted depth.
    XmlDepthLimit,
    /// The source exceeds the XML attribute budget.
    XmlAttributeLimit,
    /// An XML attribute value exceeds the permitted size.
    AttributeValueLimit,
    /// The source contains more molecular records than the profile admits.
    RecordLimit,
    /// An individual molecular record has too many atoms.
    AtomsPerRecordLimit,
    /// Combined atom count exceeds the source atom budget.
    AtomLimit,
    /// An individual molecular record has too many bonds.
    BondsPerRecordLimit,
    /// Combined bond count exceeds the source bond budget.
    BondLimit,
    /// Tracking source identifiers would exceed the mapping budget.
    SourceIdMapLimit,
    /// Source identifier text exceeds the profile's identifier budget.
    IdentifierBytesLimit,
    /// The proposed CDML exceeds the document candidate budget.
    CandidateBytesLimit,
    /// The serialized completion exceeds the public response budget.
    ResponseBytesLimit,
    /// The generated CDML did not pass document validation.
    CandidateValidationFailed,
    /// The candidate or completion could not be serialized.
    SerializationFailed,
    /// A required registry or execution invariant failed.
    InternalFailure,
    /// The expected revision differs from the current revision.
    RevisionMismatch,
    /// The expected digest differs from the current document digest.
    DigestMismatch,
    /// The live receipt no longer applies to the current document.
    LiveReceiptStale,
    /// There is no usable live receipt for this operation.
    LiveReceiptUnavailable,
    /// The decoder could not obtain its required chemistry runtime.
    ChemistryRuntimeUnavailable,
}

/// Redacted exact refusal triple. Fields are private so callers cannot forge invalid triples.
#[derive(Clone, Copy, Debug, Eq, JsonSchema, PartialEq, Serialize)]
pub struct InterchangeImportRefusalV1 {
    category: InterchangeImportRefusalCategoryV1,
    reason: InterchangeImportRefusalReasonV1,
    recovery: InterchangeImportRecoveryV1,
}

impl InterchangeImportRefusalV1 {
    /// Map a specific refusal reason to its fixed public category and recovery.
    #[must_use]
    pub const fn for_reason(reason: InterchangeImportRefusalReasonV1) -> Self {
        let (category, recovery) = match reason {
            InterchangeImportRefusalReasonV1::InvalidUtf8
            | InterchangeImportRefusalReasonV1::InvalidXml
            | InterchangeImportRefusalReasonV1::InvalidXmlDeclaration
            | InterchangeImportRefusalReasonV1::UnexpectedXmlText
            | InterchangeImportRefusalReasonV1::UnexpectedXmlNode
            | InterchangeImportRefusalReasonV1::InvalidScalar
            | InterchangeImportRefusalReasonV1::InvalidCoordinate
            | InterchangeImportRefusalReasonV1::CoordinateNotFinite
            | InterchangeImportRefusalReasonV1::CoordinateOutOfRange
            | InterchangeImportRefusalReasonV1::DuplicateSourceId
            | InterchangeImportRefusalReasonV1::DuplicateAtomId
            | InterchangeImportRefusalReasonV1::DanglingBond
            | InterchangeImportRefusalReasonV1::SelfBond
            | InterchangeImportRefusalReasonV1::DuplicateBond
            | InterchangeImportRefusalReasonV1::InvalidGraph
            | InterchangeImportRefusalReasonV1::EmptyDocument => (
                InterchangeImportRefusalCategoryV1::ConversionFailed,
                InterchangeImportRecoveryV1::ChooseSupportedFormat,
            ),
            InterchangeImportRefusalReasonV1::NamespaceUnsupported
            | InterchangeImportRefusalReasonV1::RootUnsupported
            | InterchangeImportRefusalReasonV1::ProfileMismatch
            | InterchangeImportRefusalReasonV1::AttributeUnsupported
            | InterchangeImportRefusalReasonV1::ArrayAttributeUnsupported
            | InterchangeImportRefusalReasonV1::UnrepresentedSemanticFact
            | InterchangeImportRefusalReasonV1::DtdForbidden
            | InterchangeImportRefusalReasonV1::EntityForbidden
            | InterchangeImportRefusalReasonV1::ExternalResourceForbidden
            | InterchangeImportRefusalReasonV1::XincludeForbidden
            | InterchangeImportRefusalReasonV1::StylesheetForbidden
            | InterchangeImportRefusalReasonV1::CompressionForbidden
            | InterchangeImportRefusalReasonV1::FormatAliasUnsupported
            | InterchangeImportRefusalReasonV1::DirectionUnsupported => (
                InterchangeImportRefusalCategoryV1::ConversionUnsupported,
                InterchangeImportRecoveryV1::RemoveUnsupportedFeatures,
            ),
            InterchangeImportRefusalReasonV1::InputBytesLimit
            | InterchangeImportRefusalReasonV1::XmlTextBytesLimit
            | InterchangeImportRefusalReasonV1::XmlDeclarationLimit
            | InterchangeImportRefusalReasonV1::CommentBytesLimit
            | InterchangeImportRefusalReasonV1::PiBytesLimit
            | InterchangeImportRefusalReasonV1::XmlElementLimit
            | InterchangeImportRefusalReasonV1::XmlDepthLimit
            | InterchangeImportRefusalReasonV1::XmlAttributeLimit
            | InterchangeImportRefusalReasonV1::AttributeValueLimit
            | InterchangeImportRefusalReasonV1::RecordLimit
            | InterchangeImportRefusalReasonV1::AtomsPerRecordLimit
            | InterchangeImportRefusalReasonV1::AtomLimit
            | InterchangeImportRefusalReasonV1::BondsPerRecordLimit
            | InterchangeImportRefusalReasonV1::BondLimit
            | InterchangeImportRefusalReasonV1::SourceIdMapLimit
            | InterchangeImportRefusalReasonV1::IdentifierBytesLimit
            | InterchangeImportRefusalReasonV1::CandidateBytesLimit
            | InterchangeImportRefusalReasonV1::ResponseBytesLimit => (
                InterchangeImportRefusalCategoryV1::ResourceLimit,
                InterchangeImportRecoveryV1::ReduceInput,
            ),
            InterchangeImportRefusalReasonV1::CandidateValidationFailed
            | InterchangeImportRefusalReasonV1::SerializationFailed
            | InterchangeImportRefusalReasonV1::InternalFailure => (
                InterchangeImportRefusalCategoryV1::DocumentAdmissionFailed,
                InterchangeImportRecoveryV1::RetryOrReportProblem,
            ),
            InterchangeImportRefusalReasonV1::RevisionMismatch
            | InterchangeImportRefusalReasonV1::DigestMismatch
            | InterchangeImportRefusalReasonV1::LiveReceiptStale
            | InterchangeImportRefusalReasonV1::LiveReceiptUnavailable => (
                InterchangeImportRefusalCategoryV1::StaleDocument,
                InterchangeImportRecoveryV1::ReopenOrRetry,
            ),
            InterchangeImportRefusalReasonV1::ChemistryRuntimeUnavailable => (
                InterchangeImportRefusalCategoryV1::ChemistryUnavailable,
                InterchangeImportRecoveryV1::InstallChemistryRuntime,
            ),
        };
        Self {
            category,
            reason,
            recovery,
        }
    }
    /// Return the coarse failure category for caller dispatch.
    #[must_use]
    pub const fn category(self) -> InterchangeImportRefusalCategoryV1 {
        self.category
    }
    /// Return the precise bounded reason for this refusal.
    #[must_use]
    pub const fn reason(self) -> InterchangeImportRefusalReasonV1 {
        self.reason
    }
    /// Return the recovery instruction assigned to this reason.
    #[must_use]
    pub const fn recovery(self) -> InterchangeImportRecoveryV1 {
        self.recovery
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_joins_the_owning_crates_and_refuses_unknown_aliases() {
        InterchangeFormatRegistryV1::validate_exact_join().expect("exact interchange join");
        let descriptor =
            InterchangeFormatRegistryV1::lookup_input_alias("cml2").expect("CML2 alias");
        assert_eq!(
            descriptor.profile_id(),
            CML_SIMPLE_MOLECULE_IMPORT_PROFILE_V1
        );
        let refusal =
            InterchangeFormatRegistryV1::lookup_input_alias("xml").expect_err("unknown alias");
        assert_eq!(
            refusal.reason(),
            InterchangeImportRefusalReasonV1::FormatAliasUnsupported
        );
        assert_eq!(
            refusal.category(),
            InterchangeImportRefusalCategoryV1::ConversionUnsupported
        );
        let suffix = InterchangeFormatRegistryV1::lookup_input_suffix(".sd").expect("SDF suffix");
        assert_eq!(suffix.decoder(), InterchangeDecoderKeyV1::Sdf);
    }

    #[test]
    fn cdxml_descriptor_uses_the_chemistry_source_byte_limit() {
        let descriptor =
            InterchangeFormatRegistryV1::lookup_input_alias("cdxml").expect("CDXML descriptor");
        assert_eq!(
            descriptor.limits().max_source_bytes(),
            CDXML_SIMPLE_MOLECULE_IMPORT_MAX_SOURCE_BYTES_V1
        );
    }

    #[test]
    fn every_enabled_descriptor_has_one_closed_decoder_and_complete_transport_policy() {
        for descriptor in InterchangeFormatRegistryV1::descriptors() {
            assert!(!descriptor.input_aliases().is_empty());
            assert!(!descriptor.input_suffixes().is_empty());
            assert!(!descriptor.profile_id().is_empty());
            assert!(descriptor.limits().max_source_bytes() > 0);
            assert!(descriptor.limits().max_response_bytes() > 0);
            assert!(matches!(
                descriptor.decoder(),
                InterchangeDecoderKeyV1::CmlSimpleMolecule
                    | InterchangeDecoderKeyV1::CdxmlSimpleMolecule
                    | InterchangeDecoderKeyV1::Sdf
            ));
        }
    }

    #[test]
    fn refusal_dto_serializes_only_the_typed_recovery_triple() {
        let refusal =
            InterchangeImportRefusalV1::for_reason(InterchangeImportRefusalReasonV1::XmlDepthLimit);
        assert_eq!(
            serde_json::to_value(refusal).expect("refusal serializes"),
            serde_json::json!({
                "category": "resource_limit",
                "reason": "xml_depth_limit",
                "recovery": "reduce_input",
            })
        );
    }
}
