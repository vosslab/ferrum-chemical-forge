//! Immutable frontend pointer evidence for direct-bond authoring.

use ferrum_document::{
    DirectBondAdmissionRefusalV1, DirectBondGestureErrorV1, DirectBondPoint2V1, DocumentFenceV1,
    DocumentObjectIdV1,
};
use thiserror::Error;

use crate::direct_bond_lifecycle::DirectBondLifecycleGesture;

/// Atom-hit evidence reported by the frontend at capture time.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DirectBondPointerHitState {
    /// The frontend found no direct atom hit. The resolver may still snap to an atom.
    None,
    /// The frontend found one direct atom and must supply its durable ID.
    UniqueAtom,
    /// The frontend found multiple direct atom hits and cannot certify one ID.
    AmbiguousAtom,
}

/// Finite affine mapping from viewport pixels to scene coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DirectBondViewportToScene {
    m11: f64,
    m12: f64,
    m21: f64,
    m22: f64,
    dx: f64,
    dy: f64,
}

impl DirectBondViewportToScene {
    /// Capture the affine mapping from viewport pixels to scene coordinates.
    ///
    /// # Errors
    ///
    /// Returns [DirectBondPointerProbeError::MalformedTransform] for nonfinite
    /// coefficients or a determinant whose absolute value is at most machine epsilon.
    pub fn new(
        m11: f64,
        m12: f64,
        m21: f64,
        m22: f64,
        dx: f64,
        dy: f64,
    ) -> Result<Self, DirectBondPointerProbeError> {
        let values = [m11, m12, m21, m22, dx, dy];
        if values.iter().any(|value| !value.is_finite())
            || (m11 * m22 - m12 * m21).abs() <= f64::EPSILON
        {
            return Err(DirectBondPointerProbeError::MalformedTransform);
        }
        Ok(Self {
            m11,
            m12,
            m21,
            m22,
            dx,
            dy,
        })
    }

    pub(crate) fn viewport_point_for(
        self,
        point: DirectBondPoint2V1,
    ) -> Result<DirectBondPoint2V1, DirectBondPointerProbeError> {
        let determinant = self.m11 * self.m22 - self.m12 * self.m21;
        let translated_x = point.x() - self.dx;
        let translated_y = point.y() - self.dy;
        DirectBondPoint2V1::new(
            (self.m22 * translated_x - self.m21 * translated_y) / determinant,
            (-self.m12 * translated_x + self.m11 * translated_y) / determinant,
        )
        .map_err(|_| DirectBondPointerProbeError::MalformedTransform)
    }
}

/// One frozen pointer observation for a direct-bond endpoint.
#[derive(Clone, Debug, PartialEq)]
pub struct DirectBondPointerProbe {
    pub(crate) scene_point: DirectBondPoint2V1,
    pub(crate) viewport_to_scene: DirectBondViewportToScene,
    pub(crate) direct_hit_state: DirectBondPointerHitState,
    pub(crate) direct_atom_object_id: Option<DocumentObjectIdV1>,
}

impl DirectBondPointerProbe {
    /// Capture a scene point and consistent hit evidence under the supplied transform.
    ///
    /// # Errors
    ///
    /// Returns an error for nonfinite coordinates or if an atom ID is supplied
    /// without a unique hit, or omitted for a unique hit.
    pub fn new(
        scene_x: f64,
        scene_y: f64,
        viewport_to_scene: DirectBondViewportToScene,
        direct_hit_state: DirectBondPointerHitState,
        direct_atom_object_id: Option<DocumentObjectIdV1>,
    ) -> Result<Self, DirectBondPointerProbeError> {
        let scene_point = DirectBondPoint2V1::new(scene_x, scene_y)
            .map_err(|_| DirectBondPointerProbeError::NonFiniteScenePoint)?;
        match (direct_hit_state, direct_atom_object_id.is_some()) {
            (DirectBondPointerHitState::UniqueAtom, true)
            | (DirectBondPointerHitState::None | DirectBondPointerHitState::AmbiguousAtom, false) =>
                {}
            _ => return Err(DirectBondPointerProbeError::InvalidHitEvidence),
        }
        Ok(Self {
            scene_point,
            viewport_to_scene,
            direct_hit_state,
            direct_atom_object_id,
        })
    }
}

