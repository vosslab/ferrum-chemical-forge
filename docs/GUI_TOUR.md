# Making figures in Ferrum Qt

Use the desktop editor to arrange a molecule, add an arrow or a guide, and
export a figure for your slides. Browse the [14 example windows](#regenerated-tour)
or follow the [installation guide](INSTALL.md) to work with your own drawing.

## Open a drawing

From the checkout, launch the editor with a blank US Letter page or open
the [ATP example](../examples/structures/atp_neutral_acid.cdml) directly.

```bash
build/bin/ferrum-qt
build/bin/ferrum-qt examples/structures/atp_neutral_acid.cdml
```

- Use **File > Open** for an existing drawing. See the
  [supported formats](FILE_FORMATS.md) before importing an external file.
- Start a new structure from the [template catalog](#template-catalog), or
  [draw a bond](#draw-a-bond) and [attach a ring](#attach-a-ring).
- Use [Content](#view-controls) to inspect the molecule and **Page** to check
  its position on the sheet. Zoom changes the view, leaving the export scale intact.

## Show carbon labels

Ferrum Qt draws ordinary carbons as line ends and corners. Click a vertex to
select or edit its carbon. Isolated, charged, numbered, and isotope-labeled
carbons keep their labels.

To follow carbons through a drawing, launch the editor with `--explicit-carbons`.
The setting applies to the canvas and figure exports for that launch. Saving
the drawing preserves the original CDML visibility settings.

```bash
build/bin/ferrum-qt --explicit-carbons examples/structures/atp_neutral_acid.cdml
```

The [glycolysis animations](galleries/GLYCOLYSIS_GALLERY.md) keep their own
carbon labels to help you track atoms through each reaction.

## Save and export

Use **File > Save As** to keep an editable CDML original. For a drawing
imported from CDXML, CML, or SDF, choose a new CDML file on the first save.
Use **File > Export** to make a separate copy for publication.

| Format | Use it for |
| --- | --- |
| SVG | A figure you can enlarge on a slide while keeping sharp lines and labels. |
| PDF | A page for printing or a handout. |
| Transparent PNG | A bitmap for a colored background. The editor exports one pixel per point. |

The editor exports the document page. For a tightly framed sugar projection,
use the [glucose example](../README.md#make-a-pair-of-glucose-figures).
See [CLI and API for AI agents](AGENT_GUIDE.md) to generate a series of figures.

## Regenerated tour

Choose a scene to inspect its full window. The screenshots show the Qt offscreen backend.

<!-- screenshots:begin (managed by screenshot-docs) -->

### Sucrose workspace

![Editable stereochemical sucrose drawing in the Ferrum workspace](screenshots/gui/workspace.webp)

### Pentapeptide import

![Native ANKLE pentapeptide import with one 40-atom and 39-bond molecule](screenshots/gui/pentapeptide_import.webp)

### Add an atom

![A new carbon shown as CH4 beside sucrose, with Add Atom at Point still active](screenshots/gui/atom_authoring.webp)

### Draw a bond

![Selected single bond from an unlabeled carbon endpoint to OH](screenshots/gui/direct_bond.webp)

### Insert a ring

![A cyclohexane ring beside the original CH4 label](screenshots/gui/inserted_cyclohexane.webp)

### Attach a ring

![Cyclohexanol with the original C-O bond extending from a ring corner to OH](screenshots/gui/attached_cyclohexane.webp)

### Template catalog

![Alpha-D-glucofuranose selected in the Template Catalog before placement](screenshots/gui/template_catalog.webp)

### Edit an atom

![The label changes from CH4 to NH3 after editing the selected atom](screenshots/gui/selected_atom_edit.webp)

### SMARTS search

![Distearoylphosphatidylcholine with all eight oxygen SMARTS matches reported](screenshots/gui/smarts_result.webp)

### Reaction arrow

![Committed reaction arrow below editable sucrose](screenshots/gui/reaction_arrow.webp)

### Base pair guides

![Adenine-thymine pair with two dashed noncovalent Watson-Crick hydrogen-bond guides](screenshots/gui/presentation_vector.webp)

### Open a CDXML drawing

![Centered C-O-N-F document opened from ChemDraw XML with wavy, bold, and dashed bonds](screenshots/gui/cdxml_open.webp)

### View controls

![Visible status-bar zoom, Page, and Content controls beside complete distearoylphosphatidylcholine](screenshots/gui/view_controls.webp)

### Command palette

![Command Palette search results for registered reaction commands above sucrose and a reaction arrow](screenshots/gui/command_palette_reaction.webp)

<!-- screenshots:end -->

## Capture command

Install the Python 3.12 dependencies in [INSTALL.md](INSTALL.md), including PySide6.
Build the runtime, then capture the full tour from the repository root.

```bash
./build.sh
source source_me.sh && QT_QPA_PLATFORM=offscreen python3 devel/capture_gui_screenshots.py --backend qt
```

The harness creates a fresh workspace for each scene, uses real Ferrum commands and
canvas actions, and captures the complete 1440 by 900 application window. It frames
completed content, exposes the task ribbon tab, and hides the hex grid. It stages and
verifies all quality-90 WebPs before publication. Use `--scene NAME` for one registered
scene or `--list` to print scene names. Add `--explicit-carbons` and
`--output-directory output/labeled` to capture a separate labeled set.

## Publishing screenshots in documentation

The root [README.md](../README.md) has a managed `screenshot-docs` block populated
from this current tour. Re-run the full command before changing its embeds. Keep the
full window in each preview and link to the matching scene heading here.
