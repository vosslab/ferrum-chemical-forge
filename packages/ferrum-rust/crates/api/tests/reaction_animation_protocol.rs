use std::fmt::Write as _;

use ferrum_api::reaction::{ReactionDocument, inspect_reaction, prepare_reaction, reaction_schema};
use ferrum_api::{
    OperationProtocolEnvelopeV1, execute_operation_v1, generated_operation_protocol_schema_v1,
};
use serde_json::{Value, json};

const DONOR_AND_ACCEPTOR: &str = r#"
<cdml xmlns="urn:ferrum:cdml">
  <molecule id="donor">
    <atom id="o" name="O" explicit_hydrogens="1"><point x="100" y="80"/></atom>
    <atom id="h" name="H"><point x="160" y="80"/></atom>
    <bond id="oh" start="o" end="h" type="n1"/>
  </molecule>
  <molecule id="acceptor">
    <atom id="o" name="O" charge="-1" explicit_hydrogens="1"><point x="280" y="80"/></atom>
  </molecule>
</cdml>
"#;

fn mechanism() -> Value {
    json!({
        "schema": "ferrum-reaction-v1",
        "document": DONOR_AND_ACCEPTOR.trim(),
        "timing": {"fps": 25, "end_hold_ms": 60},
        "highlights": [{"kind": "atom", "atom": "donor/h", "color": "#ff9900"}],
        "steps": [{
            "duration_ms": 120,
            "motions": [{"kind": "move_atom", "atom": "donor/h", "to": {"x": 220, "y": 80}}],
            "highlights": [{"kind": "atom", "atom": "acceptor/o", "color": "#4499ff"}],
            "edits": [
                {"kind": "break_bond", "bond": {"a": "donor/o", "b": "donor/h"}},
                {"kind": "form_bond", "bond": {"a": "donor/h", "b": "acceptor/o"}, "order": 1},
                {"kind": "set_charge", "atom": "donor/o", "charge": -1},
                {"kind": "set_charge", "atom": "acceptor/o", "charge": 0}
            ]
        }]
    })
}

fn request(kind: &str, reaction: &Value) -> Value {
    json!({
        "schema": "ferrum-operation-request-v1",
        "request_id": "mechanism review",
        "operation": {"kind": kind, "reaction": reaction},
    })
}

fn execute(kind: &str, reaction: &Value) -> Value {
    let input = request(kind, reaction);
    let envelope = execute_operation_v1(&input.to_string()).expect("JSON input");
    serde_json::to_value(envelope).expect("envelope serializes")
}

#[test]
fn prepare_validate_and_inspect_agree_on_admitted_reaction_facts() {
    let input = mechanism();
    let protocol = generated_operation_protocol_schema_v1();
    let response_schema = jsonschema::validator_for(&protocol).expect("response schema compiles");
    for kind in ["reaction.validate.v1", "reaction.inspect.v1"] {
        let response = execute(kind, &input);
        assert_eq!(response["request_id"], "mechanism review");
        assert_eq!(response["outcome"]["kind"], kind, "{response}");
        assert!(response_schema.is_valid(&response), "{response}");
    }
    assert_eq!(
        execute("reaction.validate.v1", &input)["outcome"]["valid"],
        true
    );

    let document = serde_json::from_value::<ReactionDocument>(input.clone()).expect("reaction");
    let prepared = prepare_reaction(document).expect("mechanism validates");
    let inspection = inspect_reaction(&prepared);
    let wire = execute("reaction.inspect.v1", &input)["outcome"]["inspection"].clone();
    assert_eq!(
        wire,
        serde_json::to_value(inspection).expect("inspection serializes")
    );

    assert_eq!(wire["duration_ms"], 180);
    assert_eq!(wire["highlights"][0]["atom"], "donor/h");
    assert_eq!(wire["initial"]["at_ms"], 0);
    let step = &wire["steps"][0];
    assert_eq!(step["index"], 0);
    assert_eq!(step["start_ms"], 0);
    assert_eq!(step["end_ms"], 120);
    assert_eq!(step["state"]["at_ms"], 120);
    assert_eq!(step["highlights"][0]["atom"], "acceptor/o");
    assert_eq!(
        step["bond_changes"],
        json!([
            {"bond": {"a": "acceptor/o", "b": "donor/h"}, "before": null, "after": 1},
            {"bond": {"a": "donor/h", "b": "donor/o"}, "before": 1, "after": null}
        ]),
    );
    assert_eq!(
        step["charge_changes"],
        json!([
            {"atom": "acceptor/o", "before": -1, "after": 0},
            {"atom": "donor/o", "before": 0, "after": -1}
        ]),
    );
    let hydrogen = |frame: &Value| {
        frame["atoms"]
            .as_array()
            .expect("frame contains atoms")
            .iter()
            .find(|atom| atom["id"] == "donor/h")
            .expect("hydrogen identity persists")
            .clone()
    };
    assert_eq!(
        hydrogen(&wire["initial"])["position"],
        json!({"x": 160.0, "y": 80.0})
    );
    assert_eq!(
        hydrogen(&step["state"])["position"],
        json!({"x": 220.0, "y": 80.0})
    );
}

