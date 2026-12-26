# Plan: Ferrum reaction choreography

## Context

Ferrum's delivered `ferrum-reaction-v1` supports an embedded CDML starting scene, explicit edits,
and authored atom motion. It does not derive a reaction from independently authored structures or
show a bond changing over time. This plan replaces that pre-production format with one canonical
animation system for the Rust API and CLI.

The first experimental observation is important. The staged converter reduces
`[CH3:1][O:2][H:3]` to `[CH3:1][OH:2]`, so a mapped explicit hydrogen is lost before reaction
matching. The implementation must repair that ingestion design before SMILES can support mapped
proton transfers.

## Outcomes

- Authors reference external CDML drawings from JSON and may use inline SMILES.
- Two or more structures with persistent atom IDs or explicit correspondence animate as one
  sequence of chemical keyframes.
- Ferrum derives bond, order, and charge changes, then validates every stable chemistry state.
- Default choreography gives broken bonds tension, center splitting, recoil, and settling. Formed
  bonds approach, grow inward from clipped glyph endpoints, join, and settle.
- Authors may override timing, intensity, positions, paths, highlights, and electron arrows.
- The public Rust API, CLI, inspection, SVG, PNG, RGBA, and looping WebP use the same prepared
  animation.
- Every rendered sample maintains Ferrum's strict bond--glyph alignment policy. Every visible
  terminal of a full or partial bond must meet its glyph-facing attachment threshold. Intentional
  center gaps never excuse a detached terminal.

## Design and ownership

Apply **use the scientific method**, **fix the design, not the symptom**, **keep it simple**, and
**design for adaptability**. Chemical identity, geometry, choreography, and rendered ink are
separate concerns.

```text
JSON + CDML references or SMILES
             |
             v
resolved structures -> persistent atom correspondence -> validated keyframes
             |                                      |
             +----------> trajectory + choreography -+
                                                    |
                                                    v
                                        sampled frame -> native Ferrum renderer
```

| Owner | Responsibility |
| --- | --- |
| `crates/api/src/reaction/` | Versioned animation input, source-neutral preparation, chemistry states, sampling, inspection, and export facade |
| `crates/chemistry/` | Map-preserving SMILES parsing, atom-aligned coordinates, and native capability boundary |
| `crates/geometry/` | Registration, interpolation, finite trajectories, and bounded collision analysis |
| `crates/render/src/reaction_scene/` | Native clipped glyphs, partial bond strokes, labels, highlights, arrows, and measured ink |
| `crates/api/src/cli/` | File-safe input resolution, commands, diagnostics, and artifact publication |
| `examples/reactions/`, `measure_stack/`, `docs/` | Examples, independent visual evidence, API/cookbook documentation, and progress receipts |

Paths beginning `crates/` are relative to `packages/ferrum-rust/`.

## Canonical public contract

Replace v1 in place with `ferrum-reaction-v2`. Migration is permitted because Ferrum is
pre-production. Remove animation JSON fields that embed CDML. Extract bundled structure drawings
to `.cdml` files and migrate every Rust, CLI, protocol, and example caller in the same change.

```json
{
  "schema": "ferrum-reaction-v2",
  "initial": {"cdml_file": "structures/reactants.cdml"},
  "steps": [
    {
      "duration_ms": 2400,
      "to": {"cdml_file": "structures/products.cdml"},
      "animation": {"style": "energetic", "intensity": 0.8, "commit_ms": 1200}
    }
  ]
}
```

Each structure source contains exactly one of `cdml_file` or `smiles`. A file reference is relative
to the animation JSON file. Standard input requires the existing explicit base-directory option.
The CLI resolves only bounded, regular, non-symbolic files inside that base directory. Rust callers
provide a source resolver, keeping animation evaluation independent of a filesystem.

CDML retains its authored molecule and atom IDs. Ferrum matches identical qualified IDs, accepts a
complete one-to-one `atom_map` when IDs differ, and uses SMILES atom-map numbers when supplied.
An unmapped SMILES source may animate a single unchanged structure. A transition between separately
authored unmapped SMILES structures requires an explicit map. Elements, isotopes, mapped explicit
hydrogens, and total formal charge must agree across matched atoms. Ambiguity is an admission error.