/// Closed direct-bond pointer-probe refusal contract.
#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum DirectBondPointerProbeError {
    /// The scene x or y coordinate is NaN or infinite.
    #[error("direct-bond pointer scene coordinate is not finite")]
    NonFiniteScenePoint,
    /// The transform's coefficients or inverse cannot support valid coordinates.
    #[error("direct-bond viewport-to-scene transform is malformed")]
    MalformedTransform,
    /// The reported hit state and optional atom ID disagree.
    #[error("direct-bond pointer hit evidence is inconsistent")]
    InvalidHitEvidence,
    /// The claimed direct hit cannot resolve to a current eligible atom.
    #[error("direct-bond direct atom identity is unknown, stale, or not an atom")]
    UnknownDirectAtom,
    /// Several atoms could be the intended endpoint.
    #[error("direct-bond pointer endpoint is ambiguous")]
    AmbiguousAtom,
    /// The observed revision no longer matches the session.
    #[error("direct-bond source revision is stale")]
    StaleRevision,
    /// The observed digest no longer matches the session.
    #[error("direct-bond source digest is stale")]
    StaleDigest,
}

/// Stable failure classes for interpreting a direct-bond pointer probe.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DirectBondPointerProbeCategory {
    /// The scene coordinate failed finite point validation.
    NonFiniteScenePoint,
    /// The viewport transformation could not be used to resolve the endpoint.
    MalformedTransform,
    /// The hit state and presence of an atom ID disagree.
    InvalidHitEvidence,
    /// The claimed direct atom no longer resolves to an eligible target.
    UnknownDirectAtom,
    /// The endpoint evidence did not resolve to a unique atom.
    AmbiguousAtom,
    /// The source revision failed the snapshot check.
    StaleRevision,
    /// The source digest failed the snapshot check.
    StaleDigest,
}

/// How the caller can recover from a rejected endpoint probe.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DirectBondPointerProbeRecovery {
    /// Supply valid coordinates, transform coefficients, and hit evidence.
    CorrectInput,
    /// Move or reselect the endpoint to provide a usable atom hit.
    AdjustEndpoint,
    /// Refresh the document observation and capture a new gesture.
    RefreshAndRestart,
}

/// Closed semantic refusal contract after a direct-bond pointer endpoint resolves.
///
/// Pointer evidence failures and document-admission failures deliberately remain
/// separate: a valid pointer can name an endpoint that the document must refuse.
#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum DirectBondAdmissionRefusal {
    /// The gesture was issued by a different document session.
    #[error("direct bond gesture belongs to a different document session")]
    ForeignSession,
    /// The one-use gesture authorization was already redeemed.
    #[error("direct bond gesture was already redeemed")]
    Consumed,
    /// The originating document revision is stale.
    #[error("direct bond gesture revision is stale")]
    StaleRevision,
    /// The originating snapshot digest is stale.
    #[error("direct bond gesture digest is stale")]
    StaleDigest,
    /// The starting durable ID does not resolve to a supported atom.
    #[error("direct bond gesture start atom is unknown or unsupported")]
    UnknownStartAtom,
    /// The ending durable ID does not resolve to a supported atom.
    #[error("direct bond gesture end atom is unknown or unsupported")]
    UnknownEndAtom,
    /// The requested order or bond style is outside the supported profile.
    #[error("direct bond gesture presentation is unsupported")]
    UnsupportedPresentation,
    /// The endpoint or snap policy failed input validation.
    #[error("direct bond gesture endpoint input is invalid")]
    InvalidEndpointInput,
    /// The resolved endpoint lies on the starting atom's position.
    #[error("direct bond gesture endpoint collapsed onto its start atom")]
    CollapsedEndpoint,
    /// The two endpoints name the same atom.
    #[error("direct bond gesture cannot join an atom to itself")]
    SelfLoop,
    /// The endpoints belong to different molecules.
    #[error("direct bond gesture cannot join atoms from different molecules")]
    CrossMolecule,
    /// The requested atom pair is already bonded.
    #[error("direct bond gesture would duplicate an existing bond")]
    DuplicateBond,
    /// The candidate exceeds the supported neutral bonding capacity.
    #[error("direct bond gesture candidate exceeds neutral bond capacity")]
    ExceedsChemistryCapacity,
    /// The candidate is outside the supported neutral chemistry profile.
    #[error("direct bond gesture candidate is outside the supported neutral chemistry profile")]
    UnsupportedChemistryAdmission,
    /// Renderer admission rejected the candidate depiction.
    #[error("direct bond gesture candidate cannot be rendered")]
    UnrenderableCandidate,
}

