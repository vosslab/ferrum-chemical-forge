use super::*;

// Both arms at c2 are slanted and the marked bonds occur in reverse traversal order.
const KETOSE: &str = r#"<cdml xmlns="urn:ferrum:cdml" version="26.07">
<molecule id="sugar" projection="haworth">
  <atom id="o5" name="O"><point x="300" y="180"/></atom>
  <atom id="c2" name="C"><point x="410" y="230"/></atom>
  <atom id="c3" name="C"><point x="350" y="340"/></atom>
  <atom id="c4" name="C"><point x="240" y="330"/></atom>
  <atom id="c5" name="C"><point x="180" y="230"/></atom>
  <atom id="o2" name="O"><point x="450" y="140"/></atom>
  <atom id="c1" name="C"><point x="425" y="315"/></atom>
  <atom id="o1" name="O"><point x="530" y="350"/></atom>
  <atom id="h1" name="H"><point x="570" y="410"/></atom>
  <bond id="a" start="c5" end="o5" type="n1" haworth_position="back"/>
  <bond id="b" start="c5" end="c4" type="w1" haworth_position="front"/>
  <bond id="c" start="c3" end="c4" type="q1" haworth_position="front"/>
  <bond id="d" start="c2" end="c3" type="w1" haworth_position="front"/>
  <bond id="e" start="o5" end="c2" type="n1" haworth_position="back"/>
  <bond id="f" start="c2" end="o2" type="n1"/>
  <bond id="g" start="c2" end="c1" type="n1"/>
  <bond id="h" start="c1" end="o1" type="n1"/>
  <bond id="i" start="o1" end="h1" type="n1"/>
</molecule></cdml>"#;

#[test]
fn fits_the_shared_furanose_template_and_both_faces_of_a_ketose() {
    use ferrum_domain::haworth::{HAWORTH_ARM, HAWORTH_BOND, RingForm, ring_template};
    let bond_length = 100.0;
    let positions =
        standardize_reaction_pose(KETOSE, &ReactionCanvas::default(), bond_length).unwrap();
    let ring = ["o5", "c2", "c3", "c4", "c5"].map(|key| positions[&format!("sugar/{key}")]);
    let origin = ring[0];
    let template = ring_template(RingForm::Furanose);
    for (point, expected) in ring.iter().zip(template) {
        for axis in 0..2 {
            let offset =
                (expected[axis] - template[0][axis]) * bond_length * HAWORTH_BOND / HAWORTH_ARM;
            assert!((point[axis] - origin[axis] - offset).abs() < 1e-5);
        }
    }
    let [x, y] = positions["sugar/c2"];
    for (key, length) in [("sugar/o2", -bond_length), ("sugar/c1", bond_length)] {
        assert_eq!(positions[key][0], x);
        assert!((positions[key][1] - y - length).abs() < 1e-5);
    }
    let h = positions["sugar/h1"];
    let o = positions["sugar/o1"];
    assert!(
        ((h[0] - o[0]).hypot(h[1] - o[1]) - bond_length * COVALENT_H_BOND_FRACTION).abs() < 1e-5
    );
}

