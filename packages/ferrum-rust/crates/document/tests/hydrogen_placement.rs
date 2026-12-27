//! Joint label placement through the same document projection used for export.

use ferrum_document::DocumentSession;
use ferrum_render::{BondRenderOpV1, RenderBatchContentV4, TextScript};

const ATP: &str = include_str!("../../../../../examples/structures/atp_neutral_acid.cdml");

#[test]
fn adjacent_ribose_hydroxyls_face_outward_and_keep_the_oxygen_bond_axis() {
    let observation = DocumentSession::load(ATP)
        .expect("neutral ATP")
        .observe_render_v2(0)
        .expect("ATP depiction");
    let molecule = &observation.document().projection().molecules()[0];
    let plan = observation.resolved().molecule_plans()[0].plan();
    assert!(plan.issues().is_empty(), "{:?}", plan.issues());
    let mut gaps = Vec::new();
    for (id, bond_id, left) in [
        ("o2_hydroxyl", "b_c2_o2", true),
        ("o3_hydroxyl", "b_c3_o3", false),
    ] {
        let source = molecule
            .atoms()
            .iter()
            .find(|a| a.source_id() == Some(id))
            .expect("oxygen");
        let atom = plan
            .batches()
            .iter()
            .find(|b| b.target().document_object_id() == source.document_object_id())
            .expect("hydroxyl label");
        let RenderBatchContentV4::Atom(atom) = atom.content() else {
            panic!("expected atom")
        };
        let label = atom.label();
        let [oxygen, hydrogen] = label.text().runs() else {
            panic!("expected displayed hydroxyl")
        };
        assert_eq!(oxygen.text(), "O");
        assert_eq!(hydrogen.text(), "H");
        assert_eq!(hydrogen.script(), TextScript::Baseline);
        assert_eq!(hydrogen.scale(), oxygen.scale());
        assert_eq!(hydrogen.origin().y(), oxygen.origin().y());
        assert_eq!(hydrogen.origin().x() < oxygen.origin().x(), left);
        let core = label.core_element_ink_bounds();
        let anchor = atom.atom_local_anchor();
        assert_eq!(anchor.x(), source.position().x());
        assert_eq!(anchor.y(), source.position().y());
        assert_eq!(core.center().unwrap().x(), 0.0);
        let bond = molecule
            .bonds()
            .iter()
            .find(|b| b.source_id() == Some(bond_id))
            .expect("C-O");
        let stroke = plan
            .batches()
            .iter()
            .find(|b| b.target().document_object_id() == bond.document_object_id())
            .expect("bond batch");
        let RenderBatchContentV4::Bond(stroke) = stroke.content() else {
            panic!("expected bond")
        };
        let [BondRenderOpV1::Line(line)] = stroke.operations() else {
            panic!("expected single bond")
        };
        assert_eq!(stroke.attachment_axis().end(), anchor);
        assert_eq!(line.end().x(), anchor.x());
        let gap = anchor.y() + core.min_y() - line.end().y();
        assert!(gap > line.width().get(), "visible oxygen clearance: {gap}");
        gaps.push(gap);
    }
    assert!(
        (gaps[0] - gaps[1]).abs() < 1e-9,
        "mirrored OH clearance: {gaps:?}"
    );
}

#[test]
fn an_unavoidable_hydrogen_collision_is_reported_instead_of_painted() {
    let document = r#"<cdml xmlns="urn:ferrum:cdml"><molecule id="blocked">
        <atom id="left" name="O"><point x="90" y="100"/></atom>
        <atom id="middle" name="O" explicit_hydrogens="1" hydrogens="on"><point x="100" y="100"/></atom>
        <atom id="right" name="O"><point x="110" y="100"/></atom>
        <atom id="above" name="O"><point x="100" y="90"/></atom>
        <atom id="below" name="O"><point x="100" y="110"/></atom>
    </molecule></cdml>"#;
    let result = DocumentSession::load(document)
        .unwrap()
        .observe_render_v2(0);
    assert!(
        result.is_err(),
        "every H position intersects neighboring oxygen ink"
    );
}