#[test]
fn both_operations_reject_unresolved_targets_with_step_context() {
    let mut input = mechanism();
    input["steps"][0]["motions"][0]["atom"] = json!("missing/h");
    for kind in ["reaction.validate.v1", "reaction.inspect.v1"] {
        let envelope =
            execute_operation_v1(&request(kind, &input).to_string()).expect("JSON input");
        let OperationProtocolEnvelopeV1::Error(response) = envelope else {
            panic!("unknown atom must be refused");
        };
        let wire = serde_json::to_value(response).expect("refusal serializes");
        assert_eq!(wire["request_id"], "mechanism review");
        assert_eq!(wire["error"]["operation"], kind);
        assert_eq!(wire["error"]["category"], "document_invalid");
        let message = wire["error"]["message"].as_str().expect("error message");
        assert!(message.contains("step 1"), "{message}");
        assert!(message.contains("missing/h"), "{message}");
    }
}

#[test]
fn protocol_validation_preflights_intermediate_ink() {
    let input = json!({
        "schema": "ferrum-reaction-v1",
        "document": r#"<cdml xmlns="urn:ferrum:cdml"><molecule id="m"><atom id="o" name="O"><point x="100" y="80"/></atom></molecule></cdml>"#,
        "steps": [{
            "duration_ms": 80,
            "motions": [{
                "kind": "move_atom", "atom": "m/o", "to": {"x": 100, "y": 80},
                "control": {"x": -98, "y": 80}
            }]
        }],
    });
    let inspection = execute("reaction.inspect.v1", &input);
    assert_eq!(inspection["outcome"]["kind"], "reaction.inspect.v1");

    let response = execute("reaction.validate.v1", &input);
    assert_eq!(response["error"]["operation"], "reaction.validate.v1");
    assert_eq!(response["error"]["category"], "render_failed", "{response}");
    assert!(response.get("outcome").is_none());
}

#[test]
fn protocol_inspection_respects_the_shared_response_limit() {
    let mut cdml = String::from(r#"<cdml xmlns="urn:ferrum:cdml"><molecule id="water">"#);
    for index in 0..100 {
        write!(
            cdml,
            r#"<atom id="o{index}" name="O"><point x="{}" y="80"/></atom>"#,
            20 + index * 10
        )
        .expect("append atom");
    }
    cdml.push_str("</molecule></cdml>");
    let input = json!({
        "schema": "ferrum-reaction-v1",
        "document": cdml,
        "steps": vec![json!({"duration_ms": 40}); 100],
    });
    let document = serde_json::from_value::<ReactionDocument>(input.clone()).expect("reaction");
    prepare_reaction(document).expect("the inspection input prepares within reaction limits");
    let response = execute("reaction.inspect.v1", &input);
    assert_eq!(response["request_id"], "mechanism review");
    assert_eq!(response["error"]["operation"], "reaction.inspect.v1");
    assert_eq!(response["error"]["category"], "resource_limit");
    assert_eq!(
        response["error"]["resource_limit"]["reason"],
        "response_size_exceeded"
    );
    assert!(response.get("outcome").is_none());
}

#[test]
fn generated_schemas_include_the_closed_reaction_document() {
    let reaction = reaction_schema();
    let validator = jsonschema::validator_for(&reaction).expect("reaction schema compiles");
    assert!(validator.is_valid(&mechanism()));
    let mut malformed = mechanism();
    malformed["schema"] = json!("ferrum-unknown");
    assert!(!validator.is_valid(&malformed));

    let protocol = generated_operation_protocol_schema_v1();
    let request_schema = json!({
        "$schema": protocol["$schema"],
        "$defs": protocol["$defs"],
        "$ref": protocol["x-ferrum-roots"]["request"]["$ref"],
    });
    let request_validator =
        jsonschema::validator_for(&request_schema).expect("request schema compiles");
    assert!(request_validator.is_valid(&request("reaction.inspect.v1", &mechanism())));
    assert!(!request_validator.is_valid(&request("reaction.inspect.v1", &malformed)));
}
