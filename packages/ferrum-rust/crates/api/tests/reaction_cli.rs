use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

use serde_json::{Value, json};

const DOCUMENT: &str = r#"<cdml xmlns="urn:ferrum:cdml" version="26.07">
    <molecule id="m">
        <atom id="o" name="O"><point x="50" y="40"/></atom>
        <atom id="c" name="C"><point x="80" y="40"/></atom>
        <bond id="b" start="o" end="c" type="n1"/>
    </molecule>
</cdml>"#;

fn reaction() -> Value {
    json!({
        "schema": "ferrum-reaction-v2",
        "initial": {"cdml_file": "molecule.cdml"},
        "canvas": {"width": 200, "height": 120},
        "timing": {"fps": 5, "end_hold_ms": 200},
        "steps": [{
            "duration_ms": 400,
            "motions": [{"kind": "translate_group", "atoms": ["m/o", "m/c"], "by": {"x": 20, "y": 0}}]
        }]
    })
}

fn invoke(arguments: &[&str], input: Option<&str>) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_ferrum"));
    command
        .arg("reaction")
        .args(arguments)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    match input {
        Some(input) => {
            let base_dir = stdin_source_root();
            command.arg("--base-dir").arg(base_dir);
            let mut child = command
                .stdin(Stdio::piped())
                .spawn()
                .expect("ferrum starts");
            child
                .stdin
                .take()
                .expect("stdin is piped")
                .write_all(input.as_bytes())
                .expect("reaction input reaches stdin");
            child.wait_with_output().expect("ferrum completes")
        }
        None => command.stdin(Stdio::null()).output().expect("ferrum runs"),
    }
}

fn stdin_source_root() -> PathBuf {
    let directory = std::env::temp_dir()
        .canonicalize()
        .expect("temporary root resolves")
        .join(format!("ferrum-reaction-cli-{}-stdin", std::process::id()));
    fs::create_dir_all(&directory).expect("stdin fixture directory is created");
    fs::write(directory.join("molecule.cdml"), DOCUMENT).expect("stdin CDML fixture is written");
    directory
}

