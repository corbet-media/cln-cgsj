use std::path::{Path, PathBuf};
use std::process::Command;

use cgs::cal::convention::agent::{Context, IdempotencyKey};
use cgs::cal::convention::envelope::{Actor, Cause};
use cgs::cal::convention::external::External;
use cgs::door::{Bundle, CommandDoor, FileDoor};
use cgs::kit::Env;
use cgs::noun::{Order, OrderId};
use cgs::sink::MemorySink;
use cgs::store::{FsStore, OrderState};
use cgsj::brief::KIND_JOURNEY;
use cgsj::generator::Journey;
use serde_json::json;

use crate::common::{default_parts, default_tools, temp_dir};

#[test]
fn real_cds_door_for_journey_funnel() {
    let Some(door_bin) = std::env::var_os("CDS_DOOR_BIN") else {
        eprintln!("skipping real_cds_door_for_journey_funnel: CDS_DOOR_BIN is not set");
        return;
    };
    let Some(pieces_dir) = std::env::var_os("CDS_PIECES_DIR") else {
        eprintln!("skipping real_cds_door_for_journey_funnel: CDS_PIECES_DIR is not set");
        return;
    };
    let door_path = PathBuf::from(door_bin);
    let pieces_path = PathBuf::from(pieces_dir);
    if !door_path.is_file() || !pieces_path.is_dir() {
        eprintln!(
            "skipping real_cds_door_for_journey_funnel: {} or {} missing",
            door_path.display(),
            pieces_path.display()
        );
        return;
    }

    let out = Command::new(&door_path)
        .args(["door", "--kind", KIND_JOURNEY, "--pieces"])
        .arg(&pieces_path)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "cds door --kind {KIND_JOURNEY} failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    Bundle::from_json(&out.stdout)
        .unwrap_or_else(|e| panic!("cds door --kind {KIND_JOURNEY} invalid JSON bundle: {e}"));

    let tmp = temp_dir("cgsj-real-cds");
    let store = FsStore::new(tmp.join("store"));
    let sink = MemorySink::default();
    let door = CommandDoor::new(&door_path).with_pieces(&pieces_path);
    let parts = default_parts(&tmp);
    let tools = default_tools();
    let journey = Journey;

    let order: Order = serde_json::from_value(json!({
        "contract": 1,
        "order": OrderId::mint().unwrap(),
        "kind": KIND_JOURNEY,
        "brief": {
            "title": "Real door trial funnel",
            "summary": "Journey funnel verified end-to-end through the real cds door.",
            "actor": "Evaluator",
            "trigger": "Follows docs link",
            "goal": "Runs trial and keeps result",
            "steps": [
                {
                    "id": "land",
                    "title": "Land on sandbox",
                    "stage": "discover",
                    "channel": "web",
                    "userAction": "Run prefilled sample",
                    "systemResponse": "Live result renders immediately",
                    "choices": [{ "id": "go-arrive", "label": "Keep output", "target": "arrive" }]
                },
                {
                    "id": "arrive",
                    "title": "Export result",
                    "stage": "arrive",
                    "channel": "web",
                    "userAction": "Download archive",
                    "systemResponse": "Archive downloaded"
                }
            ],
            "rights": {
                "holder": "The test",
                "license": "LicenseRef-Test",
                "territories": ["001"],
                "audience": "general"
            }
        },
        "requestedAt": "2027-01-04T09:00:00.000Z[Europe/Zurich]"
    }))
    .unwrap();
    let mut env = Env::new(
        &store,
        &sink,
        &door,
        Context {
            actor: Actor::rule("cgs.j.test"),
            cause: Cause::Outside(External::new("test", "cds-door", "journey").unwrap()),
            run: None,
            key: IdempotencyKey::new("real-cds/journey").unwrap(),
        },
    );
    env.parts = Some(&parts);
    env.tools = Some(&tools);
    let outcome = cgs::kit::run(&journey, &order, &env).unwrap();
    assert_eq!(outcome.state, OrderState::Made);

    let cdsq_dir = pieces_path.join("cdsq");
    if cdsq_dir.join("checks/journey.toml").is_file() {
        let mut bundle_json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        let brand_entry = json!({
            "piece": "cdsb",
            "commit": "2222222222222222222222222222222222222222",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000097",
            "asked": "house",
            "resolved": "house",
            "about": "House brand",
            "state": "agreed",
            "fields": [
                { "id": "display-name", "level": "house", "about": "display-name", "value": "Harbor House" },
                { "id": "slogan", "level": "house", "about": "slogan", "value": "Built to trace" },
                { "id": "short-name", "level": "house", "about": "short-name", "value": "Harbor" }
            ],
            "words": [],
            "examples": [],
            "references": {}
        });
        let page_entry = json!({
            "piece": "cdsp",
            "commit": "6666666666666666666666666666666666666666",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000098",
            "asked": "web-flow",
            "resolved": "web-flow",
            "about": "Web flow page",
            "state": "agreed",
            "fields": [
                { "id": "header-place", "level": "web-flow", "about": "header-place", "value": "full-width" },
                { "id": "footer-place", "level": "web-flow", "about": "footer-place", "value": "full-width" },
                { "id": "paragraph-gap", "level": "web-flow", "about": "paragraph-gap", "value": 2 }
            ],
            "words": [],
            "examples": [],
            "references": {}
        });
        let journey_entry = json!({
            "piece": "cdsj",
            "commit": "3333333333333333333333333333333333333333",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000099",
            "asked": "trial-default",
            "resolved": "trial-default",
            "about": "Proof-first trial funnel",
            "state": "agreed",
            "fields": [
                { "id": "character", "level": "trial-default", "about": "character", "value": ["brisk", "forgiving"] },
                { "id": "scope", "level": "trial-default", "about": "scope", "value": "flow" },
                { "id": "ordering", "level": "trial-default", "about": "ordering", "value": "sequential" },
                { "id": "progress-cue", "level": "trial-default", "about": "progress-cue", "value": "count" }
            ],
            "words": [],
            "examples": [],
            "references": {}
        });
        let tone_entry = json!({
            "piece": "cdst",
            "commit": "8888888888888888888888888888888888888888",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000096",
            "asked": "trial-tone",
            "resolved": "trial-tone",
            "about": "Trial tone",
            "state": "agreed",
            "fields": [
                { "id": "language-tag", "level": "trial-tone", "about": "language-tag", "value": "en-US" },
                { "id": "prefer-words", "level": "trial-tone", "about": "prefer-words", "value": ["utilize -> use"] },
                { "id": "heading-case", "level": "trial-tone", "about": "heading-case", "value": "sentence" }
            ],
            "words": [],
            "examples": [],
            "references": {}
        });
        let entries_obj = bundle_json
            .as_object_mut()
            .unwrap()
            .entry("entries")
            .or_insert_with(|| json!({}))
            .as_object_mut()
            .unwrap();
        entries_obj.insert("brand".to_owned(), brand_entry);
        entries_obj.insert("page".to_owned(), page_entry);
        entries_obj.insert("journey".to_owned(), journey_entry);
        entries_obj.insert("tone".to_owned(), tone_entry);

        let bundle_path = tmp.join("journey-bundle.json");
        std::fs::write(
            &bundle_path,
            serde_json::to_vec_pretty(&bundle_json).unwrap(),
        )
        .unwrap();
        let bundle_door = FileDoor::new(bundle_path);

        let mut ord2 = order.clone();
        ord2.order = OrderId::mint().unwrap();
        ord2.brief["steps"][0]["copy"] = json!(["First paragraph.", "Second paragraph."]);
        let mut env2 = Env::new(
            &store,
            &sink,
            &bundle_door,
            Context {
                actor: Actor::rule("cgs.j.test"),
                cause: Cause::Outside(External::new("test", "cds-door", "journey-cdsq").unwrap()),
                run: None,
                key: IdempotencyKey::new("real-cds/journey-cdsq").unwrap(),
            },
        );
        env2.parts = Some(&parts);
        env2.tools = Some(&tools);
        env2.cdsq = Some(cdsq_dir.clone());
        let outcome2 = cgs::kit::run(&journey, &ord2, &env2).unwrap();
        assert_eq!(outcome2.state, OrderState::Made);
        let chain_path = tmp
            .join("store/works")
            .join(outcome2.work.as_deref().unwrap())
            .join("versions/1/chain.toml");
        let chain_text = std::fs::read_to_string(chain_path).unwrap();
        for expected in [
            "cdsq.brand.display-name",
            "cdsq.brand.slogan",
            "cdsq.brand.short-name",
            "cdsq.page.header-place",
            "cdsq.page.footer-place",
            "cdsq.page.paragraph-gap",
            "cdsq.journey.progress-cue",
            "cdsq.tone.language-tag",
            "cdsq.tone.prefer-words",
            "cdsq.tone.heading-case",
        ] {
            assert!(
                chain_text.contains(expected),
                "expected loaded cdsq check {expected} in chain.toml:\n{chain_text}"
            );
        }

        // Verify rejected cds page values stay unproven under real cdsq (never passed=true).
        let mut bad_bundle = bundle_json.clone();
        bad_bundle["entries"]["page"]["fields"] = json!([
            { "id": "header-place", "level": "web-flow", "about": "header-place", "value": "split" },
            { "id": "footer-place", "level": "web-flow", "about": "footer-place", "value": "outer" },
            { "id": "paragraph-gap", "level": "web-flow", "about": "paragraph-gap", "value": 3 }
        ]);
        let bad_bundle_path = tmp.join("journey-bad-page.json");
        std::fs::write(
            &bad_bundle_path,
            serde_json::to_vec_pretty(&bad_bundle).unwrap(),
        )
        .unwrap();
        let bad_door = FileDoor::new(bad_bundle_path);
        let mut ord3 = ord2.clone();
        ord3.order = OrderId::mint().unwrap();
        let mut env3 = Env::new(
            &store,
            &sink,
            &bad_door,
            Context {
                actor: Actor::rule("cgs.j.test"),
                cause: Cause::Outside(
                    External::new("test", "cds-door", "journey-cdsq-unproven").unwrap(),
                ),
                run: None,
                key: IdempotencyKey::new("real-cds/journey-cdsq-unproven").unwrap(),
            },
        );
        env3.parts = Some(&parts);
        env3.tools = Some(&tools);
        env3.cdsq = Some(cdsq_dir.clone());
        let outcome3 = cgs::kit::run(&journey, &ord3, &env3).unwrap();
        assert_eq!(outcome3.state, OrderState::Made);
        let at3 = outcome3.creations[0];
        let chain3 = cgs::store::Store::chain_of(&store, at3.creation, at3.version)
            .unwrap()
            .unwrap();
        let checks3: Vec<_> = chain3
            .step
            .iter()
            .filter_map(|s| match s {
                cgs::chain::Step::Check { checks, .. } => Some(checks),
                _ => None,
            })
            .flatten()
            .collect();
        for cid in [
            "cdsq.page.header-place",
            "cdsq.page.footer-place",
            "cdsq.page.paragraph-gap",
        ] {
            let entry = checks3
                .iter()
                .find(|c| c.check == cid)
                .unwrap_or_else(|| panic!("missing {cid} in {checks3:#?}"));
            assert!(
                !entry.passed && entry.effective_status() == cgs::reason::CheckStatus::Unproven,
                "{cid} must be unproven when page field is in not_followed: {entry:?}"
            );
        }

        // Also check order.words = "no header" keeps cdsq.page.header-place unproven.
        let mut ord4 = ord2;
        ord4.order = OrderId::mint().unwrap();
        ord4.words = Some("no header".to_owned());
        let mut env4 = Env::new(
            &store,
            &sink,
            &bundle_door,
            Context {
                actor: Actor::rule("cgs.j.test"),
                cause: Cause::Outside(
                    External::new("test", "cds-door", "journey-cdsq-words").unwrap(),
                ),
                run: None,
                key: IdempotencyKey::new("real-cds/journey-cdsq-words").unwrap(),
            },
        );
        env4.parts = Some(&parts);
        env4.tools = Some(&tools);
        env4.cdsq = Some(cdsq_dir);
        let outcome4 = cgs::kit::run(&journey, &ord4, &env4).unwrap();
        assert_eq!(outcome4.state, OrderState::Made);
        let at4 = outcome4.creations[0];
        let chain4 = cgs::store::Store::chain_of(&store, at4.creation, at4.version)
            .unwrap()
            .unwrap();
        let hdr4 = chain4
            .step
            .iter()
            .filter_map(|s| match s {
                cgs::chain::Step::Check { checks, .. } => Some(checks),
                _ => None,
            })
            .flatten()
            .find(|c| c.check == "cdsq.page.header-place")
            .unwrap();
        assert!(
            !hdr4.passed && hdr4.effective_status() == cgs::reason::CheckStatus::Unproven,
            "cdsq.page.header-place must stay unproven when overridden by order.words: {hdr4:?}"
        );
    }
}

