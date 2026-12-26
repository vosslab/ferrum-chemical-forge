//! Shared direct-bond planning primitives.

use thiserror::Error;

/// Revision and content digest used together to bind an operation to a document snapshot.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DocumentFenceV1 {
    revision: u64,
    digest: [u8; 32],
}

impl DocumentFenceV1 {
    /// Capture both values from the same authoritative observation.
    #[must_use]
    pub const fn new(revision: u64, digest: [u8; 32]) -> Self {
        Self { revision, digest }
    }

    /// Session revision supplied when the operation was prepared.
    #[must_use]
    pub const fn revision(self) -> u64 {
        self.revision
    }

    /// Content digest of the observed CDML.
    #[must_use]
    pub const fn digest(self) -> [u8; 32] {
        self.digest
    }
}

/// Finite two-dimensional position in scene points for direct bond authoring.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DirectBondPoint2V1 {
    x: f64,
    y: f64,
}

impl DirectBondPoint2V1 {
    /// Construct an unsnapped scene position.
    ///
    /// # Errors
    ///
    /// Returns `NonFinitePoint` if either coordinate is infinite or NaN.
    pub fn new(x: f64, y: f64) -> Result<Self, DirectBondGestureErrorV1> {
        if x.is_finite() && y.is_finite() {
            Ok(Self { x, y })
        } else {
            Err(DirectBondGestureErrorV1::NonFinitePoint)
        }
    }

    /// Horizontal scene coordinate in points.
    #[must_use]
    pub const fn x(self) -> f64 {
        self.x
    }

    /// Vertical scene coordinate in points.
    #[must_use]
    pub const fn y(self) -> f64 {
        self.y
    }
}

/// Optional hex-grid, angle, and length constraints applied during direct bond planning.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DirectBondSnapPolicyV1 {
    hex_grid: bool,
    angle_increment_degrees: Option<u16>,
    fixed_length_pt: Option<f64>,
}

impl DirectBondSnapPolicyV1 {
    /// Validate and store independent grid, angular, and length settings.
    ///
    /// # Errors
    ///
    /// Returns `InvalidSnapPolicy` unless an enabled angle increment is 15, 30, or 45 degrees and an enabled length is positive and finite.
    pub fn new(
        hex_grid: bool,
        angle_increment_degrees: Option<u16>,
        fixed_length_pt: Option<f64>,
    ) -> Result<Self, DirectBondGestureErrorV1> {
        if !matches!(angle_increment_degrees, None | Some(15 | 30 | 45))
            || fixed_length_pt.is_some_and(|value| !value.is_finite() || value <= 0.0)
        {
            return Err(DirectBondGestureErrorV1::InvalidSnapPolicy);
        }
        Ok(Self {
            hex_grid,
            angle_increment_degrees,
            fixed_length_pt,
        })
    }

    /// Create a policy with every snap constraint disabled.
    #[must_use]
    pub const fn free() -> Self {
        Self {
            hex_grid: false,
            angle_increment_degrees: None,
            fixed_length_pt: None,
        }
    }

    /// Whether hex-grid snapping is enabled.
    #[must_use]
    pub const fn hex_grid(self) -> bool {
        self.hex_grid
    }

    /// Angular increment in degrees, if enabled.
    #[must_use]
    pub const fn angle_increment_degrees(self) -> Option<u16> {
        self.angle_increment_degrees
    }

    /// Fixed prospective bond length in scene points, if enabled.
    #[must_use]
    pub const fn fixed_length_pt(self) -> Option<f64> {
        self.fixed_length_pt
    }
}