fn success(output: Output) -> Vec<u8> {
    assert!(
        output.status.success(),
        "ferrum failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stderr.is_empty());
    output.stdout
}

fn refusal(output: Output, diagnostic: &str) {
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8(output.stderr).expect("diagnostic is UTF-8");
    assert!(stderr.contains(diagnostic), "{stderr}");
}

fn test_directory(label: &str) -> PathBuf {
    let directory = std::env::temp_dir()
        .canonicalize()
        .expect("temporary root resolves")
        .join(format!(
            "ferrum-reaction-cli-{}-{label}",
            std::process::id()
        ));
    fs::create_dir(&directory).expect("test directory is created");
    fs::write(directory.join("molecule.cdml"), DOCUMENT).expect("CDML fixture is written");
    directory
}

#[test]
fn reaction_help_lists_five_commands_and_schema_uses_the_public_contract() {
    let help = String::from_utf8(success(invoke(&["--help"], None))).expect("help is UTF-8");
    for verb in ["schema", "validate", "inspect", "render", "animate"] {
        assert!(help.contains(verb));
        let verb_help = String::from_utf8(success(invoke(&[verb, "--help"], None)))
            .expect("verb help is UTF-8");
        assert!(verb_help.contains(&format!("ferrum reaction {verb}")));
    }
    let schema: Value =
        serde_json::from_slice(&success(invoke(&["schema"], None))).expect("schema is JSON");
    assert_eq!(schema, ferrum_api::reaction::reaction_schema());
    assert_eq!(
        schema["properties"]["schema"]["const"],
        "ferrum-reaction-v2"
    );
}

#[test]
fn reaction_validation_and_inspection_report_admitted_timeline_facts() {
    let input = reaction().to_string();
    assert_eq!(
        success(invoke(&["validate", "-"], Some(&input))),
        b"Reaction is valid.\n"
    );
    let validation: Value =
        serde_json::from_slice(&success(invoke(&["validate", "-", "--json"], Some(&input))))
            .expect("validation is JSON");
    assert_eq!(validation, json!({"valid": true}));

    let summary = String::from_utf8(success(invoke(&["inspect", "-"], Some(&input))))
        .expect("summary is UTF-8");
    assert!(summary.contains("600 ms"));
    assert!(summary.contains("Step 1 from 0 to 400 ms"));
    let inspection: Value =
        serde_json::from_slice(&success(invoke(&["inspect", "-", "--json"], Some(&input))))
            .expect("inspection is JSON");
    assert_eq!(inspection["schema"], "ferrum-reaction-v2");
    assert_eq!(inspection["duration_ms"], 600);
    assert_eq!(inspection["steps"][0]["end_ms"], 400);
    assert_eq!(inspection["initial"]["atoms"][0]["id"], "m/o");
    assert_eq!(
        inspection["steps"][0]["state"]["atoms"][0]["position"]["x"],
        70.0
    );
    let sampled: Value = serde_json::from_slice(&success(invoke(
        &["inspect", "-", "--at-ms", "200", "--json"],
        Some(&input),
    )))
    .expect("sampled inspection is JSON");
    assert_eq!(sampled["at_ms"], 200);
    assert_eq!(sampled["atoms"].as_array().map(Vec::len), Some(2));
}

#[test]
fn reaction_named_input_uses_its_current_directory_as_the_cdml_root() {
    let directory = test_directory("current-directory");
    fs::write(directory.join("reaction.json"), reaction().to_string())
        .expect("reaction fixture is written");
    let output = Command::new(env!("CARGO_BIN_EXE_ferrum"))
        .current_dir(&directory)
        .args(["reaction", "validate", "reaction.json"])
        .stdin(Stdio::null())
        .output()
        .expect("ferrum runs in fixture directory");
    assert_eq!(success(output), b"Reaction is valid.\n");
    fs::remove_dir_all(directory).expect("test directory is cleaned");
}

#[test]
fn reaction_writes_svg_png_and_webp_directly_to_standard_output() {
    let input = reaction().to_string();
    let svg = success(invoke(
        &["render", "-", "--at-ms", "200", "--to", "svg"],
        Some(&input),
    ));
    assert!(svg.starts_with(b"<svg"));
    let png = success(invoke(
        &["render", "-", "--at-ms", "200", "-o", "-", "--to", "png"],
        Some(&input),
    ));
    assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
    let webp = success(invoke(&["animate", "-", "--to", "webp"], Some(&input)));
    assert!(webp.starts_with(b"RIFF"));
    assert_eq!(webp.get(8..12), Some(b"WEBP".as_slice()));
    assert!(webp.windows(4).any(|bytes| bytes == b"ANMF"));
}

#[test]
fn reaction_infers_named_formats_and_refuses_to_replace_destinations() {
    let directory = test_directory("publication");
    let input = directory.join("reaction.json");
    let source = reaction().to_string();
    fs::write(&input, &source).expect("reaction input is written");
    let input = input.to_str().expect("test input path is UTF-8");
    let validated = success(invoke(&["validate", input], None));
    assert_eq!(validated, b"Reaction is valid.\n");

    for (name, verb, prefix) in [
        ("frame.SVG", "render", b"<svg".as_slice()),
        ("frame.png", "render", b"\x89PNG".as_slice()),
        ("reaction.webp", "animate", b"RIFF".as_slice()),
    ] {
        let destination = directory.join(name);
        let output = destination.to_str().expect("test output path is UTF-8");
        let mut arguments = vec![verb, input, "-o", output];
        if verb == "render" {
            arguments.extend(["--at-ms", "200"]);
        }
        assert!(success(invoke(&arguments, None)).is_empty());
        let bytes = fs::read(&destination).expect("artifact was published");
        assert!(bytes.starts_with(prefix));
        refusal(invoke(&arguments, None), "publication:");
        assert_eq!(fs::read(destination).expect("artifact survives"), bytes);
    }

    let incompatible = directory.join("incompatible.png");
    refusal(
        invoke(
            &[
                "render",
                input,
                "--at-ms",
                "200",
                "--to",
                "svg",
                "-o",
                incompatible.to_str().expect("test path is UTF-8"),
            ],
            None,
        ),
        ".png conflicts with --to svg",
    );
    assert!(!incompatible.exists());

    let malformed = directory.join("malformed.json");
    fs::write(&malformed, "{").expect("malformed fixture is written");
    let missing = directory.join("failed.webp");
    refusal(
        invoke(
            &[
                "animate",
                malformed.to_str().expect("test path is UTF-8"),
                "-o",
                missing.to_str().expect("test path is UTF-8"),
            ],
            None,
        ),
        "malformed.json: EOF",
    );
    assert!(!missing.exists());
    assert_eq!(fs::read_to_string(input).expect("input survives"), source);
    assert_eq!(
        fs::read_dir(&directory)
            .expect("test directory reads")
            .count(),
        6
    );
    fs::remove_dir_all(directory).expect("test directory is cleaned");
}

#[cfg(unix)]
#[test]
fn reaction_refuses_named_symlinks_before_publication() {
    let directory = test_directory("symlink");
    let input = directory.join("reaction.json");
    let alias = directory.join("linked.json");
    let output = directory.join("reaction.webp");
    fs::write(&input, reaction().to_string()).expect("reaction input is written");
    std::os::unix::fs::symlink(&input, &alias).expect("named symlink is created");
    refusal(
        invoke(
            &[
                "animate",
                alias.to_str().expect("test path is UTF-8"),
                "-o",
                output.to_str().expect("test path is UTF-8"),
            ],
            None,
        ),
        "does not accept symlink paths",
    );
    assert!(!output.exists());
    fs::remove_dir_all(directory).expect("test directory is cleaned");
}

#[test]
fn reaction_invalid_steps_and_sample_times_are_reported_on_standard_error() {
    let mut invalid = reaction();
    invalid["steps"][0]["motions"][0]["atoms"] = json!(["m/missing"]);
    refusal(
        invoke(&["validate", "-", "--json"], Some(&invalid.to_string())),
        "m/missing",
    );
    let input = reaction().to_string();
    refusal(
        invoke(
            &["render", "-", "--at-ms", "601", "--to", "svg"],
            Some(&input),
        ),
        "601",
    );
    refusal(invoke(&["animate", "-"], None), "choose --to webp");

    let mut transient = reaction();
    let bond_arrow = json!({
        "from": {"kind": "bond", "bond": {"a": "m/o", "b": "m/c"}},
        "to": {"kind": "atom", "atom": "m/o"},
        "control": {"x": 62, "y": 20}
    });
    transient["steps"][0]["arrows"] = json!([bond_arrow.clone()]);
    success(invoke(&["validate", "-"], Some(&transient.to_string())));
    transient["steps"][0]["arrows"] = json!([bond_arrow.clone(), bond_arrow]);
    refusal(
        invoke(&["validate", "-"], Some(&transient.to_string())),
        "supplies more electron pairs than its starting order",
    );
}

#[test]
fn reaction_validation_refuses_a_collision_between_valid_endpoints() {
    let mut input = reaction();
    input["steps"][0]["motions"] = json!([
        {"kind": "move_atom", "atom": "m/o", "to": {"x": 110, "y": 40}}
    ]);
    let input = input.to_string();
    success(invoke(&["inspect", "-", "--json"], Some(&input)));
    refusal(invoke(&["validate", "-"], Some(&input)), "200 ms");
}
