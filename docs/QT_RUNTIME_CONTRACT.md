# Qt runtime contract

This topic owns the Qt contract for worker lifetime, command discovery, and native document opening.

## Workers and UI thread

The first render-plan slice is Qt-thread affine: `ferrum_chem` calls and all
QGraphics construction occur on the Qt main thread. Background render work is
introduced only with an owned-value handoff and a documented main-thread
projection delivery contract.

Native artifact export follows the same lifetime rule without moving a
`DocumentSession` off the UI thread. Its worker receives one owned immutable
observation and creates an owned Rust artifact receipt. Qt fences the tab before
starting that work and again before publication. Export retains the captured tab as
busy; ordinary Open and Open in Current Tab also refuse to start while export is
live, while export refuses when a local Open is active or queued. Close cancels
future delivery and waits for retirement; it does not claim to interrupt Rust work
or publication already begun.

Selected read-only workers capture selection only at admission. Diagnostics and
selected SMILES capture the selected molecule IDs with immutable revision/digest
facts before their worker starts. Delivery authenticates worker/cancel state, a
live active ready tab, exact captured revision/digest, and the receipt molecule
ID/schema; it does not require that the user still has that molecule selected.

A later selection change or clear preserves a valid historical diagnostics
result. Its dialog becomes stale and disables rerun until the original molecule
selection is recaptured. Selected SMILES treats a file dialog as pre-admission
and rechecks selection before starting; post-worker delivery uses only the
captured fence and receipt. During either read-only worker, Select Structure
remains available while selection mutations, including Delete, remain disabled
until the worker finishes.

All singular molecule export clients use the same Rust selected-root export
core: Molfile V2000/V3000, SDF V2000/V3000, canonical SMILES, Standard InChI,
and Fixed-Hydrogen InChI. Qt supplies only the selected direct-root ID and the
captured observation fence, presents a typed refusal, and may ask the Rust
publisher to create a new destination after computation completes. It never
lowers a graph, decides format support, rewrites output, or publishes a partial
result. Coordinate-required formats refuse without valid coordinates; the
shared compact-group lowerer decides representation support. The plural
multi-record SDF export remains a different workflow and must not be routed
through a singular selection.

## Command discovery and reference

`ActionRegistry` remains the live owner of registered action identity, label,
help, enabled state, and invocation. Its views join validated `menus.yaml`
placement once into an immutable `CommandCatalogEntry` catalog. Command Palette
and Command Reference consume that catalog rather than maintaining parallel
command lists.

Command Reference is modeless and nonmutating. F1, using Qt's native Help
standard key, and **Help > Command Reference...** open it with the search field
focused. It finds label, help, stable ID, current native shortcut, and YAML
breadcrumb, retains unavailable commands with an explanation, and provides no
activation gesture. Close or Escape restores focus to the invoking control.
The filter, list, status, and close control have explicit accessible names and
descriptions with a defined tab order. Focused Qt tests prove this behavior;
native keyboard dispatch and assistive-technology review remain human desktop
acceptance work, not a claim made by this contract.

## Native Open lifecycle

`LocalDocumentOpenCatalogV2` is the sole Rust discovery authority for local
File/Open. It issues opaque handles for native CDML, decoded CD-SVG, and each
`DocumentImportNew` interchange descriptor. Qt retains one issued descriptor
and calls one generic preparation API; it does not inspect a source kind,
reselect an interchange parser from a suffix, or synthesize a fallback
document/render result. Rust admission prepares exactly one revision-bound,
issue-free render observation before a new tab or replacement can be published.
File/Open's descriptor fact chooses current-tab replacement eligibility.
`File > Import SDF Records into Current Drawing...` intentionally remains a
distinct source-read/current-document insertion workflow using the
catalog-issued SDF handle.

The local-CDML, decoded-CD-SVG, CML, and CDXML profiles retain the admitted regular descriptor
long enough for Rust to mint an opaque equality-only origin token. The private one-use PyO3 receipt
transfers the authenticated session, render observation, token, and closed source kind together.
The token is live-tab lifecycle state only; it is not CDML, serialized document/session state,
history, a preference, or a cross-process identity. Decoded CD-SVG retains canonical embedded CDML
only; CML and CDXML retain imported molecule semantics only; source wrappers and interchange text
never enter the session or Qt projection.

