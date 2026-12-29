# Qt document and render contract

This topic owns the Qt contract for Rust-issued session observations and their document and render-plan projections.

## Session observations

Rust checks the session revision before applying an edit.

- `observe(expected_revision)` returns a frozen snapshot and projection facts.
- A mutation, undo, redo, save, or recovery export receives the expected revision.
- `SessionOperation.create_atom` receives a current durable molecule selector,
  element, and finite position. Rust supplies the new persistent atom identifier.
- `SessionOperationResult.observation` contains the accepted document state.
  Python receives the specific outcome object directly in `result.outcome`,
  or `None` for an operation without additional facts. For example, an
  `AtomCreatedOutcome` carries `atom_identifier`.
- A revision conflict, rejected operation, publication failure, or render failure
  is a stable typed error with actionable context.

The document layer owns `SessionDocumentObservationV1`, containing the
revision-bound snapshot and typed document projection. It is the observation
for document and presentation facts. The API layer composes that observation
with verified render metrics into `RenderObservationV2`, the separate
observation for molecule render plans. Neither value replaces the other, and
Qt does not manufacture either from XML or graphics.

The frontend maintains the latest accepted observation appropriate to each
projection. It derives title, dirty indication, and action enablement from the
latest accepted document observation. It derives molecule graphics only from
the matching render observation. A rejected request leaves the current
projection in place. A successful save changes the durable baseline only when
Rust reports the publication result and Qt installs a matching fresh render
observation; the UI does not mark a document saved itself.

## Render-plan painter

The Ferrum molecule painter consumes a final `RenderObservationV2`, composed by
the API from one revision-checked `SessionDocumentObservationV1` and verified
render metrics. It does not consume retired atom or bond models or Python XML.
The final observation contains frozen
`DocumentMoleculeRenderPlanV4` values in document root order. Each entry keeps
document-root molecule identity and order separate from the molecule-local atom
and bond order inside its `RenderPlanV4`.

```text
SessionDocumentObservationV1
  snapshot: revision, digest, and dirty state
  projection: typed durable facts with the same revision and digest

RenderObservationV2
  document: SessionDocumentObservationV1
  molecule_plans: tuple[DocumentMoleculeRenderPlanV4, ...]

DocumentMoleculeRenderPlanV4
  molecule: MoleculeRenderRootV1
    document_object_id: opaque durable document object key
  plan: RenderPlanV4
  bounds: MoleculeContentBoundsV1
    left, top, right, bottom: finite Rust-measured painted bounds
  member_issues: tuple[MoleculeMemberDepictionIssueV1, ...]

RenderPlanV4
  schema: ferrum-render-plan-v4
  provenance:
    revision: exactly document.snapshot.revision
    digest: exactly document.snapshot.digest
  batches: tuple[RenderBatchV4, ...]
  issues: tuple[RenderIssueV1, ...]
```

Each molecule entry becomes one disposable, noninteractive
`FerrumMoleculeRootItem`. It copies only the Rust-issued document-object identity
and measured content bounds, owns its ordinary child items for lifetime and
disposal, and neither paints nor handles selection. Its z order comes from the
matching backend-issued direct-root order. Each batch has a durable
`RenderTargetV1` keyed by opaque `DocumentObjectIdV1`, plus a declared
coordinate space and exactly one closed atom, compact-group, or bond content
payload. Atom content carries renderer-issued molecule-label runs, structural core
run, exact full/core ink bounds, and positive bond-ink clearance. Ordered typed
operations contain the established line, mask, text, ellipse, and path leaves.
Every line carries its required `line_cap`. Rust clips the centerline so the
painted end of a round molecular stroke clears the glyph. Qt uses that cap
for drawing and hit testing. Perpendicular hatch marks retain flat ends.
A path is a finite validated stream of
`MoveTo`, `LineTo`, `CubicTo`, and `Close` commands with explicit optional
stroke, fill, and z facts. Scene-space bond batches admit received lines and
paths and frozen `BondAttachmentAxisV1` center-to-center connection facts;
atom-local batches retain masks and text. The axis is transport-only: Qt checks
its exact finite endpoints but never paints or hit-tests it. Paint is explicit lowercase
six-digit `Rgb24`. Text runs declare their
supplied origins, exact glyph identifiers, exact glyph origins, script, scale,
size, face, and paint. Paint is document depiction data, not a Qt palette
selection. The plan is complete or reports explicit target issues; Qt does not
infer missing coordinates, hydrogen policy, line width, color, visibility,
font, glyph mapping, or other depiction defaults.

`FerrumRenderProjection` validates the schema, exact revision, root envelope,
DTO shape, and Rust bounds before allocating scene objects. It copies received path commands
into `QPainterPath` and paints or hit-tests only received geometry and paint; Qt
does not create, complete, recolor, or reinterpret paths, and does not turn a
bond attachment axis into a line. It builds a complete detached
scene containing explicit molecule ownership roots and every supported presentation-vector root
from the same document observation before replacing scene ownership. Molecule
root children keep molecule-local order; top-level molecule and presentation
roots use backend-issued document order. Construction failure disposes the
detached roots and leaves the previous projection visible.

