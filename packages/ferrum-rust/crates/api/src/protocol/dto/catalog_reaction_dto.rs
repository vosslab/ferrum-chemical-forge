//! DTOs for catalog placement and durable reaction operations.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Optional filters over immutable shipped template catalog summary facts.
///
/// Family and category use exact closed identities. Query trims ASCII whitespace,
/// compares ASCII case-insensitively, and matches only emitted summary names and
/// identifiers; catalog source, recipe, and document payloads are never searched.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CatalogListRequestV1 {
    /// Restrict results to this catalog family when supplied.
    pub family: Option<ProtocolCatalogFamilyV1>,
    /// Restrict results to this exact catalog category identifier when supplied.
    pub category: Option<String>,
    /// Match summary names and identifiers by ASCII case-insensitive substring.
    pub query: Option<String>,
}

/// Closed, stateless catalog insertion request. The caller names a catalog ID,
/// never a recipe, CDML fragment, path, or rendering payload.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CatalogInsertRequestV1 {
    /// Complete source CDML to which the template will be added.
    pub document: String,
    /// Portable revision expected for the submitted document.
    pub expected_revision: u64,
    /// Expected lowercase hexadecimal digest of the submitted document.
    pub expected_digest_hex: String,
    /// Identifier of a shipped entry from the catalog listing.
    pub catalog_id: String,
    /// Horizontal placement anchor in document coordinates.
    pub anchor_x: f64,
    /// Vertical placement anchor in document coordinates.
    pub anchor_y: f64,
}

/// Create a durable reaction definition using existing direct-root objects.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReactionCreateRequestV1 {
    /// Complete source CDML that owns the proposed members.
    pub document: String,
    /// Portable revision expected for the submitted document.
    pub expected_revision: u64,
    /// Expected lowercase hexadecimal digest of the submitted document.
    pub expected_digest_hex: String,
    /// Durable IDs of reactant molecules in authored role order.
    pub reactant_document_object_ids: Vec<String>,
    /// Durable IDs of product molecules in authored role order.
    pub product_document_object_ids: Vec<String>,
    /// Durable ID of the reaction arrow root.
    pub arrow_document_object_id: String,
    /// Durable IDs of reagent roots in authored role order.
    pub reagent_document_object_ids: Vec<String>,
    /// Durable IDs of plus-sign roots in authored role order.
    pub plus_document_object_ids: Vec<String>,
}

/// Read reaction definitions in one fenced, request-owned document.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReactionObservationRequestV1 {
    /// Complete source CDML containing the reactions to list.
    pub document: String,
    /// Portable revision expected for the submitted document.
    pub expected_revision: u64,
    /// Expected lowercase hexadecimal digest of the submitted document.
    pub expected_digest_hex: String,
}

/// Address one durable reaction definition in a fenced, request-owned document.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReactionObserveRequestV1 {
    /// Complete source CDML containing the addressed reaction.
    pub document: String,
    /// Portable revision expected for the submitted document.
    pub expected_revision: u64,
    /// Expected lowercase hexadecimal digest of the submitted document.
    pub expected_digest_hex: String,
    /// Durable ID of the reaction definition to address.
    pub reaction_document_object_id: String,
}

/// Replace the membership of one durable reaction definition.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReactionPatchMembershipRequestV1 {
    /// Complete source CDML that owns the reaction and replacement members.
    pub document: String,
    /// Portable revision expected for the submitted document.
    pub expected_revision: u64,
    /// Expected lowercase hexadecimal digest of the submitted document.
    pub expected_digest_hex: String,
    /// Durable ID of the existing reaction definition.
    pub reaction_document_object_id: String,
    /// Complete replacement list of reactants in authored role order.
    pub reactant_document_object_ids: Vec<String>,
    /// Complete replacement list of products in authored role order.
    pub product_document_object_ids: Vec<String>,
    /// Durable ID of the replacement reaction arrow.
    pub arrow_document_object_id: String,
    /// Complete replacement list of reagents in authored role order.
    pub reagent_document_object_ids: Vec<String>,
    /// Complete replacement list of plus signs in authored role order.
    pub plus_document_object_ids: Vec<String>,
}

/// Read-only summary of one durable reaction and its admitted members.
#[derive(Clone, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReactionObservationSummaryV1 {
    /// Durable ID of the observed reaction definition.
    pub reaction_document_object_id: String,
    /// Whether the definition qualifies for strict reaction operations.
    pub disposition: ProtocolReactionDefinitionDispositionV1,
    /// Stable diagnostic strings that explain limitations on this definition.
    pub diagnostics: Vec<String>,
    /// Members admitted to the observation with role and paint-order facts.
    pub members: Vec<ReactionMemberSummaryV1>,
}

/// One renderer-backed member of an observed durable reaction.
#[derive(Clone, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReactionMemberSummaryV1 {
    /// Durable ID of the direct-root member.
    pub document_object_id: String,
    /// Protocol string identifying the member's role in the reaction.
    pub role: String,
    /// Position of the member within its authored role.
    pub role_ordinal: u32,
    /// Global order is available only for admitted renderer-backed members.
    pub document_paint_order: u32,
}

/// Support level of an observed durable reaction definition.
#[derive(Clone, Copy, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ProtocolReactionDefinitionDispositionV1 {
    /// Admitted to the strict reaction profile.
    Strict,
    /// Retained for display with diagnostic reasons strict admission failed.
    DisplayOnly,
}

/// Immutable, provenance-safe catalog entry facts. This DTO deliberately has
/// no template source, CDML, filesystem location, or presentation asset.
#[derive(Clone, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CatalogEntrySummaryV1 {
    /// Stable identifier to supply to a catalog insertion request.
    pub id: String,
    /// Catalog family that owns this entry.
    pub family: ProtocolCatalogFamilyV1,
    /// Category that groups this entry in the catalog.
    pub category: CatalogCategorySummaryV1,
    /// Catalog-authored display label for the entry.
    pub name: String,
    /// Source and license facts safe to publish with the entry.
    pub provenance: CatalogProvenanceSummaryV1,
}

/// Closed set of shipped template families used by catalog filters.
#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ProtocolCatalogFamilyV1 {
    /// General-purpose system templates.
    System,
    /// Biomolecular templates.
    Biomolecule,
}

/// Stable grouping and ordering facts for one catalog category.
#[derive(Clone, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CatalogCategorySummaryV1 {
    /// Stable category identifier usable in a catalog filter.
    pub id: String,
    /// Catalog-authored display name of the category.
    pub name: String,
    /// Catalog-authored ordering key for display.
    pub order: u16,
}

/// Published source and licensing facts for a shipped template entry.
#[derive(Clone, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CatalogProvenanceSummaryV1 {
    /// Classification of the source from which the entry was authored.
    pub source_kind: String,
    /// Catalog-owned identifier for the published source.
    pub source_id: String,
    /// SPDX expression for the source license.
    pub license_spdx: String,
}
