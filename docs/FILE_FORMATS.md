# Ferrum file formats

Ferrum owns the format registry, decoders, CDML writer, and artifact renderers.
This page states the implemented boundaries. Query `ferrum formats --json` when
software needs the current molecular-interchange catalog. See
[CDML_FORMAT_SPEC.md](CDML_FORMAT_SPEC.md) for CDML grammar,
[REACTION_API.md](REACTION_API.md) for reaction JSON, and
[USAGE.md](USAGE.md) for commands.

## Documents and imports

Native CDML is UTF-8 XML in the Ferrum CDML namespace. A successful CDML
rewrite preserves document facts, namespace URIs and local names, ordered
children, comments, processing instructions, mixed content, and opaque XML
content. It does not promise byte-for-byte output.

The desktop File/Open catalog accepts the following regular, uncompressed
local files.

| Source | Accepted profile | Result |
| --- | --- | --- |
| `.cdml` | Native CDML | Ferrum document |
| `.svg` | CD-SVG with one canonical embedded CDML payload | Ferrum document |
| `.cml` | CML or CML2 simple molecule | New CDML document |
| `.cdxml` | CDXML simple molecule | New CDML document |
| `.sdf`, `.sd` | SDF | New CDML document |

The first Save or Save As after CML, CDXML, SDF, or CD-SVG import writes
CDML. Import does not preserve the original source as a save target.

CD-SVG is a narrow input route. Ferrum selects and decodes the CDML payload,
then discards SVG geometry, scripts, styles, images, references, metadata,
and presentation. It does not import general SVG, read compressed SVG, export
CD-SVG, or round-trip wrapper bytes.

The CML and CDXML profiles accept at most 1 MiB and 1,024 records, each
with up to 10,000 atoms and 20,000 bonds. SDF accepts at most 40,000,000
source bytes and 100,000 records. Use `ferrum formats --json` for the
registered names, byte limits and runtime requirements.

### CML simple-molecule profile

Use a `cml` root with the default namespace `http://www.xml-cml.org/schema`
for CML1 or `http://www.xml-cml.org/schema/cml2/core` for CML2. Each
`molecule` has an `atomArray` and may have a `bondArray`. CML1 uses
ordered `builtin` fields. The CML2 writer uses the following form.

- Each atom has `id`, `elementType`, `x2` and `y2` attributes. Optional
  `formalCharge` and `isotopeNumber` describe charge and mass number.
- Each bond names two distinct atoms in `atomRefs2`. Accepted orders are
  `1`, `2`, `3` or `S`, `D`, `T`. A single bond may carry a `stereo` child
  with `W` for a wedge or `H` for a hash at the first atom.
- For graph inspection without creating a drawing, use
  `ferrum inspect-graph molecule.cml --from cml --json`.

### CDXML simple-molecule profile

`ferrum open molecule.cdxml --format cdxml --output molecule.cdml` and Desktop
File/Open use the same input-only CDXML route. `ferrum convert` refuses CDXML
and directs the caller to `ferrum open`.

