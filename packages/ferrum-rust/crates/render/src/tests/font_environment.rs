use crate::glyph_metrics::GlyphMetrics;
use crate::{
    AtomLabelFacts, AtomLabelFontProfile, FerrumFontEnvironment, FontFace, PositiveFinite,
    RenderPaintV3, Rgb24, TextScript, VerifiedMoleculeLabelGlyphMetrics,
};
use ferrum_render_contract::{MOLECULE_LABEL_RESOURCE_ID, MOLECULE_LABEL_SHA256};
use std::sync::atomic::{AtomicU64, Ordering};

fn paint() -> RenderPaintV3 {
    RenderPaintV3::authored_rgb24(Rgb24::new("000000").expect("test rgb"))
}

static NEXT_FIXTURE: AtomicU64 = AtomicU64::new(0);

fn size(value: f64) -> PositiveFinite {
    PositiveFinite::new(value).expect("test size is finite and positive")
}

#[test]
fn bundled_molecule_label_asset_matches_its_closed_resource_contract() {
    let environment =
        FerrumFontEnvironment::load().expect("bundled Atkinson Hyperlegible Next is verified");
    let asset = environment.molecule_label();
    assert_eq!(asset.resource_id(), MOLECULE_LABEL_RESOURCE_ID);
    assert_eq!(asset.bytes(), 65_068);
    assert_eq!(asset.sha256(), MOLECULE_LABEL_SHA256);
    assert_eq!(asset.family(), "Atkinson Hyperlegible Next");
    assert_eq!(asset.postscript_name(), "AtkinsonHyperlegibleNext-Regular");
}

#[test]
fn bundled_fixed_width_font_matches_its_catalog_identity_and_has_equal_ascii_advances() {
    let asset = FerrumFontEnvironment::fixed_width().expect("bundled Mono Regular is verified");
    assert_eq!(asset.family(), "Atkinson Hyperlegible Mono");
    assert_eq!(asset.postscript_name(), "AtkinsonHyperlegibleMono-Regular");
    let catalog: serde_json::Value =
        serde_json::from_str(include_str!("../../assets/fonts/catalog.json"))
            .expect("bundled font catalog");
    assert_eq!(catalog["default_roles"]["fixed_width"], asset.resource_id());
    let row = catalog["families"]
        .as_array()
        .expect("catalog families")
        .iter()
        .flat_map(|family| family["assets"].as_array().expect("catalog assets"))
        .find(|row| row["id"] == asset.resource_id())
        .expect("catalog describes the selected Mono resource");
    assert_eq!(row["bytes"], asset.bytes());
    assert_eq!(row["sha256"], asset.sha256());
    let face = ttf_parser::Face::parse(asset.data(), 0).expect("Mono parses");
    let mut advances = (' '..='~').map(|character| {
        let glyph = face
            .glyph_index(character)
            .expect("Mono covers printable ASCII");
        face.glyph_hor_advance(glyph)
            .expect("Mono glyph has an advance")
    });
    let first_advance = advances.next().expect("printable ASCII has an advance");
    assert!(first_advance > 0);
    assert!(advances.all(|advance| advance == first_advance));
}

#[test]
fn bundled_molecule_label_font_matches_the_shared_scalar_capability_table() {
    let environment =
        FerrumFontEnvironment::load().expect("bundled Atkinson Hyperlegible Next is verified");
    VerifiedMoleculeLabelGlyphMetrics::new(&environment)
        .expect("bundled Atkinson Hyperlegible Next must satisfy every shared scalar capability");
}

#[test]
fn verified_metrics_lay_out_the_verified_font_without_a_family_lookup() {
    let environment =
        FerrumFontEnvironment::load().expect("bundled Atkinson Hyperlegible Next is verified");
    let metrics = VerifiedMoleculeLabelGlyphMetrics::new(&environment)
        .expect("pure-Rust parser opens verified Atkinson Hyperlegible Next");
    let font = AtomLabelFontProfile::new(FontFace::molecule_label(), size(12.0), paint());
    let label = AtomLabelFacts::new("Cl", None, 1, 2).expect("chemical label is valid");
    let layout = metrics
        .layout_atom_label(&label, &font)
        .expect("verified Atkinson Hyperlegible Next lays out the label");
    assert_eq!(layout.runs().len(), 4);
    assert!(layout.bounds().min_x() < 0.0);
    assert!(layout.bounds().max_x() > 0.0);
}

