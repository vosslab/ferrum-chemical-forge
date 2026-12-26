use thiserror::Error;

use crate::RecordKind;

/// Core structural validation errors.
#[derive(Clone, Debug, Eq, Error, PartialEq)]
pub enum ModelError {
    /// A source-backed record lacks a valid explicit identifier.
    #[error("{kind:?} record requires a valid explicit source identifier")]
    InvalidSourceIdentity {
        /// Class of the record requiring an identifier.
        kind: RecordKind,
    },
    /// A position contains infinity or NaN.
    #[error("{axis} coordinate must be finite")]
    NonFiniteCoordinate {
        /// Name of the coordinate component that failed validation.
        axis: &'static str,
    },
    /// A supplied element value lacks any non-whitespace characters.
    #[error("present atom element is blank")]
    BlankAtomElement,
    /// An explicitly specified spin multiplicity is zero.
    #[error("present atom multiplicity is zero")]
    ZeroMultiplicity,
    /// A supplied bond-type token lacks any non-whitespace characters.
    #[error("present bond type is blank")]
    BlankBondType,
    /// A non-atom vertex constructor received a kind other than group, text, or query.
    #[error("invalid non-atom vertex kind {kind:?}")]
    InvalidVertexKind {
        /// Rejected record class.
        kind: RecordKind,
    },
    /// A record's internal identity disagrees with its carried source facts.
    #[error("{kind:?} identity does not match its kind, origin, or carried fields")]
    IdentityMismatch {
        /// Class expected for the record being validated.
        kind: RecordKind,
    },
    /// Multiple records claim the same internal locator.
    #[error("duplicate internal identity")]
    DuplicateIdentity,
    /// Multiple records within the molecule share a source identifier.
    #[error("duplicate molecule-local source identifier")]
    DuplicateSourceId,
    /// Both ordered bond endpoints refer to the same typed vertex.
    #[error("bond has identical typed endpoints")]
    SelfBond,
    /// The molecule does not contain the typed vertex named by an endpoint.
    #[error("bond endpoint does not resolve to its declared typed vertex")]
    UnresolvedBondEndpoint,
    /// The endpoint's record identity carries a different kind from its enum variant.
    #[error("vertex reference variant does not match its record kind")]
    VertexKindMismatch,
}
