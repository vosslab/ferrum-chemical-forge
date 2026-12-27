//! Immutable bond endpoints and authored bond depiction facts.

use ferrum_core::{BondOrder, BondStyle};
use serde::Serialize;

use crate::{
    DocumentObjectIdV1, NonZeroFiniteV1, PositiveFiniteV1, ProjectionLocalObjectKeyV1, Rgb24V1,
};

/// The typed target category carried by one retained bond endpoint.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BondEndpointKindV1 {
    /// The reference resolves to a retained atom record.
    Atom,
    /// The reference resolves to a retained compact group.
    Group,
    /// The reference resolves to molecule-owned text.
    MoleculeText,
    /// The reference resolves to a retained query vertex.
    Query,
    /// An endpoint token was supplied but did not resolve.
    Unknown,
    /// The required endpoint attribute was omitted.
    Missing,
}

/// Authored Haworth depth carried by a retained bond presentation fact.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DocumentHaworthPositionV1 {
    /// The authored bond lies in the foreground of the Haworth ring.
    Front,
    /// The authored bond lies in the background of the Haworth ring.
    Back,
}

/// One literal bond endpoint reference and its resolved durable object key, if any.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct BondEndpointV1 {
    source_id: Option<String>,
    object_id: Option<DocumentObjectIdV1>,
    kind: BondEndpointKindV1,
}

impl BondEndpointV1 {
    /// Construct the absence of one required endpoint attribute.
    #[must_use]
    pub const fn missing() -> Self {
        Self {
            source_id: None,
            object_id: None,
            kind: BondEndpointKindV1::Missing,
        }
    }
    /// Construct an endpoint whose authored token resolves to no retained object.
    #[must_use]
    pub fn unknown(source_id: String) -> Self {
        Self {
            source_id: Some(source_id),
            object_id: None,
            kind: BondEndpointKindV1::Unknown,
        }
    }
    /// Construct a retained endpoint only for one resolved target category.
    #[must_use]
    pub fn resolved(
        source_id: String,
        object_id: DocumentObjectIdV1,
        kind: BondEndpointKindV1,
    ) -> Option<Self> {
        matches!(
            kind,
            BondEndpointKindV1::Atom
                | BondEndpointKindV1::Group
                | BondEndpointKindV1::MoleculeText
                | BondEndpointKindV1::Query
        )
        .then_some(Self {
            source_id: Some(source_id),
            object_id: Some(object_id),
            kind,
        })
    }
    /// Return the literal authored endpoint token, when supplied.
    #[must_use]
    pub fn source_id(&self) -> Option<&str> {
        self.source_id.as_deref()
    }
    /// Return the resolved durable object key, when the target was retained.
    #[must_use]
    pub fn object_id(&self) -> Option<&DocumentObjectIdV1> {
        self.object_id.as_ref()
    }
    /// Return the endpoint target category without synthesizing a fallback.
    #[must_use]
    pub fn kind(&self) -> BondEndpointKindV1 {
        self.kind
    }
}

/// Immutable bond facts in source order.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct BondProjectionV1 {
    id: DocumentObjectIdV1,
    projection_key: ProjectionLocalObjectKeyV1,
    source_id: Option<String>,
    source_order: u32,
    start: BondEndpointV1,
    end: BondEndpointV1,
    source_type: Option<String>,
    order: Option<BondOrder>,
    style: Option<BondStyle>,
    haworth_position: Option<DocumentHaworthPositionV1>,
    condensed_hydroxymethyl: bool,
    line_width: Option<PositiveFiniteV1>,
    bond_width: Option<NonZeroFiniteV1>,
    wedge_width: Option<PositiveFiniteV1>,
    center: Option<bool>,
    color: Option<Rgb24V1>,
}

