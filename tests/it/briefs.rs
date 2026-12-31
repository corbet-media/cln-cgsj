use std::os::unix::fs::symlink;
use std::path::Path;
use std::process::Command;

use cgs::Code;
use cgs::door::FileDoor;
use cgs::store::OrderState;
use cgsj::brief::{JourneyBrief, KIND_JOURNEY, schema_files, schema_for};
use cgsj::generator::Journey;
use serde_json::json;

use crate::common::{World, door_with_entries, load_bundle_door, make_order, temp_dir};

#[test]
fn schema_file_matches_code() {
    let files = schema_files();
    assert!(!files.is_empty(), "schema_files must emit journey schema");
    for (name, expected) in files {
        let path = Path::new("schema").join(name);
        let actual = std::fs::read_to_string(&path).unwrap_or_else(|e| {
            panic!(
                "missing schema file {}: {e} (run `cgsj schema --write`)",
                path.display()
            )
        });
        assert_eq!(actual, expected, "stale schema {}", path.display());
    }
}

#[test]
fn schema_accepts_valid_brief_and_rejects_unknown_fields() {
    let schema_val = schema_for(KIND_JOURNEY).unwrap();
    let validator = jsonschema::validator_for(&schema_val).unwrap();
    let valid = json!({
        "title": "Self-hosted trial onboarding",
        "summary": "Developer runs a working trial before choosing whether to keep a workspace.",
        "actor": "Developer arriving from docs link",
        "trigger": "Clicks Try Now",
        "goal": "Runs trial and keeps or exports output",
        "steps": [
            {
                "id": "land",
                "title": "Open sandbox",
                "stage": "discover",
                "channel": "web",
                "userAction": "Pick a prefilled example",
                "systemResponse": "Live workspace opens without sign-up",
                "choices": [
                    { "id": "pick-sample", "label": "Run example", "target": "arrive" }
                ],
                "exits": [
                    { "id": "leave-docs", "label": "Read docs", "kind": "detour" }
                ]
            },
            {
                "id": "arrive",
                "title": "Inspect result",
                "stage": "arrive",
                "channel": "web",
                "userAction": "Export or close",
                "systemResponse": "Downloadable archive"
            }
        ],
        "rights": {
            "holder": "House",
            "license": "CC-BY-4.0",
            "territories": ["001"],
            "audience": "general"
        }
    });
    assert!(validator.validate(&valid).is_ok());

    let mut bad = valid.clone();
    bad.as_object_mut()
        .unwrap()
        .insert("extraBogus".to_owned(), json!(true));
    assert!(validator.validate(&bad).is_err());
    let err = JourneyBrief::from_map(bad.as_object().unwrap(), false).unwrap_err();
    assert_eq!(err.code, Code::Invalid);
}

#[test]
fn collects_all_validation_faults_at_once() {
    let bad = json!({
        "title": "   ",
        "summary": "",
        "slug": "-Bad Slug-",
        "abandonRule": ["quiet", "handoff"],
        "steps": [
            {
                "id": "BadStep",
                "title": "",
                "choices": [
                    { "id": "c1", "label": "", "target": "missing-step" }
                ],
                "exits": [
                    { "id": "e1", "label": "  " }
                ]
            }
        ],
        "rights": {
            "holder": "",
            "license": "",
            "territories": [],
            "audience": ""
        }
    });
    let err = JourneyBrief::from_map(bad.as_object().unwrap(), false).unwrap_err();
    assert_eq!(err.code, Code::Invalid);
    for expected in [
        "title:",
        "summary:",
        "slug:",
        "abandonRule:",
        "steps[0].id:",
        "steps[0].title:",
        "steps[0].choices[0].label:",
        "steps[0].exits[0].label:",
        "rights.holder:",
        "rights.license:",
        "rights.audience:",
        "rights.territories:",
    ] {
        assert!(
            err.reason.contains(expected),
            "expected fault {expected:?} in {:?}",
            err.reason
        );
    }
}

#[test]
fn skill_readme_examples_match_brief_schema_and_run_through_kit() {
    let skill = std::fs::read_to_string("skill/README.md").unwrap();
    let schema_val = schema_for(KIND_JOURNEY).unwrap();
    let validator = jsonschema::validator_for(&schema_val).unwrap();
    let world = World::new("skill-examples");
    let door: FileDoor = load_bundle_door(
        &world.root,
        &door_with_entries(std::collections::BTreeMap::new()),
    );
    let mut count = 0usize;
    let mut rest = skill.as_str();
    while let Some(start) = rest.find("```json\n") {
        let after = &rest[start + 8..];
        let end = after
            .find("\n```")
            .expect("closing json fence in skill/README.md");
        let block = &after[..end];
        let val: serde_json::Value = serde_json::from_str(block).expect("valid JSON in skill");
        assert!(
            validator.validate(&val).is_ok(),
            "skill example failed brief schema: {block}"
        );
        JourneyBrief::from_map(val.as_object().unwrap(), false)
            .expect("skill example must pass JourneyBrief::from_map");
        if count == 1 {
            // Real cgsi requires aspect when cds image.aspect is unset.
            let img_brief = &val["steps"][0]["visuals"][0]["imagePart"]["brief"];
            assert!(
                img_brief.get("aspect").and_then(|v| v.as_str()).is_some(),
                "skill example 2 imagePart.brief must declare aspect for standalone orders"
            );
        }
        let ord = make_order(val);
        let out = cgs::kit::run(&Journey, &ord, &world.env(&ord, &door)).unwrap();
        assert_eq!(out.state, OrderState::Made, "{out:#?}");
        count += 1;
        rest = &after[end + 4..];
    }
    assert_eq!(
        count, 2,
        "expected 2 JSON brief examples in skill/README.md"
    );
}

#[test]
fn schema_cli_refuses_symlinks() {
    let bin = env!("CARGO_BIN_EXE_cgsj");
    let dir = temp_dir("schema-symlink");
    let outside = temp_dir("schema-outside");
    let secret = outside.join("target.json");
    std::fs::write(&secret, "original").unwrap();

    // 1. Symlinked schema file inside real schema/ directory.
    let schema_dir = dir.join("schema");
    std::fs::create_dir_all(&schema_dir).unwrap();
    symlink(&secret, schema_dir.join("journey.funnel.brief.json")).unwrap();

    let out_write = Command::new(bin)
        .current_dir(&dir)
        .args(["schema", "--write"])
        .output()
        .unwrap();
    assert!(
        !out_write.status.success(),
        "schema --write must refuse symlinked target file"
    );
    assert_eq!(std::fs::read_to_string(&secret).unwrap(), "original");

    let out_check = Command::new(bin)
        .current_dir(&dir)
        .args(["schema", "--check"])
        .output()
        .unwrap();
    assert!(
        !out_check.status.success(),
        "schema --check must refuse symlinked target file"
    );

    // 2. Symlinked schema directory itself.
    let dir2 = temp_dir("schema-dir-symlink");
    symlink(&outside, dir2.join("schema")).unwrap();
    let out_dir = Command::new(bin)
        .current_dir(&dir2)
        .args(["schema", "--write"])
        .output()
        .unwrap();
    assert!(
        !out_dir.status.success(),
        "schema --write must refuse symlinked schema directory"
    );
}
