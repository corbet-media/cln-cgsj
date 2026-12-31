use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

use cgs::middle::conform::{GeneratorRun, conform_generator};
use serde_json::{Value, json};

use crate::common::temp_dir;

#[test]
fn conform_generator_passes_ordinary_orders() {
    let bin = env!("CARGO_BIN_EXE_cgsj");
    let orders_dir = Path::new("orders");
    let door_path = Path::new("tests/it/fixtures/door.json");

    let count = std::fs::read_dir(orders_dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
        .count();
    assert!(
        (8..=12).contains(&count),
        "expected 8..=12 orders in orders/, found {count}"
    );

    let work = temp_dir("conform-routes");
    let dummy_part = work.join("dummy-part.py");
    std::fs::write(
        &dummy_part,
        r##"#!/usr/bin/env python3
import json, sys
if sys.argv[1] == "declaration":
    print(json.dumps({
        "contract": 1,
        "letter": "t",
        "version": "0.1.0",
        "kinds": [
            {"kind": k, "brief": {"type": "object"}, "styles": [], "presets": {}, "determinism": "repeatable", "needs": [], "marks": [], "rough": True}
            for k in ["text.short", "text.passage", "web.page", "image.picture"]
        ],
        "checks": []
    }))
    sys.exit(0)
sys.exit(1)
"##,
    )
    .unwrap();
    std::fs::set_permissions(&dummy_part, std::fs::Permissions::from_mode(0o755)).unwrap();

    let routes_path = work.join("routes.json");
    let route_entries: Vec<Value> = ["text.short", "text.passage", "web.page", "image.picture"]
        .iter()
        .enumerate()
        .map(|(i, k)| {
            let st = work.join(format!("part-store-{i}"));
            std::fs::create_dir_all(&st).unwrap();
            json!({ "kind": k, "program": dummy_part, "store": st })
        })
        .collect();
    std::fs::write(&routes_path, serde_json::to_vec(&route_entries).unwrap()).unwrap();

    let _own_bin = env!("CARGO_BIN_EXE_cgsj-own");
    let findings = conform_generator(&GeneratorRun {
        program: Path::new(bin),
        orders: orders_dir,
        door: door_path,
        pieces: None,
        clients: None,
        campaigns: None,
        routes: Some(&routes_path),
        cai: None,
        tools: Some(Path::new("tools")),
    })
    .unwrap();
    assert!(
        findings.is_empty(),
        "cgs conform --generator findings: {findings:#?}"
    );

    let out = Command::new(bin)
        .args([
            "conform",
            "--generator",
            bin,
            "--door",
            door_path.to_str().unwrap(),
            "--routes",
            routes_path.to_str().unwrap(),
            "--tools",
            "tools",
            orders_dir.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "cgsj conform failed:\n{}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}