impl BondProjectionV1 {
    /// Construct a bond projection from already-normalized source facts.
    #[expect(
        clippy::too_many_arguments,
        reason = "each immutable bond fact remains explicit at the projection boundary"
    )]
    #[must_use]
    pub fn new(
        id: DocumentObjectIdV1,
        projection_key: ProjectionLocalObjectKeyV1,
        source_id: Option<String>,
        source_order: u32,
        start: BondEndpointV1,
        end: BondEndpointV1,
        source_type: Option<String>,
        order: Option<BondOrder>,
        style: Option<BondStyle>,
        haworth_position: Option<DocumentHaworthPositionV1>,
        condensed_hydroxymethyl: bool,
        line_width: Option<PositiveFiniteV1>,
        bond_width: Option<NonZeroFiniteV1>,
        wedge_width: Option<PositiveFiniteV1>,
        center: Option<bool>,
        color: Option<Rgb24V1>,
    ) -> Self {
        Self {
            id,
            projection_key,
            source_id,
            source_order,
            start,
            end,
            source_type,
            order,
            style,
            haworth_position,
            condensed_hydroxymethyl,
            line_width,
            bond_width,
            wedge_width,
            center,
            color,
        }
    }
    /// Return the exact durable document object ID for this retained bond.
    #[must_use]
    pub fn document_object_id(&self) -> &DocumentObjectIdV1 {
        &self.id
    }
    /// Return the non-operation key unique within this projection.
    #[must_use]
    pub fn projection_key(&self) -> &ProjectionLocalObjectKeyV1 {
        &self.projection_key
    }
    /// Return the literal CDML ID when authored.
    #[must_use]
    pub fn source_id(&self) -> Option<&str> {
        self.source_id.as_deref()
    }
    /// Return the child position in its molecule.
    #[must_use]
    pub fn source_order(&self) -> u32 {
        self.source_order
    }
    /// Return the first retained endpoint fact.
    #[must_use]
    pub fn start(&self) -> &BondEndpointV1 {
        &self.start
    }
    /// Return the second retained endpoint fact.
    #[must_use]
    pub fn end(&self) -> &BondEndpointV1 {
        &self.end
    }
    /// Return the authored bond type token.
    #[must_use]
    pub fn source_type(&self) -> Option<&str> {
        self.source_type.as_deref()
    }
    /// Return the normalized order when the token is understood.
    #[must_use]
    pub fn order(&self) -> Option<BondOrder> {
        self.order
    }
    /// Return the normalized drawing style when the token is understood.
    #[must_use]
    pub fn style(&self) -> Option<&BondStyle> {
        self.style.as_ref()
    }
    /// Return authored Haworth depth without inferring a bond style or depiction.
    #[must_use]
    pub fn haworth_position(&self) -> Option<DocumentHaworthPositionV1> {
        self.haworth_position
    }
    /// Return whether this ordinary bond carries the graph-preserving `CH2OH` compact marker.
    ///
    /// Projection sets this fact only for an authored `type="n1"`
    /// `condensed="hydroxymethyl"` bond. Consumers still validate the surrounding
    /// atom and bond topology before changing its depiction.
    #[must_use]
    pub const fn is_condensed_hydroxymethyl(&self) -> bool {
        self.condensed_hydroxymethyl
    }
    /// Return authored positive line width.
    #[must_use]
    pub fn line_width(&self) -> Option<PositiveFiniteV1> {
        self.line_width
    }
    /// Return the authored signed parallel-lane spacing.
    #[must_use]
    pub fn bond_width(&self) -> Option<NonZeroFiniteV1> {
        self.bond_width
    }
    /// Return authored positive wedge width.
    #[must_use]
    pub fn wedge_width(&self) -> Option<PositiveFiniteV1> {
        self.wedge_width
    }
    /// Return authored centered-double-bond intent without choosing a default.
    #[must_use]
    pub fn center(&self) -> Option<bool> {
        self.center
    }
    /// Return authored line colour.
    #[must_use]
    pub fn color(&self) -> Option<&Rgb24V1> {
        self.color.as_ref()
    }
}
