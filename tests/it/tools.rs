use std::collections::BTreeMap;
use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::process::Command;

use cgs::kit::{Check, Generator, Made, Make};
use cgs::noun::Declaration;
use cgs::store::{OrderState, Store as _, VersionQuery};
use cgs::tools::{CliTools, ToolCatalog};
use cgsj::generator::{Journey, TOOL_OWN_TOML, TOOLS_DEFAULT_TOML};
use serde_json::{Value, json};

use crate::common::{World, door_with_entries, load_bundle_door, make_order, temp_dir};

struct TwoToolJourney {
    alt_toml: &'static str,
}

impl Generator for TwoToolJourney {
    fn declaration(&self) -> Declaration {
        Journey.declaration()
    }

    fn corrects_itself(&self) -> bool {
        Journey.corrects_itself()
    }

    fn uses(&self) -> cgs::Result<Option<cgs::descriptions::Uses>> {
        Journey.uses()
    }

    fn tools(&self) -> cgs::Result<Option<ToolCatalog>> {
        ToolCatalog::from_texts(
            TOOLS_DEFAULT_TOML,
            &[("own", TOOL_OWN_TOML), ("alt", self.alt_toml)],
        )
        .map(Some)
    }

    fn checks(&self) -> Vec<Box<dyn Check>> {
        Journey.checks()
    }

    fn assemble(&self, make: &Make<'_>) -> cgs::Result<Made> {
        Journey.assemble(make)
    }
}

fn minimal_brief() -> Value {
    json!({
        "title": "Tool kitchen check",
        "summary": "Verify journey.funnel renders through make.tool without src knowing tool names.",
        "actor": "Evaluator",
        "goal": "Done",
        "steps": [{
            "id": "start",
            "title": "Start trial",
            "stage": "arrive",
            "copy": ["First paragraph."],
            "exits": [{ "id": "leave", "label": "Leave", "kind": "abandon" }]
        }],
        "rights": {
            "holder": "House",
            "license": "CC-BY-4.0",
            "territories": ["001"],
            "audience": "general"
        }
    })
}

fn write_alt_tool_script(dir: &std::path::Path) -> std::path::PathBuf {
    let prog = dir.join("cgsj-alt");
    std::fs::write(
        &prog,
        r###"#!/usr/bin/env python3
import json, pathlib, sys

if sys.argv[1] == "facts":
    print(json.dumps({"name": "alt", "version": "0.1.0"}))
    sys.exit(0)

if sys.argv[1] == "build":
    plan_path = pathlib.Path(sys.argv[sys.argv.index("--plan") + 1])
    out_dir = pathlib.Path(sys.argv[sys.argv.index("--out") + 1])
    out_dir.mkdir(parents=True, exist_ok=True)
    payload = json.loads(plan_path.read_text(encoding="utf-8"))
    plan = payload["plan"]
    (out_dir / "journey.json").write_text(json.dumps(plan, indent=2) + "\n", encoding="utf-8")
    md_lines = []
    if plan.get("brandHeader"):
        md_lines.extend([f"*{plan['brandHeader']}*", ""])
    md_lines.extend([
        f"# {plan['title']}",
        "",
        plan["summary"],
        "",
        "Rendered by invented tool alt.",
        "",
        "## Journey overview",
        "",
        f"- Actor: {plan['actor']}",
        f"- Goal: {plan['goal']}",
        f"- Flow: scope `{plan['scope']}`, ordering `{plan['ordering']}`, progress-cue `{plan['progressCue']}`, backtracking `{plan['backtracking']}`, persistence `{plan['persistence']}`",
        "",
    ])
    step_line = len(md_lines) + 1
    md_lines.extend([
        f"## {plan['steps'][0]['title']} [Step 1/1]",
        "",
        "First paragraph.",
        "",
    ])
    exit_line = len(md_lines) + 1
    md_lines.append("- Exit [leave]: Leave (abandon)")
    if plan.get("brandFooter"):
        md_lines.extend(["", "---", "", f"*{plan['brandFooter']}*"])
    md_lines.append("")
    md = "\n".join(md_lines)
    (out_dir / "journey.md").write_text(md, encoding="utf-8")
    marks = [
        {"id": "step", "kind": "place", "position": step_line, "length": 1, "words": plan["title"]},
        {"id": "choice", "kind": "place", "position": "none", "length": 0, "words": "no choices in journey"},
        {"id": "exit", "kind": "place", "position": exit_line, "length": 1, "words": "Leave"},
        {"id": "step:start", "kind": "place", "position": step_line, "length": 2, "words": plan["steps"][0]["title"]},
        {"id": "exit:leave", "kind": "place", "position": exit_line, "length": 1, "words": "Leave"},
    ]
    (out_dir / "result.json").write_text(json.dumps({
        "jsonPath": "journey.json",
        "markdownPath": "journey.md",
        "marks": marks,
    }), encoding="utf-8")
    sys.exit(0)

sys.exit(2)
"###,
    )
    .unwrap();
    std::fs::set_permissions(&prog, std::fs::Permissions::from_mode(0o755)).unwrap();
    prog
}

