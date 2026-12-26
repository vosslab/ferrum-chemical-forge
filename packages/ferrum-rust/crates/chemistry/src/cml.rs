//! Closed, non-retaining CML1/CML2 molecule codec.
//!
//! The decoder preserves source chemistry and Cartesian coordinates. Document
//! admission applies the drawing transform to y-down scene coordinates and
//! allocates persistent identities.

use thiserror::Error;

use crate::{AtomicNumber, BondDirection, BondOrder, MolBond, MolBondDirectionError};

/// One source-space atom retained by the closed CML import profile.
#[derive(Clone, Debug, PartialEq)]
pub struct CmlSourceAtomV1 {
    source_id: String,
    element: AtomicNumber,
    formal_charge: Option<i32>,
    isotope: Option<u16>,
    x2: f64,
    y2: f64,
}

impl CmlSourceAtomV1 {
    /// Return the source atom identifier, scoped to its molecule.
    #[must_use]
    pub fn source_id(&self) -> &str {
        &self.source_id
    }
    /// Return the element resolved from the canonical source symbol.
    #[must_use]
    pub const fn element(&self) -> AtomicNumber {
        self.element
    }
    /// Return the explicit formal charge, preserving absence.
    #[must_use]
    pub const fn formal_charge(&self) -> Option<i32> {
        self.formal_charge
    }
    /// Return the isotope mass number when supplied.
    #[must_use]
    pub const fn isotope(&self) -> Option<u16> {
        self.isotope
    }
    /// Return the horizontal 2D source coordinate before drawing-unit conversion.
    #[must_use]
    pub const fn x2(&self) -> f64 {
        self.x2
    }
    /// Return the vertical 2D source coordinate before the drawing transform.
    #[must_use]
    pub const fn y2(&self) -> f64 {
        self.y2
    }
}

/// One owned bond expressed by stable atom-order indexes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CmlSourceBondV1 {
    start: usize,
    end: usize,
    order: BondOrder,
    direction: Option<BondDirection>,
}

impl CmlSourceBondV1 {
    /// Return the first endpoint as a zero-based position in the record's atom list.
    #[must_use]
    pub const fn start(&self) -> usize {
        self.start
    }
    /// Return the second endpoint as a zero-based position in the record's atom list.
    #[must_use]
    pub const fn end(&self) -> usize {
        self.end
    }
    /// Return the normalized chemical order for this source bond.
    #[must_use]
    pub const fn order(&self) -> BondOrder {
        self.order
    }
    /// Return the source wedge or dash direction, when present.
    #[must_use]
    pub const fn direction(&self) -> Option<BondDirection> {
        self.direction
    }
    /// Lower this closed CML source bond into the existing chemistry model.
    ///
    /// # Errors
    ///
    /// Returns [`MolBondDirectionError`] if a represented direction is
    /// incompatible with the bond order.
    pub fn to_mol_bond(&self) -> std::result::Result<MolBond, MolBondDirectionError> {
        match self.direction {
            Some(direction) => {
                MolBond::directed(self.start, self.end, self.order, false, direction)
            }
            None => Ok(MolBond::new(self.start, self.end, self.order, false)),
        }
    }
}

/// One complete source molecule, before document-owned coordinate conversion.
#[derive(Clone, Debug, PartialEq)]
pub struct CmlDecodedRecordV1 {
    source_molecule_id: Option<String>,
    atoms: Vec<CmlSourceAtomV1>,
    bonds: Vec<CmlSourceBondV1>,
}

impl CmlDecodedRecordV1 {
    /// Return the document-local source molecule identifier, when supplied.
    #[must_use]
    pub fn source_molecule_id(&self) -> Option<&str> {
        self.source_molecule_id.as_deref()
    }
    /// Return atoms in the same order used by bond endpoint indexes.
    #[must_use]
    pub fn atoms(&self) -> &[CmlSourceAtomV1] {
        &self.atoms
    }
    /// Return bonds in source order.
    #[must_use]
    pub fn bonds(&self) -> &[CmlSourceBondV1] {
        &self.bonds
    }
}

/// Bounded ordered CML records with no retained XML or toolkit state.
#[derive(Clone, Debug, PartialEq)]
pub struct CmlDecodedDocumentV1 {
    records: Vec<CmlDecodedRecordV1>,
}

/// Closed reasons why a chemistry record cannot be represented as canonical CML2.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CmlEncoderRefusalReasonV1 {
    /// There are no molecule records to serialize.
    EmptyDocument,
    /// A supplied record title is outside the canonical CML2 profile.
    TitleUnsupported,
    /// The record has interchange properties outside the canonical CML2 profile.
    PropertiesUnsupported,
    /// The graph lacks the atom-aligned 2D coordinates required by the profile.
    CoordinatesRequired,
    /// A coordinate is non-finite or too large after conversion to CML2 units.
    CoordinateOutOfRange,
    /// An atom carries a fact that the closed profile cannot encode.
    AtomChemistryUnsupported,
    /// A bond carries an order, aromaticity, or stereo fact the profile cannot encode.
    BondChemistryUnsupported,
    /// The serialized document exceeds the CML2 output byte budget.
    OutputBytesLimit,
    /// The output does not satisfy the closed CML decoder's own profile.
    GeneratedDocumentRejected,
}

