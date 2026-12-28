use super::*;
use crate::{
    AtomLabelRenderV1, FerrumFontEnvironment, FontFace, InkBoundsV1, PositiveFinite, RenderPaintV3,
    RenderPoint, Rgb24, TextOp, TextScript, VerifiedMoleculeLabelGlyphMetrics,
};
use ferrum_geometry::Vector2;

fn size(value: f64) -> PositiveFinite {
    PositiveFinite::new(value).expect("test font size is valid")
}

fn font() -> AtomLabelFontProfile {
    AtomLabelFontProfile::new(
        FontFace::molecule_label(),
        size(12.0),
        RenderPaintV3::authored_rgb24(Rgb24::new("000000").expect("test paint is valid")),
    )
}

#[test]
fn verified_molecule_label_font_issues_exact_centered_structural_core_runs() {
    let environment =
        FerrumFontEnvironment::load().expect("bundled Atkinson Hyperlegible Next is verified");
    let metrics = VerifiedMoleculeLabelGlyphMetrics::new(&environment)
        .expect("Atkinson Hyperlegible Next metrics are available");
    for (element, charge, hydrogens) in [("C", 0, 0), ("O", 0, 0), ("Cl", 0, 0), ("N", 1, 3)] {
        let facts = AtomLabelFacts::new(element, None, charge, hydrogens)
            .expect("test atom facts are admitted");
        let layout = metrics
            .layout_atom_label(&facts, &font())
            .expect("verified Atkinson Hyperlegible Next lays out test label");
        assert_eq!(layout.core_element_run_index(), 0);
        assert_eq!(layout.runs()[0].text(), element);
        assert_eq!(layout.runs()[0].script(), TextScript::Baseline);
        let core = layout.attachment().core_element_ink_bounds();
        assert_eq!((core.min_x() + core.max_x()) / 2.0, 0.0);
        assert_eq!((core.min_y() + core.max_y()) / 2.0, 0.0);
        let text = TextOp::new(
            RenderPoint::new(0.0, 0.0).expect("test origin is finite"),
            layout.runs().to_vec(),
            FontFace::molecule_label(),
            size(12.0),
            RenderPaintV3::authored_rgb24(Rgb24::new("000000").expect("test paint")),
            30,
        )
        .expect("verified Atkinson Hyperlegible Next text is valid");
        let core_index = layout.core_element_run_index();
        let full = InkBoundsV1::from_glyph_bounds(
            metrics
                .atom_label_ink_bounds(&text, core_index as usize)
                .expect("canonical full label ink is available"),
        );
        let selected_core = InkBoundsV1::from_glyph_bounds(
            metrics
                .centered_core_run_ink_bounds(&text, core_index as usize)
                .expect("canonical core ink is available"),
        );
        AtomLabelRenderV1::new(None, text, core_index, size(1.5), full, selected_core)
            .expect("durable atom label accepts the issued core run and bounds");
    }
}

#[test]
fn verified_molecule_label_font_outline_support_matches_cardinal_core_bounds() {
    let environment =
        FerrumFontEnvironment::load().expect("bundled Atkinson Hyperlegible Next is verified");
    let metrics = VerifiedMoleculeLabelGlyphMetrics::new(&environment)
        .expect("Atkinson Hyperlegible Next metrics are available");
    for element in ["C", "O", "Cl", "I"] {
        let facts = AtomLabelFacts::new(element, None, 0, 0).expect("test atom facts are admitted");
        let layout = metrics
            .layout_atom_label(&facts, &font())
            .expect("verified Atkinson Hyperlegible Next lays out test label");
        let core = layout.attachment().core_element_ink_bounds();
        let support = layout.core_outline_support();
        let cases = [
            (Vector2::new(1.0, 0.0).expect("direction"), core.max_x()),
            (Vector2::new(-1.0, 0.0).expect("direction"), -core.min_x()),
            (Vector2::new(0.0, 1.0).expect("direction"), core.max_y()),
            (Vector2::new(0.0, -1.0).expect("direction"), -core.min_y()),
        ];
        for (direction, expected) in cases {
            let actual = support.directional_extent(direction);
            assert!(
                (actual - expected).abs() < 1.0e-12,
                "{element}: {actual} != {expected}"
            );
        }
    }
}