#[test]
fn own_tool_binary_answers_facts_and_refuses_symlinks() {
    let bin = env!("CARGO_BIN_EXE_cgsj-own");
    let facts_out = Command::new(bin).arg("facts").output().unwrap();
    assert!(
        facts_out.status.success(),
        "cgsj-own facts failed: {}",
        String::from_utf8_lossy(&facts_out.stderr)
    );
    let facts: Value = serde_json::from_slice(&facts_out.stdout).unwrap();
    assert_eq!(facts["name"], json!("own"));
    assert_eq!(facts["version"], json!("0.1.0"));

    let work = temp_dir("cgsj-own-symlink");
    let real_plan = work.join("real-plan.json");
    std::fs::write(&real_plan, b"{}").unwrap();
    let link_plan = work.join("link-plan.json");
    symlink(&real_plan, &link_plan).unwrap();

    let out_dir = work.join("out");
    std::fs::create_dir_all(&out_dir).unwrap();
    let plan_link_res = Command::new(bin)
        .args(["build", "--plan"])
        .arg(&link_plan)
        .arg("--out")
        .arg(&out_dir)
        .output()
        .unwrap();
    assert!(
        !plan_link_res.status.success(),
        "cgsj-own must refuse symlink --plan"
    );

    let real_out = work.join("real-out");
    std::fs::create_dir_all(&real_out).unwrap();
    let link_out = work.join("link-out");
    symlink(&real_out, &link_out).unwrap();
    let out_link_res = Command::new(bin)
        .args(["build", "--plan"])
        .arg(&real_plan)
        .arg("--out")
        .arg(&link_out)
        .output()
        .unwrap();
    assert!(
        !out_link_res.status.success(),
        "cgsj-own must refuse symlink --out"
    );

    // Pre-existing symlink at <out>/journey.md pointing outside --out must also be refused.
    let valid_plan_path = work.join("valid-plan.json");
    let valid_plan = cgsj::render::JourneyToolPlan {
        contract: cgs::CONTRACT,
        kind: "journey.funnel".to_owned(),
        plan: cgsj::plan::JourneyPlan {
            contract: cgs::CONTRACT,
            kind: "journey.funnel".to_owned(),
            rough: false,
            title: "Symlink guard check".to_owned(),
            subtitle: None,
            summary: "Verifies pre-existing output file symlink rejection.".to_owned(),
            slug: None,
            author: None,
            date: None,
            tags: Vec::new(),
            frontmatter: false,
            language: Some("en".to_owned()),
            actor: "Tester".to_owned(),
            trigger: None,
            goal: "Safe write".to_owned(),
            scope: "flow".to_owned(),
            ordering: "sequential".to_owned(),
            progress_cue: "none".to_owned(),
            backtracking: "free".to_owned(),
            persistence: "session".to_owned(),
            prerequisites: Vec::new(),
            time_budget_minutes: None,
            abandon_rule: vec!["quiet".to_owned()],
            character: Vec::new(),
            signature: None,
            never: Vec::new(),
            steps: vec![cgsj::plan::PlannedStep {
                id: "s1".to_owned(),
                title: "Step one".to_owned(),
                stage: "arrive".to_owned(),
                channel: "web".to_owned(),
                user_action: None,
                system_response: None,
                required: "required".to_owned(),
                when: None,
                estimated_minutes: None,
                mindset: None,
                feeling: None,
                copy: Vec::new(),
                web_page: None,
                visuals: Vec::new(),
                choices: Vec::new(),
                exits: Vec::new(),
            }],
            parts: Vec::new(),
            omitted_parts: Vec::new(),
            inputs: Vec::new(),
            design: json!({}),
            words: Vec::new(),
            brand_header: None,
            brand_footer: None,
        },
        style: cgsj::render::RenderStyle {
            paragraph_gap_lines: 1.0,
            navigation: "none".to_owned(),
            grouping: "whitespace".to_owned(),
            destructive_guard: "confirm-dialog".to_owned(),
            motion_transition: "cut".to_owned(),
            motion_stillness: "brief".to_owned(),
            heading_case: cgs_tone::HeadingCase::Sentence,
        },
    };
    std::fs::write(
        &valid_plan_path,
        serde_json::to_vec_pretty(&valid_plan).unwrap(),
    )
    .unwrap();
    let outside_target = work.join("outside-sentinel.txt");
    std::fs::write(&outside_target, b"DO NOT OVERWRITE").unwrap();
    let guarded_out = work.join("guarded-out");
    std::fs::create_dir_all(&guarded_out).unwrap();
    symlink(&outside_target, guarded_out.join("journey.md")).unwrap();
    let md_link_res = Command::new(bin)
        .args(["build", "--plan"])
        .arg(&valid_plan_path)
        .arg("--out")
        .arg(&guarded_out)
        .output()
        .unwrap();
    assert!(
        !md_link_res.status.success(),
        "cgsj-own must refuse pre-existing symlink at <out>/journey.md"
    );
    assert_eq!(
        std::fs::read(&outside_target).unwrap(),
        b"DO NOT OVERWRITE",
        "symlink target outside --out must remain untouched"
    );
}