Each `fragment` under `CDXML/page` needs a unique `id`. The
[styled CDXML example](COOKBOOK.md#open-styled-cdxml-in-the-desktop-application)
shows the accepted structure.

- An `n` node needs an `id` and a 2D point `p`. Use `Element` for the atomic
  number and optional `Charge` and `Isotope` for chemistry. A text label
  must agree with the element. With neither, the atom is carbon.
- A `b` bond refers to its nodes by `B` and `E`. `Order` defaults to `1`
  and also accepts `2` and `3`. Ordinary bonds may omit `Display` or use `Solid`.
- On a single bond, `Wavy`, `Bold` and `Dash` become CDML presentation
  tokens `s1`, `b1` and `d1`. `WedgeBegin` and `WedgedHashBegin` carry
  stereo direction. End-directed wedges and styled multiple bonds fail import.

The route reports `lexical_syntax` before `document_view_metadata` when
both losses apply. It does not preserve the CDXML source or write CDXML.

## Molecular interchange

`ferrum convert` reads a named source or standard input and writes one named
target or standard output. `--from` selects an input profile when suffix
inference is unsuitable. `--to` always selects the target profile.

| Format | Input suffixes | Output suffix | Availability |
| --- | --- | --- | --- |
| CML or CML2 | `.cml` | `.cml` | Runtime-free |
| CDXML simple molecule | `.cdxml` | None | `open` and Desktop File/Open |
| SDF V2000 | `.sdf`, `.sd` | `.sdf` | Trusted runtime |
| SMILES | `.smi`, `.smiles` | `.smi` | Trusted runtime |
| Standard InChI | `.inchi` | `.inchi` | Trusted runtime |
| Fixed-H InChI | Explicit `--from` | `.inchi` | Trusted runtime |
| MDL molfile V2000 | `.mol`, `.molblock` | `.mol` | Trusted runtime |
| MDL molfile V3000 | Explicit `--from` | `.mol` | Trusted runtime |
| SDF V3000 | Explicit `--from` | `.sdf` | Trusted runtime |
| CDML | `.cdml` | `.cdml` | Conversion input requires the runtime. CDML output is runtime-free. |

The registry is authoritative for accepted aliases and combinations. Desktop
File/Open remains limited to the document-import table. `ferrum document
export-sdf` is a separate selected-document export. It atomically writes
direct CDML molecules as a multi-record SDF V2000 or V3000 artifact. It does
not make every input format an SDF conversion source or target.

## Editable chemistry and stereochemistry

CDML is the editable document format. Its `<stereoSemantics>` records durable
tetrahedral and alkene configuration. `<stereoDepictions>` records durable
wedge, hash, and alkene drawing facts. These records are separate because
drawing marks do not determine chemical configuration.

Isomeric SMILES, accepted molfile and SDF records, and configured sugar
projections retain admitted stereochemistry through CDML and supported
molecular export. A conversion refuses required chemistry facts that its
target cannot represent.

Haworth, Fischer, and chair CDML molecules carry a `projection` attribute and
their configured centers in `<stereoSemantics>`. Generic coordinate
regeneration and Clean Geometry refuse a named projection. Explicit mapped
coordinate edits remain available. `haworth --cdml` produces editable CDML
from a sugar code or configured carbohydrate SMILES. Its CDML supports SMILES
and molfile export that distinguishes anomers. See
[Carbohydrate projections](USAGE.md#carbohydrate-projections) and
[Haworth sugar drawings](CDML_FORMAT_SPEC.md#haworth-sugar-drawings).

## Static artifacts

`ferrum render` and the desktop export commands publish a complete current
CDML document as one artifact.

| Suffix or `--to` value | Artifact |
| --- | --- |
| `svg` | Complete vector SVG |
| `pdf` | Complete vector PDF |
| `png` | Transparent raster PNG with one pixel per Rust page point |

Artifacts come from Rust's complete document render plan. They do not come
from the Qt scene or an imported SVG wrapper. Ferrum refuses the whole artifact
when a molecule member is omitted or a target cannot render. Artifact SVG is
not editable CD-SVG.

## Reaction JSON and animation artifacts

Reaction commands accept UTF-8 `ferrum-reaction-v2` JSON. Each endpoint names
exactly one source. A source is either a relative `.cdml` filename or an inline
SMILES string. Reaction JSON never embeds CDML text. The initial source field
in [mapped_proton_transfer.json](../examples/reactions/mapped_proton_transfer.json)
is `"initial": {"cdml_file": "structures/proton_transfer.cdml"}`. The
[smiles_pose.json](../examples/reactions/smiles_pose.json) example instead
uses `"initial": {"smiles": "[CH3:1][OH:2]"}`.

CDML names are nonblank relative `.cdml` paths. The resolver rejects absolute
paths, parent traversal, raw XML, unsupported file kinds, and nonregular
sources. The CLI resolves names beside the reaction JSON or below `--base-dir`
when JSON arrives on standard input. Inline SMILES needs the trusted chemistry
runtime and does not provide file access.

The optional `entities` array assigns [bold group labels](REACTION_API.md#labeled-entities)
to persistent atoms. Document and step `highlights` accept rounded atom
highlights, bond halos and [moving regions](REACTION_API.md#moving-color-regions).
CDML supplies [Haworth depth cues](REACTION_API.md#haworth-ring-transitions).
Ferrum derives the sampled frame's `transitions` and
[`accents`](REACTION_API.md#bond-accents) from the changing bonds and the step's
`animation` settings.

Group motions accept an atom ID list or a selector such as
`{"fragment":"sugar/c3"}`. A sampled frame can carry a `stereo` array with
tetrahedral and double-bond assignments keyed by persistent atom ID. The
[reaction API](REACTION_API.md#stereochemistry) explains when the assignments
are drawn during a transition.

| Command | Output |
| --- | --- |
| `ferrum reaction render` | One SVG or PNG frame |
| `ferrum reaction animate` | One lossless looping WebP animation |

Named output extensions select the format. Standard output and unrecognized
extensions require `--to`. SVG, PNG, and WebP share the prepared reaction and
native renderer. Use the generated reaction schema for the complete JSON
shape and limits.

## Shared safety contract

For named inputs, `open` and `convert` infer the format from a registered
suffix. Standard input needs `--format` for `open` or `--from` for `convert`.
Ferrum does not fetch resources or decompress input automatically.
It uses a detached candidate document for
interchange admission and commits it only after an issue-free render
observation at the candidate revision. A refusal leaves no partial tab or
current-document mutation.

The JSON operation protocol carries owned text and closed format names. It
does not carry filesystem paths, library handles, live sessions, Qt objects,
or retained source descriptors. See
[FERRUM_API_CONTRACT.md](FERRUM_API_CONTRACT.md) for protocol envelopes and
[REACTION_API.md](REACTION_API.md) for reaction-specific limits.
