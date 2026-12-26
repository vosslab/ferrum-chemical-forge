use std::collections::BTreeMap;

use ferrum_api::reaction::{
    AnimationStyle, ReactionDocument, ReactionSources, inspect_reaction, prepare_reaction,
    sample_reaction,
};

const START: &str = r#"<cdml xmlns="urn:ferrum:cdml" version="26.07">
  <molecule id="water"><atom id="oxygen" name="O"><point x="120" y="120"/></atom></molecule>
</cdml>"#;

const END: &str = r#"<cdml xmlns="urn:ferrum:cdml" version="26.07">
  <molecule id="water"><atom id="oxygen" name="O"><point x="260" y="120"/></atom></molecule>
</cdml>"#;

fn sources() -> BTreeMap<String, String> {
    BTreeMap::from([
        ("start.cdml".to_owned(), START.to_owned()),
        ("end.cdml".to_owned(), END.to_owned()),
    ])
}

fn document(animation: serde_json::Value) -> ReactionDocument {
    serde_json::from_value(serde_json::json!({
        "schema": "ferrum-reaction-v2",
        "initial": {"cdml_file": "start.cdml"},
        "canvas": {"width": 400, "height": 240},
        "steps": [{
            "duration_ms": 1000,
            "to": {"cdml_file": "end.cdml"},
            "animation": animation
        }]
    }))
    .expect("reaction fixture is valid JSON")
}

#[test]
fn position_only_target_defaults_to_smooth_after_preparation() {
    let resolver = sources();
    let prepared = prepare_reaction(
        document(serde_json::json!({})),
        &ReactionSources::new(&resolver),
    )
    .expect("position-only target is admitted");
    assert_eq!(
        inspect_reaction(&prepared).steps[0].style,
        AnimationStyle::Smooth
    );
}

#[test]
fn explicit_energetic_style_is_preserved_for_position_only_motion() {
    let resolver = sources();
    let prepared = prepare_reaction(
        document(serde_json::json!({"style": "energetic"})),
        &ReactionSources::new(&resolver),
    )
    .expect("explicit presentation style is admitted");
    assert_eq!(
        inspect_reaction(&prepared).steps[0].style,
        AnimationStyle::Energetic
    );
}

#[test]
fn instant_target_remains_at_the_initial_pose_until_its_endpoint() {
    let resolver = sources();
    let prepared = prepare_reaction(
        document(serde_json::json!({"style": "instant", "commit_ms": 1000})),
        &ReactionSources::new(&resolver),
    )
    .expect("instant target is admitted");
    let before = sample_reaction(&prepared, 999).expect("pre-cut frame");
    let after = sample_reaction(&prepared, 1000).expect("endpoint frame");
    assert_eq!(before.atoms[0].position.x, 120.0);
    assert_eq!(after.atoms[0].position.x, 260.0);
}

#[test]
fn instant_rejects_midstep_commit_and_authored_motion() {
    let resolver = sources();
    let midstep = prepare_reaction(
        document(serde_json::json!({"style": "instant", "commit_ms": 500})),
        &ReactionSources::new(&resolver),
    )
    .expect_err("instant midstep commit is contradictory");
    assert!(midstep.to_string().contains("endpoint"));

    let mut document = document(serde_json::json!({"style": "instant"}));
    document.steps[0].animation.style = AnimationStyle::Instant;
    document.steps[0].motions = serde_json::from_value(serde_json::json!([{
        "kind": "move_atom",
        "atom": "water/oxygen",
        "to": {"x": 200.0, "y": 120.0}
    }]))
    .expect("motion fixture");
    let motion = prepare_reaction(document, &ReactionSources::new(&resolver))
        .expect_err("instant motion is contradictory");
    assert!(motion.to_string().contains("paths or motions"));
}
