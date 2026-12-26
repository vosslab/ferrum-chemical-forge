//! Typed payload and result facts for stateless presentation authoring.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// One finite scene coordinate pair. The executor validates finite values
/// before a renderer gesture receives them.
#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PresentationAuthorPointV1 {
    /// Horizontal scene coordinate in document points.
    pub x: f64,
    /// Vertical scene coordinate in document points.
    pub y: f64,
}

/// One fenced, request-owned presentation authoring operation.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PresentationAuthorRequestV1 {
    /// Complete CDML to admit before authoring.
    pub document: String,
    /// Portable revision expected for the supplied document.
    pub expected_revision: u64,
    /// Expected lowercase hexadecimal digest of the admitted CDML.
    pub expected_digest_hex: String,
    /// Closed presentation family and the geometry or endpoints it needs.
    pub authoring: PresentationAuthoringRequestV1,
}

/// Closed presentation authoring vocabularies. Each variant owns only the
/// geometry and policy facts meaningful to its family.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum PresentationAuthoringRequestV1 {
    /// Create a line or a shape defined by two scene points.
    Vector {
        /// Kind of vector to create from the two points.
        vector_kind: ProtocolPresentationVectorKindV1,
        /// First endpoint or bounding corner of the gesture.
        start: PresentationAuthorPointV1,
        /// Final endpoint or opposite bounding corner of the gesture.
        end: PresentationAuthorPointV1,
        /// Source of the vector's rendering defaults.
        appearance_policy: ProtocolPresentationVectorAppearancePolicyV1,
    },
    /// Create one curved arrow with the selected terminal style.
    CurvedTerminalArrow {
        /// Electron, retrosynthesis, or normal reaction terminal.
        terminal_kind: ProtocolCurvedTerminalArrowKindV1,
        /// Scene point at the arrow tail.
        start: PresentationAuthorPointV1,
        /// Scene control point for shaping the curve.
        control: PresentationAuthorPointV1,
        /// Scene point at the arrow tip.
        end: PresentationAuthorPointV1,
    },
    /// Create a curved equilibrium arrow pair.
    CurvedEquilibriumArrow {
        /// First end of the authored equilibrium curve.
        start: PresentationAuthorPointV1,
        /// Scene control point for shaping the pair.
        control: PresentationAuthorPointV1,
        /// Opposite end of the authored equilibrium curve.
        end: PresentationAuthorPointV1,
    },
    /// Create an open polyline or a closed polygon.
    Path {
        /// Whether the authored path is open or closed.
        path_kind: ProtocolPresentationPathKindV1,
        /// Ordered scene vertices of the requested path.
        points: Vec<PresentationAuthorPointV1>,
    },
    /// Create one renderer-admitted bond connecting existing or new atoms.
    DirectBond {
        /// Durable atom or scene point for the first endpoint.
        start: ProtocolDirectBondEndpointV1,
        /// Durable atom or scene point for the second endpoint.
        end: ProtocolDirectBondEndpointV1,
        /// Bond order or wedge style presented to the authoring operation.
        presentation: ProtocolDirectBondPresentationV1,
        /// Element symbol assigned to any atom created by the operation.
        new_atom_element: String,
        /// Grid, angle, and length constraints for new endpoint placement.
        snap: ProtocolDirectBondSnapV1,
    },
}

/// Shape vocabulary admitted by the vector authoring request.
#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ProtocolPresentationVectorKindV1 {
    /// Straight segment between the two endpoints.
    Line,
    /// Rectangular outline from opposite corners.
    Rectangle,
    /// Equal-sided rectangular outline.
    Square,
    /// Elliptical outline from opposite bounds.
    Oval,
    /// Equal-axis elliptical outline.
    Circle,
}

/// Where the vector authoring route gets its appearance settings.
#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ProtocolPresentationVectorAppearancePolicyV1 {
    /// Use the document's effective drawing standard.
    EffectiveDrawingStandard,
}

/// Closed terminal styles for a curved presentation arrow.
#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ProtocolCurvedTerminalArrowKindV1 {
    /// Curved electron-flow arrow.
    Electron,
    /// Curved retrosynthesis arrow.
    Retro,
    /// Curved normal reaction arrow.
    Normal,
}

/// Whether an ordered sequence of scene vertices closes.
#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ProtocolPresentationPathKindV1 {
    /// Open path through the supplied vertices.
    Polyline,
    /// Closed path connecting the last vertex back to the first.
    Polygon,
}

/// Existing atom or requested scene position for one bond endpoint.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ProtocolDirectBondEndpointV1 {
    /// Resolve a durable atom from the admitted document snapshot.
    ExistingAtom {
        /// Durable identifier of the existing atom endpoint.
        atom_id: String,
    },
    /// Create an atom at a caller-supplied scene position.
    NewAtom {
        /// Requested scene position before applying the snap policy.
        point: PresentationAuthorPointV1,
    },
}

/// Closed ordinary and wedge bond presentations for the direct-bond route.
#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ProtocolDirectBondPresentationV1 {
    /// Draw an ordinary bond of the specified order.
    Normal {
        /// Chemical bond order for the new bond.
        order: ProtocolDirectBondOrderV1,
    },
    /// Draw a solid wedge in the authored endpoint direction.
    SolidWedge,
    /// Draw a hashed wedge in the authored endpoint direction.
    HashedWedge,
}

/// Closed ordinary bond orders supported by the direct-bond route.
#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ProtocolDirectBondOrderV1 {
    /// Bond order one.
    Single,
    /// Bond order two.
    Double,
    /// Bond order three.
    Triple,
}

/// Optional placement constraints for a newly drawn direct bond.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ProtocolDirectBondSnapV1 {
    /// Whether to apply hexagonal grid snapping.
    pub hex_grid: bool,
    /// Angular increment in degrees when angle snapping is requested.
    pub angle_increment_degrees: Option<u16>,
    /// Requested fixed bond length in document points, if any.
    pub fixed_length_pt: Option<f64>,
}

/// The closed authoring variant which produced a successful operation.
#[derive(Clone, Copy, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PresentationAuthoringKindV1 {
    /// A two-point line or vector shape.
    Vector,
    /// A curved arrow with the requested terminal style.
    CurvedTerminalArrow,
    /// A curved equilibrium arrow pair.
    CurvedEquilibriumArrow,
    /// An open polyline or closed polygon.
    Path,
    /// A bond authored between existing or newly created atoms.
    DirectBond,
}

/// Durable direct-bond result facts; identifiers come from the committed
/// document session rather than the client request.
#[derive(Clone, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PresentationAuthorDirectBondOutcomeV1 {
    /// Durable ID assigned to the committed bond.
    pub bond_document_object_id: String,
    /// Durable ID of the bond's ending atom after commit.
    pub end_atom_document_object_id: String,
    /// Additional atom ID when the bond created two endpoints.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub second_created_atom_document_object_id: Option<String>,
    /// Whether the operation created at least one atom.
    pub created_new_atom: bool,
    /// Whether the operation created a direct molecule root.
    pub created_new_molecule: bool,
}
