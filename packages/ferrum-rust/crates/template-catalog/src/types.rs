use ferrum_document::DocumentUserTemplatePlanV1;
use ferrum_domain::CatalogKeyV1;

/// Wire identifier for version 1 of the template catalog snapshot.
pub const TEMPLATE_CATALOG_SCHEMA_V1: &str = "ferrum-template-catalog-v1";

/// Opaque selection key issued for an admitted catalog entry.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct TemplateCatalogKeyV1(pub(crate) String);
impl TemplateCatalogKeyV1 {
    /// Borrow the exact key used to select this entry from the snapshot.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Digest identity of retained content or of the complete snapshot.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TemplateContentIdentityV1 {
    hex: String,
}
impl TemplateContentIdentityV1 {
    pub(crate) fn sha256(hex: String) -> Self {
        Self { hex }
    }
    /// Return the algorithm name used to interpret the digest.
    #[must_use]
    pub fn algorithm(&self) -> &'static str {
        "sha256"
    }
    /// Borrow the hexadecimal digest.
    #[must_use]
    pub fn hex(&self) -> &str {
        &self.hex
    }
}

/// Origin of an admitted catalog entry.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TemplateCatalogSourceV1 {
    /// Entry issued by the bundled Ferrum manifest.
    Shipped,
    /// Entry admitted from a local CDML template file.
    UserDirectory,
}
/// Content representation used to apply a retained entry.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TemplateFormatV1 {
    /// Built-in chemistry or depiction recipe with a closed identifier.
    FerrumAuthoredRecipe,
    /// Retained CDML template admitted under the document template profile.
    Cdml,
}
/// Admission profile and source format associated with a retained entry.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TemplateCompatibilityV1 {
    profile: &'static str,
    format: TemplateFormatV1,
}
impl TemplateCompatibilityV1 {
    pub(crate) const fn new(profile: &'static str, format: TemplateFormatV1) -> Self {
        Self { profile, format }
    }
    /// Return the identifier of the profile that defines supported content.
    #[must_use]
    pub const fn profile(&self) -> &'static str {
        self.profile
    }
    /// Return the representation used by the retained selection.
    #[must_use]
    pub const fn format(&self) -> TemplateFormatV1 {
        self.format
    }
}
/// Origin and review facts carried by a catalog entry.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TemplateCatalogProvenanceV1 {
    source_kind: String,
    source_id: String,
    license_spdx: Option<String>,
    reviewed_on: Option<String>,
    chemistry_scope: Option<String>,
}
impl TemplateCatalogProvenanceV1 {
    pub(crate) fn new(
        source_kind: String,
        source_id: String,
        license_spdx: Option<String>,
        reviewed_on: Option<String>,
        chemistry_scope: Option<String>,
    ) -> Self {
        Self {
            source_kind,
            source_id,
            license_spdx,
            reviewed_on,
            chemistry_scope,
        }
    }
    /// Borrow the provenance category issued for this source.
    #[must_use]
    pub fn source_kind(&self) -> &str {
        &self.source_kind
    }
    /// Borrow the source identifier issued for this entry.
    #[must_use]
    pub fn source_id(&self) -> &str {
        &self.source_id
    }
    /// Borrow the SPDX license expression when the source declares one.
    #[must_use]
    pub fn license_spdx(&self) -> Option<&str> {
        self.license_spdx.as_deref()
    }
    /// Borrow the review date when one is recorded for this source.
    #[must_use]
    pub fn reviewed_on(&self) -> Option<&str> {
        self.reviewed_on.as_deref()
    }
    /// Borrow the description of the source's chemistry scope when supplied.
    #[must_use]
    pub fn chemistry_scope(&self) -> Option<&str> {
        self.chemistry_scope.as_deref()
    }
}

