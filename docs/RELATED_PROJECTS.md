# Related projects

Ferrum serves chemists and chemical-software developers who author, inspect,
convert, or preserve bounded 2D chemical documents. These are visitor
destinations, not a dependency list or an implementation recipe.

## Confirmed related projects

### BKChem

- Relationship: prior art
- Link: [BKChem](https://bkchem.zirael.org/)
- Why visitors may care: Chemists comparing Ferrum's desktop drawing workflow can
  examine the free drawing application from which Ferrum's Qt frontend lineage
  continues.
- Evidence: [PROVENANCE.md](PROVENANCE.md) records the carried-forward frontend
  lineage, and the [BKChem site](https://bkchem.zirael.org/) identifies BKChem as
  a chemical drawing program.

### OASA

- Relationship: prior art
- Link: [OASA](https://bkchem.zirael.org/oasa_en.html)
- Why visitors may care: Developers assessing historical behavior comparisons can
  consult the format-manipulation library that Ferrum-Chem replaces.
- Evidence: [PROVENANCE.md](PROVENANCE.md) identifies OASA as an external
  migration oracle, and the [OASA site](https://bkchem.zirael.org/oasa_en.html)
  identifies it as the library underlying BKChem.

## Possible related projects

### Ketcher

- Relationship: direct alternative
- Link: [Ketcher](https://lifescience.opensource.epam.com/ketcher/index.html)
- Why visitors may care: Chemists who need a browser-based editor can draw, edit,
  and exchange molecular structures or reactions in a workflow adjacent to
  Ferrum's desktop editor.
- Evidence: Ketcher's [official documentation](https://lifescience.opensource.epam.com/ketcher/index.html)
  describes an open-source web editor for chemical structures and reactions with
  drawing and file-exchange support.
- Confidence: likely

### MarvinSketch

- Relationship: direct alternative
- Link: [Marvin Desktop Suite](https://docs.chemaxon.com/lts-osmium/marvin_marvin-desktop-suite.html)
- Why visitors may care: Chemists who need a more extensive desktop editor can
  draw structures, queries, and reactions with wider format and calculation
  support.
- Evidence: ChemAxon's [Marvin Desktop Suite documentation](https://docs.chemaxon.com/lts-osmium/marvin_marvin-desktop-suite.html)
  describes MarvinSketch as a chemical editor for structures, queries, and
  reactions.
- Confidence: likely

### Open Babel

- Relationship: same-workflow implementation
- Link: [Open Babel](https://openbabel.org/)
- Why visitors may care: Developers who need broad molecular-file interchange can
  use `obabel` to convert, filter, and manipulate chemical data outside Ferrum's
  deliberately bounded format routes.
- Evidence: Open Babel's [command-line guide](https://openbabel.org/docs/Command-line_tools/babel.html)
  documents those conversion, filtering, and manipulation workflows, while
  [FILE_FORMATS.md](FILE_FORMATS.md) defines Ferrum's admitted profiles.
- Confidence: likely

### RDKit

- Relationship: companion and interoperability tool
- Link: [RDKit overview](https://www.rdkit.org/docs/Overview.html)
- Why visitors may care: Chemical-software developers can use its
  cheminformatics toolkit and 2D or 3D molecular operations alongside Ferrum's
  document-authoring workflow.
- Evidence: [PROVENANCE.md](PROVENANCE.md) records Ferrum's narrow private
  local-runtime adapter, and the [RDKit overview](https://www.rdkit.org/docs/Overview.html)
  describes its cheminformatics and molecular-operation scope.
- Confidence: possible

### Chemical Markup Language

- Relationship: domain standard and resource
- Link: [CML specifications](https://www.xml-cml.org/spec/)
- Why visitors may care: Developers working with Ferrum's bounded CML and CML2
  routes can consult the schema, conventions, dictionaries, and validation
  context.
- Evidence: The [CML specifications](https://www.xml-cml.org/spec/) provide
  those resources, and [FILE_FORMATS.md](FILE_FORMATS.md) defines Ferrum's
  bounded CML and CML2 profile.
- Confidence: likely

## Evidence notes

This refresh used a seed round from Ferrum's README, provenance, and format
documentation, followed by a widening round over official project and standard
documentation on 2026-12-27. The confirmed entries have explicit Ferrum
lineage evidence. Every possible entry has an official source and a concrete
shared or adjacent visitor workflow.