#[test]
fn verified_metrics_center_the_closed_plus_glyph_without_frontend_advances() {
    let environment =
        FerrumFontEnvironment::load().expect("bundled Atkinson Hyperlegible Next is verified");
    let metrics = VerifiedMoleculeLabelGlyphMetrics::new(&environment)
        .expect("pure-Rust parser opens verified Atkinson Hyperlegible Next");
    let layout = metrics
        .layout_centered_plus(size(18.0), paint())
        .expect("verified Atkinson Hyperlegible Next lays out the fixed plus content");
    let operation = layout.operation();
    assert_eq!(operation.face(), &FontFace::molecule_label());
    let [run] = operation.runs() else {
        panic!("fixed plus layout has one exact run");
    };
    assert_eq!(run.text(), "+");
    assert_eq!(run.glyphs().len(), 1);
    assert_ne!(run.glyphs()[0].glyph_index(), 0);
    let bounds = layout.bounds();
    // Atkinson Hyperlegible Next + has positive x bearing and ink below its baseline. Centering the
    // true outline (55..551 x -248..248 design units) must not include the
    // operation origin in the rectangle.
    assert_eq!(
        (
            operation.origin().x(),
            operation.origin().y(),
            bounds.min_x(),
            bounds.min_y(),
            bounds.max_x(),
            bounds.max_y(),
        ),
        (
            -5.454,
            4.4639999999999995,
            -4.4639999999999995,
            -4.4639999999999995,
            4.4639999999999995,
            4.4639999999999995,
        )
    );
}

#[test]
fn true_ink_metrics_and_atom_label_clipping_envelope_have_distinct_contracts() {
    let environment =
        FerrumFontEnvironment::load().expect("bundled Atkinson Hyperlegible Next is verified");
    let metrics = VerifiedMoleculeLabelGlyphMetrics::new(&environment)
        .expect("pure-Rust parser opens verified Atkinson Hyperlegible Next");
    let font = AtomLabelFontProfile::new(FontFace::molecule_label(), size(12.0), paint());

    let ink = metrics
        .measure_text_run("I", font.size(), size(1.0))
        .expect("Atkinson Hyperlegible Next I is measurable");
    // The exact design outline is x=55..337 at 12 scene units per em.
    assert_eq!(
        (
            ink.x_bearing(),
            ink.y_bearing(),
            ink.width(),
            ink.height(),
            ink.x_advance()
        ),
        (0.66, -8.016, 3.3840000000000003, 8.016, 4.704000000000001)
    );

    let label = metrics
        .layout_atom_label(
            &AtomLabelFacts::new("I", None, 0, 0).expect("valid iodine label"),
            &font,
        )
        .expect("iodine label is laid out");
    // Atom/bond clipping uses the exact visible ink envelope, whose structural
    // element has been centered on the atom origin.
    assert_eq!(
        (
            label.bounds().min_x(),
            label.bounds().min_y(),
            label.bounds().max_x(),
            label.bounds().max_y(),
        ),
        (-1.6920000000000002, -4.008, 1.6920000000000002, 4.008)
    );
}

#[test]
fn wrong_file_cannot_pass_the_asset_verifier() {
    let wrong = std::env::temp_dir().join("ferrum-not-molecule_label_font.ttf");
    std::fs::write(&wrong, b"not a font").expect("write isolated invalid font fixture");
    let result = FerrumFontEnvironment::load_for_test(&wrong);
    std::fs::remove_file(&wrong).expect("remove isolated invalid font fixture");
    assert!(result.is_err());
}

#[cfg(unix)]
#[test]
fn symlinked_asset_component_cannot_pass_the_resource_verifier() {
    use std::os::unix::fs::symlink;

    let root = fixture_root().join(format!(
        "ferrum-molecule_label_font-symlink-{}",
        std::process::id()
    ));
    let target = root.join("target");
    let linked = root.join("linked");
    std::fs::create_dir_all(&target).expect("create isolated target directory");
    std::fs::copy(
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/fonts/atkinson_hyperlegible_next/ttf/atkinson_hyperlegible_next_regular.ttf"
        ),
        target.join("atkinson_hyperlegible_next_regular.ttf"),
    )
    .expect("copy verified Atkinson Hyperlegible Next fixture");
    symlink(&target, &linked).expect("create isolated symlink component");

    let result = FerrumFontEnvironment::load_for_test(
        &linked.join("atkinson_hyperlegible_next_regular.ttf"),
    );
    std::fs::remove_dir_all(&root).expect("remove isolated symlink fixture");
    assert!(result.is_err());
}

