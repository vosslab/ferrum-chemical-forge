use std::collections::BTreeMap;

use ferrum_api::{
    ChemistryRuntimeErrorV1, ChemistryRuntimeV1, OperationProtocolEnvelopeV1, execute_operation_v1,
    execute_operation_with_reaction_resolver_v2, generated_operation_protocol_schema_v1,
    operation_protocol_schema_v1,
};
use ferrum_chemistry::ChemEngine;
use serde_json::{Value, json};

const WATER: &str = r#"
<cdml xmlns="urn:ferrum:cdml">
  <molecule id="water">
    <atom id="o" name="O"><point x="120" y="80"/></atom>
  </molecule>
</cdml>
"#;

struct NoRuntime;

impl ChemistryRuntimeV1 for NoRuntime {
    fn with_engine<T>(
        &self,
        _operation: impl FnOnce(&dyn ChemEngine) -> Result<T, ChemistryRuntimeErrorV1>,
    ) -> Result<T, ChemistryRuntimeErrorV1> {
        Err(ChemistryRuntimeErrorV1::Unavailable)
    }
}

fn animation() -> Value {
    json!({
        "schema": "ferrum-reaction-v2",
        "initial": {"cdml_file": "water.cdml"},
        "timing": {"fps": 25, "end_hold_ms": 60},
        "steps": [{"duration_ms": 120}]
    })
}

fn smiles_animation() -> Value {
    json!({
        "schema": "ferrum-reaction-v2",
        "initial": {"smiles": "O"},
        "timing": {"fps": 25, "end_hold_ms": 60},
        "steps": [{"duration_ms": 120}]
    })
}

fn request(kind: &str, reaction: &Value) -> String {
    json!({
        "schema": "ferrum-operation-request-v1",
        "request_id": "reaction animation",
        "operation": {"kind": kind, "reaction": reaction}
    })
    .to_string()
}

fn resolver() -> BTreeMap<String, String> {
    BTreeMap::from([("water.cdml".to_owned(), WATER.trim().to_owned())])
}

#[test]
fn protocol_uses_out_of_band_cdml_sources() {
    let sources = resolver();
    let response = execute_operation_with_reaction_resolver_v2(
        &request("reaction.validate.v2", &animation()),
        &NoRuntime,
        &sources,
    )
    .expect("protocol input decodes");
    let wire = serde_json::to_value(response).expect("response serializes");
    assert_eq!(wire["outcome"]["kind"], "reaction.validate.v2");
    assert_eq!(wire["outcome"]["valid"], true);
}

#[test]
fn path_free_executor_refuses_unresolved_cdml_source() {
    let response = execute_operation_v1(&request("reaction.inspect.v2", &animation()))
        .expect("protocol input decodes");
    let OperationProtocolEnvelopeV1::Error(response) = response else {
        panic!("a path-free protocol executor cannot load a CDML file");
    };
    let wire = serde_json::to_value(response).expect("response serializes");
    assert_eq!(wire["error"]["operation"], "reaction.inspect.v2");
    assert_eq!(wire["error"]["category"], "document_invalid");
    assert!(
        wire["error"]["message"]
            .as_str()
            .expect("message")
            .contains("out-of-band source resolver")
    );
}

#[test]
fn inline_smiles_requires_a_trusted_chemistry_runtime() {
    let response = execute_operation_v1(&request("reaction.validate.v2", &smiles_animation()))
        .expect("protocol input decodes");
    let OperationProtocolEnvelopeV1::Error(response) = response else {
        panic!("path-free execution cannot prepare inline SMILES");
    };
    let wire = serde_json::to_value(response).expect("response serializes");
    assert_eq!(wire["error"]["operation"], "reaction.validate.v2");
    assert_eq!(wire["error"]["category"], "chemistry_unavailable");
}

#[test]
fn protocol_rejects_embedded_cdml() {
    let malformed = json!({
        "schema": "ferrum-reaction-v2",
        "document": WATER,
        "steps": []
    });
    let response = execute_operation_v1(&request("reaction.validate.v2", &malformed))
        .expect("protocol input decodes");
    let wire = serde_json::to_value(response).expect("response serializes");
    assert_eq!(wire["error"]["category"], "invalid_request");
}

#[test]
fn generated_schema_admits_v2_and_excludes_v1_operations() {
    let protocol = generated_operation_protocol_schema_v1();
    let request_schema = json!({
        "$schema": protocol["$schema"],
        "$defs": protocol["$defs"],
        "$ref": protocol["x-ferrum-roots"]["request"]["$ref"]
    });
    let validator = jsonschema::validator_for(&request_schema).expect("schema compiles");
    assert!(
        validator.is_valid(
            &serde_json::from_str::<Value>(&request("reaction.inspect.v2", &animation()))
                .expect("request JSON")
        )
    );
    assert!(
        !validator.is_valid(
            &serde_json::from_str::<Value>(&request("reaction.inspect.v1", &animation()))
                .expect("request JSON")
        )
    );

    let mut dramatic = animation();
    dramatic["steps"][0]["animation"] = json!({"blast": "lightning", "intensity": 0.5});
    let validate = |reaction: &Value| {
        let request = serde_json::from_str(&request("reaction.inspect.v2", reaction)).unwrap();
        validator.is_valid(&request)
    };
    assert!(validate(&dramatic));
    dramatic["steps"][0]["animation"]["intensity"] = json!(11.0);
    assert!(!validate(&dramatic));

    let inspect = execute_operation_with_reaction_resolver_v2(
        &request("reaction.inspect.v2", &animation()),
        &NoRuntime,
        &resolver(),
    )
    .expect("inspection completes");
    let wire = serde_json::to_value(inspect).expect("inspection serializes");
    let mut initial = wire["outcome"]["inspection"]["initial"].clone();
    assert_eq!(initial["label_size"], 40.0);
    let frame_schema = json!({
        "$schema": protocol["$schema"],
        "$defs": protocol["$defs"],
        "$ref": "#/$defs/ReactionFrame"
    });
    let validator = jsonschema::validator_for(&frame_schema).expect("frame schema compiles");
    assert!(validator.is_valid(&initial));
    initial["label_size"] = json!(0.0);
    assert!(!validator.is_valid(&initial));
    initial.as_object_mut().unwrap().remove("label_size");
    assert!(!validator.is_valid(&initial));
}

#[test]
fn checked_in_schema_matches_generated_v2_contract() {
    let checked_in: Value =
        serde_json::from_str(operation_protocol_schema_v1()).expect("checked-in schema is JSON");
    assert_eq!(checked_in, generated_operation_protocol_schema_v1());
}
