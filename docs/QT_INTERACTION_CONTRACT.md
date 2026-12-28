# Qt interaction contract

This topic owns the Qt contract for selection, authoring interaction, and bond-presentation editing.

Qt scene coordinates, lengths, and widths are PostScript points. CDML string
lengths cross the Rust-owned `ferrum_geometry::parse_length_pt` boundary; the
matching Python API is `ferrum_chem.parse_length_pt`, with explicit
`ferrum_chem.cm_to_points_v1` and `ferrum_chem.points_to_cm_v1` conversions
available to adapters that handle authored centimetres. The parser accepts
bare points and `pt`, `px`, `cm`, `mm`, or `in` suffixes; legacy `px` means
points. Qt writes changed CDML lengths as bare points and retains untouched
authored values. Paper dimensions remain millimetres, and Qt projects them
with `ferrum_chem.POINTS_PER_MILLIMETRE`. Raster density is a separate
pixels-per-point choice.

Qt gets the 24-point authoring grid pitch and default label, stroke, lane
spacing and wedge values from the shared `ferrum_chem` drawing constants.
See [the drawing standard](DESIGN_DECISIONS.md#generated-chemistry-uses-one-bond-to-label-ratio).

## Selection and interaction

Selection has two projection-local maps rebuilt after every accepted
observation:

- Qt item to immutable `RenderTargetV1`.
- Durable record ID to current live Qt item.

The projection exposes selected targets and selection by durable targets.
Actions capture durable record IDs and observation revision, release Qt
wrappers, submit the intent, then select from the resulting replacement
projection. An id-less projection-local key may be selected for non-mutating
interaction only; it is never a durable operation target, clipboard identifier,
or save identifier. Issues have no selectable graphics item and appear in the
non-modal diagnostic/status model. Qt never creates durable-looking or
provisional correlation identifiers.

The delivered M6 structural-member action bridge is tab-owned. A
`StructureInteractionSelectionV1` remains a Rust-issued opaque selection
fenced by revision and digest; the document tab accepts it only when that fence
matches the installed snapshot and exposes its immutable target tuple to
selection-aware actions. The structural controller owns replace/clear calls and
the projection draws only bounds feedback. Scene selection remains the fallback
for generic root/presentation actions; the two sources are exclusive and never
merge. The tab clears structural action selection before successful
snapshot/projection replacement, when refresh cannot install a matching
projection, and on tool, tab, or disposal lifecycle exit. A refused mutation
preserves it. Qt must not recreate per-atom items, infer target kind from object
IDs, or rebase a stale selection after mutation. Combined focused Qt/PyO3 bridge
coverage passed 57 tests; the registered no-pointer keyboard E2E exited 0; an
independent final review accepted the implementation with no P1 finding. The
YAML `selected_structure` context uses those shared enabled actions, while the
generic focus owner waits for both menu destruction and modal terminal lifecycle
before returning focus to the viewport.

`Edit -> Change Element...` is available only for exactly one current durable
selected atom. Before opening its modal form and again before submission, Qt
rechecks that one-atom selection and its captured observation revision. Zero,
multiple, stale, busy, closed, or tab-switched selection refuses the request
without a Rust submission or document, history, scene, or selection mutation.
Cancel or Escape closes the form with the same preservation guarantee. The
action and dialog use the visible `Change Element` label; keyboard activation
opens the dialog with focus on its bounded `Element symbol:` input. A
screen-reader announcement reports either the successful element change after
the authoritative replacement installs or a typed refusal with recovery
guidance; it does not announce success for cancellation or a refused request.

`Edit Atom Properties...` is the visible property action for exactly one current
durable selected atom. Its modal dialog edits the element, charge, valence,
isotope, multiplicity, visibility, hydrogen visibility, label size, and label
color. Size and color each use the atom's override when present or inherit the
effective document `<standard>`. The size control supports fractional point
values.
Qt submits only edited fields in one Rust property mutation using the selected
atom's durable ID and current observation revision and digest. An untouched
inherited field continues to follow the document standard. Cancel, Escape, and
accepting an untouched form leave the document intact. On an accepted mutation,
Qt installs Rust's authoritative replacement observation and reports the
update. The edit participates in Rust-owned history and survives Save and
reopen.

The native vector-properties action is available only for one selected durable
rectangle, square, oval, circle, polygon, or ordinary polyline issued by the
current Rust projection. The detached form may submit width and stroke changes;
closed shapes may additionally submit fill or explicit no-fill. The form rejects
source widths it cannot represent instead of rounding them. Rust owns the closed
three-field request, geometry and target validation, semantic no-op decision,
revision check, detached candidate, and history. A Wavy polyline is not an
ordinary vector target. Its dedicated form may submit only width and line color
that its controls preserve without coercion. Rust owns the two-field request,
exact Wavy target and point-structure validation, semantic no-op decision,
revision check, detached candidate, and history. Qt neither interprets XML nor
regenerates the authored Wavy point path.

`Draw Wavy Line` captures one current observation provenance and two finite
scene endpoints. Its straight drag line is disposable interaction feedback,
not persistent geometry. Rust owns the bounded segment/amplitude policy,
generated durable presentation ID, complete authored point path, default
stroke, detached-candidate validation, revision check, and one-use commit. The
created Wavy target becomes selected only after its matching observation
replaces the scene. Invalid, stale, zero-length, or over-bound intent leaves the
authoritative document and next generated identity unchanged.

`Draw Rectangular Bracket` and `Draw Round Bracket` capture one current
observation provenance and the same finite normalized drag box. Their rectangle
is disposable interaction feedback, not persistent geometry. Rust owns the
selected closed style, proportional control points, two generated durable
polyline IDs, effective drawing-standard stroke, explicit pair relationship,
detached candidate, revision check, and one-use commit. Qt selects the two
backend-issued member targets after replacement and never infers pairing from
proximity. A projected round pair uses a distinct closed root kind; Qt sends its
four Rust-issued points through the shared cubic-path builder without parsing
CDML or applying a geometry tolerance.

When both durable sides of one rendered bracket pair are selected, the existing
vector form may submit only a common representable width and line color. Rust
revalidates pair identity, side roles, four-point geometry, retained appearance,
and revision before changing both ordinary polylines in one detached candidate.
Qt does not edit either side independently or persist a separate pair registry.

`Rotate Selected Atoms` captures one or more selected durable atom addresses,
their immutable projected positions, affected bond endpoints, and exact
observation provenance. Qt derives the selection center and paints a dashed
atom-and-bond skeleton above the unchanged authoritative scene while the user
drags. The skeleton is interaction feedback only: immutable render-plan items
do not move, and Qt does not write document coordinates. Escape, stale
provenance, tab change, or teardown retires the skeleton without submission.
Release retires it before one Rust rotation operation; durable atom selection
returns only after the accepted replacement observation installs.

`Move Complete Roots` observes one immutable private Rust
`TopLevelTranslationAnchorV1` receipt at press for the exact complete durable
roots. The receipt canonically retains selectors, source revision/digest, and
the finite lower-left union of authored-coordinate bounds; it is neither CDML
nor document/history/preference state. Qt captures the current `Snap New and
Moved Points to Hex Grid` boolean with it. Enabled moves resolve one delta as
`snap(anchor + raw_delta) - anchor`; disabled moves retain `raw_delta`. The
same finite rigid delta translates the dashed projection-only preview and the
revision/digest-fenced Rust commit. Projected bounds are overlay-only, not
anchor authority. Escape, stale provenance, tab change, or teardown retires
the group without submission. A typed stale category covers a changed selection
set or revision/digest race and reports `Native Move Complete Roots Stale` with
the recovery instruction to select complete roots and drag again. Validation
and nonfinite-input failures remain Error or Unavailable. An accepted replacement
restores durable selection and established undo/save/reopen behavior. Rotation
remains angular input and exact existing-atom joins create no moved coordinate.

`Add Atom at Point` is a one-click mode. The frontend captures one current
durable molecule selector, an explicit element spelling, and the observation
provenance before it waits for the click. A tab change, Escape, pending
authority, or provenance change cancels or rejects the intent without
submission. The generated atom becomes selected only after the matching Rust
observation has replaced the scene. If Rust accepted the mutation but the
render projection could not be installed, the tab enters pending-authority
state: Save, Save As, Change Element, Add Atom, Undo, Redo, and Close are
disabled, Refresh Authoritative View is the recovery action, and the tab cannot
close even if an accepted undo made the Rust document clean.

`Draw Bond` captures one immutable Next Drawing normal-order snapshot at mouse
press. The shared QSettings client offers only Single, Double, and Triple;
Rust maps those values to `n1`, `n2`, and `n3` for all four direct-bond endpoint
forms. New endpoints are carbon in this bounded P0.1 route. Rust retains target
validation, duplicate detection, candidate atomicity, provenance, history,
selection, and accepted render facts; Qt owns only disposable feedback and
preview objects. Personal preferences never enter CDML, `<standard>`, document
state, history, dirty/save state, or selection.
When grid snapping is enabled, new endpoints snap to a 24-point hex grid
anchored at the fixed endpoint. An explicit angle controls the bearing and an
explicit fixed distance controls the length.

Directed direct-bond authoring uses the sole current unversioned in-process
Rust/PyO3 pointer capability: begin a direct-bond gesture, resolve its endpoint,
prepare the generic `PreparedSessionTransitionV1`, then generically commit it.
Qt owns pointer events, finite viewport-to-scene conversion, and exact
`none`/unique/ambiguous scene-hit evidence; it neither scans projected atoms
nor applies endpoint geometry. `ferrum-document-render` resolves the UI pointer
probe and one-use authoring capability. `ferrum-document` owns the durable
`CreateDirectBondV1` request and generic transition, including endpoint forms,
fencing, candidate construction, renderer admission, and the immutable
operations Qt paints. A probe error and a post-resolution document refusal are
separate typed native outcomes with closed nonmodal recovery. A same-atom
directed gesture is `self_loop` with `adjust_endpoint`, not malformed pointer
input. V1 applies only to durable document, fence, presentation, snap, and
transition values where it is the actual contract version. The separate public
`ferrum-document` neutral seam is native-Rust-only, noninteractive programmatic
mutation with already-resolved durable atom IDs or finite new-atom points; it
accepts no UI facts and has no Qt/PyO3 route.

Selected-bond Properties is a separate editor for one already-projected durable
bond. It retains its independently supported broader Rust-owned style
vocabulary; the bounded Normal/Solid-wedge/Hashed-wedge vocabulary describes
the M3.P6 authoring actions, not this editor. Qt submits changes through the
existing revision-bound Rust property patch and replaces from the accepted
projection without repairing historical styles or inferring endpoint direction.

`Edit -> Next Drawing...` is the standard MainWindow-owned labelled route to a
compact client of that same shared application model, including at narrow
window widths. Editing Tools projects the action at low priority; it adds no
second preference or document owner. Escape in the focused client restores its
accepted input and, for an active Draw Bond gesture, composes the shared Cancel
Tool action. Armed and press-frozen feedback names the selected normal order;
an empty-space endpoint remains carbon in this bounded route.

`Insert Cyclohexane Ring` is one shared Edit and Editing Tools QAction for a
closed native detached-ring outcome. At an empty finite page location, its
press captures the active tab/revision/digest and resolves the centre once with
`snap_authored_scene_point`. Rust's private `DetachedRegularRingInsertionV1`
request supplies the canonical 24-point-side-length C6 flat-top vertices in
y-down coordinates; Qt copies only those exact vertices into a disposable
preview. On release, the tab commits the one-use Rust prepared receipt and
installs its authoritative projection and selected created atoms. An atom hit
reports empty-page guidance. Escape, Cancel Tool, tab changes, teardown, and
stale provenance retire the preview/tool and preserve the current document and
selection. The Rust family can validate detached sizes 3 through 8, while the
UI exposes only cyclohexane. It writes ordinary C atoms, points, and `n1`
bonds, not ring metadata, a template name, an orientation preference, or any
other UI state in CDML. Attachment/fusion, UI size selection, heteroatoms,
aromaticity, orientation/rotation, and preferences require their own contracts.

`Edit -> Insert Haworth Ring...` is the adjacent shared Edit and Editing Tools
action for exactly four named detached D-glucose recipes: alpha/beta
D-glucopyranose and alpha/beta D-glucofuranose. Its parented modal chooser collects
only ring form and anomer and displays the resulting concrete name. Rust owns the
literal C6O6 recipe, finite local geometry, durable IDs, CDML authoring, history,
selection, candidate validation, revision/digest-bound one-use receipt, and normal
Render Plan V2 output. Qt captures the active tab and the shared snap decision once,
copies only the Rust preview receipt, and replaces its disposable preview with the
authoritative observation after commit. Pyranose closes `O5-C1-C2-C3-C4-C5`; furanose
closes `O4-C1-C2-C3-C4` and continues as `C4-C5-C6`. The front C2-C3 edge is `q1` with
a round-cap V2 front-stroke layer; directed shoulders C1->C2 and C4->C3 are `w1` front
wedges; remaining ring edges are `n1` back edges and exocyclic edges are ordinary
`n1`. These presentation facts are chemical single bonds, not Qt geometry. An authoritative
atom or bond at either the raw click point or its shared snapped point refuses placement,
preserves document and selection, and retains the same armed intent for a later empty-page
click. Escape, Cancel Tool, stale provenance, tab change, and teardown retire the preview and
preserve durable state. The chooser has no
QSettings state and no UI choice enters CDML, history, selection, or document data.
Generic codes/catalogs, other sugars, attachment/fusion, rotation/reflow, and general
stereochemical inference require new contracts.

The accepted current-source/staged-local-runtime walkthrough exercises all four chooser variants,
one shared snap anchor, receipt-derived preview, and one authoritative commit. It verifies
occupied-page, Cancel, Escape, and stale-intent preservation; public tab Undo/Redo restores
semantic CDML and history even though revisions advance; and Save/reopen retains the inserted
molecules. It confirms that CDML retains only durable Haworth presentation facts and that neither
the chooser nor QSettings stores Haworth UI metadata. This walkthrough is disposable integration
evidence, while compact semantic Rust, binding, renderer, and visible product tests remain the
permanent coverage.

`Chemistry -> Insert Direct-Glycosidic Haworth...` is an accepted native V1 client. Its
initially empty, accessible `Structural SMILES` dialog
explains that the tool draws only a limited two-ring C/O profile and does not identify a sugar,
infer stereochemistry, or name a glycosidic linkage. Rust alone parses and accepts exactly two
vertex-disjoint five- or six-member C/O rings plus one exterior degree-two oxygen bridge: 11--13
atoms, neutral nonaromatic single bonds, and no other atoms, bonds, charges, stereo, or source
facts. This is a structural drawing profile, not sucrose, anomer, D/L, linkage, or general-SMILES
recognition. No sample or preset is shipped. After typed Rust preparation, Qt captures the source
tab, revision, digest, and one shared snapped empty-page anchor; it paints only frozen
receipt-derived V2 preview batches, then installs the ordinary Rust observation after one commit.
Raw or snapped durable atom/bond occupancy preserves the document and leaves a current intent
available for an empty location. Cancel, Escape, stale/busy/closed/tab-change state, and failed
delivery retire preview/intent without mutation or redirection. Rust owns graph admission, IDs,
CDML, history, selection, persistence, and normal V2 q1/w1/n1 lowering; private PyO3 owns only
the receipt seam. SMILES, names, parser coordinates, ring choice, preview state, and preferences
remain outside CDML, QSettings, public `.pyi`, CLI, wire, and composite rendering. Compact
semantic Rust/binding/Qt behaviors are permanent evidence. A sealed local runtime passed the
focused private/public suite (4 passed); the independent public walkthrough accepted blank and
invalid inline accessible recovery, pointer-tool cancellation, valid occupied-location retry,
selection, Escape/tab-switch/close containment, Undo/Redo, save/reopen, and normal V2
receipt-only installation without a direct-glycosidic marker. Local runtime mechanics,
offscreen-focus behavior, screenshots, parser, visual, accessibility, and occupancy probes remain
disposable.

`Chemistry -> Check Bond Capacity...` is an accepted ordinary-native, read-only FQ-010
diagnostic for selected complete direct roots. It accepts neutral, nonaromatic ordinary
`H`, `B`, `C`, `N`, `O`, `F`, `Cl`, `Br`, and `I` graphs with absent or zero formal charge,
single/double/triple connectivity, and no authored `valency`, `multiplicity`, or
`free_sites` fact. Rust retains whether formal charge and explicit hydrogen values were
authored, evaluates explicit-H plus incident bond-order demand, and reports each assessed
atom as Within Capacity or Exceeds Capacity. A root outside that grammar receives one
Not checked result rather than a partial atom verdict; bond depiction is ignored. This is
not a chemical-validity, valence, or oxidation-state claim. Rust owns the finite table,
grammar, authenticated receipt, and provenance; the private PyO3 seam transfers it and Qt
owns only the fenced worker and selectable report dialog. The route adds no Properties,
QSettings, CDML, history, selection, public Python, CLI, or wire contract. Compact
Rust/API/private-binding/public-action behavior tests are permanent, including a mixed-root public
regression. The accepted public real-worker walkthrough exercises supported/no-excess/finding/Not checked
reports, every assessed atom's authored charge/H supporting facts in a mixed excess root, direct-root
order, depiction independence, lifecycle/nonmutation, and accessibility. Fresh local-runtime,
visual, and timing observations remain disposable evidence.

`Chemistry -> Atom Oxidation State...` is a read-only Rust protocol client for exactly one
selected durable atom in one direct-root molecule. It is enabled only for a current, eligible
Ferrum tab with one resolved atom selection and no conflicting document operation. Rust alone
evaluates the complete materialized H/C/N/O root under
`formal-electron-assignment-hcno-v1`; Qt sends one fenced public
`document.atom.oxidation.observe.v1` request through `execute_operation_v1` and presents the
typed response without deriving chemistry or adding a mark. The modeless accessible `Atom
Oxidation State` dialog displays the atom and source revision, selectable read-only details, a
visible source-status label, `Run Again`, and `Close`. An accepted observation displays its signed
number and convention; an unavailable observation displays its closed reason and recovery. A
typed refusal is displayed as a failed observation rather than as chemical unavailability.

The dialog is source-bound historical context. If its captured document changes, requires refresh,
or loses its revision/digest fence, the details remain selectable and the source status states that
the result is from an earlier revision. `Run Again` recaptures exactly the original active source
tab's current single-atom selection and fresh fence; it is disabled while that source is inactive,
stale, unavailable, or lacks one eligible atom. Closing the source tab retires the dialog. The
interaction never redirects a result or rerun to another tab and never changes CDML, history,
selection, or renderer state.

`Chemistry -> Molecule Report...` is an ordinary-native, read-only receipt viewer with one
source-bound modeless lifecycle. The dialog may remain visible as historical context when the
author changes tabs, but `Run again` is enabled only while its captured source tab is still the
active live tab and has a complete selected molecule. Rerun recaptures that source tab's current

Each displayed record presents the Rust-issued nested composition DTO exactly when available:
formula, net formal charge, finite average molecular weight and monoisotopic mass in Da, and
canonical isotope-aware element contributions with their counts and mass percentages. The dialog
also displays the required tagged report aggregate exactly as either a complete composition or its
closed Rust omission reason; it does not derive formula, mass, percentages, or aggregate state.
selection; it cannot resolve the current selection from another tab. Before its source tab is
disposed, Qt terminally retires the dialog and its rerun action. Rust remains the sole source of
report facts; Qt neither reveals an inferred atom nor mutates a document while presenting or
retiring the receipt.

For each molecule-report record, Qt treats `stereo_semantics` and
`stereo_depiction` as distinct Rust receipts. The former alone carries chemical
tetrahedral and E/Z configuration. The latter carries Rust-issued editable
directed-bond and E/Z carrier-mark facts. Qt renders the issued marks but never
derives configuration from marks or coordinates, and never invents marks from
configuration.

`Chemistry -> Create Fragment...` and `View Fragments...` are accepted ordinary-native
Explicit Fragment V1 clients. Create captures one live source tab, revision, digest, direct-root
molecule, and durable atom/bond selection before the modal name form. It accepts one nonblank
plain name after trimming outer whitespace, retains duplicate labels, and asks Rust to create only
one explicit durable annotation in that molecule. Rust owns direct-child eligibility, selected-bond
endpoint closure, canonical molecule-source order, collision-safe identity, one-use revision-bound
commit, CDML, history, undo/redo, save/reopen, and the scalar observation. Disconnected selected
members are valid metadata; creating the label changes neither molecule chemistry nor selection.
Qt owns only the dialog, frozen capture, focus/recovery, status, and receipt-based projection
installation. It keeps typed text for safe retry, and Cancel, Escape, stale/revision/tab/close/busy
state, or refusal preserves document and selection and directs the author to select again. View is
read-only: it lists only exact supported explicit records and may show one safe notice that retained
imported metadata cannot be edited here. Delete, rename, highlight, type selection, clipboard,
groups/templates, inference, cross-molecule records, QSettings, public `.pyi`, CLI, and wire
surfaces are outside V1. The private PyO3 seam is runtime plumbing, not a stable Python promise.
The independent rereview accepted the View lifecycle repair (source tab, revision, digest, busy,
refresh, and close retire a modal View without redirecting focus) and the stable typed-error repair
(expected Rust errors retain the Create name/focus without exposing internal reasons). Installed
public evidence accepted endpoint closure/source order, duplicate labels, blank retry/Cancel/stale
containment, retained notice, View lifecycle, undo/redo, and save/reopen. Compact semantic
Rust/binding/Qt tests are permanent evidence; local-runtime, screenshots, keyboard/accessibility,
visual, corpus, and timing observations remain disposable.

## Compact group attachment

Attached compact groups use the document's label size and line width during
placement and redraw. Rust measures the label and bond attachment together and
passes the resulting geometry to Qt.

## Bond presentation editing

One selected durable Rust bond exposes exactly one closed
`DocumentBondPresentationV1` through `BondProjectionV1.presentation`.  Python
does not combine an order field with a style field, reinterpret a CDML token, or
keep a shadow bond model.  The dialog performs a display-only mapping from that
one value to its controls and returns one replacement presentation intent.

The only authorable choices are normal single, double, and triple (`n1`, `n2`,
`n3`), solid wedge (`w1`), hashed wedge (`h1`), Haworth front edge (`q1`), bold
(`b1`), dashed (`d1`), and wavy (`s1`).  Non-normal presentations are fixed to
single order.  Changing a presentation produces one
`DocumentBondPropertyChangeV1.presentation(...)`; it is never split into order
and style changes.  The Qt adapter explicitly clears optional scalar facts that
the replacement cannot retain: centering is only meaningful for a normal double
bond, bond width for normal double or triple bonds, and wedge width for solid or
hashed wedges.  Rust validates the whole patch atomically and returns the fresh
authoritative observation, so a rejection leaves the document and the installed
projection unchanged.

This is an intentionally closed editing grammar, not a claim that every
foreign source fact is authorable.  Rust may preserve or refuse unsupported
source observations with a typed diagnostic; Qt neither normalizes those facts
nor supplies a Python parser or renderer fallback.  The edited tab rebuilds
only from the returned Rust render observation.  Its source presentation,
geometry, and diagnostics therefore have one owner.

