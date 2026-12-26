//! Immutable catalog of shipped recipes and admitted local CDML templates.
//!
//! A snapshot carries the exact selections that can be applied through the
//! document session, along with the limits and refusals from its local scan.
//!
//! ```
//! use ferrum_template_catalog::{TemplateCatalogLimitsV1, snapshot_template_catalog_v1};
//!
//! let snapshot = snapshot_template_catalog_v1(None, TemplateCatalogLimitsV1::product_default())?;
//! assert!(snapshot.find_key_v1("system/rings/benzene").is_some());
//! # Ok::<(), ferrum_template_catalog::TemplateCatalogErrorV1>(())
//! ```

mod error;
mod snapshot;
mod types;
mod user_directory;

#[cfg(test)]
mod tests;

pub use error::{
    TemplateCatalogErrorV1, TemplateCatalogRecoveryV1, TemplateCatalogRefusalCategoryV1,
    TemplateCatalogRefusalV1,
};
pub use snapshot::{
    TemplateCatalogApplyErrorV1, TemplateCatalogPlacementResultV1, TemplateCatalogSnapshotV1,
    apply_template_catalog_entry_v1, snapshot_template_catalog_v1,
};
pub use types::{
    TEMPLATE_CATALOG_SCHEMA_V1, TemplateCatalogEntryV1, TemplateCatalogKeyV1,
    TemplateCatalogLimitsV1, TemplateCatalogProvenanceV1, TemplateCatalogSourceV1,
    TemplateCompatibilityV1, TemplateContentIdentityV1, TemplateFormatV1,
};