Target-based steps derive all changes. Explicit edit-based steps remain only for authoring a
mechanism whose next drawing is unavailable. A step chooses one chemistry definition, avoiding two
competing products. Intermediate drawings are normal target keyframes.

Default controls are `style: "energetic"` for chemical changes, `style: "smooth"` for position-only
changes, intensity `1.0`, and midpoint chemical commit. Use `instant` only for a deliberate cut.
Authored atom, group, and molecule paths override generated position paths. Electron arrows and
highlights remain authored overlays.

## Choreography rules

1. Find conserved connected fragments from retained bonds.
2. Fit each fragment with an orientation-preserving rigid 2D transform.
3. Interpolate translation and shortest rotation, then interpolate any residual deformation to its
   exact target position.
4. Apply authored paths, then bounded energetic displacements.
5. Validate generated samples, including labels, glyph clearance, and canvas admission.

For a breaking bond, tension shifts participating fragments along the bond axis, the visible clipped
stroke opens from the center, halves retract toward their glyphs, and a bounded damped recoil settles
into target motion. For a forming bond, atoms approach, clipped halves grow inward from their glyphs,
join at the center, compress slightly, and settle. The chemical graph commits atomically at
`commit_ms`; transient partial strokes never imply fractional valence.

Order changes preserve the shared central lane and grow, shrink, or reposition the remaining native
clipped lanes. A full bond uses current rendering rules. A partial bond is omitted at zero extent and
never represented by a dot or a zero-length stroke.

Use the smallest experiments to choose transform registration, recoil curve, split acceleration,
growth acceleration, and collision-routing policy. Compare candidates using endpoint error,
bond-length distortion, collision measurements, decoded playback, and independent visual review.
Record the selected candidate and evidence in the progress ledger.

## Milestone plan

| M | Title | Deliverable and autonomous exit check |
| --- | --- | --- |
| M01 | Baseline | Record v1 behavior, source limits, gallery facts, and explicit-H SMILES loss. |
| M02 | Contract | Define the replacement JSON and Rust input types. Generated schema validates representative scripts. |
| M03 | Source resolution | Resolve bounded external CDML references from JSON and Rust resolvers. |
| M04 | CDML admission | Project complete CDML scenes into qualified atom and bond facts. |
| M05 | SMILES admission | Preserve atom maps and explicit H through native parsing. |
| M06 | SMILES layout | Produce usable fixed-canvas 2D depictions. |
| M07 | Atom correspondence | Resolve persistent and explicitly mapped IDs unambiguously. |
| M08 | Graph differences | Derive correct bond and charge changes between structures. |
| M09 | Chemical admission | Validate derived and authored edits against stable chemistry states. |
| M10 | Intermediate states | Prepare immutable ordered multistep keyframes. |
| M11 | Source diagnostics | Give actionable invalid-reference and mapping failures. |
| M12 | Translation | Interpolate one atom or molecule with exact endpoints. |
| M13 | Registration | Fit conserved fragments with correct orientation. |
| M14 | Rotation | Interpolate rigid transforms without internal distortion. |
| M15 | Structural deformation | Smoothly interpolate residual coordinate changes. |
| M16 | Waypoints | Apply predictable author-directed routes and timing. |
| M17 | Collision avoidance | Evaluate deterministic bounded alternatives or give an explicit refusal. |
| M18 | Timeline | Sample continuously and deterministically at arbitrary timestamps. |
| M19 | Easing | Deliver stable acceleration and deceleration. |
| M20 | Tension | Show readable, bounded pre-break anticipation. |
| M21 | Recoil | Show visible, bounded, decaying separation. |
| M22 | Approach | Coordinate fragments before bond formation. |
| M23 | Settling | Finish at the exact resting geometry. |
| M24 | Simultaneous events | Choreograph several changes without conflicting movement. |
| M25 | Transition geometry | Represent clipped partial bond strokes without changing static policy. |
| M26 | Breaking strokes | Split and retract from the midpoint while every visible terminal remains glyph-aligned. |
| M27 | Forming strokes | Grow inward from aligned glyph-facing terminals and join cleanly. |
| M28 | Bond orders | Transition parallel lanes while retaining the chemical connection. |
| M29 | Label stability | Keep hydrogen sides, labels, and marks collision-free at every sample. |
| M30 | Overlay integration | Keep highlights and electron arrows legible in moving frames. |
| M31 | Rust facade | Publish preparation, sampling, inspection, and export for external callers. |
| M32 | CLI | Deliver the complete command-line workflow and safe local resolution. |
| M33 | Protocol | Migrate machine operations and regenerate their schema. |
| M34 | Still output | Verify SVG, PNG, and RGBA frame geometry agrees. |
| M35 | Animated export | Preserve timeline timing and looping in WebP. |
| M36 | Introductory examples | Deliver reusable motion, split, and join examples. |
| M37 | Reaction examples | Migrate the gallery and add mapped target transitions. |
| M38 | Measurement support | Produce independent sampled bond and label evidence. |
| M39 | Alignment acceptance | Audit every example sample and repair visual defects. |
| M40 | Independent consumers | Verify Rust and CLI consumers use documented public interfaces. |
| M41 | Visual assessment | Independently assess decoded motion and refine from evidence. |
| M42 | Documentation | Publish schema, cookbook, API, and reproducible authoring guidance. |
| M43 | Integration | Rebuild, reverify, review, and reconcile all evidence. |

