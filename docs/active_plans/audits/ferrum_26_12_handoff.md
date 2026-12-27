# Ferrum 26.12 handoff execution

## Scope and source

This execution ledger turns the evidence in the slide-builder
`ferrum_26_12_handoff.md` into Ferrum-owned work. The slide repository remains
an external reproducibility source. Ferrum keeps its own fixtures, tests, API
contracts, and evidence so its behavior does not depend on lecture files.

The outcome is chemically distinct, readable static and projected molecular
drawings. Every accepted route preserves configuration through import,
conversion, document preparation, layout, and rendering. Carbon skeletons
retain their bonds. Atom and bond highlighting works on ordinary CDML.

## Reproduction baseline

The December 26 slide-builder update describes the earlier installation.
The table records those historical failures. For a new run, retain the
`cargo_source_sha256`, CLI and CLI payload hashes from
`build/current/runtime/python/ferrum-local-runtime-receipt.json`.
The [projection commands](../../USAGE.md#carbohydrate-projections) reproduce the
current `haworth`, `haworth --cdml`, `fischer` and `chair` workflows.

| Case | Observed result | Required result |
| --- | --- | --- |
| Alpha and beta D-glucose through `convert`, `coords`, and SDF `open` | Each pair renders to an identical SVG. SDF retains parity semantic records but emits no directed depiction. | The five configured centers remain. C1 is the only inverted glucose center, and visible wedge or hash bonds distinguish the anomers. |
| R and S `C[C@H](O)F` | The pair renders identically. | The configured center and visible depiction distinguish the pair. |
| Aromatic ibuprofen and ATP native insertion | Configuration is absent after native aromatic normalization. | Aromaticity normalization retains tetrahedral, double-bond, and directed-bond facts. |
| `coords` on glucose | Bonds are approximately 1.5 drawing units and the depiction clips at the page edge. | Typical bonds are approximately 40 drawing units and the complete labeled molecule is on page. |
| Catalog alpha and beta D-glucopyranose | C3-OH is on the wrong side. Alpha C1-OH crosses a ring edge. | Haworth substituents follow C2 down, C3 up, C4 down, C5-CH2OH up, with C1-OH down for alpha and up for beta. |
| `show="no"` on ethanol carbons | Both C-C and C-O bonds disappear. | Carbon text is suppressed while all bonds and stereobonds remain connected at carbon vertices. |
| Static CDML ATP | The ordinary renderer has no atom or bond highlight surface. | Typed highlights render below molecular ink without changing stereo, labels, or clipped terminals. |

The baseline also found an incorrect beta-D-fructofuranose record and two
swapped L-ketohexose names. Those data corrections are independent of layout
or rendering work.

## December 26 recheck

The updated slide-builder handoff identifies the original failures as historical.
Its linked illustration review asks for a six-residue glycogen graph on 04C35.
The slide data includes a three-residue branch. The accompanying
`openstax-3.9-glycogen` figure shows two maltotriose chains. The
[Ferrum example](../../../examples/structures/glycogen_branch.smi) follows the
figure's upper C1 to the lower middle C6, with the free reducing OH down.
The audit follows the projected graph through all six rings and five bridges.

The [gallery](../../HAWORTH_GALLERY.md) checks 96 simple sugars from codes.
Cellotetraose requires the reducing end to be configured. The source with
unspecified C1 fails at atom 25. The beta fixture exercises the configured
molecule. Alternating cellulose illustrations, repeat brackets, hydrogen bonds,
fiber hierarchy, slide placement and projected readability belong to the slide
composition. The [enolase example](../../../examples/reactions/README.md) shows
net connectivity with unspecified substrate stereochemistry.

The following SHA-256 values distinguish these inputs and the installed build
from earlier runs carrying the same 26.12.0 version.

| Input | SHA-256 |
| --- | --- |
| Slide-builder handoff | `67c77923002dd8115c64786ff87026cac90b791797bba812ea0e81ef205aed8e` |
| Linked illustration review | `0cc23fedd99d0037afa1b07f19002a931d9b1b6df1f94afbc75a6a427901eea3` |
| Cargo source | `39a571c42ce34bc84d4cdc9ca39f6ad5c7f4bc2228e404daae02c437eb793644` |
| CLI launcher | `8ea6103742eef8ccc133e5b71004e67132fe1b5a9e947af359902cf7530516b9` |
| CLI payload | `5eab7e5f872d559997938e780f4815eb4c8152242f5fbc59d7baf968ff61a455` |

## Decisions

- Follow the [CDML ring design](../../CDML_FORMAT_SPEC.md#haworth-sugar-drawings)
  and the [August catalog contract](../reports/current_migration_handoff_20260814.md).
  A continuous heavy front has one center and two tapered shoulders. The
  requested glucose corrections concern substituent direction and crossings.

- Preserve complete `MolGraph` stereo facts across every normalization step.
  A conversion that cannot preserve a fact returns a typed refusal. It never
  silently emits an achiral document.
- Treat CDML semantics and directed bond presentation as one preparation
  result. Parity alone is insufficient when the drawing needs configuration.
- Generate projection positions from the verified graph, with explicit
  acceptance fixtures for glucose, ribose, linked sugars, and alpha(1-6)
  branches. Static recipes remain a catalog convenience, not the sole source
  of carbohydrate correctness.
- Keep labels, bond clipping, stroke width, and glyph-gap measurement in the
  native renderer. Projection and highlighting code issue structural facts
  rather than post-process SVG paths.
- Use independent semantic and raster assertions. Tests compare configuration,
  atom and bond identity, directed presentation, topology, viewport fit, and
  measured glyph alignment. They do not use byte-equivalent SVG fixtures.

## Execution ledger

| ID | Owner | Outcome | Depends on | Completion evidence | Status |
| --- | --- | --- | --- | --- | --- |
| H01 | `aromatic` | Preserve chirality, directions, and bond stereo through native aromatic kekulization. | Native graph adapter | `e2e_stereo_depiction.py` compares semantic records and visible ink for aromatic ibuprofen R/S and ATP. | Complete |
| H02 | `convert` | Preserve direct SMILES to CDML and CDML to SMILES stereo facts. | H01 | Public CLI checks retain glucose and R/S configuration through CDML, SMILES, and InChI. Selected-root document export now uses admitted stereo reports for every chemistry format. | Complete |
| H03 | `sdf` | Regenerate SDF wedge and hash directions from retained tetrahedral parity. | Native SDF adapter | The Rust `native_sdf_stereo_adapter` test and public CLI V2000 round trips reopen alpha/beta and R/S with distinct parity and wedge/hash ink. Native import calls one RDKit `wedgeMolBonds` pass before wire export. | Complete |
| H04 | `coords` | Scale and fit generated coordinates in CDML drawing space. | H02 | CLI coordinate checks require normal bond scale, page fit, retained stereo, and readable labels for glucose. | Complete |
| H05 | `glucose` | Correct catalog glucose geometry and hydrogen labels. | None | The four D-glucopyranose and D-glucofuranose recipes preserve their ring faces and C1 inversion. CLI checks count five hydroxyls, one methylene, 12 chemical edges and 11 drawn bonds per drawing. | Complete |
| H06 | `reference` | Correct fructofuranose and L-ketohexose data. | None | Configured InChI and sugar-code tests. | Complete |
| H07 | `skeletal` | Keep eligible hidden-carbon bond vertices in the render plan. | H01-H03 for stereo cases | Ethanol and stereo fixtures retain every expected source bond. Neutral terminal hydroxyls show one hydrogen when skeletal facts permit it. | Complete |
| H08 | `static` | Add typed static atom and bond highlights plus the `--skeletal` CLI path. | H07 | Rust and public CLI checks retain ordinary ink and stereo while placing three ATP atom colors and bond highlights below molecule ink in SVG, PDF, and PNG. | Complete |
| H09 | `sugar_core` | Provide graph stereo and layout facts shared by projections. | H01 | Domain and native-adapter tests establish ring detection, neighbor order, parity, and explicit typed rejection. | Complete |
| H10 | `cyclic` | Generate graph-driven Haworth layouts for configured sugars and linked rings. | H09 | CLI and native-adapter tests cover glucose, ribose, deoxyribose, sucrose, lactose, maltose, and alpha(1-6) isomaltose. Tests also cover maltotriose, three- and six-residue glycogen branches and beta-cellotetraose. Only a marked terminal CH2OH can imply its C-O stroke. The sucrose fructofuranose rotates as a complete unit, retaining the same molecular front face even though its bold edges appear above the rotated ring on the page. | Complete |
| H11 | `fischer` | Generate open-chain Fischer projections from configured graphs. | H09 | CLI checks require CHO-to-CH2OH placement and D-glucose OH sides right, left, right, right. They check C2 ketones, including fructose and dihydroxyacetone. | Complete |
| H12 | `chair` | Generate the beta-D-glucopyranose 4C1 chair. | H09, H10 | Domain and CLI checks render both anomers with a nonplanar contour, distinct output, and all 12 source bonds. | Complete |
| H13 | `sugar_api` | Publish Haworth, Fischer, and chair CLI and Rust routes. | H09-H12 | Public CLI and Rust API routes accept configured SMILES, refuse unsupported topology, and publish complete SVGs. | Complete |
| H14 | `mixed` | Admit mixed alkene and tetrahedral stereo for the verified eicosanoids. | H01 | Python binding tests compare source-derived configured tetrahedral centers and E/Z maps for prostaglandin E1, thromboxane A2, and prostacyclin. | Complete |
| H15 | `handoff_e2e` | Add permanent public CLI regression coverage for this handoff. | H01-H14 | Registered CLI checks cover stereo, selected-root and batch V2000 export, skeletal bonds, ATP highlights, Haworth measurements, Fischer and chair projections, POPC strokes, morphine, alpha-amanitin and rifampicin. | Complete |

## Broader chemistry cases

The cases below extend the completed Ferrum work. Ferrum-owned examples and tests cover the
first three. Run the PIP2 generator separately for its mapping and clearance checks.
Watson-Crick and RNA/DNA comparisons remain slide-level authoring artifacts and
are outside this repository's completed scope.

| Case | Acceptance criteria |
| --- | --- |
| PIP2 cleavage | The matched generator maps all 46 DAG atoms and all 24 IP3 atoms from PIP2, including the charge-changing cleavage oxygen, and verifies stereo, clearance, and page fit. |
| Chlorophyll Mg-N | The public coordination API renders chlorophyll a and b with four glyph-clipped dashed Mg-N links, and the examples verify every atom stays inside the page. |
| Alpha-amanitin and rifampicin | `e2e_complex_depictions.py` converts and skeletal-renders alpha-amanitin with 64 atoms and 68 bonds, including its sulfoxide lone pair, and rifampicin with 59 atoms and 63 bonds. Every accepted source bond has visible SVG ink. |
| Slide-level Watson-Crick contacts | Retained as external slide authoring work. |
| Slide-level RNA and DNA comparisons | Retained as external slide authoring work. |

## Autonomous acceptance checks

The manager runs the public workflows and assigns independent review to a
fresh agent. Each check below has its own executable evidence. On a failure,
the manager assigns a correction to the owning module, reruns the failing
case, and repeats the affected integration checks. A reviewer can reproduce
each result from Ferrum alone. No milestone waits for a person to inspect
output or approve a drawing.

| Case | Executable evidence | Acceptance |
| --- | --- | --- |
| Charged ATP | `e2e_stereo_depiction.py` | Native ATP retains all four ribose centers. Charged and neutral drawings retain their molecular strokes under three phosphorus highlights and a bond highlight. |
| Adenine amino group | `e2e_stereo_depiction.py` and skeletal depiction unit tests | Both terminal N and bracketed NH2 produce the three amino glyphs. Explicit hydrogen suppression, charge and double-bond attachment prevent inference. |
| Sugar identity | `e2e_sugar_projections.py` and `e2e_measure_haworth.py` | The D-glucose reference code `ARLRDM` names the sugar. The code path requires explicit ring form and anomer. Configured SMILES and four catalog keys also supply these facts. Only C1 changes side between alpha and beta. |
| Projection comparison | `e2e_sugar_projections.py` and native sugar tests | C1 switches sides in both chair and Haworth forms. Fischer shows CHO and CH2OH termini and the right, left, right, right OH sequence. |
| Haworth ink | `e2e_measure_haworth.py` | All four catalog and 16 graph projections retain their source edges, front profiles and continuous ring junctions, with no crossings or glyph violations. The manager reruns this after changes to geometry, labels or clipping. |
| Skeletal connectivity | `e2e_complex_depictions.py` and `e2e_lipid_strokes.py` | Morphine retains 23 bonds and five directed stereobonds through conversion and coordinate regeneration. POPC retains both tails, separated cis double-bond strokes and the glycerol stereobond. |

Run all CLI checks through `./all_test.sh`. The [Haworth check](../../GLYPH_BOND_MEASUREMENT.md#haworth-projections)
writes plain SVGs and machine-readable measurements to `output/haworth/`.
The 20 drawings cover single, linked and branched rings. A nonzero exit or a missing
report fails the check. The example below provides a reproduction input for diagnostics.

### Charged ATP reproduction

Run from the Ferrum root in a fresh scratch directory. The input is the
`ATP` constant in [e2e_stereo_depiction.py](../../../tests/e2e/e2e_stereo_depiction.py).
The IDs below apply to this conversion. For other inputs read the P IDs from
the generated CDML and follow their connections from ribose.

```bash
ferrum="$PWD/build/bin/ferrum"
work=$(mktemp -d)
printf '%s\n' 'C1=NC(=C2C(=N1)N(C=N2)[C@H]3[C@@H]([C@@H]([C@H](O3)COP(=O)([O-])OP(=O)([O-])OP(=O)([O-])[O-])O)O)N' > "$work/atp.smi"
"$ferrum" convert "$work/atp.smi" --to cdml -o "$work/atp.cdml"
"$ferrum" render "$work/atp.cdml" --skeletal \
  --highlight-atom ferrum-atom-v1-16=A7D9DE \
  --highlight-atom ferrum-atom-v1-20=F8C77D \
  --highlight-atom ferrum-atom-v1-24=CDACE1 \
  -o "$work/atp.svg"
printf '%s\n' "$work/atp.svg"
```

## Review and closure

Every implementation task requires a fresh specification review, a separate
quality review, and exact focused test evidence. The integration review then
runs `./build.sh`, `./check_rust.sh`, `source source_me.sh && pytest tests/`,
the installed CLI E2E corpus, strict Qt glyph measurement, and the reaction
alignment audit. Review failure has one response: correct the owning boundary,
rerun its focused evidence, then repeat the affected integration checks.

Known external evidence belongs to the handoff source at
`/Users/vosslab/Documents/teaching/CLASS/djot-slide-builder/docs/active_plans/audits/ferrum_26_12_handoff.md`.
This ledger intentionally has no runtime dependency on that path.
