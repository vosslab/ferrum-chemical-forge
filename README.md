# Ferrum Chemical Forge

Ferrum helps chemistry and biochemistry educators make figures for slides
and handouts. It turns editable structures into matching diagrams at a
common scale and animates reactions with color that follows individual atoms.

**[Install Ferrum](docs/INSTALL.md)** &middot;
**[Draw and export in the GUI](docs/GUI_TOUR.md)** &middot;
**[CLI and API for AI agents](docs/AGENT_GUIDE.md)**

Browse [all five galleries](docs/galleries/README.md) without installing anything.
Making your own figures currently requires a checkout on an Apple silicon Mac.
Ferrum is in pre-alpha. See the [roadmap](docs/ROADMAP.md) for remaining work.

## Figures for slides and handouts

Open a preview for the full-size figure or workspace. Static drawings use a
shared 2:1 target for ordinary bond length relative to label size, so structures
placed side by side have a consistent scale.

<!-- screenshots:begin (managed by screenshot-docs) -->

### Sugar structures and reaction loops

Build a comparison panel from [336 Haworth projections](docs/galleries/HAWORTH_GALLERY.md#find-a-sugar)
or choose a loop for any of the [ten steps of glycolysis](docs/galleries/GLYCOLYSIS_GALLERY.md).
In the [aldolase animation](docs/galleries/GLYCOLYSIS_GALLERY.md#4-aldolase), the ring
opens before the C3-C4 bond breaks. Gold and teal follow the carbons into
the two products.

<a href="docs/galleries/HAWORTH_GALLERY.md#glucopyranose"><img src="docs/screenshots/haworth/haworth_glucopyranose.webp" width="396" alt="Alpha and beta glucopyranose in the D and L series"></a>
<a href="docs/galleries/GLYCOLYSIS_GALLERY.md#4-aldolase"><img src="docs/screenshots/glycolysis/glycolysis_04_aldolase.webp" width="396" alt="Aldolase opens the ring and separates gold DHAP from teal GAP"></a>

### Matched molecular structures

The [fatty acid gallery](docs/galleries/FATTY_ACID_GALLERY.md) lines up 23 chains by
their carboxyl ends. The [steroid gallery](docs/galleries/STEROID_GALLERY.md) aligns
20 ring systems and highlights the groups that differ. Use the
[cis and trans comparison](docs/galleries/FATTY_ACID_GALLERY.md#three-18-carbon-chains) or the
[cortisol and cortisone plate](docs/galleries/STEROID_GALLERY.md#from-cholesterol-to-adrenal-steroids)
as a starting point for a figure.

<a href="docs/galleries/FATTY_ACID_GALLERY.md#three-18-carbon-chains"><img src="docs/screenshots/fatty_acids/fatty_acids_cis_trans.webp" width="396" alt="Stearic, oleic and elaidic acid with a single, cis or trans bond at carbon 9"></a>
<a href="docs/galleries/STEROID_GALLERY.md#from-cholesterol-to-adrenal-steroids"><img src="docs/screenshots/steroids/steroids_origins.webp" width="396" alt="Six steroids with the OH of cortisol and the carbonyl of cortisone highlighted"></a>

### Peptide backbones and contacts

Show parallel and antiparallel strands together in a
[mixed beta sheet](docs/galleries/BETA_SHEET_GALLERY.md) or zoom in on
[one residue and its neighbors](docs/galleries/BETA_SHEET_GALLERY.md#follow-one-residue).
The editor can also turn a sequence such as
[ANKLE into an editable pentapeptide](docs/GUI_TOUR.md#pentapeptide-import).

<a href="docs/galleries/BETA_SHEET_GALLERY.md"><img src="docs/screenshots/beta_sheets/beta_sheet_mixed.webp" width="396" alt="Three parallel and three antiparallel hydrogen bonds across a mixed beta sheet"></a>
<a href="docs/GUI_TOUR.md#pentapeptide-import"><img src="docs/screenshots/gui/pentapeptide_import.webp" width="396" alt="The imported ANKLE pentapeptide in the Ferrum editor"></a>

### Edit a figure in Ferrum

Start with a drawing like [sucrose](docs/GUI_TOUR.md#sucrose-workspace) or
pick a ring from the [template catalog](docs/GUI_TOUR.md#template-catalog).

<a href="docs/GUI_TOUR.md#sucrose-workspace"><img src="docs/screenshots/gui/workspace.webp" width="396" alt="Editable sucrose with stereochemical wedges in the desktop workspace"></a>
<a href="docs/GUI_TOUR.md#template-catalog"><img src="docs/screenshots/gui/template_catalog.webp" width="396" alt="Alpha-D-glucofuranose selected in the template catalog before placement"></a>

Use a SMARTS search to find [all eight oxygens in a phospholipid](docs/GUI_TOUR.md#smarts-search).
Add dashed guides to show [hydrogen bonds in a base pair](docs/GUI_TOUR.md#base-pair-guides)
without changing its covalent bonds.

<a href="docs/GUI_TOUR.md#smarts-search"><img src="docs/screenshots/gui/smarts_result.webp" width="396" alt="Eight oxygen matches in distearoylphosphatidylcholine"></a>
<a href="docs/GUI_TOUR.md#base-pair-guides"><img src="docs/screenshots/gui/presentation_vector.webp" width="396" alt="Two dashed hydrogen-bond guides between adenine and thymine"></a>

[Tour all 14 editor scenes](docs/GUI_TOUR.md#regenerated-tour), including
bond drawing, ring attachment, and reaction arrows.

<!-- screenshots:end -->

## Quick start

### Make a pair of glucose figures

For a ready-made panel, open the [glucopyranose plate](docs/galleries/HAWORTH_GALLERY.md#glucopyranose).
For separate figures you can place on successive slides, follow the
[installation guide](docs/INSTALL.md) and run these commands from the checkout.

```bash
build/bin/ferrum haworth --sugar-code ARLRDM --ring pyranose --anomer alpha -o alpha.svg
build/bin/ferrum haworth --sugar-code ARLRDM --ring pyranose --anomer beta -o beta.svg
```

The two SVGs show D-glucose at the same scale. The OH at carbon 1 points
down in `alpha.svg` and up in `beta.svg`. Use the short code under any
[Haworth plate](docs/galleries/HAWORTH_GALLERY.md) to make the corresponding sugar.

### Keep an editable original

Use `--cdml` for a drawing you can reopen in the desktop editor.

```bash
build/bin/ferrum haworth --sugar-code ARLRDM --ring pyranose --anomer beta --cdml -o beta.cdml
build/bin/ferrum-qt beta.cdml
```

[Save your edits as CDML](docs/GUI_TOUR.md#save-and-export). Export SVG for
a scalable figure, PDF for a handout, or transparent PNG for a slide with a
colored background.

## More ways to make figures

- **Carbohydrates.** Generate [Haworth, Fischer, and chair views](docs/USAGE.md#carbohydrate-projections)
  from configured structures.
- **Highlights.** [Color selected atoms and bonds](docs/USAGE.md#static-highlights)
  or [align reactants and products](docs/USAGE.md#matched-and-slide-scale-structures)
  across a sequence of slides.
- **Motion.** Use the [reaction cookbook](docs/REACTION_COOKBOOK.md) to export
  stills or looping WebP animations. [Glycolysis steps 4 and 5](docs/REACTION_COOKBOOK.md#follow-glycolysis-steps-4-and-5)
  show how the two three-carbon fragments become matching products.

## Formats and project status

The [GUI guide](docs/GUI_TOUR.md) covers editing and export. Check
[supported file formats](docs/FILE_FORMATS.md) before importing another
program's drawing. Ferrum uses CDML for editing and preserves object identities
during structural rewrites. The [CLI and API guide](docs/AGENT_GUIDE.md)
covers automation, validation, and technical references.

Native-window visual and accessibility review is still pending. The
[renderer measurements](docs/GLYPH_BOND_MEASUREMENT.md) describe the checks
for atom labels, bond spacing, and the Atkinson Hyperlegible Next typeface.

## Provenance and licenses

Ferrum's PySide6 application is AGPL-3.0-only under
[LICENSE.AGPL-3.0](LICENSE.AGPL-3.0). The Ferrum-Chem Rust workspace is LGPL-3.0-only
under [LICENSE.LGPL-3.0](LICENSE.LGPL-3.0). [docs/PROVENANCE.md](docs/PROVENANCE.md)
records the code boundary, lineage, notices, and limits of the current pre-production
claim.