Ready work with disjoint ownership may proceed in parallel. Shared contract changes are serialized
through M02. Every milestone follows implementer evidence, fresh specification review, fresh quality
review, correction when needed, and fresh re-review. The manager records dependencies, decisions,
reviewers, commands, and residual limitations in the ledger. No milestone depends on human action.

## Verification

- Add chemistry tests for source admission, correspondence, map mismatch, mapped H round trip,
  isotope preservation, total charge, target derivation, and invalid intermediate states.
- Add geometry tests for exact endpoints, rotation, degenerate fragments, waypoints, deterministic
  sampling, bounded recoil, and no accumulated state across repeated sampling.
- Include output timestamps at each start, commit, split or join landmark, end, effect extremum,
  and final hold. Decode WebP independently and compare dimensions, ordering, delay, duration, and
  infinite-loop metadata.
- Preserve static bond evidence thresholds. Measure every partial-bond glyph-facing terminal
  independently, permit only intentional center gaps, require zero glyph detachment or label
  collision, and reject stray pixels after disappearance.
- Use Atkinson Hyperlegible Next for chemical labels. Confirm H cap height, baseline, count,
  attachment, and selected side at every sample.
- Compile and run a separate Rust consumer. Run the staged CLI from a clean working directory with
  relative CDML references, standard input plus base directory, invalid paths, malformed mapping,
  and rejected chemistry cases.
- Run focused tests during each milestone. At integration, run `./check_rust.sh`, `./build.sh`, the
  staged Python and CLI checks, native glyph corpus, animation audit, gallery, external consumers,
  and documentation commands. Record skipped checks with reason and correction route.

## Risks and recovery

| Risk | Trigger | Recovery |
| --- | --- | --- |
| Explicit H disappears in SMILES | Native round trip changes graph facts | Repair parser and wire boundary before enabling SMILES reactions. |
| Correspondence is ambiguous | ID or map reuse | Refuse input with source and atom context. |
| Registration distorts molecules | Intermediate bond lengths or orientation fail | Compare against direct interpolation and select the measured candidate. |
| Energetic effects collide | Sampled label or ink admission fails | Reduce generated displacement, preserve authored endpoints, or report the failing time. |
| Partial bonds detach from glyphs | Endpoint measurement fails | Generate partial geometry after native glyph clipping. |
| Animation and inspection disagree | Same time returns different facts | Route all consumers through one prepared timeline and sampler. |
| Design expands without evidence | New option lacks a demonstrated use | Remove it or record a focused experiment first. |

## Close-out

Update `FERRUM_API_CONTRACT.md`, `REACTION_API.md`, `REACTION_COOKBOOK.md`, `USAGE.md`, generated
schemas, examples, and `CHANGELOG.md`. Keep this blueprint and
`ferrum_reaction_choreography_progress.md` current. The work closes only after fresh integration
review accepts the actual artifacts and evidence.
