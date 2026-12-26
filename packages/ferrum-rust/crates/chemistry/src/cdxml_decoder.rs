//! Bounded Rust-owned CDXML simple-molecule import profile.

#[path = "cdxml_decoder/parser.rs"]
mod parser;
#[path = "cdxml_decoder/values.rs"]
mod values;

use thiserror::Error;
use xmlparser::Tokenizer;

use crate::{
    AtomicNumber, BondDirection, BondOrder, Coordinates, InterchangeRecordV1, MolAtom, MolBond,
    MolGraph, Point2,
};

/// Maximum accepted source size for the bounded CDXML simple-molecule profile.
pub const CDXML_SIMPLE_MOLECULE_IMPORT_MAX_SOURCE_BYTES_V1: usize = 1_048_576;

/// A declared, intentionally omitted CDXML source category.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum CdxmlLossCategoryV1 {
    /// XML surface syntax such as the declaration, comments, and processing instructions.
    LexicalSyntax,
    /// Document and page display preferences outside the molecule record.
    DocumentViewMetadata,
}

/// A fixed-single CDXML bond depiction retained until document admission.
///
/// This source-specific fact is deliberately separate from stereochemical
/// [`BondDirection`].  Its order is the source `MolGraph` bond order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CdxmlBondPresentationV1 {
    /// A wavy stroke along a single bond.
    Wavy,
    /// A thick solid stroke along a single bond.
    Bold,
    /// A dashed stroke along a single bond.
    Dashed,
}

/// One source fragment converted into an owned chemistry record.
#[derive(Clone, Debug, PartialEq)]
pub struct CdxmlDecodedRecordV1 {
    source_fragment_id: String,
    record: InterchangeRecordV1,
    bond_presentations: Vec<Option<CdxmlBondPresentationV1>>,
}
impl CdxmlDecodedRecordV1 {
    /// Construct one internally validated CDXML record and its source-order
    /// presentation carrier.
    ///
    /// `bond_presentations[index]` always describes `record.molecule().bonds()[index]`.
    pub(crate) fn new(
        source_fragment_id: String,
        record: InterchangeRecordV1,
        bond_presentations: Vec<Option<CdxmlBondPresentationV1>>,
    ) -> Result<Self> {
        let bonds = record.molecule().bonds();
        if bond_presentations.len() != bonds.len()
            || bond_presentations
                .iter()
                .zip(bonds)
                .any(|(presentation, bond)| {
                    presentation.is_some()
                        && (bond.order() != BondOrder::Single
                            || bond.direction() != BondDirection::None)
                })
        {
            return refused(CdxmlRefusalReasonV1::InternalFailure);
        }
        Ok(Self {
            source_fragment_id,
            record,
            bond_presentations,
        })
    }
    /// Return the fragment identifier carried by the CDXML source.
    #[must_use]
    pub fn source_fragment_id(&self) -> &str {
        &self.source_fragment_id
    }
    /// Return the owned chemistry record for this source fragment.
    #[must_use]
    pub fn record(&self) -> &InterchangeRecordV1 {
        &self.record
    }
    /// Return one optional source display style per bond in graph order.
    #[must_use]
    pub fn bond_presentations(&self) -> &[Option<CdxmlBondPresentationV1>] {
        &self.bond_presentations
    }
}

/// Ordered records and a canonical, deduplicated set of declared source losses.
#[derive(Clone, Debug, PartialEq)]
pub struct CdxmlDecodedDocumentV1 {
    pub(crate) records: Vec<CdxmlDecodedRecordV1>,
    pub(crate) declared_losses: Vec<CdxmlLossCategoryV1>,
}
impl CdxmlDecodedDocumentV1 {
    /// Return the molecular fragments in page and fragment order.
    #[must_use]
    pub fn records(&self) -> &[CdxmlDecodedRecordV1] {
        &self.records
    }
    #[must_use]
    /// Return loss categories in canonical enum order, with each category at most once.
    pub fn declared_losses(&self) -> &[CdxmlLossCategoryV1] {
        &self.declared_losses
    }
}

