# Ferrum GUI Tour

The Ferrum GUI tour captures 14 completed states from the locally built PySide6
application. It runs outside `all_test.sh` and records current documentation evidence.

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
scene or `--list` to print scene names.

## Storyboard

The registered full-run storyboard targets these paths. A focused diagnostic run
may write one path, but it does not publish or validate the complete tour.

| File | Completed visible capability |
| --- | --- |
| `docs/screenshots/workspace.webp` | Editable sucrose with two rings, a glycosidic oxygen, and stereochemical wedge/hash bonds. |
| `docs/screenshots/pentapeptide_import.webp` | Native ANKLE pentapeptide import with one 40-atom, 39-bond molecule moved wholly onto the visible page through Ferrum's typed root operation. |
| `docs/screenshots/atom_authoring.webp` | Sucrose with one additional authored atom and Add Atom at Point visibly rearmed. |
| `docs/screenshots/direct_bond.webp` | A committed C-O single bond remains selected. |
| `docs/screenshots/inserted_cyclohexane.webp` | Detached six-carbon cyclohexane beside the original carbon. |
| `docs/screenshots/attached_cyclohexane.webp` | Cyclohexane with all six ring bonds plus the retained host C-O bond. |
| `docs/screenshots/template_catalog.webp` | Alpha-D-glucofuranose selected in the Template Catalog before placement. |
| `docs/screenshots/selected_atom_edit.webp` | Carbon changed to nitrogen through the selected-atom editing workflow. |
| `docs/screenshots/smarts_result.webp` | Distearoylphosphatidylcholine prepared through direct SMILES insertion with `[O]` returning all eight oxygen matches. |
| `docs/screenshots/reaction_arrow.webp` | Straight reaction arrow committed below editable sucrose. |
| `docs/screenshots/presentation_vector.webp` | Adenine-thymine pair with two dashed noncovalent Watson-Crick hydrogen-bond guides. |
| `docs/screenshots/cdxml_open.webp` | ChemDraw XML opened as an editable centered C-O-N-F chain with Wavy, Bold, and Dashed bonds. |
| `docs/screenshots/view_controls.webp` | Visible status-bar zoom, Page, and Content controls beside complete distearoylphosphatidylcholine. |
| `docs/screenshots/command_palette_reaction.webp` | Command Palette query showing registered reaction commands above sucrose and a reaction arrow. |

## What the tour covers

The scenes use direct SMILES insertion for sucrose, DSPC, adenine, and thymine.
The pentapeptide uses the native ANKLE importer. The template catalog uses the
Rust-backed glucose entry. The CDXML scene uses Ferrum File/Open. The remaining
scenes cover authoring, bonds and rings, editing, SMARTS results, reaction notation,
presentation guides, view controls, and the live command palette.

## Regenerated tour

These embeds are the registered documentation tour.

<!-- screenshots:begin (managed by screenshot-docs) -->

![Editable stereochemical sucrose drawing in the Ferrum workspace](screenshots/workspace.webp)

![Native ANKLE pentapeptide import with one 40-atom and 39-bond molecule](screenshots/pentapeptide_import.webp)

![Sucrose with an additional authored atom and Add Atom at Point visibly rearmed](screenshots/atom_authoring.webp)

![Committed C-O single bond selected in the Ferrum canvas](screenshots/direct_bond.webp)

![Detached six-carbon cyclohexane beside the original carbon](screenshots/inserted_cyclohexane.webp)

![Cyclohexane with six ring bonds and the retained host C-O bond](screenshots/attached_cyclohexane.webp)

![Alpha-D-glucofuranose selected in the Template Catalog before placement](screenshots/template_catalog.webp)

![Carbon changed to nitrogen through the selected-atom editing workflow](screenshots/selected_atom_edit.webp)

![Distearoylphosphatidylcholine with all eight oxygen SMARTS matches reported](screenshots/smarts_result.webp)

![Committed reaction arrow below editable sucrose](screenshots/reaction_arrow.webp)

![Adenine-thymine pair with two dashed noncovalent Watson-Crick hydrogen-bond guides](screenshots/presentation_vector.webp)

![Centered C-O-N-F document opened from ChemDraw XML with wavy, bold, and dashed bonds](screenshots/cdxml_open.webp)

![Visible status-bar zoom, Page, and Content controls beside complete distearoylphosphatidylcholine](screenshots/view_controls.webp)

![Command Palette search results for registered reaction commands above sucrose and a reaction arrow](screenshots/command_palette_reaction.webp)

<!-- screenshots:end -->

## Publishing screenshots in documentation

The root [README.md](../README.md) has a managed `screenshot-docs` block populated
from this current tour. Re-run the full command before changing its embeds. Reuse the
exact paths above with descriptive Markdown alt text.
