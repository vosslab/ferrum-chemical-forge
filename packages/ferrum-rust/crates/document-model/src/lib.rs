//! Renderer-readable, immutable facts about a complete retained CDML document.
//!
//! This crate deliberately has no session, history, generated identifiers, or
//! toolkit state.  It is the lower ownership boundary used by renderer contracts.
//!
//! ```
//! use ferrum_document_model::inspect_complete_cdml_v1;
//!
//! let facts = inspect_complete_cdml_v1("<cdml><molecule/></cdml>")?;
//! assert_eq!(facts.direct_roots(), ["molecule"]);
//! assert!(!facts.contains_rich_text());
//! # Ok::<(), ferrum_document_model::CompleteCdmlModelErrorV1>(())
//! ```

mod compact_group_catalog_v1;
mod complete_cdml_document;

pub use compact_group_catalog_v1::{
    CompactGroupCatalogKeyV1, CompactGroupMaterializationRecipeV1, CompactGroupRecipeAtomV1,
    CompactGroupRecipeBondOrderV1, CompactGroupRecipeBondPresentationV1, CompactGroupRecipeBondV1,
    attached_compact_group_authoring_keys_v1, is_admitted_atom_symbol_v1,
    materialization_recipe_v1, supports_attached_compact_group_authoring_v1,
};
pub use complete_cdml_document::{
    CompleteCdmlDocumentV1, CompleteCdmlModelErrorV1, inspect_complete_cdml_v1,
};