#[test]
fn decorated_label_selects_a_clear_parallel_terminal_layout() {
    let environment =
        FerrumFontEnvironment::load().expect("bundled Atkinson Hyperlegible Next is verified");
    let metrics = VerifiedMoleculeLabelGlyphMetrics::new(&environment)
        .expect("Atkinson Hyperlegible Next metrics are available");
    let facts = AtomLabelFacts::new("C", Some(13), 1, 3).expect("decorated carbon facts");
    let canonical = metrics
        .layout_atom_label(&facts, &font())
        .expect("canonical decorated layout");
    let corridor = AtomLabelAttachmentCorridor::new(
        Vector2::new(1.0, 0.0).expect("rightward direction"),
        -3.5,
        3.5,
        size(0.75),
        size(0.375),
    )
    .expect("parallel terminal corridor");
    let placed = canonical
        .clone()
        .place_decorations_around_attachment_corridors(
            &[corridor],
            size(0.6),
            size(12.0),
            &metrics,
            None,
        )
        .expect("decorated label has one admitted layout");
    // The isotope keeps its horizontal register and rises to clear H3.
    let mass = placed.runs()[0].origin();
    assert_eq!(mass.x(), canonical.runs()[0].origin().x());
    assert!(mass.y() < canonical.runs()[0].origin().y());
    let decorations = placed.non_core_run_ink_bounds();
    assert!(decorations[0].max_y() < decorations[1].min_y());
    assert!(decorations[0].max_y() < decorations[2].min_y());
    assert_eq!(placed.runs()[1].origin(), canonical.runs()[1].origin());
    assert!(placed.runs()[2].origin().x() < placed.runs()[1].origin().x());
    assert!(placed.runs()[3].origin().x() < placed.runs()[1].origin().x());
    assert!(decorations[3].max_x() < decorations[1].min_x().min(decorations[2].min_x()));
    assert_eq!(
        placed.core_outline_support(),
        canonical.core_outline_support()
    );
    assert!(
        placed
            .non_core_run_ink_bounds()
            .iter()
            .all(|bounds| !corridor.intersects(*bounds, placed.core_outline_support()))
    );
    let text = TextOp::new(
        RenderPoint::new(0.0, 0.0).expect("test origin"),
        placed.runs().to_vec(),
        FontFace::molecule_label(),
        size(12.0),
        RenderPaintV3::authored_rgb24(Rgb24::new("000000").expect("test paint")),
        30,
    )
    .expect("relocated label text");
    assert_eq!(
        placed.bounds(),
        metrics
            .atom_label_ink_bounds(&text, placed.core_element_run_index() as usize)
            .expect("relocated runs retain exact Atkinson Hyperlegible Next bounds")
    );
}

#[test]
fn decorated_label_clears_parallel_terminals_in_eight_directions() {
    let environment =
        FerrumFontEnvironment::load().expect("bundled Atkinson Hyperlegible Next is verified");
    let metrics = VerifiedMoleculeLabelGlyphMetrics::new(&environment)
        .expect("Atkinson Hyperlegible Next metrics are available");
    let facts = AtomLabelFacts::new("P", Some(31), 1, 4).expect("decorated phosphorus facts");
    let canonical = metrics
        .layout_atom_label(&facts, &font())
        .expect("canonical decorated layout");
    let diagonal = std::f64::consts::FRAC_1_SQRT_2;
    for (x, y) in [
        (1.0, 0.0),
        (diagonal, diagonal),
        (0.0, 1.0),
        (-diagonal, diagonal),
        (-1.0, 0.0),
        (-diagonal, -diagonal),
        (0.0, -1.0),
        (diagonal, -diagonal),
    ] {
        let corridor = AtomLabelAttachmentCorridor::new(
            Vector2::new(x, y).expect("test direction is normalized"),
            -3.5,
            3.5,
            size(0.75),
            size(0.375),
        )
        .expect("parallel terminal corridor");
        let placed = canonical
            .clone()
            .place_decorations_around_attachment_corridors(
                &[corridor],
                size(0.6),
                size(12.0),
                &metrics,
                None,
            )
            .unwrap_or_else(|error| {
                panic!("decorated label has no admitted layout for direction ({x}, {y}): {error}")
            });
        assert_eq!(
            placed.attachment(),
            canonical.attachment(),
            "structural core changed for direction ({x}, {y})"
        );
        assert!(
            placed
                .non_core_run_ink_bounds()
                .iter()
                .all(|bounds| !corridor.intersects(*bounds, placed.core_outline_support())),
            "decoration entered the terminal corridor for direction ({x}, {y})"
        );
    }
}

#[test]
fn attachment_rejects_tiny_forged_nonzero_core_center() {
    let forged = GlyphBounds::new(-1.0, -1.0, 1.0 + 1.0e-15, 1.0)
        .expect("forged bounds are geometrically nonempty");
    assert!(AtomLabelAttachmentGeometry::new(forged).is_err());
}
#[test]
fn durable_label_rejects_reordered_baseline_run_as_the_structural_core() {
    let environment =
        FerrumFontEnvironment::load().expect("bundled Atkinson Hyperlegible Next is verified");
    let metrics = VerifiedMoleculeLabelGlyphMetrics::new(&environment)
        .expect("Atkinson Hyperlegible Next metrics are available");
    let facts = AtomLabelFacts::new("N", None, 1, 3).expect("test atom facts are admitted");
    let layout = metrics
        .layout_atom_label(&facts, &font())
        .expect("verified Atkinson Hyperlegible Next lays out ammonium");
    let mut reordered_runs = layout.runs().to_vec();
    reordered_runs.swap(0, 1);
    assert_eq!(reordered_runs[0].script(), TextScript::Baseline);
    assert_eq!(reordered_runs[1].script(), TextScript::Baseline);
    let text = TextOp::new(
        RenderPoint::new(0.0, 0.0).expect("test origin is finite"),
        reordered_runs,
        FontFace::molecule_label(),
        size(12.0),
        RenderPaintV3::authored_rgb24(Rgb24::new("000000").expect("test paint")),
        30,
    )
    .expect("reordered runs retain exact glyph placements");
    let core_index = layout.core_element_run_index();
    let full = InkBoundsV1::from_glyph_bounds(
        metrics
            .text_ink_bounds(&text)
            .expect("reordered text still has exact Atkinson Hyperlegible Next ink"),
    );
    let original_core =
        InkBoundsV1::from_glyph_bounds(layout.attachment().core_element_ink_bounds());
    assert!(
        AtomLabelRenderV1::new(None, text, core_index, size(1.5), full, original_core).is_err()
    );
}
