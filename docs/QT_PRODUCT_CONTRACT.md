# Qt product contract

This topic owns the Qt product presentation, visible-state, boundary, and verification contract.

## Authoring ribbon presentation

The authoring ribbon is one projection of the existing `ActionRegistry`; it is
not a command owner. Failure-atomic window preflight resolves menus, the
complete ribbon layout, and the exact command-icon catalog before any visible
client is constructed. Each quick-access, tab-group, overflow, menu, and
Command Palette client therefore shares the same live `QAction` identity,
label, help, enabled/checked state, shortcut, icon, and invocation.

`ribbon_layout.yaml` owns persistent quick access, global discovery actions,
task tabs, group and entry order, primary/supporting role, reduction priority,
and semantic accent. The closed theme `ribbon` mapping owns every ribbon color.
`actions/command_icons.py` is the exact theme-aware visual binding for every
ribbon command; chemistry-authoring commands use packaged BKChem artwork while
platform file and view commands use Qt standard icons. The widget tree may
only project these resolved values.

`ribbon_contract.py` owns one component geometry instead of allowing action
text to create arbitrary rectangles. Every primary, singleton supporting, and
popup tile occupies a 72-pixel frame. Supporting pairs form 34-pixel rows with
one 4-pixel internal gap; adjacent components and groups use the declared
8-pixel rhythm. Live text hints snap to bounded 32-pixel width increments.
The closed theme owns one default fill, foreground, border, radius, disabled
state, hover state, checked state, and focus state for every command tile.

The fixed header contains brand, icon-only quick access, a keyboard-reachable
`QTabBar`, and the labelled Command Palette route. A `QStackedWidget` exposes
the selected task page. Each page measures its real width and reduces groups
from expanded to compact to collapsed in reverse declared order. Supporting
commands move to a labelled **More** menu, then all group commands move to one
consistently shaped **More** popup under the still-visible group caption;
neither transition duplicates or loses an action, its full accessible name and
tooltip remain specific to the group, and focus follows a control that remains
exposed.

Every direct and popup control has a visible label or tooltip, accessible name
and description, and strong keyboard focus. Text pairs meet 4.5:1 contrast;
focus, checked-state boundaries, and semantic category rails meet 3:1 in both
shipped themes. Native focus traversal and assistive-technology output remain
human desktop acceptance work.

## Visible state model

| State | Session/backend fact | Qt presentation and permitted action |
| --- | --- | --- |
| Loading | A current open or projection request is pending. | Keep the prior complete projection visible when present; show loading status and disable only actions that require the pending result. |
| Empty | The accepted Rust document has no renderable targets. | Show the empty canvas and normal creation affordances; do not invent a document object or render default. |
| Valid | An accepted observation has complete supported batches. | Show the rebuilt projection, durable selection, current title, and dirty state from Rust. |
| Invalid | Rust reports rejected document content, projection failure, or render issues. | Retain the last valid projection when replacement fails; show the typed diagnostic and selectable targets only where a batch exists. |
| Busy | A current worker or submission is active. | Show progress/status; stale delivery is discarded by request token and session identity. |
| Success | Rust accepts an operation, load, save, or recovery publication. | Replace from the returned observation and report the typed outcome; only confirmed publication updates saved UI state. |
| Failure | Rust rejects an operation or publication/projection fails. | Preserve the current accepted observation and projection; report the typed error with a recovery action when one exists. |

## Native product boundary

The public command and `MainWindow` own the complete Rust-native document lifecycle:
Open, Open in Current Tab, save/reopen, cancellation and stale fences, recovery export,
ordinary artifact export, and shutdown. There is no second editor, alternate session
model, compatibility tab, or action-policy switch.

Before a tab closes or the application shuts down, `MainWindow` retires every active
canvas pointer owner for that tab, including `Select Structure`, before the tab disposes
its viewport. The focused Qt behavior test
`test_close_selected_structure_tab_retires_the_active_pointer_tool` is the permanent
evidence for this ownership invariant; staged-local-runtime walkthroughs remain
disposable integration evidence.

The product accepts local CDML, the bounded decoded-CD-SVG profile, closed Rust-owned CML/CML2,
and bounded input-only CDXML simple-molecule import. CML and CDXML always create clean new tabs
and never replace the current tab; neither has a source Save baseline or export route. The first
Save or Save As publishes CDML. The product explicitly refuses CDX, unsupported CDXML chemistry
or presentation, namespaces, compressed copies, `.svgz`, `.cdsvg`, and unsupported or incomplete
documents without mutation. The recovery copy writes CDML only; it does not offer format conversion.
Broader historical editing modes, template catalogs, import/export families, and clipboard or
presentation workflows are preproduction drops unless a later slice gives them a complete Rust
owner and an explicit user contract. See [FILE_FORMATS.md](FILE_FORMATS.md) for the concise
current disposition.

Historical note: the former mixed-host migration bridge and its retained-session shutdown
path were removed with the second host. They are not current product behavior or test
requirements.

## Verification evidence

Permanent tests stay small and behavior-focused: a supported native operation, typed
refusal with preserved document state, and Rust/PyO3 contracts that can regress independently.
They do not assert private worker wiring, module inventories, timing, fixed action counts,
or visual bytes. Source/dependency inventories, fresh staged-runtime checks,
manual walkthroughs, screenshots, accessibility checks, and race observations are useful
one-time implementation evidence, not permanent fast-suite gates.

Before accepting a slice that claims those capabilities, prove its actual user
path: open or create a document, obtain the required revision-bound Ferrum
observation, paint its plan with verified molecule-label bytes, select durable IDs,
submit its supported operation, replace the projection, and save/reopen through
Rust without losing CDML order, IDs, or opaque content. A bounded slice proves
only the operations and document classes named by its receipt.

Run focused Rust, PyO3, and offscreen Qt behavior tests for the changed slice.
Use a managed end-to-end receipt for staged-local-runtime and visual evidence. Keep
the fast suite free of timing, private-wiring, fixture-heavy, and exact-count
checks. Follow the repository source-file guidance rather than treating a line
count as a functional acceptance gate.

The focused tests establish this boundary: the dialog maps the one Rust
presentation value, emits the one presentation patch with required clears, and
the generic Open path accepts styled CDXML only through a clean Rust render
receipt.  The real Qt window end-to-end check additionally covers Wavy, Bold,
and Dashed import plus Current Tab refusal without mutation.  It is stronger
than an offscreen unit test, but it is still local automated evidence.  Fresh
human review of the captured window, accessibility review, CI execution on its
supported runners, and release packaging are separate acceptance gates; none is
implied by a green local test run.
