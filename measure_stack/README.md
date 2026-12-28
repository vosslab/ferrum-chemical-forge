# Ferrum measurement stack

`measure_stack/` is Ferrum-owned, pixel-only visual-quality measurement code.
It implements the OASA-style feedback method without importing OASA code or
runtime. It consumes only rendered raster layers and fixture CDML/graph
identity. It never reads renderer-issued bounds, attachment axes, clipped
endpoints, clearances, or Qt visual corrections. Rust owns geometry; Qt is an
unmodified plan consumer.

For a practical explanation of the layers, statistics, strict thresholds, and
developer commands, read
[`docs/GLYPH_BOND_MEASUREMENT.md`](../docs/GLYPH_BOND_MEASUREMENT.md).

## Find a measurement tool

| Question | Entry point |
| --- | --- |
| Can the checks catch deliberately bad scenes? | [Synthetic runner](runner.py) |
| Did native Rust place the glyphs and bonds correctly? | [Rust capture](../devel/run_measure_stack_rust.sh) and [batch measurements](batch.py) |
| Does the installed Qt application reproduce the intended geometry? | [Qt capture](../devel/run_measure_stack_qt.sh) in strict or baseline mode |
| Do Rust and Qt measure the same Atkinson glyphs? | [Design metric comparison](../packages/ferrum-rust/devel/measure_m12_font_metrics.py) |
| Are the catalog and graph-derived Haworth drawings complete and aligned? | [Haworth SVG measurements](../tests/e2e/e2e_measure_haworth.py) |
| Does every sugar code produce the correct faces and visible bonds? | [Gallery capture](../devel/capture_haworth_gallery.py) |
| Which endpoint failed and where is it in the image? | [Pixel measurements](measure.py) and [annotated contact sheets](diagnostics.py) |
| How do I reproduce reaction evidence from the public API? | [Rust capture example](../packages/ferrum-rust/crates/api/examples/reaction_audit.rs) |
| Do the visible terminals, hydrogen labels and motion survive export? | [Archival audit](reaction_animation_audit.py), [transition checks](animation.py) and [hydrogen checks](animation_hydrogen.py) |
| Does each sampled SVG match the corresponding decoded WebP interval? | [Playback audit](reaction_playback.py) |
| Do C-O and H-H bonds retain spacing and line weight across formats? | [Rust visual tests](../packages/ferrum-rust/crates/api/tests/reaction_visual.rs) |

The commands below regenerate evidence from source. Generated reports,
contact sheets and one-off comparisons live outside the source tree or in
ignored output directories. The repository hygiene suite alone does not run
the rendering tools.

## Closed V2 evidence

V2, `ferrum-measure-stack-raster-layers-v2`, is the acceptance contract. Each
manifest binds a fixture ID, SHA-256 of its exact CDML, a named fixed capture
profile, graph identity, expected visual relations, and SHA-256 of every PNG
layer. The required layers are the normal composite, per-atom target-core glyph,
per-atom full label, and final per-bond footprint. Paths must stay below the
manifest directory and every layer must use the declared pixel dimensions.

The V2 catalog at `fixtures/v2/fixtures.json` contains:

- 14 authoritative, renderable CDML cases from the Rust alignment corpus.
- Seven synthetic adversarial cases for detached, overlap, centerline, style,
  crop, orphan, and third-label-collision rejection predicates.

The real Qt lane captures only the 14 renderable cases through
`QGraphicsScene.render`. The synthetic runner materializes only the seven
declared negative scenes and proves each reaches its named failure category.
Positive renderer acceptance comes only from real native and Qt pixels; the
runner does not fabricate acceptance evidence for renderable CDML.

V2 is the sole accepted measurement artifact contract. The stack deliberately
rejects V1 manifests rather than silently dropping full-label, fixed-profile,
or content-hash evidence.

## Measurements and policy

`MeasurementPolicy` in `measure.py` defines the general limits. The fixed
native and Qt fixtures also use `static_bond_proportion_violations` to catch
gap and line-weight changes within those limits. Measurements include

- Signed target-core gap, normalized to glyph height and stroke width. Solid
  wedges use the median pixel-derived width of topology-valid incident normal
  bonds as the gap reference when available. Reports also give the wedge
  footprint width.
- centerline/perpendicular error to the target core glyph;
- target-label overlap and non-endpoint full-label collision;
- final-footprint coverage, endpoint connectivity, and component health; and
- topology sanity for normal, double, triple, dashed, bold, wavy, solid wedge,
  hashed wedge, Haworth-front stroke, and Haworth-front wedge bonds.

At the fixed-profile scene level it also reports occupancy, margins, crop, and
orphaned declared ink. Reports contain JSON metrics, annotated overlays, and a
contact sheet. A threshold may only be changed against this fixed corpus, never
against a newly generated output.

Reaction transition frames use `measure_stack.animation`. A declared `split`
state permits a center gap only. The normal endpoint, centerline, full-label,
third-label, and footprint checks remain active for both glyph-facing terminal
strokes. The transition audit separately rejects center bridge ink during a
split. This keeps an intentional snapping gap from weakening Ferrum's strict
bond-glyph alignment policy.

## Permanent tests versus rebuild evidence

`source source_me.sh && python3 -m pytest measure_stack/tests -q` is the
permanent unit test lane. It uses generated arrays and `tmp_path`, stays
offline, and tests manifest rejection, content
hashing, pure metric behavior, parallel optical-clearance rejection, style
classification, transition-center separation, framing behavior, and nonfinite JSON refusal. It does not
assert the exact fixture inventory, render
Qt scenes, or publish contact sheets.