/// Redacted refusal from the closed canonical CML2 encoder.
#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
#[error("CML output refused: {reason:?}")]
pub struct CmlEncoderErrorV1 {
    reason: CmlEncoderRefusalReasonV1,
}

impl CmlEncoderErrorV1 {
    /// Return the reason this record set cannot be emitted as canonical CML2.
    #[must_use]
    pub const fn reason(self) -> CmlEncoderRefusalReasonV1 {
        self.reason
    }
}

impl CmlDecodedDocumentV1 {
    /// Return the decoded molecular records in source order.
    #[must_use]
    pub fn records(&self) -> &[CmlDecodedRecordV1] {
        &self.records
    }
}

/// Closed decoder reasons, deliberately free of source excerpts or parser detail.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CmlRefusalReasonV1 {
    /// The source bytes are not valid UTF-8.
    InvalidUtf8,
    /// The XML tokenizer rejected the source or its element structure is malformed.
    InvalidXml,
    /// The XML declaration violates the profile's placement, length, or encoding rules.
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
    /// The XML namespace or prefix is outside the accepted vocabulary.
    NamespaceUnsupported,
    /// The document root is outside the supported syntax.
    RootUnsupported,
    /// The source mixes representations outside the declared CML1 or CML2 profile.
    ProfileMismatch,
    /// An attribute is unexpected or repeated at its location.
    AttributeUnsupported,
    /// An array uses an attribute form that the profile does not decode.
    ArrayAttributeUnsupported,
    /// A source feature cannot be represented by this simple-molecule profile.
    UnrepresentedSemanticFact,
    /// The source uses an unsupported document type declaration.
    DtdForbidden,
    /// The source contains a disallowed entity reference.
    EntityForbidden,
    /// An external identifier requests a resource outside the source document.
    ExternalResourceForbidden,
    /// The XML uses the reserved XInclude prefix.
    XincludeForbidden,
    /// A processing instruction requests an XML stylesheet.
    StylesheetForbidden,
    /// The source exceeds the input byte budget.
    InputBytesLimit,
    /// Decoded XML character data exceeds the cumulative byte budget.
    XmlTextBytesLimit,
    /// The XML declaration exceeds its dedicated byte budget.
    XmlDeclarationLimit,
    /// XML comments exceed the cumulative byte budget.
    CommentBytesLimit,
    /// Processing instructions exceed the cumulative byte budget.
    PiBytesLimit,
    /// The XML element count exceeds the parser's budget.
    XmlElementLimit,
    /// An element would exceed the allowed XML nesting depth.
    XmlDepthLimit,
    /// An element supplies too many attributes.
    XmlAttributeLimit,
    /// An XML attribute value exceeds its byte budget.
    AttributeValueLimit,
    /// The document contains more molecular records than the profile permits.
    RecordLimit,
    /// A molecule exceeds the per-record atom count limit.
    AtomsPerRecordLimit,
    /// The total atom count exceeds the document-wide budget.
    AtomLimit,
    /// A molecule exceeds the per-record bond count limit.
    BondsPerRecordLimit,
    /// The total bond count exceeds the document-wide budget.
    BondLimit,
    /// The combined molecule and atom identifier indexes exceed their entry budget.
    SourceIdMapLimit,
    /// A source identifier exceeds the byte limit.
    IdentifierBytesLimit,
    /// An internal parser invariant failed while converting source facts.
    InternalFailure,
}

/// Redacted rejection from the closed CML decoder.
#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
#[error("CML input refused: {reason:?}")]
pub struct CmlDecoderErrorV1 {
    reason: CmlRefusalReasonV1,
}

impl CmlDecoderErrorV1 {
    /// Return the input refusal category without retaining source XML.
    #[must_use]
    pub const fn reason(self) -> CmlRefusalReasonV1 {
        self.reason
    }
}

type Result<T> = std::result::Result<T, CmlDecoderErrorV1>;
fn refused<T>(reason: CmlRefusalReasonV1) -> Result<T> {
    Err(CmlDecoderErrorV1 { reason })
}

#[path = "cml_decoder.rs"]
mod cml_decoder;
pub use cml_decoder::decode_cml_bytes_v1;

#[path = "cml_encoder.rs"]
mod cml_encoder;
pub use cml_encoder::{encode_cml_decoded_document_v1, encode_cml_interchange_records_v1};

#[cfg(test)]
#[path = "cml_tests.rs"]
mod cml_tests;
