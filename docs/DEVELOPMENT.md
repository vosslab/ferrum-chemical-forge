# Develop Ferrum

Use this guide to change and verify the repository. [INSTALL.md](INSTALL.md)
sets up a checkout; [USAGE.md](USAGE.md) explains the supported CLI and desktop
workflows. The active migration scope and accepted evidence live in
[active_plans/active/FULL_PARITY_RUST_FIRST.md](active_plans/active/FULL_PARITY_RUST_FIRST.md).

## Preserve shared work

Ferrum is developed in a shared, frequently dirty worktree. Establish the scope
you own before editing and preserve every unrelated change:

```bash
git status --short
git diff -- path/to/file
```

Do not stage, commit, reset, restore, clean, or reformat unrelated work. Agents
do not change the Git index; a human owns staging and commits. Keep each change
small, update [CHANGELOG.md](CHANGELOG.md) for human review, and record evidence
at the same scope as the behavior changed.

## Navigate the codebase

Use the current Graphify map to identify a narrow starting point before broad
repository exploration. Its graph is navigation evidence, not architectural
proof; confirm every conclusion in the current source and tests.

```bash
graphify query "How does the requested behavior cross Rust, PyO3, and Qt?" --budget 1500
graphify explain path/or/symbol
graphify affected path/or/symbol --depth 2
```

Use [CODE_ARCHITECTURE.md](CODE_ARCHITECTURE.md) and
[FILE_STRUCTURE.md](FILE_STRUCTURE.md) to choose the owning layer. Read the
nearest contract and its focused tests before moving a boundary. `OTHER_REPOS/`
is ignored, read-only reference material, never a production dependency.

## Build the local program

`build.sh` is the supported local product builder. It creates one sealed
program below `build/programs/`, then atomically exposes its CLI, Qt launcher,
and native runtime through `build/current`, `build/bin/`, and `build/runtime/`.
It neither publishes a wheel nor installs Ferrum globally.

```bash
./build.sh
build/bin/ferrum --version
build/bin/ferrum-qt
```

The local Python bootstrap requires that staged extension. Run Python only after
a successful build, always through `source_me.sh`:

```bash
source source_me.sh && python3 -B -m pytest tests/ -q -W error
```

The bootstrap selects Python 3.12, keeps repository Qt source ahead of the
sealed extension runtime, validates that exact extension import, and prevents
bytecode-cache writes. Do not substitute a globally installed Ferrum package.
See [LOCAL_BUILD.md](LOCAL_BUILD.md) for build ownership, leases, and cleanup.

To upgrade Homebrew's Rustup and update the installed Rust toolchains, run
`./devel/update_rust.sh` from the repository root.

## Choose the validation lane

Run the narrowest lane that proves the edited contract while iterating, then run
the applicable front door before handoff. The lanes below have different
durability and acceptance boundaries; a green result in one does not imply the
others.

| Change or question | Command | What it proves |
| --- | --- | --- |
| Rust package behavior | `cd packages/ferrum-rust && cargo test -p PACKAGE --locked` | Affected native contract |
| Rust workspace boundary | `./check_rust.sh` | One-workspace formatting, checks, strict Clippy, tests, and docs |
| Repository policy or Python behavior | `source source_me.sh && python3 -B -m pytest tests/ -q -W error` | Fast repository checks; E2Es stay excluded |
| Qt presentation behavior | `source source_me.sh && QT_QPA_PLATFORM=offscreen python3 -B -m pytest packages/ferrum-chem-qt.app/tests/ -q -W error` | Deterministic headless Qt behavior through the staged extension |
| Product workflow | `./build.sh && bash tests/e2e/run_all.sh` | Registered CLI and Qt E2Es against the staged local program |
| Local acceptance | `./build.sh && ./all_test.sh` | Hygiene, staged-runtime receipt, launcher smoke, registered E2Es, PyO3, and Qt suites |

Run `./check_rust.sh` after Rust workspace changes. It verifies the sole workspace,
including the `crates/api-python/` PyO3 crate, with lockfiles and a disposable
`build/.cargo-check-target.XXXXXX` directory that it removes when complete.
Use an explicit Cargo target only when qualifying a platform or changing
target-sensitive native code. Rust and boundary rules are in
[RUST_STYLE.md](RUST_STYLE.md) and [RUST_PYO3_STYLE.md](RUST_PYO3_STYLE.md).

### Permanent automated tests

Keep Rust unit tests in a `#[cfg(test)] mod tests` beside the code they protect.
Put durable Rust integration tests in the owning crate's `tests/` directory. Use
the repository-root `tests/_temp/` workspace for temporary verification, then
promote or remove the check before handoff. Name permanent tests for the
behavior or public contract they preserve.

`tests/test_*.py` is the fast, deterministic pytest lane. It covers durable
unit, integration, and repository-hygiene contracts; it has no network,
sleeps, real subprocess round trips, or file I/O outside `tmp_path`. Run it
with the sourced Python environment after a build.

`tests/e2e/` is a separate permanent E2E lane, excluded from `pytest tests/`.
Register recurring offline CLI and Qt workflows in
[checks.tsv](../tests/e2e/checks.tsv). Run [the suite](../tests/e2e/run_all.sh)
while changing a workflow, then `./all_test.sh` for the full local checks.

Reserve permanent pytest and E2E coverage for stable behavioral contracts. Use
[PYTEST_STYLE.md](PYTEST_STYLE.md) and
[FERRUM_E2E_TESTS.md](FERRUM_E2E_TESTS.md) to decide whether a check has a
stable behavioral contract and the appropriate execution model.

### Developer and acceptance evidence

