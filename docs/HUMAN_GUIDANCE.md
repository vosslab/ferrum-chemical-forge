# Human guidance

<!-- VENDORED HEADER: START -->
Record the durable guidance Neil Voss states, or approves for preservation here, in his own words:
first person or close paraphrase, one to three lines per bullet. Material he supplies as a source
may inform [DESIGN_DECISIONS.md](DESIGN_DECISIONS.md) once it is settled, and an entry of uncertain
origin belongs there too. Rules: [REPO_STYLE.md](REPO_STYLE.md).
[PROPAGATED HEADER - ENTRIES BELOW ARE YOURS]
<!-- VENDORED HEADER: END -->

## Direct preferences

- Give me automated results and independent agent assessments. I do not want HTML
  galleries to inspect. Never embed Base64 content in HTML.
- My preferred fonts are Atkinson Hyperlegible Next and Atkinson Hyperlegible Mono.
- Vendor all forms of Atkinson Hyperlegible Next, including Atkinson Hyperlegible Mono, and use
  proportional Atkinson Hyperlegible Next Regular as the default.
- Keep it simple: avoid speculative machinery when a focused durable design will do.
- Plans must continue to completion while I am unavailable; do not make my interaction a gate.
- Run `all_test.sh` periodically to detect repository drift and overly complicated permanent
  tests. Use focused checks during active edits; treat full runs as a design-quality signal, not
  merely a pass/fail gate.
- Fix the design that permits a problem rather than masking it with incidental fallbacks. Prefer
  adaptable ownership boundaries and durable improvements when their value justifies the cost;
  stop at a good, correct system when further refinement would not materially improve it.
- This codebase is pre-production and has no users. Use that freedom to choose one strong canonical
  schema, contract, abstraction, and ownership boundary in a coordinated cutover.
- State agent instructions positively: name the desired action or tool and omit unwanted
  alternatives unless a safety or correctness boundary needs to be explicit.
- Continue through safe work exposed by the current plan. Give each known gap a concrete owner,
  success condition, and validation step so the plan finishes the strongest practical design.
- Classify rebuild-only proof separately from permanent pytest. Keep permanent tests only when
  they meet `PYTEST_STYLE.md`; remove a test when its durable value is uncertain.
- Target a 16:10 desktop aspect for Ferrum screenshots. Measure the complete outer application
  window, including the ribbon/menu and status bar; the canvas is not the aspect-ratio boundary.
- Make the Ferrum ribbon colorful and exciting instead of Windows 3.1-like. Use the current
  LibreOffice ribbon and original BKChem icon language as visual direction.
- I noticed the letters are poorly aligned with the bond lines, we spend significant time and make
  crazy tests for OASA to perfect this.
- Keep bond ends rounded for all molecules. Hold bond-to-glyph alignment to a strict
  standard in every frame. Small misalignments and wrongly sized H labels stand out.
- The bond-to-label ratio is a goal state for only static images.
- Keep the custom Haworth ring shapes and dark red ring oxygen. Rerender every
  sugar and measure the results after changing the drawing rules.
- Use short sugar codes to recreate Haworth drawings. The gallery shows what Ferrum
  can draw. I do not want downloadable CDML files there.
- Ordinary chemical structures in screenshots should come from SMILES. Do not hand-author sucrose
  unless the screenshot deliberately teaches a Fischer or Haworth projection.
- When the repository PubChem YAML supplies a molecule, use it as the real documentation and
  fixture source rather than copying a separate structure into a capture script.