#[cfg(unix)]
#[test]
fn final_symlink_replacement_between_parent_and_final_open_is_rejected() {
    use std::os::unix::fs::symlink;

    let fixture = TreeFixture::molecule_label_font();
    let font = fixture.font_path();
    let replacement = fixture.root().join("replacement.ttf");
    std::fs::write(&replacement, b"replacement bytes").expect("write replacement fixture");
    let font_for_hook = font.to_owned();
    let result = FerrumFontEnvironment::load_for_test_with_after_parent_open(font, move || {
        std::fs::remove_file(&font_for_hook).expect("remove final fixture before open");
        symlink(&replacement, &font_for_hook).expect("replace final fixture with symlink");
    });
    assert!(result.is_err());
}

#[cfg(unix)]
#[test]
fn parent_replacement_after_descriptor_open_cannot_redirect_final_open() {
    use std::os::unix::fs::symlink;

    let fixture = TreeFixture::molecule_label_font();
    let font = fixture.font_path();
    let parent = font.parent().expect("font has fixture parent").to_owned();
    let moved_parent = fixture.root().join("fonts-retained");
    let redirect = fixture.root().join("redirect");
    std::fs::create_dir(&redirect).expect("create isolated redirect directory");
    std::fs::write(
        redirect.join("atkinson_hyperlegible_next_regular.ttf"),
        b"replacement bytes",
    )
    .expect("write isolated redirect font");
    let result = FerrumFontEnvironment::load_for_test_with_after_parent_open(font, move || {
        std::fs::rename(&parent, &moved_parent).expect("move visible parent after descriptor open");
        symlink(&redirect, &parent).expect("replace visible parent with a symlink");
    });
    assert!(result.is_ok());
}

#[test]
fn final_replacement_after_descriptor_open_cannot_change_same_handle_verification() {
    let fixture = TreeFixture::molecule_label_font();
    let font = fixture.font_path();
    let replacement = fixture.root().join("replacement.ttf");
    std::fs::write(&replacement, b"replacement bytes").expect("write replacement fixture");
    let font_for_hook = font.to_owned();
    let environment = FerrumFontEnvironment::load_for_test_with_after_final_open(font, move || {
        std::fs::rename(&replacement, &font_for_hook)
            .expect("replace visible final entry after descriptor open");
    })
    .expect("the retained final descriptor still reads and verifies the original Atkinson Hyperlegible Next bytes");
    let metrics = VerifiedMoleculeLabelGlyphMetrics::new(&environment)
        .expect("pure-Rust parser consumes immutable verified bytes");
    let font = AtomLabelFontProfile::new(FontFace::molecule_label(), size(12.0), paint());
    let label = AtomLabelFacts::new("Cl", None, 1, 2).expect("chemical label is valid");
    assert!(metrics.layout_atom_label(&label, &font).is_ok());
}

#[test]
fn verified_metrics_use_memory_after_the_asset_path_is_replaced() {
    let asset = PathFixture::molecule_label_copy();
    let environment = FerrumFontEnvironment::load_for_test(asset.path())
        .expect("copied Atkinson Hyperlegible Next is verified into immutable resource bytes");
    std::fs::write(asset.path(), b"replacement bytes").expect("replace only the fixture pathname");
    let metrics = VerifiedMoleculeLabelGlyphMetrics::new(&environment)
        .expect("pure-Rust parser receives retained verified bytes rather than reopening the path");
    let font = AtomLabelFontProfile::new(FontFace::molecule_label(), size(12.0), paint());
    let label = AtomLabelFacts::new("Cl", None, 1, 2).expect("chemical label is valid");
    assert!(metrics.layout_atom_label(&label, &font).is_ok());
}

#[test]
fn verified_metrics_reject_controls_and_missing_scalars_without_fallback() {
    let environment =
        FerrumFontEnvironment::load().expect("bundled Atkinson Hyperlegible Next is verified");
    let metrics = VerifiedMoleculeLabelGlyphMetrics::new(&environment)
        .expect("pure-Rust parser opens verified Atkinson Hyperlegible Next");
    let result = metrics.glyphs_for_run("C\n", size(12.0), size(1.0));
    assert!(result.is_err());
    let result = metrics.glyphs_for_run("\u{10ffff}", size(12.0), size(1.0));
    assert!(result.is_err());
}