A non-spline presentation polyline carries at least two finite Rust-issued
points, and a polygon carries at least three. A `style="wavy"` polyline is a
distinct Wavy projection root but retains the durable CDML polyline target. Qt
connects its exact authored points in order; it does not regenerate or smooth
the wave. Qt closes only polygons. Rectangle, square, oval, and circle roots
carry finite normalized Rust-issued bounds. Every vector carries an explicit
noncosmetic stroke and an explicit RGB or transparent fill decision where fill
applies. Qt does not reduce paths to their endpoints, infer splines, alter
historical box proportions, apply a toolkit simplifier, or choose palette
fallbacks.
Retirement failures remain explicit diagnostics through the existing
retained-record lifecycle.

A supported normal non-spline arrow carries its complete finite source path,
backend-shortened axis path, validated head dimensions, zero to two ordered
four-point head polygons, and explicit noncosmetic stroke. Qt paints those
paths directly and does not choose arrowhead dimensions or shorten the axis.
Unsupported arrow families and spline interpolation remain preserved document
facts with typed presentation issues; Qt does not substitute normal-arrow art.

A fixed-content plus root carries a finite scene anchor and resolved source
appearance in `SessionDocumentObservationV1`, but that source projection does
not perform font layout. The API resolves the supported family to the verified
vendored Atkinson Hyperlegible Next Regular resource and publishes one centered glyph identifier, its exact
origins, explicit foreground and optional background paint, and finite ink
bounds. Qt calls `QRawFont.pathForGlyph` for that supplied identifier and caches
the resulting outline. It does not shape the `+` string, calculate an advance,
measure the font, consult the system font database, or reposition the anchor.
An authored unsupported family produces a typed issue and no plus graphics
item; there is no silent substitution.

The native Plus property form starts from one exact frozen
`PlusProjectionV1`. It may submit only fields its controls can preserve without
coercion: integer size from 4 through 144 and six-digit foreground color. The
Rust operation is revision-bound and source-ID-targeted; it owns family, size,
foreground, and optional background mutation, detached candidate validation,
history, and the post-operation observation. Qt never edits XML, rounds a
fractional source size, or invents an absent background.

The native Arrow property form starts from one exact frozen normal non-spline
`ArrowProjectionV1`. It may submit start/end head flags, six-digit color, and a
line width that its one-decimal 0.5-through-20 control can preserve without
rounding. The Rust operation remains source-ID-targeted and revision-bound, and
also defines the durable spline field. Qt visibly disables spline editing until
that renderer exists; it neither authors an omitted visual fact nor converts a
spline into a normal arrow. Supported vector graphics items participate in the
combined scene's durable selection map so replacement restores Arrow selection
by backend-issued identity.

Molecule-plan and presentation-vector facts remain separate V1 projections.
The presentation builder consumes exactly `SessionDocumentObservationV1`; it
does not derive presentation facts from paint operations. Each supported
vector owns one top-level graphics root. The standalone presentation
controller replaces the complete root set transactionally: validate and build a
detached candidate, preflight prior callbacks while their roots are scene-owned,
remove the prior roots, attach the candidate roots, then publish. Retirement
never invokes a preflighted callback twice.

If ordinary recovery succeeds, the prior roots and public projection remain
current and the detached candidate roots are retired. If rollback leaves native Qt
ownership ambiguous, the controller invalidates itself, clears its public
projection, retains the prior and candidate projections as explicit recovery
ownership, and rejects later replacement attempts. It never guesses which
scene-owned graphics to dispose. `BaseException` remains outside ordinary
rollback handling.

`FerrumPlanItem` is one selectable, immovable `QGraphicsObject` per render
batch. It owns immutable batch data, cached paths, and bounds. Its `paint()`,
`boundingRect()`, and `shape()` use the same fixed geometry. Qt adds only local
hover and selection decoration. Zoom, pan, DPI, clipping, and antialiasing are
view concerns, not changes to the plan.

`Scene` coordinates map directly to Qt scene units. For `AtomLocal(anchor)`,
Qt paints a run at `anchor + TextOp.origin + TextRun.origin` exactly once. Lines
use the declared scene-unit width and the renderer's one documented pen policy.
Plan paint never resolves a palette role at paint time. Qt-local hover and
selection decoration may use the current UI palette because it is not document
depiction or render-plan content.

### Molecule-label bytes

Ferrum plans use face
`ferrum-atkinson-hyperlegible-next-regular-2.001`. The Python extension supplies
the packaged Atkinson Hyperlegible Next Regular bytes after Rust verifies file
type, byte length, SHA-256, family, and PostScript name. The Qt painter repeats
those checks and loads the bytes directly with `QRawFont.loadFromData`.

Qt uses the loaded `QRawFont` only to resolve the supplied glyph IDs into
outlines at Rust-issued positions and scales. Rust owns measurement, advance,
layout, family selection, and glyph admission. Invalid bytes, font identity, or
glyph resolution raises a render error and preserves the previous projection.