The synthetic runner, native Rust raster command, actual Qt capture, baseline,
contact sheets, upstream font/catalog census, and before/after comparisons are
explicit rebuild/developer evidence. Run them when their owned source changes;
keep their exact counts, images, and receipts out of permanent pytest.
Verify the complete local font catalog with:

```bash
source source_me.sh && python3 \
  packages/ferrum-rust/devel/verify_vendored_font_catalog.py
```

## Run the lanes

Check SVG, PNG, RGBA and WebP output with the Rust visual tests.

```bash
(
  cd packages/ferrum-rust
  cargo test --locked -p ferrum-api --test reaction_visual
)
```

Run the native synthetic contract baseline into an empty ignored output
directory. It exits zero only when every good fixture is accepted and every
synthetic negative produces its exact expected failure category.

```bash
source source_me.sh && python3 -m measure_stack.runner \
  --output-dir output_measure_stack_runner --fail-on-violation
```

Run the actual Rust final-ink handoff. Its fixed output is
`output_glyph_alignment/v2/`. This strict gate publishes diagnostics for every
emitted manifest and one `run_summary.json` with the fixture-level violation
inventory. It exits nonzero for any finding.

```bash
devel/run_measure_stack_rust.sh
```

Run the archival reaction-animation final-ink audit after building the staged
CLI. It samples every encoded WebP display time, isolates actual SVG
source-order atom and bond batches, and rasterizes those batches independently.
It measures every changing bond's glyph-facing terminals. A formation or break
must have no component crossing the isolated bond footprint's own projected
center. Bond-order changes remain connected and retain their normal
lane-topology checks. The molecular manifest contains only declared atom and
bond batches, so presentation overlays are never mistaken for unexplained
molecular ink. For each sampled time, the decoded WebP is also compared with
Ferrum's native PNG rendition of the full presentation.

For repeatable CDML evidence, first capture public Rust API SVG/JSON with
`reaction_audit`. That Rust example skips SMILES sources because it deliberately
does not select a native chemistry engine. The archival audit falls back to the
staged CLI for an uncaptured script such as `smiles_pose.json`.

```bash
./build.sh
(
  cd packages/ferrum-rust
  audit_target=/private/tmp/ferrum-reaction-audit-target
  CARGO_TARGET_DIR="$audit_target" cargo build --release --locked -p ferrum-api \
    --example reaction_audit
  "$audit_target/release/examples/reaction_audit" ../../examples/reactions \
    /private/tmp/ferrum-reaction-capture
)
```

```bash
source source_me.sh && python3 -m measure_stack.reaction_animation_audit \
  --input-dir examples/reactions \
  --capture-dir /private/tmp/ferrum-reaction-capture \
  --output-dir output_reaction_animation_alignment
```

The rapid playback companion consumes that capture and the corresponding
[verified WebP files](../examples/reactions/README.md). It rasterizes each full
SVG through `resvg_py`, decodes the WebP,
and maps every captured SVG sample to the WebP display interval that contains
it. Consecutive byte-identical held SVGs reuse their independent molecular
measurement while each sample remains represented in the JSON receipt.

```bash
(cd packages/ferrum-rust && cargo run --release --locked -p ferrum-api \
  --example reaction_gallery -- ../../examples/reactions ../../output_reactions)
source source_me.sh && python3 -m measure_stack.reaction_playback \
  --capture-dir /private/tmp/ferrum-reaction-capture \
  --webp-dir output_reactions \
  --output /private/tmp/ferrum-reaction-playback.json
```

After `./build.sh`, run the real offscreen Qt consumer strict gate. It captures
the same 14 authoritative V2 fixtures and exits zero only when every fixture
satisfies the policy. Strict mode is the default.

```bash
devel/run_measure_stack_qt.sh --strict
```

Optional baseline mode proves capture health, fixture provenance, and the
frozen accepted-zero failure classification.

```bash
devel/run_measure_stack_qt.sh --baseline
```

The Qt commands write immutable manifests, reports, overlays, contact sheets,
and `run_summary.json` below `output_measure_stack_qt/`. Baseline mode also
writes `baseline_summary.json`. All output directories are ignored.

## Current interpretation

The contract lane is green when it proves the measuring instrument itself. Each
Qt fixture names a fixed, graph-authored `presentation` profile: profiles are
chosen from the immutable fixture graph's intended normal-scale extent and
never fitted from current rendered ink. This makes viewport composition a real
consumer-visible criterion while allowing compact, ring, and directional
fixtures to use their own declared normal framing. The
real-renderer lanes are intentionally distinct: current Rust and Qt strict
receipts both contain zero violations, and the optional Qt baseline freezes
that accepted-zero state. A future renderer change belongs in Rust glyph
anchors, endpoint clipping/style lowering, or complete-plan admission according
to the failed metric. Qt must not add a visual correction.

The V2 corpus measures Ferrum's selected byte-verified Atkinson Hyperlegible
Next Regular molecule-label face. Rust owns that role, exact tight outline
bounds, placement, and clipping; Qt only replays the issued glyphs. A future
role change updates the one selection before fresh native and Qt corpus
evidence is accepted.

## Limits

- Target-core masks identify the fixture-declared atom character; they do not
  infer chemistry from arbitrary text.
- Raster topology is a robust sanity check, not a proof of every artistic
  feature of curved or hashed ink.
- Capture composition detects crop, occupancy, and isolation; it does not by
  itself judge pedagogical usefulness.