// The Qt comparison tool consumes these live rows through Cargo's ignored-test runner.
#[test]
#[ignore = "developer metric receipt; run through devel/measure_m12_font_metrics.py"]
fn metric_receipt_rows_cover_the_complete_pre_tolerance_corpus() {
    use serde_json::json;

    let environment = FerrumFontEnvironment::load().expect("verified molecule label font");
    let asset = environment.molecule_label();
    let face = ttf_parser::Face::parse(asset.data(), 0).expect("verified font parses");
    let metrics = VerifiedMoleculeLabelGlyphMetrics::new(&environment).expect("label metrics");
    let font = AtomLabelFontProfile::new(FontFace::molecule_label(), size(12.0), paint());
    let baseline = metrics
        .baseline_metrics(font.size())
        .expect("font baseline");
    for (name, element, charge, hydrogens) in [
        ("C", "C", 0, 0),
        ("Cl", "Cl", 0, 0),
        ("Br", "Br", 0, 0),
        ("H2", "H", 0, 2),
        ("NH3+", "N", 1, 3),
        ("I", "I", 0, 0),
    ] {
        let label = AtomLabelFacts::new(element, None, charge, hydrogens).expect("corpus label");
        let layout = metrics
            .layout_atom_label(&label, &font)
            .expect("label layout");
        let bounds = layout.bounds();
        let mut runs = Vec::new();
        for run in layout.runs() {
            let ink = metrics
                .measure_text_run(run.text(), font.size(), run.scale())
                .expect("run metrics");
            let script = match run.script() {
                TextScript::Baseline => "baseline",
                TextScript::Subscript => "subscript",
                TextScript::Superscript => "superscript",
            };
            let glyphs: Vec<_> = run
                .glyphs()
                .iter()
                .map(|glyph| {
                    json!({
                        "id": glyph.glyph_index(),
                        "origin": {"x": glyph.origin().x(), "y": glyph.origin().y()},
                    })
                })
                .collect();
            runs.push(json!({
                "text": run.text(), "size": font.size().get(), "scale": run.scale().get(),
                "script": script, "glyphs": glyphs,
                "origin": {"x": run.origin().x(), "y": run.origin().y()},
                "bearing": {"x": ink.x_bearing(), "y": ink.y_bearing()},
                "advance": {"x": ink.x_advance(), "y": ink.y_advance()},
                "width": ink.width(), "height": ink.height(),
            }));
        }
        let row = json!({
            "schema": "ferrum-m12-truetype-design-metric-row", "label": name,
            "native_libraries": {"metric_backend": "ttf-parser-design"},
            "font": {
                "bytes": asset.bytes(), "family": asset.family(), "id": asset.resource_id(),
                "postscript_name": asset.postscript_name(), "sha256": asset.sha256(),
                "units_per_em": face.units_per_em(), "kerning": false,
                "load_flags": ["no_scale", "no_hinting", "no_bitmap"],
            },
            "baseline": {
                "ascent": baseline.ascent(), "descent": baseline.descent(), "height": baseline.height(),
            },
            "final_bounds": {
                "min_x": bounds.min_x(), "max_x": bounds.max_x(),
                "min_y": bounds.min_y(), "max_y": bounds.max_y(),
            },
            "runs": runs,
        });
        println!("M12_METRIC_JSONL:{row}");
    }
}

struct PathFixture {
    path: std::path::PathBuf,
}

struct TreeFixture {
    root: std::path::PathBuf,
    font: std::path::PathBuf,
}

impl TreeFixture {
    fn molecule_label_font() -> Self {
        let root = fixture_root().join(format!(
            "ferrum-molecule_label_font-tree-{}-{}",
            std::process::id(),
            NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed)
        ));
        let fonts = root.join("package/fonts");
        std::fs::create_dir_all(&fonts).expect("create isolated Atkinson Hyperlegible Next tree");
        let font = fonts.join("atkinson_hyperlegible_next_regular.ttf");
        std::fs::copy(
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/assets/fonts/atkinson_hyperlegible_next/ttf/atkinson_hyperlegible_next_regular.ttf"
            ),
            &font,
        )
        .expect("copy verified Atkinson Hyperlegible Next fixture");
        Self { root, font }
    }

    fn root(&self) -> &std::path::Path {
        &self.root
    }

    fn font_path(&self) -> &std::path::Path {
        &self.font
    }
}

impl Drop for TreeFixture {
    fn drop(&mut self) {
        let _result = std::fs::remove_dir_all(&self.root);
    }
}

impl PathFixture {
    fn molecule_label_copy() -> Self {
        let path = fixture_root().join(format!(
            "ferrum-molecule_label_font-copy-{}-{}.ttf",
            std::process::id(),
            NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::copy(
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/assets/fonts/atkinson_hyperlegible_next/ttf/atkinson_hyperlegible_next_regular.ttf"
            ),
            &path,
        )
        .expect("copy verified Atkinson Hyperlegible Next fixture");
        Self { path }
    }

    fn path(&self) -> &std::path::Path {
        &self.path
    }
}

fn fixture_root() -> std::path::PathBuf {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target");
    std::fs::create_dir_all(&root).expect("create workspace target fixture directory");
    root.canonicalize()
        .expect("canonical workspace target fixture directory")
}

impl Drop for PathFixture {
    fn drop(&mut self) {
        let _result = std::fs::remove_file(&self.path);
    }
}
