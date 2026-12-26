//! Typed-CDML to immutable lower-projection adaptation.

mod molecule;
mod record_facts;
mod snapshot;

pub(crate) use record_facts::point;
pub(crate) use snapshot::document_projection_from_snapshot_v1;