#[test]
fn line_entries_and_orders_resolve_through_real_cds_and_run() {
    let Some(cds_bin) = std::env::var_os("CDS_DOOR_BIN") else {
        eprintln!("skipped: set CDS_DOOR_BIN and CDS_PIECES_DIR to test line/entries via cds");
        return;
    };
    let Some(pieces_dir) = std::env::var_os("CDS_PIECES_DIR") else {
        eprintln!("skipped: set CDS_DOOR_BIN and CDS_PIECES_DIR to test line/entries via cds");
        return;
    };
    let cds_path = Path::new(&cds_bin);
    let pieces_path = Path::new(&pieces_dir);
    if !cds_path.is_file() || !pieces_path.is_dir() {
        eprintln!("skipped: CDS_DOOR_BIN or CDS_PIECES_DIR does not exist");
        return;
    }

    let tmp = crate::common::temp_dir("line-cds-door");
    // Copy only cdsa and journey.funnel's category repos to tmp/pieces (skipping cds/target).
    let copied_pieces = tmp.join("pieces");
    std::fs::create_dir_all(&copied_pieces).unwrap();
    for item in std::fs::read_dir(pieces_path).unwrap() {
        let item = item.unwrap();
        let name = item.file_name();
        if name == "cds" {
            continue;
        }
        if item.path().is_dir() {
            let cp_status = Command::new("cp")
                .args(["-a"])
                .arg(item.path())
                .arg(copied_pieces.join(&name))
                .output()
                .unwrap();
            assert!(cp_status.status.success(), "cp -a {name:?} failed");
        }
    }

    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let line_entries = repo_root.join("line/entries");
    for entry in std::fs::read_dir(&line_entries).unwrap() {
        let entry = entry.unwrap();
        let piece_name = entry.file_name();
        let src_entries = entry.path().join("entries");
        if src_entries.is_dir() {
            let dst_entries = copied_pieces.join(&piece_name).join("entries");
            let cp_ent = Command::new("cp")
                .args(["-a"])
                .arg(format!("{}/.", src_entries.display()))
                .arg(&dst_entries)
                .output()
                .unwrap();
            assert!(
                cp_ent.status.success(),
                "copying {:?} entries failed",
                piece_name
            );
            let piece_repo = copied_pieces.join(&piece_name);
            let git_add = Command::new("git")
                .args(["-C", piece_repo.to_str().unwrap(), "add", "entries"])
                .output()
                .unwrap();
            assert!(
                git_add.status.success(),
                "git add entries failed for {piece_name:?}: {}",
                String::from_utf8_lossy(&git_add.stderr)
            );
            let git_commit = Command::new("git")
                .args([
                    "-C",
                    piece_repo.to_str().unwrap(),
                    "-c",
                    "user.name=Test",
                    "-c",
                    "user.email=test@example.invalid",
                    "commit",
                    "-m",
                    "test line entries overlay",
                ])
                .output()
                .unwrap();
            assert!(
                git_commit.status.success(),
                "git commit entries failed for {piece_name:?}: {}",
                String::from_utf8_lossy(&git_commit.stderr)
            );
        }
    }

    let store = FsStore::new(tmp.join("store"));
    let sink = MemorySink::default();
    let door = CommandDoor::new(cds_path).with_pieces(&copied_pieces);
    let parts = crate::common::default_parts(&tmp);
    let tools = default_tools();
    let journey = Journey;
    let cdsq_dir = pieces_path.join("cdsq");

    let mut line_order_paths: Vec<_> = std::fs::read_dir(repo_root.join("line/orders"))
        .unwrap()
        .filter_map(|e| e.ok().map(|x| x.path()))
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("json"))
        .collect();
    line_order_paths.sort();
    assert_eq!(line_order_paths.len(), 5, "expected 5 line/orders files");

    for path in line_order_paths {
        let raw = std::fs::read(&path).unwrap();
        let ord: Order = serde_json::from_slice(&raw).unwrap();
        let mut env = Env::new(
            &store,
            &sink,
            &door,
            Context {
                actor: Actor::rule("cgs.j.test"),
                cause: Cause::Outside(External::new("test", "line-cds", "order").unwrap()),
                run: None,
                key: IdempotencyKey::new(&format!("line-cds/{}", ord.order)).unwrap(),
            },
        );
        env.parts = Some(&parts);
        env.tools = Some(&tools);
        if cdsq_dir.join("checks/journey.toml").is_file() {
            env.cdsq = Some(cdsq_dir.clone());
        }
        let outcome = cgs::kit::run(&journey, &ord, &env)
            .unwrap_or_else(|e| panic!("{}: {e:?}", path.display()));
        assert_eq!(
            outcome.state,
            OrderState::Made,
            "{} failed: {outcome:#?}",
            path.display()
        );
    }
}