/// Closed, redacted reasons a CDXML source cannot enter this profile.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CdxmlRefusalReasonV1 {
    /// The source bytes are not valid UTF-8.
    InvalidUtf8,
    /// The XML tokenizer rejected the source or its element structure is malformed.
    InvalidXml,
    /// The XML declaration is not a supported initial UTF-8 XML 1.0 declaration.
    InvalidXmlDeclaration,
    /// Character data appeared at a location that accepts only whitespace.
    UnexpectedXmlText,
    /// A node such as a CDATA section appeared outside the accepted XML grammar.
    UnexpectedXmlNode,
    /// A scalar value violates the supported syntax or domain for its field.
    InvalidScalar,
    /// The coordinate is missing or could not be parsed in the supported syntax.
    InvalidCoordinate,
    /// A parsed coordinate is infinite or NaN.
    CoordinateNotFinite,
    /// A finite source coordinate exceeds the allowed magnitude.
    CoordinateOutOfRange,
    /// A source molecule or fragment identifier repeats in the document.
    DuplicateSourceId,
    /// An atom identifier repeats within its molecule.
    DuplicateAtomId,
    /// A bond cites an atom identifier absent from its molecule.
    DanglingBond,
    /// Both bond endpoints resolve to the same atom.
    SelfBond,
    /// An unordered pair of atoms has more than one bond.
    DuplicateBond,
    /// The decoded atoms or bonds violate the molecule graph invariants.
    InvalidGraph,
    /// The source contains no accepted molecular records.
    EmptyDocument,
    /// The source uses namespace syntax excluded from this CDXML profile.
    NamespaceUnsupported,
    /// The document root is not the supported unprefixed CDXML element.
    RootUnsupported,
    /// An attribute is unexpected or repeated at its location.
    AttributeUnsupported,
    /// A source feature cannot be represented by this simple-molecule profile.
    UnrepresentedSemanticFact,
    /// The source uses a DTD other than the recognized declaration with no internal subset.
    DtdForbidden,
    /// The source contains an XML entity reference.
    EntityForbidden,
    /// The source exceeds the input byte budget.
    InputBytesLimit,
    /// The XML element count exceeds the parser's budget.
    XmlElementLimit,
    /// An XML attribute value exceeds its byte budget.
    AttributeValueLimit,
    /// The document contains more molecular records than the profile permits.
    RecordLimit,
    /// A molecule exceeds the per-record atom count limit.
    AtomsPerRecordLimit,
    /// A molecule exceeds the per-record bond count limit.
    BondsPerRecordLimit,
    /// A source identifier exceeds the byte limit.
    IdentifierBytesLimit,
    /// An internal parser invariant failed while converting source facts.
    InternalFailure,
}

/// Redacted rejection from the closed CDXML decoder.
#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
#[error("CDXML input refused: {reason:?}")]
pub struct CdxmlDecoderErrorV1 {
    pub(crate) reason: CdxmlRefusalReasonV1,
}
impl CdxmlDecoderErrorV1 {
    /// Return the refusal category without retaining source text.
    #[must_use]
    pub const fn reason(self) -> CdxmlRefusalReasonV1 {
        self.reason
    }
}
type Result<T> = std::result::Result<T, CdxmlDecoderErrorV1>;
fn refused<T>(reason: CdxmlRefusalReasonV1) -> Result<T> {
    Err(CdxmlDecoderErrorV1 { reason })
}

/// Decode bounded UTF-8 CDXML into direct page-fragment chemistry records.
///
/// The result preserves source fragment order and reports accepted source
/// features that are omitted from the chemistry records as declared losses.
///
/// # Errors
///
/// Returns [`CdxmlDecoderErrorV1`] for malformed XML, unsupported CDXML features,
/// limit violations, or atom and bond facts outside the bounded profile.
pub fn decode_cdxml_bytes_v1(input: &[u8]) -> Result<CdxmlDecodedDocumentV1> {
    let input = input.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(input);
    if input.len() > CDXML_SIMPLE_MOLECULE_IMPORT_MAX_SOURCE_BYTES_V1 {
        return refused(CdxmlRefusalReasonV1::InputBytesLimit);
    }
    let source = std::str::from_utf8(input).map_err(|_| CdxmlDecoderErrorV1 {
        reason: CdxmlRefusalReasonV1::InvalidUtf8,
    })?;
    let mut parser = parser::Parser::new();
    for token in Tokenizer::from(source) {
        parser.token(token.map_err(|_| CdxmlDecoderErrorV1 {
            reason: CdxmlRefusalReasonV1::InvalidXml,
        })?)?;
    }
    parser.finish()
}

#[cfg(test)]
#[path = "cdxml_tests.rs"]
mod cdxml_tests;
