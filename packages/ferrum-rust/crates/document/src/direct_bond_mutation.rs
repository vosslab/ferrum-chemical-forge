//! Public semantic endpoint values for native direct-bond authoring.

use crate::DirectBondPoint2V1;

/// Explicitly resolved input for native, noninteractive direct-bond mutation.
///
/// Pointer probing, viewport transforms, render plans, and admission proofs are
/// deliberately outside this semantic input boundary.
#[derive(Clone, Debug, PartialEq)]
pub enum DirectBondEndpointIntent {
    /// Join the start atom to an existing atom in the same molecule.
    ExistingAtom {
        /// Durable ID of the intended bond endpoint.
        atom: crate::DocumentObjectIdV1,
    },
    /// Create a new atom at the endpoint selected by the gesture.
    NewAtomAt {
        /// Unsnapped pointer position in scene points.
        raw_point: DirectBondPoint2V1,
    },
}