#[test]
fn turns_an_inverted_ring_and_its_branches_together() {
    let inverted = KETOSE
        .replace(r#"y="180""#, r#"y="380""#)
        .replace(r#"y="340""#, r#"y="110""#)
        .replace(r#"y="330""#, r#"y="120""#);
    let p = standardize_reaction_pose(&inverted, &ReactionCanvas::default(), 60.0).unwrap();
    assert!(p["sugar/c3"][1] > p["sugar/o5"][1]);
    assert!(p["sugar/c2"][0] < p["sugar/c5"][0]);
    assert!(p["sugar/o2"][1] > p["sugar/c2"][1]);
    assert!(p["sugar/h1"][0] < p["sugar/o1"][0]);
}

#[test]
fn rejects_two_arms_that_would_occupy_the_same_face() {
    let source = KETOSE.replace(r#"x="450" y="140""#, r#"x="450" y="290""#);
    let error = standardize_reaction_pose(&source, &ReactionCanvas::default(), 100.0).unwrap_err();
    assert!(
        error
            .to_string()
            .contains("sugar/c2 need distinct up/down faces")
    );
}

#[test]
fn independent_components_retain_their_centers_and_bond_directions() {
    let source = r#"<cdml xmlns="urn:ferrum:cdml" version="26.07">
    <molecule id="chain">
        <atom id="b" name="O"><point x="100" y="100"/></atom>
        <atom id="a" name="C"><point x="50" y="100"/></atom>
        <atom id="c" name="H"><point x="100" y="160"/></atom>
        <bond id="ab" start="a" end="b" type="n1"/>
        <bond id="bc" start="b" end="c" type="n1"/>
    </molecule>
    <molecule id="isolated"><atom id="b" name="O"><point x="320" y="180"/></atom></molecule>
    </cdml>"#;
    let points = standardize_reaction_pose(source, &ReactionCanvas::default(), 20.0).unwrap();
    assert_eq!(points["isolated/b"], [320.0, 180.0]);
    assert_eq!(points["chain/a"], [70.0, 115.0]);
    assert_eq!(points["chain/b"], [90.0, 115.0]);
    assert_eq!(points["chain/c"], [90.0, 130.0]);
}

// Scaling the four rays flips the Cl-Br-I face opposite F, but the F-Br-I face
// opposite Cl retains its winding. Only the actual authored carrier matters.
const FOUR_LIGANDS: &str = r#"<cdml xmlns="urn:ferrum:cdml" version="26.07"><molecule id="m">
<atom id="c" name="C"><point x="300" y="300"/></atom>
<atom id="f" name="F"><point x="250" y="250"/></atom>
<atom id="cl" name="Cl"><point x="400" y="300"/></atom>
<atom id="br" name="Br"><point x="330" y="330"/></atom>
<atom id="i" name="I"><point x="300" y="400"/></atom>
<bond id="b0" start="c" end="cl" type="h1"/>
<bond id="b1" start="c" end="f" type="n1"/>
<bond id="b2" start="c" end="br" type="n1"/>
<bond id="b3" start="c" end="i" type="n1"/>
<stereoSemantics><tetrahedral center="0" ligands="1,2,3,4" parity="clockwise"/></stereoSemantics>
<stereoDepictions><tetrahedralDirectedBond bondIndex="0" start="0" end="2" presentation="h1"/></stereoDepictions>
</molecule></cdml>"#;

#[test]
fn checks_each_authored_stereo_carrier_against_its_own_opposite_face() {
    let canvas = ReactionCanvas::default();
    let points = standardize_reaction_pose(FOUR_LIGANDS, &canvas, 90.0).unwrap();
    assert_eq!(points["m/br"], [361.63961, 361.63961]);
    let two_carriers = FOUR_LIGANDS
        .replace(r#"end="f" type="n1""#, r#"end="f" type="h1""#)
        .replace("</stereoDepictions>", r#"<tetrahedralDirectedBond bondIndex="1" start="0" end="1" presentation="h1"/></stereoDepictions>"#);
    let error = standardize_reaction_pose(&two_carriers, &canvas, 90.0).unwrap_err();
    assert!(
        error
            .to_string()
            .contains("authored stereo mark in molecule m")
    );
}

#[test]
fn rejects_coincident_products_of_distinct_bond_rays_at_the_saved_precision() {
    let source = r#"<cdml xmlns="urn:ferrum:cdml" version="26.07"><molecule id="m">
    <atom id="p" name="P"><point x="200" y="200"/></atom>
    <atom id="o1" name="O"><point x="260" y="200"/></atom>
    <atom id="o2" name="O"><point x="270" y="200.0000001"/></atom>
    <atom id="o3" name="O"><point x="280" y="200"/></atom>
    <atom id="o4" name="O"><point x="200" y="180"/></atom>
    <bond id="b0" start="p" end="o1" type="n1"/>
    <bond id="b1" start="p" end="o2" type="n1"/>
    <bond id="b2" start="p" end="o3" type="n1"/>
    <bond id="b3" start="p" end="o4" type="n1"/></molecule></cdml>"#;
    let error = standardize_reaction_pose(source, &ReactionCanvas::default(), 90.0).unwrap_err();
    assert!(
        error
            .to_string()
            .contains("m/o1 and m/o2 at the same point")
    );
}