/// Count and byte limits for scanning local template candidates.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TemplateCatalogLimitsV1 {
    max_entries: usize,
    max_candidates: usize,
    max_refusals: usize,
    max_file_bytes: usize,
    max_total_bytes: usize,
}
impl TemplateCatalogLimitsV1 {
    /// Build scan limits with a candidate cap of four times the entry cap and a
    /// refusal cap of twice the entry cap, with at least one refusal slot.
    #[must_use]
    pub const fn new(max_entries: usize, max_file_bytes: usize, max_total_bytes: usize) -> Self {
        let candidate_product = max_entries.saturating_mul(4);
        let max_candidates = if candidate_product > max_entries {
            candidate_product
        } else {
            max_entries
        };
        let refusal_product = max_entries.saturating_mul(2);
        let max_refusals = if refusal_product > 1 {
            refusal_product
        } else {
            1
        };
        Self::with_scan_limits(
            max_entries,
            max_candidates,
            max_refusals,
            max_file_bytes,
            max_total_bytes,
        )
    }
    /// Construct an explicit bounded directory-scan contract.
    #[must_use]
    pub const fn with_scan_limits(
        max_entries: usize,
        max_candidates: usize,
        max_refusals: usize,
        max_file_bytes: usize,
        max_total_bytes: usize,
    ) -> Self {
        Self {
            max_entries,
            max_candidates,
            max_refusals,
            max_file_bytes,
            max_total_bytes,
        }
    }
    /// Return product defaults including the document profile's per-file byte budget.
    #[must_use]
    pub const fn product_default() -> Self {
        Self::new(
            256,
            ferrum_document::document_user_template_budget_v1().max_utf8_bytes,
            64 * 1024 * 1024,
        )
    }
    /// Return the cap on retained candidate files from the local scan.
    #[must_use]
    pub const fn max_entries(&self) -> usize {
        self.max_entries
    }
    /// Return the maximum byte length of one local candidate.
    #[must_use]
    pub const fn max_file_bytes(&self) -> usize {
        self.max_file_bytes
    }
    /// Return the cap on candidate names retained for inspection during the scan.
    #[must_use]
    pub const fn max_candidates(&self) -> usize {
        self.max_candidates
    }
    /// Return the refusal budget used to bound reported scan and admission events.
    #[must_use]
    pub const fn max_refusals(&self) -> usize {
        self.max_refusals
    }
    /// Return the combined byte limit for local candidate content retained by the scan.
    #[must_use]
    pub const fn max_total_bytes(&self) -> usize {
        self.max_total_bytes
    }
}

pub(crate) enum TemplateCatalogSelectionV1 {
    Shipped(CatalogKeyV1),
    User(DocumentUserTemplatePlanV1),
}
/// One admitted selection with display and search metadata.
pub struct TemplateCatalogEntryV1 {
    pub(crate) key: TemplateCatalogKeyV1,
    pub(crate) identity: TemplateContentIdentityV1,
    pub(crate) label: String,
    pub(crate) search_terms: Vec<String>,
    pub(crate) source: TemplateCatalogSourceV1,
    pub(crate) family: Option<String>,
    pub(crate) family_label: Option<String>,
    pub(crate) family_order: usize,
    pub(crate) category: Option<String>,
    pub(crate) category_label: Option<String>,
    pub(crate) category_order: usize,
    pub(crate) entry_order: usize,
    pub(crate) provenance: TemplateCatalogProvenanceV1,
    pub(crate) compatibility: TemplateCompatibilityV1,
    pub(crate) selection: TemplateCatalogSelectionV1,
    pub(crate) aliases: Vec<String>,
}
impl TemplateCatalogEntryV1 {
    /// Borrow the exact selection key issued for this entry.
    #[must_use]
    pub fn key(&self) -> &TemplateCatalogKeyV1 {
        &self.key
    }
    /// Borrow the digest of the admitted bytes or canonical recipe descriptor.
    #[must_use]
    pub fn content_identity(&self) -> &TemplateContentIdentityV1 {
        &self.identity
    }
    /// Borrow the user-visible catalog name.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }
    /// Return bounded Rust-issued search vocabulary without exposing content.
    #[must_use]
    pub fn search_terms(&self) -> &[String] {
        &self.search_terms
    }
    /// Return the source that supplied this selection.
    #[must_use]
    pub const fn source(&self) -> TemplateCatalogSourceV1 {
        self.source
    }
    /// Borrow the stable family identifier when the source groups entries by family.
    #[must_use]
    pub fn family(&self) -> Option<&str> {
        self.family.as_deref()
    }
    /// Borrow the display label for the entry's family when present.
    #[must_use]
    pub fn family_label(&self) -> Option<&str> {
        self.family_label.as_deref()
    }
    /// Return the ordering rank of the entry's family.
    #[must_use]
    pub const fn family_order(&self) -> usize {
        self.family_order
    }
    /// Borrow the stable category identifier when one is present.
    #[must_use]
    pub fn category(&self) -> Option<&str> {
        self.category.as_deref()
    }
    /// Borrow the display label for the category when present.
    #[must_use]
    pub fn category_label(&self) -> Option<&str> {
        self.category_label.as_deref()
    }
    /// Return the ordering rank of the entry's category.
    pub const fn category_order(&self) -> usize {
        self.category_order
    }
    /// Return the entry's zero-based position in snapshot order.
    pub const fn entry_order(&self) -> usize {
        self.entry_order
    }
    /// Borrow the source and review facts recorded for the entry.
    #[must_use]
    pub fn provenance(&self) -> &TemplateCatalogProvenanceV1 {
        &self.provenance
    }
    /// Borrow the admission profile and format for the retained content.
    #[must_use]
    pub fn compatibility(&self) -> &TemplateCompatibilityV1 {
        &self.compatibility
    }
    /// Borrow the source basename and any duplicate basenames for a local entry.
    #[must_use]
    pub fn aliases(&self) -> &[String] {
        &self.aliases
    }
}