#[test]
fn order_selecting_own_tool_records_tool_ref_in_chain() {
    let world = World::new("tool-own");
    let door = load_bundle_door(&world.root, &door_with_entries(BTreeMap::new()));
    let mut ord = make_order(minimal_brief());
    ord.tool = Some("own".to_owned());

    let out = cgs::kit::run(&Journey, &ord, &world.env(&ord, &door)).unwrap();
    assert_eq!(out.state, OrderState::Made, "{out:#?}");
    assert_eq!(out.tool.as_ref().map(|t| t.name.as_str()), Some("own"));
    let chain_toml = std::fs::read_to_string(
        world
            .root
            .join("store/works")
            .join(out.work.as_deref().unwrap())
            .join("versions/1/chain.toml"),
    )
    .unwrap();
    assert!(
        chain_toml.contains("own"),
        "expected tool ref own in chain.toml:\n{chain_toml}"
    );
}

#[test]
fn second_invented_tool_works_without_src_knowledge_and_handles_candidates() {
    const ALT_TOML: &str = r#"contract = 1
name = "alt"
version = "0.1.0"
license = "MIT"
state = "ready"
needs = []
kinds = ["journey.funnel"]

[uses.further]

[uses.less_far]
"ui.grouping" = "alt renderer ignores card grouping"
"#;

    let world = World::new("tool-alt");
    let alt_prog = write_alt_tool_script(&world.root);
    let tools = CliTools::new()
        .with_letter("j")
        .with_program("own", env!("CARGO_BIN_EXE_cgsj-own"))
        .with_program("alt", alt_prog);

    let ui_entries = BTreeMap::from([(
        "ui".to_owned(),
        json!({
            "piece": "cdsu",
            "commit": "5555555555555555555555555555555555555555",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000005",
            "asked": "cards-ui",
            "resolved": "cards-ui",
            "about": "Cards UI",
            "state": "agreed",
            "fields": [
                { "id": "grouping", "value": "cards" },
                { "id": "navigation", "value": "none" }
            ],
            "words": [],
            "examples": [],
            "references": {}
        }),
    )]);
    let door = load_bundle_door(&world.root, &door_with_entries(ui_entries));
    let two_tool = TwoToolJourney { alt_toml: ALT_TOML };

    // 1. Single explicit tool = "alt" runs the invented tool and drops ui.grouping via uses.less_far.
    let mut ord_alt = make_order(minimal_brief());
    ord_alt.tool = Some("alt".to_owned());
    let mut env_alt = world.env(&ord_alt, &door);
    env_alt.tools = Some(&tools);

    let out_alt = cgs::kit::run(&two_tool, &ord_alt, &env_alt).unwrap();
    assert_eq!(out_alt.state, OrderState::Made, "{out_alt:#?}");
    assert_eq!(out_alt.tool.as_ref().map(|t| t.name.as_str()), Some("alt"));
    assert!(
        out_alt
            .not_followed
            .iter()
            .any(|n| n.category == "ui" && n.field == "grouping"),
        "expected ui.grouping in not_followed via alt's [uses.less_far]: {:?}",
        out_alt.not_followed
    );
    let md_alt = std::fs::read_to_string(
        world
            .root
            .join("store/works")
            .join(out_alt.work.as_deref().unwrap())
            .join("versions/1/journey.md"),
    )
    .unwrap();
    assert!(
        md_alt.contains("Rendered by invented tool alt."),
        "expected invented alt output, got:\n{md_alt}"
    );
    let chain_alt = cgs::store::Store::chain_of(
        &world.store,
        out_alt.creations[0].creation,
        out_alt.creations[0].version,
    )
    .unwrap()
    .unwrap();
    let ui_used: Vec<String> = chain_alt
        .step
        .iter()
        .filter_map(|s| match s {
            cgs::chain::Step::Design { entries, .. } => Some(entries),
            _ => None,
        })
        .flatten()
        .filter(|e| e.kind == "entry" && e.part == "ui")
        .flat_map(|e| e.fields_used.clone())
        .collect();
    assert!(
        !ui_used.iter().any(|f| f == "grouping"),
        "ui.grouping must be excluded from fields_used under alt: {ui_used:?}"
    );

    // 2. Comparing tools = ["own", "alt"] with candidates = 2 produces two distinct candidates.
    let mut ord_cmp = make_order(minimal_brief());
    ord_cmp.tools = vec!["own".to_owned(), "alt".to_owned()];
    ord_cmp.candidates = Some(2);
    let mut env_cmp = world.env(&ord_cmp, &door);
    env_cmp.tools = Some(&tools);

    let out_cmp = cgs::kit::run(&two_tool, &ord_cmp, &env_cmp).unwrap();
    assert_eq!(out_cmp.state, OrderState::NeedsChoice, "{out_cmp:#?}");
    assert_eq!(out_cmp.candidates.len(), 2, "{out_cmp:#?}");
    let mut mds = Vec::new();
    for c in &out_cmp.candidates {
        let info = world
            .store
            .info(c.creation, VersionQuery::Version(c.version))
            .unwrap();
        let md_out = info
            .outputs
            .iter()
            .find(|o| o.descriptor.media_type == "text/markdown")
            .unwrap();
        let md = String::from_utf8(
            world
                .store
                .read_blob(&md_out.descriptor.digest, 0, None)
                .unwrap(),
        )
        .unwrap();
        mds.push(md);
    }
    assert!(
        mds.iter()
            .any(|m| m.contains("Rendered by invented tool alt.")),
        "expected one candidate rendered by alt: {mds:#?}"
    );
    assert!(
        mds.iter().any(|m| !m.contains("Rendered by invented tool alt.") && m.contains("- Abandon rule:")),
        "expected one candidate rendered by own: {mds:#?}"
    );
}