/// Refusal while preparing or redeeming a direct bond gesture.
#[derive(Clone, Debug, Error, PartialEq)]
pub enum DirectBondGestureErrorV1 {
    /// The session advanced after the gesture's source observation.
    #[error("direct bond gesture revision is stale")]
    StaleRevision,
    /// The supplied digest differs from the current CDML digest.
    #[error("direct bond gesture digest is stale")]
    StaleDigest,
    /// The gesture was issued by another session.
    #[error("direct bond gesture belongs to a different document session")]
    ForeignSession,
    /// The single-use gesture was already redeemed.
    #[error("direct bond gesture was already redeemed")]
    Consumed,
    /// The start does not resolve to a supported live atom.
    #[error("direct bond gesture start atom is unknown or unsupported")]
    UnknownStartAtom,
    /// The end does not resolve to a supported live atom.
    #[error("direct bond gesture end atom is unknown or unsupported")]
    UnknownEndAtom,
    #[error(
        "direct bond gesture accepts normal single, double, or triple bonds, solid-wedge bonds, or hashed-wedge bonds only"
    )]
    /// The requested bond depiction is outside the direct authoring profile.
    UnsupportedPresentation,
    /// Both bond endpoints resolve to the same atom.
    #[error("direct bond gesture cannot join an atom to itself")]
    SelfLoop,
    /// The endpoints belong to different molecules.
    #[error("direct bond gesture cannot join atoms from different molecules")]
    CrossMolecule,
    /// The endpoint pair already has a bond.
    #[error("direct bond gesture would duplicate an existing bond")]
    DuplicateBond,
    /// The pointer contains an infinite or NaN coordinate.
    #[error("direct bond gesture point is not finite")]
    NonFinitePoint,
    /// The requested angle increment or fixed length is unsupported.
    #[error("direct bond gesture snapping policy is invalid")]
    InvalidSnapPolicy,
    /// The resolved pointer position puts the endpoint at the start atom.
    #[error("direct bond gesture endpoint collapsed onto its start atom")]
    CollapsedEndpoint,
    /// The proposed document could not produce a renderable candidate.
    #[error("direct bond gesture candidate cannot be rendered")]
    UnrenderableCandidate,
    /// The proposed bond exceeds the neutral capacity of an endpoint.
    #[error("direct bond gesture candidate exceeds neutral bond capacity")]
    ExceedsChemistryCapacity,
    /// Some proposed atom or bond facts fall outside the supported neutral chemistry profile.
    #[error("direct bond gesture candidate is outside the supported neutral chemistry profile")]
    UnsupportedChemistryAdmission,
    /// The session refused the gesture during commit.
    #[error("direct bond gesture commit was rejected by the document session")]
    SessionConflict,
}

/// Closed user-facing refusal taxonomy for direct-bond candidate admission.
#[derive(Clone, Debug, Error, PartialEq)]
pub enum DirectBondAdmissionRefusalV1 {
    /// The candidate's gesture originated in another session.
    #[error("direct bond gesture belongs to a different document session")]
    ForeignSession,
    /// The gesture's one-use authority was already redeemed.
    #[error("direct bond gesture was already redeemed")]
    Consumed,
    /// The current revision differs from the candidate's source revision.
    #[error("direct bond gesture revision is stale")]
    StaleRevision,
    /// The current document bytes differ from those observed for the candidate.
    #[error("direct bond gesture digest is stale")]
    StaleDigest,
    /// The chosen start does not resolve to a supported live atom.
    #[error("direct bond gesture start atom is unknown or unsupported")]
    UnknownStartAtom,
    /// The chosen end does not resolve to a supported live atom.
    #[error("direct bond gesture end atom is unknown or unsupported")]
    UnknownEndAtom,
    #[error(
        "direct bond gesture accepts normal single, double, or triple bonds, solid-wedge bonds, or hashed-wedge bonds only"
    )]
    /// The requested depiction is outside the direct bond drawing profile.
    UnsupportedPresentation,
    /// The proposed endpoint input could not be used during candidate preparation.
    #[error("direct bond gesture endpoint input is invalid")]
    InvalidEndpointInput,
    /// Snapping or endpoint resolution places the end at the start position.
    #[error("direct bond gesture endpoint collapsed onto its start atom")]
    CollapsedEndpoint,
    /// Both endpoint references identify the same atom.
    #[error("direct bond gesture cannot join an atom to itself")]
    SelfLoop,
    /// The bond would connect atoms from separate molecule roots.
    #[error("direct bond gesture cannot join atoms from different molecules")]
    CrossMolecule,
    /// A bond already connects the selected atoms.
    #[error("direct bond gesture would duplicate an existing bond")]
    DuplicateBond,
    /// At least one endpoint would exceed its admitted neutral bond capacity.
    #[error("direct bond gesture candidate exceeds neutral bond capacity")]
    ExceedsChemistryCapacity,
    /// The resulting chemistry falls outside the supported neutral admission profile.
    #[error("direct bond gesture candidate is outside the supported neutral chemistry profile")]
    UnsupportedChemistryAdmission,
    /// The candidate could not pass render admission.
    #[error("direct bond gesture candidate cannot be rendered")]
    UnrenderableCandidate,
}