Use explicit developer evidence for checks that are useful but unsuitable as
permanent tests: a clean staged build, `./check_rust.sh`, the isolated wheel
gate, a focused unregistered E2E, measurement corpus runs, and real-window
inspection. These checks can use real processes, native dependencies, a display,
or broader workloads; record their command, result, and scope with the change.

The screenshot harness is documentation evidence, not a visual-regression
suite. A successful capture proves its staged scene conditions and full-window
framing, but it does not prove native accessibility, focus behavior, human
visual acceptance, or release readiness. Keep manual desktop review and any
machine-specific measurement outside permanent pytest and E2E gates.

## Change bounded CDXML bond presentation

The Rust CDXML decoder owns imported bond presentation. Its bounded
simple-molecule profile maps ChemDraw `Display="Wavy"`, `Display="Bold"`, and
`Display="Dash"` to Ferrum's durable document presentation, then the renderer
and PyO3 binding expose the resulting facts to Qt. Do not teach the Python
frontend to parse CDXML attributes or recreate chemistry semantics.

The authorable CDML vocabulary is deliberately closed: `n1`, `n2`, and `n3`
are normal single, double, and triple bonds; `w1`, `h1`, and `q1` are the
single-bond wedge presentations; and `b1`, `d1`, and `s1` are bold, dashed,
and wavy single bonds. A styled non-single source is a typed refusal, not a
best-effort conversion. The generic interchange route also prepares a clean,
complete render before it publishes a new document, so a later invalid record
cannot leave an earlier fragment installed.

For this boundary, start with the affected Rust crate tests. Before handoff,
run `./check_rust.sh`, rebuild, and run the registered E2Es. The CLI and Qt
CDXML E2Es exercise successful Wavy, Bold, and Dash import plus refusal and
nonmutation behavior. They establish automated contract evidence; they do not
replace a real-window usability or accessibility review. See
[FERRUM_E2E.md](FERRUM_E2E.md) for the owned E2E scope and
[GUI_TOUR.md](GUI_TOUR.md) for the separate documentation-capture boundary.

## Verify packaged boundaries

Run the isolated wheel gate after changing PyO3, Cargo extension ownership, or
Maturin configuration:

```bash
bash devel/verify_python_wheel.sh
```

Maturin takes the wheel version from the `ferrum-api-python` crate, which
inherits the Rust workspace version. The gate builds with the lockfile,
installs the wheel in a disposable CPython 3.12 environment, clears the
developer `PYTHONPATH`, imports the installed module and creates an empty
document. This checks the package independently of the staged local runtime.

The optional `tests/e2e/reference/` environment contains Python RDKit only for
one-time maintainer measurements. Keep it out of product and routine developer
dependencies.

## Prepare a release

Release preparation starts from a stable committed `HEAD`; local builds and
tests establish development evidence but do not publish a release. After the
applicable build, Rust, pytest, E2E, wheel, documentation, and human acceptance
gates have been recorded separately, preview the source snapshot with reviewed
release notes:

```bash
source source_me.sh && python3 -B devel/make_release.py --dry-run --notes-file path/to/release_notes.md
```

The default and `--dry-run` modes write nothing. With `--notes-file`, the
script checks the version/tag and committed license contract, warns when tracked
changes would be absent from the `HEAD` snapshot, and prints the planned archive
and release-document work. Omitting `--notes-file` prints a release-notes draft
prompt instead of validating or building a snapshot.

Use `--write` only when the release notes and committed snapshot are ready. It
creates and verifies source archives below `output_release/` and prepends
`RELEASE_HISTORY.md` and `NEWS.md`; it never creates a tag or calls GitHub.
The printed tag and `gh release create` commands remain human-owned publishing
steps. See [RELEASE_HISTORY.md](RELEASE_HISTORY.md) and
[NEWS.md](NEWS.md) for the published-record formats.

## Change the native render contract

Rust owns chemistry semantics, label layout, bond clipping, final ink bounds,
and all render-plan ordering. The current closed PyO3 route is
`RenderObservationV2` with `DocumentMoleculeRenderPlanV4` and
`RenderPlanV4` (`ferrum-render-plan-v4`). Qt validates and replays these frozen
DTOs into disposable graphics items; it does not infer atom-label placement,
complete a missing bond, reinterpret chemistry, or preserve a retired render
schema. Keep a change within its owning Rust crate until the native contract is
complete, then expose its exact immutable facts through PyO3 and add the
matching Qt projection behavior.

This pre-production repository has no compatibility obligation to retired
OASA, BKChem, or earlier Ferrum contracts. Replace a superseded contract
throughout its owned boundary and its focused tests instead of retaining an
alias, fallback, or dual route. A `V1`, `V2`, or later suffix names one
deliberate durable schema; it is not permission to keep older schemas alive.
Use [FERRUM_API_CONTRACT.md](FERRUM_API_CONTRACT.md) and
[QT_CONTRACT.md](QT_CONTRACT.md) for exact public facts and ownership.

## Review documentation and capture visuals

Keep durable Markdown ASCII-only, concise, and linked with paths relative to
the document that contains them. Check documentation from the repository root:

```bash
source source_me.sh && python3 -B -m pytest tests/test_ascii_compliance.py tests/test_markdown_links.py -q -W error
git diff --check
```

Run [MARKDOWN_STYLE.md](MARKDOWN_STYLE.md)'s link and encoding rules before
handoff.

After a user-visible Qt change, rebuild the local program and capture the
complete [GUI tour](GUI_TOUR.md). The Qt backend can run offscreen.

```bash
./build.sh
source source_me.sh && QT_QPA_PLATFORM=offscreen python3 devel/capture_gui_screenshots.py --backend qt
```

The harness verifies the visible task result, window framing and decoded
WebP dimensions before publishing the tour. Native focus and accessibility
checks require a desktop session.