/// Stable classification for a refused resolved bond endpoint.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DirectBondAdmissionCategory {
    /// The receiving session differs from the gesture issuer.
    ForeignSession,
    /// The authorization was already used.
    Consumed,
    /// The document revision changed.
    StaleRevision,
    /// The document digest changed.
    StaleDigest,
    /// The starting atom is unknown or unsupported.
    UnknownStartAtom,
    /// The ending atom is unknown or unsupported.
    UnknownEndAtom,
    /// The bond appearance is unsupported.
    UnsupportedPresentation,
    /// The endpoint or snapping input is invalid.
    InvalidEndpointInput,
    /// The resolved end collapses onto the start position.
    CollapsedEndpoint,
    /// The candidate would connect an atom to itself.
    SelfLoop,
    /// The candidate would connect two different molecules.
    CrossMolecule,
    /// The candidate repeats an existing connection.
    DuplicateBond,
    /// The candidate exceeds neutral bond capacity.
    ExceedsChemistryCapacity,
    /// The candidate falls outside the supported chemistry profile.
    UnsupportedChemistryAdmission,
    /// The candidate has no admitted renderer depiction.
    UnrenderableCandidate,
}

/// Caller actions after refusal of a resolved bond candidate.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DirectBondAdmissionRecovery {
    /// Refresh the snapshot and acquire a new gesture.
    RefreshAndRestart,
    /// Choose a valid endpoint or adjust the proposed endpoint coordinates.
    AdjustEndpoint,
    /// Choose a different supported bond presentation.
    ChangePresentation,
}

impl From<DirectBondAdmissionRefusalV1> for DirectBondAdmissionRefusal {
    fn from(value: DirectBondAdmissionRefusalV1) -> Self {
        match value {
            DirectBondAdmissionRefusalV1::ForeignSession => Self::ForeignSession,
            DirectBondAdmissionRefusalV1::Consumed => Self::Consumed,
            DirectBondAdmissionRefusalV1::StaleRevision => Self::StaleRevision,
            DirectBondAdmissionRefusalV1::StaleDigest => Self::StaleDigest,
            DirectBondAdmissionRefusalV1::UnknownStartAtom => Self::UnknownStartAtom,
            DirectBondAdmissionRefusalV1::UnknownEndAtom => Self::UnknownEndAtom,
            DirectBondAdmissionRefusalV1::UnsupportedPresentation => Self::UnsupportedPresentation,
            DirectBondAdmissionRefusalV1::InvalidEndpointInput => Self::InvalidEndpointInput,
            DirectBondAdmissionRefusalV1::CollapsedEndpoint => Self::CollapsedEndpoint,
            DirectBondAdmissionRefusalV1::SelfLoop => Self::SelfLoop,
            DirectBondAdmissionRefusalV1::CrossMolecule => Self::CrossMolecule,
            DirectBondAdmissionRefusalV1::DuplicateBond => Self::DuplicateBond,
            DirectBondAdmissionRefusalV1::ExceedsChemistryCapacity => {
                Self::ExceedsChemistryCapacity
            }
            DirectBondAdmissionRefusalV1::UnsupportedChemistryAdmission => {
                Self::UnsupportedChemistryAdmission
            }
            DirectBondAdmissionRefusalV1::UnrenderableCandidate => Self::UnrenderableCandidate,
        }
    }
}