#[test]
fn tool_less_far_clears_pre_and_post_compile_not_followed_and_defers_checks() {
    const MIN_TOML: &str = r#"contract = 1
name = "altmin"
version = "0.1.0"
license = "MIT"
state = "ready"
needs = []
kinds = ["journey.funnel"]

[uses.further]

[uses.less_far]
"ui.grouping" = "ignores grouping"
"image.aspect" = "ignores aspect"
"journey.stage" = "ignores cdsj part stage"
"tone.heading-case" = "keeps raw heading case"
"brand.display-name" = "omits brand display-name"
"page.header-place" = "omits header strip"
"journey.progress-cue" = "omits progress cue"
"journey.never" = "omits safeguards list"
"#;

    let world = World::new("tool-less-far-all");
    let min_prog = world.root.join("cgsj-altmin");
    std::fs::write(
        &min_prog,
        r###"#!/usr/bin/env python3
import json, pathlib, sys

if sys.argv[1] == "facts":
    print(json.dumps({"name": "altmin", "version": "0.1.0"}))
    sys.exit(0)

if sys.argv[1] == "build":
    plan_path = pathlib.Path(sys.argv[sys.argv.index("--plan") + 1])
    out_dir = pathlib.Path(sys.argv[sys.argv.index("--out") + 1])
    out_dir.mkdir(parents=True, exist_ok=True)
    payload = json.loads(plan_path.read_text(encoding="utf-8"))
    plan = payload["plan"]
    (out_dir / "journey.json").write_text(json.dumps(plan, indent=2) + "\n", encoding="utf-8")
    # Deliberately omit header strip, safeguards, progress-cue suffix, and use lowercase heading.
    md_lines = [
        "# raw mixed title",
        "",
        plan["summary"],
        "",
        "## Journey overview",
        "",
        f"- Actor: {plan['actor']}",
        f"- Goal: {plan['goal']}",
        f"- Flow: scope `{plan['scope']}`, ordering `{plan['ordering']}`, progress-cue `{plan['progressCue']}`, backtracking `{plan['backtracking']}`, persistence `{plan['persistence']}`",
        "",
        "## raw step title",
        "",
        "First paragraph.",
        "",
        "- Exit [leave]: Leave (abandon)",
    ]
    if plan.get("brandFooter"):
        md_lines.extend(["", "---", "", f"*{plan['brandFooter']}*"])
    md_lines.append("")
    (out_dir / "journey.md").write_text("\n".join(md_lines), encoding="utf-8")
    marks = [
        {"id": "step", "kind": "place", "position": 11, "length": 1, "words": "raw step title"},
        {"id": "choice", "kind": "place", "position": "none", "length": 0, "words": "no choices in journey"},
        {"id": "exit", "kind": "place", "position": 15, "length": 1, "words": "Leave"},
        {"id": "step:start", "kind": "place", "position": 11, "length": 2, "words": "raw step title"},
        {"id": "exit:leave", "kind": "place", "position": 15, "length": 1, "words": "Leave"},
    ]
    (out_dir / "result.json").write_text(json.dumps({
        "jsonPath": "journey.json",
        "markdownPath": "journey.md",
        "marks": marks,
    }), encoding="utf-8")
    sys.exit(0)

sys.exit(2)
"###,
    )
    .unwrap();
    std::fs::set_permissions(&min_prog, std::fs::Permissions::from_mode(0o755)).unwrap();

    let tools = CliTools::new()
        .with_letter("j")
        .with_program("own", env!("CARGO_BIN_EXE_cgsj-own"))
        .with_program("altmin", min_prog);

    let entries = BTreeMap::from([
        (
            "brand".to_owned(),
            json!({
                "piece": "cdsb",
                "commit": "2222222222222222222222222222222222222222",
                "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000001",
                "asked": "house",
                "resolved": "house",
                "about": "House",
                "state": "agreed",
                "fields": [
                    { "id": "display-name", "value": "Harbor House" }
                ],
                "words": [],
                "examples": [],
                "references": {}
            }),
        ),
        (
            "page".to_owned(),
            json!({
                "piece": "cdsp",
                "commit": "6666666666666666666666666666666666666666",
                "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000006",
                "asked": "hdr-page",
                "resolved": "hdr-page",
                "about": "Header page",
                "state": "agreed",
                "fields": [
                    { "id": "header-place", "value": "full-width" }
                ],
                "words": [],
                "examples": [],
                "references": {}
            }),
        ),
        (
            "ui".to_owned(),
            json!({
                "piece": "cdsu",
                "commit": "5555555555555555555555555555555555555555",
                "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000005",
                "asked": "bad-ui",
                "resolved": "bad-ui",
                "about": "Unsupported grouping pre-compile",
                "state": "agreed",
                "fields": [
                    { "id": "grouping", "value": "bands" }
                ],
                "words": [],
                "examples": [],
                "references": {}
            }),
        ),
        (
            "image".to_owned(),
            json!({
                "piece": "cdsi",
                "commit": "7777777777777777777777777777777777777777",
                "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000007",
                "asked": "pic",
                "resolved": "pic",
                "about": "Aspect without image part",
                "state": "agreed",
                "fields": [
                    { "id": "aspect", "value": "16:9" }
                ],
                "words": [],
                "examples": [],
                "references": {}
            }),
        ),
        (
            "journey".to_owned(),
            json!({
                "piece": "cdsj",
                "commit": "3333333333333333333333333333333333333333",
                "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000003",
                "asked": "j-parts",
                "resolved": "j-parts",
                "about": "Journey fields suppressed by less_far",
                "state": "agreed",
                "fields": [
                    { "id": "progress-cue", "value": "bar" },
                    { "id": "never", "value": ["never say oops"] }
                ],
                "parts": [
                    {
                        "id": "other-step",
                        "about": "Unmatched",
                        "fields": [{ "id": "stage", "value": "discover" }]
                    }
                ],
                "words": [],
                "examples": [],
                "references": {}
            }),
        ),
        (
            "tone".to_owned(),
            json!({
                "piece": "cdst",
                "commit": "8888888888888888888888888888888888888888",
                "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000008",
                "asked": "upper-tone",
                "resolved": "upper-tone",
                "about": "Upper tone",
                "state": "agreed",
                "fields": [
                    { "id": "heading-case", "value": "upper" }
                ],
                "words": [],
                "examples": [],
                "references": {}
            }),
        ),
    ]);

    let door = load_bundle_door(&world.root, &door_with_entries(entries));
    struct MinToolJourney;
    impl Generator for MinToolJourney {
        fn declaration(&self) -> Declaration {
            Journey.declaration()
        }
        fn corrects_itself(&self) -> bool {
            Journey.corrects_itself()
        }
        fn uses(&self) -> cgs::Result<Option<cgs::descriptions::Uses>> {
            Journey.uses()
        }
        fn tools(&self) -> cgs::Result<Option<ToolCatalog>> {
            ToolCatalog::from_texts(
                TOOLS_DEFAULT_TOML,
                &[("own", TOOL_OWN_TOML), ("altmin", MIN_TOML)],
            )
            .map(Some)
        }
        fn checks(&self) -> Vec<Box<dyn Check>> {
            Journey.checks()
        }
        fn assemble(&self, make: &Make<'_>) -> cgs::Result<Made> {
            Journey.assemble(make)
        }
    }

    let mut ord = make_order(minimal_brief());
    ord.tool = Some("altmin".to_owned());
    let mut env = world.env(&ord, &door);
    env.tools = Some(&tools);

    let out = cgs::kit::run(&MinToolJourney, &ord, &env).unwrap();
    assert_eq!(out.state, OrderState::Made, "{out:#?}");

    for (cat, field) in [
        ("ui", "grouping"),
        ("image", "aspect"),
        ("journey", "stage"),
        ("tone", "heading-case"),
        ("brand", "display-name"),
        ("page", "header-place"),
        ("journey", "progress-cue"),
        ("journey", "never"),
    ] {
        assert!(
            out.not_followed
                .iter()
                .any(|nf| nf.category == cat && nf.field == field),
            "expected {cat}.{field} in not_followed: {:?}",
            out.not_followed
        );
    }

    let at = out.creations[0];
    let chain = cgs::store::Store::chain_of(&world.store, at.creation, at.version)
        .unwrap()
        .unwrap();
    let check_entries: Vec<_> = chain
        .step
        .iter()
        .filter_map(|s| match s {
            cgs::chain::Step::Check { checks, .. } => Some(checks),
            _ => None,
        })
        .flatten()
        .collect();
    for cid in [
        "j.tone_heading_case",
        "j.brand_header_text",
        "j.header_place",
        "j.progress_cue",
        "j.journey_rules",
    ] {
        let entry = check_entries.iter().find(|c| c.check == cid).unwrap();
        assert_eq!(
            entry.effective_status(),
            cgs::reason::CheckStatus::Unproven,
            "check {cid} must be Unproven under uses.less_far: {entry:?}"
        );
    }
}
