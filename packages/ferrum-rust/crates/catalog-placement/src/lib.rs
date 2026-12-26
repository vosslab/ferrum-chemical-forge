//! Closed recipe lowering for Ferrum-authored catalog placement.
//!
//! The document session owns candidate construction, renderer admission, and
//! atomic mutation for both ordinary molecule and standalone Haworth requests.
//!
//! ```
//! use ferrum_catalog_placement::resolve_catalog_molecule_placement_v1;
//! use ferrum_document::PresentationGesturePoint2V1;
//!
//! let anchor = PresentationGesturePoint2V1::new(40.0, 80.0)?;
//! let placement = resolve_catalog_molecule_placement_v1("system/rings/benzene", anchor)?;
//! assert_eq!(placement.anchor(), anchor);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

mod molecule_placement;
mod placement_error;

pub use molecule_placement::resolve_catalog_molecule_placement_v1;
pub use placement_error::{
    CatalogPlacementCategoryV1, CatalogPlacementErrorV1, CatalogPlacementRecoveryV1,
};