impl DirectBondAdmissionRefusal {
    /// Return the stable admission category for this refusal.
    #[must_use]
    pub const fn category(self) -> DirectBondAdmissionCategory {
        match self {
            Self::ForeignSession => DirectBondAdmissionCategory::ForeignSession,
            Self::Consumed => DirectBondAdmissionCategory::Consumed,
            Self::StaleRevision => DirectBondAdmissionCategory::StaleRevision,
            Self::StaleDigest => DirectBondAdmissionCategory::StaleDigest,
            Self::UnknownStartAtom => DirectBondAdmissionCategory::UnknownStartAtom,
            Self::UnknownEndAtom => DirectBondAdmissionCategory::UnknownEndAtom,
            Self::UnsupportedPresentation => DirectBondAdmissionCategory::UnsupportedPresentation,
            Self::InvalidEndpointInput => DirectBondAdmissionCategory::InvalidEndpointInput,
            Self::CollapsedEndpoint => DirectBondAdmissionCategory::CollapsedEndpoint,
            Self::SelfLoop => DirectBondAdmissionCategory::SelfLoop,
            Self::CrossMolecule => DirectBondAdmissionCategory::CrossMolecule,
            Self::DuplicateBond => DirectBondAdmissionCategory::DuplicateBond,
            Self::ExceedsChemistryCapacity => DirectBondAdmissionCategory::ExceedsChemistryCapacity,
            Self::UnsupportedChemistryAdmission => {
                DirectBondAdmissionCategory::UnsupportedChemistryAdmission
            }
            Self::UnrenderableCandidate => DirectBondAdmissionCategory::UnrenderableCandidate,
        }
    }

    /// Return the supported caller action for this refusal.
    #[must_use]
    pub const fn recovery(self) -> DirectBondAdmissionRecovery {
        match self {
            Self::ForeignSession | Self::Consumed | Self::StaleRevision | Self::StaleDigest => {
                DirectBondAdmissionRecovery::RefreshAndRestart
            }
            Self::UnsupportedPresentation | Self::UnrenderableCandidate => {
                DirectBondAdmissionRecovery::ChangePresentation
            }
            Self::UnknownStartAtom
            | Self::UnknownEndAtom
            | Self::InvalidEndpointInput
            | Self::CollapsedEndpoint
            | Self::SelfLoop
            | Self::CrossMolecule
            | Self::DuplicateBond
            | Self::ExceedsChemistryCapacity
            | Self::UnsupportedChemistryAdmission => DirectBondAdmissionRecovery::AdjustEndpoint,
        }
    }
}

/// Direct-bond admission can fail while resolving pointer evidence or while admitting a
/// valid resolved endpoint into the document.
#[derive(Debug, Error)]
pub enum DirectBondAdmissionError {
    /// The frontend pointer evidence could not resolve against the document.
    #[error(transparent)]
    PointerProbe(#[from] DirectBondPointerProbeError),
    /// The resolved endpoint failed a document admission rule.
    #[error(transparent)]
    Refusal(#[from] DirectBondAdmissionRefusal),
    /// The underlying document gesture failed with a session error.
    #[error(transparent)]
    DocumentGesture(DirectBondGestureErrorV1),
}

impl DirectBondPointerProbeError {
    /// Return the stable pointer-probe category for this failure.
    #[must_use]
    pub const fn category(self) -> DirectBondPointerProbeCategory {
        match self {
            Self::NonFiniteScenePoint => DirectBondPointerProbeCategory::NonFiniteScenePoint,
            Self::MalformedTransform => DirectBondPointerProbeCategory::MalformedTransform,
            Self::InvalidHitEvidence => DirectBondPointerProbeCategory::InvalidHitEvidence,
            Self::UnknownDirectAtom => DirectBondPointerProbeCategory::UnknownDirectAtom,
            Self::AmbiguousAtom => DirectBondPointerProbeCategory::AmbiguousAtom,
            Self::StaleRevision => DirectBondPointerProbeCategory::StaleRevision,
            Self::StaleDigest => DirectBondPointerProbeCategory::StaleDigest,
        }
    }

    /// Return the supported caller action for recovering from this probe failure.
    #[must_use]
    pub const fn recovery(self) -> DirectBondPointerProbeRecovery {
        match self {
            Self::UnknownDirectAtom | Self::AmbiguousAtom => {
                DirectBondPointerProbeRecovery::AdjustEndpoint
            }
            Self::StaleRevision | Self::StaleDigest => {
                DirectBondPointerProbeRecovery::RefreshAndRestart
            }
            Self::NonFiniteScenePoint | Self::MalformedTransform | Self::InvalidHitEvidence => {
                DirectBondPointerProbeRecovery::CorrectInput
            }
        }
    }
}

/// Opaque direct-bond gesture retaining the resolved pointer press.
#[derive(Debug)]
pub struct DirectBondGesture {
    pub(crate) gesture: DirectBondLifecycleGesture,
    pub(crate) fence: DocumentFenceV1,
}
