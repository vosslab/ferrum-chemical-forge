# devel scripts

> This file is vendored. Local changes can and will be overwritten by propagation.

`devel/` holds engineering commands for highly technical maintainers working on
the repository itself. These commands may require source-tree knowledge, Git,
development dependencies, or internal fixtures. The canonical placement policy
is [docs/REPO_STYLE.md](../docs/REPO_STYLE.md#scripts-and-executables).

Use this folder for repository lifecycle and engineering work:

- Git, version, release, and changelog maintenance.
- Dependency refresh, environment setup, builds, packaging, and source generation.
- Lint, benchmark, probe, diagnostic, screenshot, and engineering-evidence commands.
- Documentation repair, repository hygiene, and local or vendored engineering helpers.

## Placement classifier

- Use `devel/` for maintainer and repository-engineering commands.
- Use [tools/TOOLS_README.md](../tools/TOOLS_README.md) for optional standalone user utilities
  whose domain input produces a useful domain result.
- Use the application CLI or package for primary workflows and reusable application behavior.
- Use an optional local `launchers/` directory for thin compatibility or convenience delegates
  into the application.

## Import boundary

Use `tools/`, `devel/`, `tests/`, and `launchers/` as support locations rather than
repository-level import packages. Maintainer commands in `devel/` may keep the established flat
sibling-helper pattern used by helpers such as `changelog_lib`, `version_lib`, and `version_files`.
The support-directory gate preserves this boundary and the homes of locally owned or vendored
engineering helpers.

## Propagated devel scripts

Some developer tools arrive by propagation and appear in `devel/` when this repo's
`REPO_TYPE` calls for them. Keep these vendored helpers in `devel/` alongside locally authored
engineering commands.

`devel/make_release.py` ships to the `scripted`, `compiled`, and `other` families, including
their descendants (`python`, `pypi`, `rust`, and `swift`). It prepares a GitHub source release:
CalVer freshness check, free-tag check, committed `LICENSE.<SPDX>` verification,
zip and tgz archive build with byte-level checks of every license, LLM-prompt generation for
the release description, optional `docs/RELEASE_HISTORY.md` and `docs/NEWS.md` updates,
and printed `git tag` + `gh release create` commands. Use `--dry-run` to preview or
`--write` to update doc files. See [docs/REPO_STYLE.md](../docs/REPO_STYLE.md) versioning
section for the full flow.

Other propagated devel tools are type-specific, so a repo receives only the ones
matching its `REPO_TYPE`. Examples include Python release publishing helpers and
TypeScript setup/rendering helpers.

## Repository mapping with Graphify

[graphify_map_repo.py](graphify_map_repo.py) builds a queryable map of this
repository and writes agent orientation to `graphify-out/MANAGER_CONTEXT.md`.
Read that file before exploring an unfamiliar repository: it names the major
areas, the architectural hubs, the cross-area connectors, and the map size.

Build or refresh the map, then read the orientation:

```bash
source source_me.sh && python3 devel/graphify_map_repo.py
source source_me.sh && python3 devel/graphify_map_repo.py --context
```

Force a full refresh only when needed. Use local Ollama when the Claude allowance is exhausted:

```bash
source source_me.sh && python3 devel/graphify_map_repo.py --fresh
source source_me.sh && python3 devel/graphify_map_repo.py --fresh --ollama
```

Prefer targeted Graphify traversal over a broad repository sweep:

```bash
graphify query "<question>" --budget 1500
graphify explain "<symbol_or_path>"
graphify affected "<symbol_or_path>" --depth 2
```

### Published map page

`--svg` writes both `docs/GRAPHIFY.md` and its compact `docs/GRAPHIFY_map.svg` from an
existing map:

```bash
source source_me.sh && python3 devel/graphify_map_repo.py --svg
```

Add the flag to a build when the map and published documentation should advance together:

```bash
source source_me.sh && python3 devel/graphify_map_repo.py --update --svg
source source_me.sh && python3 devel/graphify_map_repo.py --fresh --svg
```

The figure is generated directly from `graph.json`. It shows the largest twelve communities,
scales circles by membership, and weights lines by intercommunity relationships. It carries no
per-symbol labels or legend; names, repository groups, representative symbols, and observations
remain readable and searchable in the Markdown page.

`graphify-out/` is generated output and stays out of Git. The page and SVG describe the repository
where they were generated, so neither is shared between repositories. Scope comes from
`.graphifyignore`.

### Rust test symbols

Graphify's Rust extractor indexes `#[cfg(test)] mod tests` contents as
production symbols. Because those modules live inside `src/*.rs`, no ignore rule
can exclude them without dropping the production code beside them.

In a repository with a `Cargo.toml`, a fresh build therefore extracts without
clustering, removes those symbols from `graph.json`, and clusters what remains,
so community detection and hub ranking never see the test suite. The run reports
how many nodes and links it removed.

Incremental updates do not prune, because re-clustering renumbers communities
and would strand the stored labels. Orientation still filters test symbols out
of what it prints, which covers updates and other languages' inline test
conventions.

## Standardize a reaction pose

Use `ferrum coords` to generate initial coordinates for an ordinary drawing
that needs a layout. Draw the intended Haworth views and assign persistent
atom IDs before placing the poses. See [docs/USAGE.md](../docs/USAGE.md).

Use `standardize_reaction_pose` on the authored initial and `to` CDML files
before refining the animation. Choose the ordinary heavy-atom bond length
in points to suit the reaction's canvas. The example previews a glucose
6-phosphate pose at the isomerase scene's scale.

```bash
cd packages/ferrum-rust
cargo run --release --locked -p ferrum-api --example standardize_reaction_pose -- \
  --bond-length 110 ../../examples/reactions/glycolysis/02_glucopyranose_6p.cdml
```

Pass multiple CDML files to use the same scale across poses and add `--write`
to save the coordinates to those files. The tool checks the proposed poses
against a 4096-point square authoring canvas. Validate each script against its
own canvas after saving. Review its atom paths, fragment motions and molecule
names, then resample playback and run the reaction audit. See
[docs/REACTION_API.md](../docs/REACTION_API.md#standardize-cdml-poses) for placement
rules and [docs/REACTION_COOKBOOK.md](../docs/REACTION_COOKBOOK.md#check-a-full-animation)
for the audit command.

## Refine a reaction layout

Use the native `refine_reaction_layout` example to make room around the main
break in an animation. Use a CDML-backed reaction whose final moving step has
`energetic` choreography, an explicit break between two non-hydrogen atoms,
and authored motions. Start from the repository root to preview a proposal
from the seeded simulated annealer.

```bash
cd packages/ferrum-rust
cargo run --release --locked -p ferrum-api --example refine_reaction_layout -- \
  ../../examples/reactions/glycolysis/03_pfk.json --swing sugar/c1:sugar/o1
```

Repeat `--swing PIVOT:BRANCH` for each substituent that can rotate around
its attachment. Use `--seed` to reproduce a search on the same inputs or to
try a different search. The score includes clearance at earlier authored
poses and along the final motion. A lone hydrogen can land on either side
of its new partner at the same bond length. A free proton can move across
the canvas. For a validated proposal, the preview
reports before and after scores and the number of playback samples checked.
Add `--write` to apply an improving, validated layout. It updates atom
coordinates in the starting CDML drawing and motion in the reaction JSON.
It may also adjust the horizontal positions of molecule names.
Because `--write` updates shared starting CDML files in place, make a private
copy of the drawing and point the reaction script to it for independent refinement.
Review the file diff and render the animation to check the resulting poses. The authored
canvas size stays fixed. The gallery export crops the loops after rendering.
See [capture_glycolysis_gallery.py](capture_glycolysis_gallery.py).

## Running scripts

For Python scripts, use the repo bootstrap environment:

```bash
source source_me.sh && python3 devel/<script>.py
```

Run individual scripts with `--help` for current options. Keep command details
in script help output instead of duplicating them here.
