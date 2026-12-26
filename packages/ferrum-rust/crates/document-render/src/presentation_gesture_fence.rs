//! Snapshot check shared by presentation path and vector gestures.

use ferrum_document::{DocumentFenceV1, DocumentSession};

pub(crate) fn require_fence(session: &DocumentSession, fence: DocumentFenceV1) -> Result<(), ()> {
    let snapshot = session.snapshot().map_err(|_| ())?;
    (snapshot.revision() == fence.revision() && snapshot.digest() == &fence.digest())
        .then_some(())
        .ok_or(())
}
