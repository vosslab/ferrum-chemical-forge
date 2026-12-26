# Ferrum contract

Ferrum is a Qt Widgets document editor. This contract defines its durable
Rust-native ownership boundary. It follows the canonical
[active_plans/active/FULL_PARITY_RUST_FIRST.md](active_plans/active/FULL_PARITY_RUST_FIRST.md)
and applies the repository principles "Fix the design, not the symptom" and
"Long-term over short-term."

## Current composition

```text
MainWindow
  native CDML and decoded-CD-SVG tabs
    Rust-owned ferrum_chem.DocumentSession and disposable Qt projection
  native File, editing, authoring, history, recovery, and export actions
```

`MainWindow` owns Qt widgets, modal lifecycle, and disposable projection. Rust owns
CDML admission, saving, chemistry/document operations, render plans, and publication.
There is one production editor and one Rust-native session model. Historical CDML namespaces
remain valid document data; they are not product branding.

## Current completed slices

The public `MainWindow` is the bounded Rust-native editor. It opens, renders, saves, reopens,
and closes native tabs with an extension-owned `ferrum_chem.DocumentSession`.
It can change one durably selected atom's element, add one free-standing atom
at an exact scene point in an explicitly chosen durable molecule, and apply
Rust-owned undo and redo. Its reachable actions expose only operations with a complete
Rust implementation; unsupported historical workflows are explicitly refused or dropped.

Current V1 Qt slices also include the exact Rust molecule-plan painter, the
separate presentation-vector projection, and a Rust/PyO3 display-geometry
bridge. These are bounded evidence for their own routes, not completion claims
for full geometry, rendering, editing, or import/export coverage.

The closed CDML paper-name catalog is also Rust-owned and crosses PyO3 as frozen
name and millimetre-dimension values. Qt scene setup and snapshot rendering
consume those issued values. Qt does
not maintain a second paper table or infer missing dimensions. The standalone
native observation resolves orientation and physical dimensions into one finite
scene rectangle at the document origin using 72 points per inch. Qt paints that
rectangle as a noninteractive page decoration behind document roots and may use
the current UI palette for its fill and outline. Preserved malformed paper facts
remain document data; Rust supplies a typed compatibility issue and the A4
portrait display fallback. Normal-window paper/session adoption remains open.

The bounded periodic picker is another Rust projection, not a Qt chemistry
catalog. Rust publishes each picker symbol, display name, grid row/column,
category, and color as frozen facts. Qt uses them for the accessible
**Periodic table...** view beside Next atom and submits accepted symbols only to
the shared drawing-parameter preference model. A choice changes neither CDML,
session revision/digest, history, nor structural selection.

Ordinary native `File -> Export...` never paints the installed view scene or a Qt
projection. Qt captures the active registered tab and its immutable
`SessionDocumentObservationV1`, revision, digest, and opaque local-origin token
before the save chooser. After a selected destination passes the same current/idle
fence, a `QThread` gives only that immutable observation to a private Rust bridge.
Rust derives and renders one complete SVG, vector PDF, or transparent
one-pixel-per-page-point PNG receipt. Qt reauthenticates the same fence on delivery
and asks Rust to publish only a still-current receipt through the descriptor-relative
publisher. A complete-plan exclusion refuses the whole artifact; selection and
hover feedback are absent because they are not document facts.

The `Export PNG (1 pixel per point)...` label describes the Rust page geometry,
not an encoded physical-density metadata promise. A local CDML or decoded CD-SVG
origin remains an opaque Rust-held descriptor token. When present, Rust clones that
live descriptor into publication and rejects the original source or an observed
hard-link alias as a destination. Qt does not compare paths or hold a Python file
object. Cancel, stale delivery, close, and incompatible busy work make no
publication or success claim. Confirmed, directory-entry-unconfirmed, not-started,
rejected-destination, and possibly-published results have distinct recovery wording.
`Recovery Export CDML...` is a separate current-document recovery copy; it does not
replace Save/Save As or artifact export and does not convert unsupported formats.

## Authority and flow

In a Rust-owned tab, one Rust `ferrum-document` session is the authority for
the complete CDML document, durable identifiers and source order, revision and
history, dirty/save baseline, accepted mutations, recovery publication, and
canonical save. `ferrum-chemistry` owns chemistry. `ferrum-render` owns
declarative rendering. The PyO3 module `ferrum_chem` publishes copied, frozen
values and typed errors at this boundary.

Qt owns only disposable scene projection, selection interaction, modal state,
view transform, widgets, and connection lifetime. A Qt scene never becomes
document authority. Python never reconstructs a Rust snapshot by parsing XML,
and Rust never receives a `QGraphicsItem`, Qt object, mutable Python map, or
anonymous render primitive.

```text
gesture/action + expected revision
  -> FerrumSession adapter on the Qt thread
  -> ferrum_chem frozen input/output boundary
  -> Rust session accepts or rejects the operation
  -> immutable observation and typed outcome
  -> detached Qt projection
  -> atomic scene replacement and semantic UI update
```

Each arrow is one direction. Qt submits immutable intent with the observation
revision it observed. Rust returns an accepted observation or a typed failure.
Qt rebuilds its projection from that observation and emits semantic UI events
such as title, dirty, and diagnostics. Sibling widgets
do not call each other's internal methods, and no action retains a Qt item
across a backend call.

For atom insertion, Qt borrows the durable molecule selector from the current
`SessionDocumentObservationV1`, captures its revision and digest, and maps one
viewport click to one exact scene point. Rust resolves that selector against
the current typed document, allocates the persistent atom identifier from the
session-owned sequence, prepares one-use candidate XML including the explicit
point, and commits it through normal history. Caller-provided atom identifiers,
Qt provisional identifiers, hidden snapping, and implicit molecule selection
are outside this contract. Rejected validation does not advance the allocator;
an abandoned successfully prepared candidate leaves a deliberate identifier
gap.

## Topic map

Each topic contract owns the rules named in its row. The index retains product scope and the cross-boundary authority flow.

| Topic | Owned rules |
| --- | --- |
| [QT_DOCUMENT_AND_RENDER_CONTRACT.md](QT_DOCUMENT_AND_RENDER_CONTRACT.md) | Session observations and render-plan painter |
| [QT_INTERACTION_CONTRACT.md](QT_INTERACTION_CONTRACT.md) | Selection, interaction, and bond-presentation editing |
| [QT_RUNTIME_CONTRACT.md](QT_RUNTIME_CONTRACT.md) | Workers, UI thread, command discovery, and native Open lifecycle |
| [QT_PRODUCT_CONTRACT.md](QT_PRODUCT_CONTRACT.md) | Ribbon presentation, visible state, product boundary, and verification evidence |
