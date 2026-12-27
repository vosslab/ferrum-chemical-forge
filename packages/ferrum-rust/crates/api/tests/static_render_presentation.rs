//! Public protocol coverage for ordinary static-render presentations.

use base64::Engine;
use ferrum_api::{OperationProtocolEnvelopeV1, OperationProtocolOutcomeV1, execute_operation_v1};

const CDML: &str = concat!(
    "<cdml xmlns=\"urn:ferrum:cdml\"><molecule id=\"molecule\">",
    "<atom id=\"c1\" name=\"C\" show=\"no\"><point x=\"80\" y=\"100\"/></atom>",
    "<atom id=\"c2\" name=\"C\" show=\"no\"><point x=\"140\" y=\"100\"/></atom>",
    "<atom id=\"o\" name=\"O\" explicit_hydrogens=\"1\" hydrogens=\"on\">",
    "<point x=\"200\" y=\"100\"/></atom>",
    "<bond id=\"wedge\" type=\"w1\" start=\"c1\" end=\"c2\"/>",
    "<bond id=\"hash\" type=\"h1\" start=\"c2\" end=\"o\"/>",
    "</molecule></cdml>"
);

fn render_request(
    format: &str,
    highlights: serde_json::Value,
    skeletal: bool,
) -> serde_json::Value {
    serde_json::json!({
        "schema": "ferrum-operation-request-v1",
        "request_id": "static-render-presentation-test",
        "operation": {
            "kind": "document.render_artifact",
            "document": CDML,
            "format": format,
            "presentation": {
                "highlights": highlights,
                "skeletal": skeletal,
            },
        },
    })
}

fn render_bytes(format: &str, highlights: serde_json::Value, skeletal: bool) -> Vec<u8> {
    let request = render_request(format, highlights, skeletal);
    let response = execute_operation_v1(&request.to_string()).expect("request decodes");
    let OperationProtocolEnvelopeV1::Success(response) = response else {
        panic!("static render must succeed: {response:?}");
    };
    let OperationProtocolOutcomeV1::RenderArtifact {
        artifact_base64, ..
    } = response.outcome
    else {
        panic!("render response must contain the requested artifact");
    };
    base64::engine::general_purpose::STANDARD
        .decode(artifact_base64)
        .expect("artifact is valid base64")
}

fn render_refusal(highlights: serde_json::Value) -> serde_json::Value {
    let request = render_request("svg", highlights, true);
    let response = execute_operation_v1(&request.to_string()).expect("request decodes");
    let OperationProtocolEnvelopeV1::Error(response) = response else {
        panic!("invalid static highlight must refuse: {response:?}");
    };
    serde_json::to_value(response.error).expect("public refusal serializes")
}

#[test]
fn svg_underlay_precedes_stereo_ink_and_can_highlight_a_bare_carbon() {
    let baseline = String::from_utf8(render_bytes("svg", serde_json::json!([]), true))
        .expect("SVG uses UTF-8");
    let svg = String::from_utf8(render_bytes(
        "svg",
        serde_json::json!([
            {"target_id": "c1", "target_kind": "atom", "color": "#F9B233"},
            {"target_id": "wedge", "target_kind": "bond", "color": "24A4D8"},
            {"target_id": "hash", "target_kind": "bond", "color": "EB7DA6"},
        ]),
        true,
    ))
    .expect("SVG uses UTF-8");

    for color in ["#f9b233", "#24a4d8", "#eb7da6"] {
        assert!(
            svg.contains(color),
            "SVG omitted requested {color} underlay"
        );
    }
    let underlay = svg.find("#f9b233").expect("atom underlay is painted");
    let molecular_ink = svg
        .find("data-ferrum-source-order")
        .expect("molecular ink is painted");
    assert!(
        underlay < molecular_ink,
        "underlay must be emitted before molecular ink"
    );
    assert_eq!(
        baseline.matches("data-ferrum-source-order").count(),
        svg.matches("data-ferrum-source-order").count(),
        "highlights must add an underlay without changing molecular geometry"
    );
}

#[test]
fn static_highlights_use_the_same_complete_pdf_and_png_draw_paths() {
    let highlights = serde_json::json!([
        {"target_id": "o", "target_kind": "atom", "color": "f9b233"},
        {"target_id": "wedge", "target_kind": "bond", "color": "24a4d8"},
    ]);
    let pdf = render_bytes("pdf", highlights.clone(), false);
    assert!(pdf.starts_with(b"%PDF-"), "static PDF was not published");
    assert!(pdf.len() > 200, "static PDF has no meaningful draw stream");

    let png = render_bytes("png_one_pixel_per_point_transparent", highlights, false);
    assert_eq!(
        &png[..8],
        b"\x89PNG\r\n\x1a\n",
        "static PNG was not published"
    );
    assert!(png.len() > 100, "static PNG has no meaningful raster data");
}

#[test]
fn static_highlight_refusals_are_typed_and_leave_no_success_artifact() {
    for (highlights, category) in [
        (
            serde_json::json!([
                {"target_id": "o", "target_kind": "atom", "color": "not-a-color"},
            ]),
            "render_unsupported",
        ),
        (
            serde_json::json!([
                {"target_id": "missing", "target_kind": "atom", "color": "f9b233"},
            ]),
            "render_failed",
        ),
        (
            serde_json::json!([
                {"target_id": "wedge", "target_kind": "atom", "color": "f9b233"},
            ]),
            "render_failed",
        ),
    ] {
        let refusal = render_refusal(highlights);
        assert_eq!(refusal["category"], category);
        assert!(refusal.get("artifact_base64").is_none());
    }
}