Qt owns immutable Open intents and their dispositions. Interactive `File > Open...` chooses
`ReplacePristineTarget` only for the explicitly marked, clean revision-zero bootstrap `Untitled`
tab with no origin, content, selection, pending projection, worker, or canvas interaction. Rust
admission and receipt authentication happen before Qt revalidates that target, its revision/digest,
and canvas-idle fence, fully constructs the replacement from that one issue-free
Rust observation, and atomically installs it at the target index. A stale or
ineligible target instead receives the ordinary `NewTab` result. A busy target
stays current while that new tab installs in the background, so its visible preview survives until
the user resolves it. Cancellation, shutdown, invalid admission receipts, and pre-commit
construction failure preserve all existing tabs. After host resolution commits, later receipt
validation or presentation faults retain the committed tab for recovery; they never roll it back
or dispose it. A matching origin token activates the existing tab, including for a hard-link alias,
and disposes the newly admitted receipt.

For decoded CD-SVG, Qt keeps source display provenance separate from the tab's
`file_path`. The source path and closed receipt kind provide truthful tooltip and
accessible wording, but never enter CDML, history, settings, selection, or Rust session
state. The tab begins clean without a publication baseline, so Save uses the ordinary
CDML Save As flow. Once that publication succeeds, later Save uses its `.cdml`
destination while the original token remains valid for source duplicate activation.
Qt selects this route only from the requested `.svg` suffix; it does not parse, sniff,
decompress, render, or preserve a wrapper. Stable rejected-source categories explain
whether to choose a regular decoded SVG, provide one canonical payload, reduce resource
use, or choose supported embedded CDML; installation failure states that the current tab
is unchanged.

Launch and queued paths always use `NewTab`; they never consume a bootstrap page. `File -> Recent
Files` is the versioned
`FerrumNativeRecentFilesV1` QSettings-only personal client. It stores lexical
normalized absolute display paths without symlink resolution, deduplicates those display keys, and
uses descriptor-token equality only for the stronger live-tab duplicate rule. Confirmed native Open,
token activation, and Save promote an entry; failed, cancelled, and unconfirmed work does not.
Recent selection always submits a forced `NewTab` intent through the ordinary coordinator. File
rebuilds its Recent Files cascade after updates and when shown; duplicate basenames add parent context
while the full path remains the tooltip, status, and accessible description. Its default usable menu
capacity is tunable local presentation policy, not a document contract or exact-count test. A
Rust-confirmed unavailable/nonregular source presents `File Not Available` with `Keep` by default or
explicit `Remove from Recent Files` before the generic typed failure; cancellation and other failures
retain the entry. `Clear Recent Files` clears settings only.
`File -> Open in Current Tab...` is the separate, explicit ordinary-native replacement command. Its
accessible text is `Open in Current Tab...` and its standard shortcut is `Ctrl+Shift+O`. It is enabled only
for the selected registered ordinary-native tab with a complete current
projection, no close/replacement, target-owned asynchronous work, or active
canvas interaction; while a tool or target-owned operation is active its
guidance is to finish, cancel, or let that work complete. It
captures an immutable target fence, prepares and authenticates the source first, then revalidates the
registered current target before deciding anything destructive. A matching admitted descriptor token activates the
already-open native tab and preserves the requested target. A clean saved populated target is constructed
and swapped atomically at its captured index without a redundant confirmation. A dirty target alone offers
Save (default), Replace, and Cancel: named Save uses native Save, unnamed Save uses native Save As, and a
successful publication must establish and pass a fresh post-save fence before the swap. Stale, busy,
close, cancel, admission, pre-commit construction, issue-bearing render receipt,
or save failures discard the pending receipt, preserve the target's selection,
tool, preview, and focus, and report an explicit retry without document
mutation; this command never becomes NewTab. A receipt-validation or presentation fault after irreversible replacement
retains the committed new tab and reports recovery instead of restoring the disposed target.
At a successful swap the old owner retires only after the complete incoming tab registers, and the new tab
starts with its own clean selection and focus. A queued worker `finished` signal is deferred while this
modal recovery decision is active, so it cannot retire the explicit intent inside the nested event loop.

Recent state never enters CDML, standard metadata, Rust sessions/history, dirty/save state, selection,
receipts, or diagnostics. Recent Files remains confirmed-only composition through forced `NewTab`;
ordinary Open and Recent semantics are unchanged by explicit current-tab replacement.

