use std::collections::{BTreeMap, BTreeSet};

use cgs::descriptions::Uses;
use cgs::store::{OrderState, Store as _};
use cgsj::generator::{Journey, USES_TOML};
use cgsj::style::{NEUTRAL_DESCRIPTION, ResolvedJourneyStyle};
use serde_json::{Value, json};

use crate::common::{World, door_with_entries, load_bundle_door, make_order, run_with_door};

fn full_entries() -> BTreeMap<String, Value> {
    let brand_entry = json!({
        "piece": "cdsb",
        "commit": "2222222222222222222222222222222222222222",
        "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000001",
        "asked": "house",
        "resolved": "house",
        "about": "House brand",
        "state": "agreed",
        "fields": [
            { "id": "mark-form", "value": "wordmark" },
            { "id": "display-name", "value": "Harbor House" },
            { "id": "slogan", "value": "Built to trace" },
            { "id": "short-name", "value": "Harbor" }
        ],
        "words": [],
        "examples": [],
        "references": {}
    });
    let mut m = BTreeMap::new();
    m.insert("brand".to_owned(), brand_entry.clone());
    m.insert(
        "look".to_owned(),
        json!({
            "piece": "cdsl",
            "commit": "9999999999999999999999999999999999999999",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000002",
            "asked": "editorial-light",
            "resolved": "editorial-light",
            "about": "Editorial light look",
            "state": "agreed",
            "fields": [
                { "id": "brand", "value": "house" },
                { "id": "ground", "value": "#FFFFFF" },
                { "id": "radius", "value": 6 }
            ],
            "words": [],
            "examples": [],
            "references": { "house": brand_entry }
        }),
    );
    m.insert(
        "journey".to_owned(),
        json!({
            "piece": "cdsj",
            "commit": "3333333333333333333333333333333333333333",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000003",
            "asked": "proof-first",
            "resolved": "proof-first",
            "about": "Proof-first self-hosted onboarding",
            "state": "agreed",
            "fields": [
                { "id": "character", "value": ["brisk", "forgiving"] },
                { "id": "signature", "value": "Working output before asking for email." },
                { "id": "never", "value": ["gate the trial behind sign-up"] },
                { "id": "actor", "value": "Developer arriving from docs" },
                { "id": "trigger", "value": "Follows Try Now link" },
                { "id": "goal", "value": "Exports working workspace" },
                { "id": "scope", "value": "flow" },
                { "id": "ordering", "value": "sequential" },
                { "id": "progress-cue", "value": "steps" },
                { "id": "backtracking", "value": "free" },
                { "id": "persistence", "value": "session" },
                { "id": "prerequisites", "value": ["modern browser"] },
                { "id": "time-budget", "value": 10 },
                { "id": "abandon-rule", "value": ["save-link"] }
            ],
            "parts": [
                {
                    "id": "land",
                    "about": "Open live sandbox",
                    "fields": [
                        { "id": "stage", "value": "discover" },
                        { "id": "channel", "value": "web" },
                        { "id": "user-action", "value": "Pick prefilled sample" },
                        { "id": "system-response", "value": "Live workspace opens" },
                        { "id": "required", "value": "required" },
                        { "id": "when", "value": "entry link opened" },
                        { "id": "choices", "value": ["Run sample -> arrive"] },
                        { "id": "exits", "value": ["Read docs"] },
                        { "id": "mindset", "value": "Must I sign up first?" },
                        { "id": "feeling", "value": "reassured" }
                    ]
                },
                {
                    "id": "arrive",
                    "about": "Keep or export workspace",
                    "fields": [
                        { "id": "stage", "value": "arrive" },
                        { "id": "channel", "value": "web" },
                        { "id": "user-action", "value": "Export copy" },
                        { "id": "system-response", "value": "Archive downloaded" },
                        { "id": "required", "value": "required" },
                        { "id": "feeling", "value": "delighted" }
                    ]
                }
            ],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );
    m.insert(
        "ui".to_owned(),
        json!({
            "piece": "cdsu",
            "commit": "4444444444444444444444444444444444444444",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000004",
            "asked": "docs-ui",
            "resolved": "docs-ui",
            "about": "Docs UI",
            "state": "agreed",
            "fields": [
                { "id": "navigation", "value": "sidebar" },
                { "id": "grouping", "value": "dividers" },
                { "id": "destructive-guard", "value": "confirm-dialog" },
                { "id": "density", "value": "comfortable" }
            ],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );
    m.insert(
        "motion".to_owned(),
        json!({
            "piece": "cdsm",
            "commit": "5555555555555555555555555555555555555555",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000005",
            "asked": "crisp-ui",
            "resolved": "crisp-ui",
            "about": "Crisp UI motion",
            "state": "agreed",
            "fields": [
                { "id": "transition", "value": "slide" },
                { "id": "stillness", "value": "measured" },
                { "id": "easing", "value": "ease-out" }
            ],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );
    m.insert(
        "page".to_owned(),
        json!({
            "piece": "cdsp",
            "commit": "6666666666666666666666666666666666666666",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000006",
            "asked": "web-flow",
            "resolved": "web-flow",
            "about": "Web flow page",
            "state": "agreed",
            "fields": [
                { "id": "header-place", "value": "full-width" },
                { "id": "header-content", "value": ["document-title", "author", "date"] },
                { "id": "footer-place", "value": "full-width" },
                { "id": "footer-content", "value": ["copyright", "date"] },
                { "id": "paragraph-gap", "value": 2 },
                { "id": "columns", "value": 2 }
            ],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );
    m.insert(
        "image".to_owned(),
        json!({
            "piece": "cdsi",
            "commit": "7777777777777777777777777777777777777777",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000007",
            "asked": "editorial-fig",
            "resolved": "editorial-fig",
            "about": "Clean diagram figure",
            "state": "agreed",
            "fields": [
                { "id": "aspect", "value": "16:9" },
                { "id": "text-in-image", "value": "none" }
            ],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );
    m.insert(
        "tone".to_owned(),
        json!({
            "piece": "cdst",
            "commit": "8888888888888888888888888888888888888888",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000008",
            "asked": "plain-english",
            "resolved": "plain-english",
            "about": "Plain direct English",
            "state": "agreed",
            "fields": [
                { "id": "language-tag", "value": "en-GB" },
                { "id": "prefer-words", "value": ["utilize -> use"] },
                { "id": "heading-case", "value": "title-ap" },
                { "id": "formality", "value": "neutral" }
            ],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );
    m
}

#[test]
fn neutral_fallback_resolves_when_entries_empty() {
    let style = ResolvedJourneyStyle::resolve(&BTreeMap::new(), &[]);
    assert_eq!(style.description_name, NEUTRAL_DESCRIPTION);
    assert!(style.used_fields.is_empty());
    assert!(style.not_followed.is_empty());
}

#[test]
fn uses_toml_matches_every_followed_field_and_reports_unfollowed() {
    let uses = Uses::from_toml(USES_TOML).unwrap();
    let entries = full_entries();
    let world = World::new("uses-match");
    let door = load_bundle_door(&world.root, &door_with_entries(entries));

    // Order with empty steps: cdsj parts seed the funnel steps!
    let ord = make_order(json!({
        "title": "How to utilize the sandbox",
        "summary": "Users can utilize the live sandbox immediately.",
        "author": "Docs Team",
        "date": "2027-01-04",
        "steps": [],
        "rights": {
            "holder": "House",
            "license": "CC-BY-4.0",
            "territories": ["001"],
            "audience": "general"
        }
    }));
    let out = cgs::kit::run(&Journey, &ord, &world.env(&ord, &door)).unwrap();
    assert_eq!(out.state, OrderState::Made, "{out:#?}");

    // Unfollowed fields (brand.mark-form, look.ground, look.radius, ui.density, motion.easing,
    // page.columns, tone.formality) and shadowed look.brand must appear in not_followed.
    let nf_keys: BTreeSet<(String, String)> = out
        .not_followed
        .iter()
        .map(|nf| (nf.category.clone(), nf.field.clone()))
        .collect();
    for expected in [
        ("brand", "mark-form"),
        ("look", "brand"),
        ("look", "ground"),
        ("ui", "density"),
        ("motion", "easing"),
        ("page", "columns"),
        ("tone", "formality"),
    ] {
        assert!(
            nf_keys.contains(&(expected.0.to_owned(), expected.1.to_owned())),
            "expected unfollowed {expected:?} in {nf_keys:?}"
        );
    }

    let at = out.creations[0];
    let chain = world
        .store
        .chain_of(at.creation, at.version)
        .unwrap()
        .unwrap();
    let used_by_cat: BTreeMap<String, Vec<String>> = chain
        .step
        .iter()
        .filter_map(|s| match s {
            cgs::chain::Step::Design { entries, .. } => Some(entries),
            _ => None,
        })
        .flatten()
        .filter(|e| e.kind == "entry")
        .map(|e| (e.part.clone(), e.fields_used.clone()))
        .collect();

    // Verify every followed field set in full_entries() is recorded in chain.toml fields_used
    // (except look.brand which is shadowed by top-level brand).
    let expected_used: BTreeMap<&str, Vec<&str>> = BTreeMap::from([
        ("brand", vec!["display-name", "slogan", "short-name"]),
        (
            "journey",
            vec![
                "character",
                "signature",
                "never",
                "actor",
                "trigger",
                "goal",
                "scope",
                "ordering",
                "progress-cue",
                "backtracking",
                "persistence",
                "prerequisites",
                "time-budget",
                "abandon-rule",
                "stage",
                "channel",
                "user-action",
                "system-response",
                "required",
                "when",
                "choices",
                "exits",
                "mindset",
                "feeling",
            ],
        ),
        ("ui", vec!["navigation", "grouping", "destructive-guard"]),
        ("motion", vec!["transition", "stillness"]),
        (
            "page",
            vec![
                "header-place",
                "header-content",
                "footer-place",
                "footer-content",
                "paragraph-gap",
            ],
        ),
        ("tone", vec!["language-tag", "prefer-words", "heading-case"]),
    ]);
    for (cat, fields) in expected_used {
        let got = used_by_cat
            .get(cat)
            .unwrap_or_else(|| panic!("missing fields_used for category {cat:?}: {used_by_cat:?}"));
        for f in fields {
            assert!(
                got.iter().any(|x| x == f),
                "expected {cat}.{f} in fields_used: {got:?}"
            );
        }
    }
    for (cat, fields) in &used_by_cat {
        let declared = uses.category.get(cat).unwrap();
        for f in fields {
            assert!(declared.contains_key(f), "undeclared {cat}.{f}");
        }
    }
    let info = world
        .store
        .info(at.creation, cgs::store::VersionQuery::Version(at.version))
        .unwrap();
    let md_bytes = world
        .store
        .read_blob(
            &info
                .outputs
                .iter()
                .find(|o| o.descriptor.media_type == "text/markdown")
                .unwrap()
                .descriptor
                .digest,
            0,
            None,
        )
        .unwrap();
    let md = String::from_utf8(md_bytes).unwrap();
    assert!(md.contains("Harbor House"));
    assert!(md.contains("Built to trace"));
    assert!(md.contains("## Steps"));
    assert!(md.contains("How to Use the Sandbox"));
    assert!(md.contains("Users can use the live sandbox immediately."));
    assert!(md.contains("Stage: discover"));
    assert!(md.contains("-> arrive"));
    let _ = uses;
}

#[test]
fn changing_each_followed_field_changes_output_and_person_words_win() {
    let entries_a = full_entries();
    let mut entries_b = full_entries();
    entries_b.get_mut("journey").unwrap()["fields"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .for_each(|f| match f["id"].as_str() {
            Some("character") => f["value"] = json!(["calm", "deliberate"]),
            Some("signature") => f["value"] = json!("Clear confirmation receipt at exit."),
            Some("never") => f["value"] = json!(["hide export options"]),
            Some("actor") => f["value"] = json!("Operations lead"),
            Some("trigger") => f["value"] = json!("Clicks Configure Workspace"),
            Some("goal") => f["value"] = json!("Workspace configured and exported"),
            Some("progress-cue") => f["value"] = json!("bar"),
            Some("backtracking") => f["value"] = json!("confirm"),
            Some("persistence") => f["value"] = json!("saved"),
            Some("prerequisites") => f["value"] = json!(["API token"]),
            Some("scope") => f["value"] = json!("episode"),
            Some("ordering") => f["value"] = json!("free"),
            Some("time-budget") => f["value"] = json!(15),
            Some("abandon-rule") => f["value"] = json!(["handoff"]),
            _ => {}
        });
    entries_b.get_mut("ui").unwrap()["fields"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .for_each(|f| match f["id"].as_str() {
            Some("navigation") => f["value"] = json!("none"),
            Some("grouping") => f["value"] = json!("cards"),
            Some("destructive-guard") => f["value"] = json!("type-to-confirm"),
            _ => {}
        });
    entries_b.get_mut("motion").unwrap()["fields"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .for_each(|f| match f["id"].as_str() {
            Some("transition") => f["value"] = json!("fade"),
            Some("stillness") => f["value"] = json!("dominant"),
            _ => {}
        });
    entries_b.get_mut("page").unwrap()["fields"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .for_each(|f| match f["id"].as_str() {
            Some("header-place") => f["value"] = json!("none"),
            Some("footer-place") => f["value"] = json!("none"),
            Some("paragraph-gap") => f["value"] = json!(1),
            _ => {}
        });
    entries_b.get_mut("tone").unwrap()["fields"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .for_each(|f| match f["id"].as_str() {
            Some("heading-case") => f["value"] = json!("upper"),
            Some("language-tag") => f["value"] = json!("en-US"),
            _ => {}
        });

    let ord = make_order(json!({
        "title": "Self-hosted trial funnel",
        "summary": "Developer tests the sandbox before registering.",
        "steps": [],
        "rights": { "holder": "House", "license": "CC-BY-4.0", "territories": ["001"], "audience": "general" }
    }));

    let world_a = World::new("style-a");
    let door_a = load_bundle_door(&world_a.root, &door_with_entries(entries_a.clone()));
    let (plan_a, md_a) = run_with_door(&ord, &door_a);

    let world_b = World::new("style-b");
    let door_b = load_bundle_door(&world_b.root, &door_with_entries(entries_b));
    let (plan_b, md_b) = run_with_door(&ord, &door_b);

    assert_ne!(plan_a["character"], plan_b["character"]);
    assert_ne!(plan_a["signature"], plan_b["signature"]);
    assert_ne!(plan_a["never"], plan_b["never"]);
    assert_ne!(plan_a["actor"], plan_b["actor"]);
    assert_ne!(plan_a["trigger"], plan_b["trigger"]);
    assert_ne!(plan_a["goal"], plan_b["goal"]);
    assert_ne!(plan_a["prerequisites"], plan_b["prerequisites"]);
    assert_ne!(plan_a["scope"], plan_b["scope"]);
    assert_ne!(plan_a["ordering"], plan_b["ordering"]);
    assert_ne!(plan_a["progressCue"], plan_b["progressCue"]);
    assert_ne!(plan_a["backtracking"], plan_b["backtracking"]);
    assert_ne!(plan_a["persistence"], plan_b["persistence"]);
    assert_ne!(plan_a["timeBudgetMinutes"], plan_b["timeBudgetMinutes"]);
    assert_ne!(plan_a["abandonRule"], plan_b["abandonRule"]);
    assert_ne!(plan_a["language"], plan_b["language"]);
    assert_ne!(plan_a["design"]["ui"], plan_b["design"]["ui"]);
    assert_ne!(plan_a["design"]["motion"], plan_b["design"]["motion"]);
    assert_ne!(plan_a["design"]["page"], plan_b["design"]["page"]);
    assert!(md_a.contains("## Steps") && !md_b.contains("## Steps"));
    assert!(md_a.contains("Harbor House") && !md_b.contains("Harbor House"));

    // Verify look.brand fallback when top-level brand is absent.
    let mut look_only = full_entries();
    look_only.remove("brand");
    let look_door = load_bundle_door(&world_a.root, &door_with_entries(look_only));
    let (plan_l, md_l) = run_with_door(&ord, &look_door);
    assert_eq!(plan_l["design"]["look"]["brand"], json!("house"));
    assert!(md_l.contains("Harbor House"));

    // Person verbatim words override derived cds fields.
    let mut ord_words = ord.clone();
    ord_words.words =
        Some("no header, progress bar, locked backtracking, uppercase headings".to_owned());
    let (plan_w, md_w) = run_with_door(&ord_words, &door_a);
    assert_eq!(plan_w["progressCue"], json!("bar"));
    assert_eq!(plan_w["backtracking"], json!("locked"));
    assert!(!md_w.contains("Harbor House"));
    assert!(md_w.contains("# SELF-HOSTED TRIAL FUNNEL"));

    let bundle = cgs::door::Bundle::from_value(door_with_entries(entries_a)).unwrap();
    assert!(!bundle.entries().is_empty());
}

#[test]
fn prefer_words_rewrites_canonical_casing_github() {
    let mut entries = BTreeMap::new();
    entries.insert(
        "tone".to_owned(),
        json!({
            "piece": "cdst",
            "commit": "8888888888888888888888888888888888888888",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000008",
            "asked": "brand-terms",
            "resolved": "brand-terms",
            "about": "Canonical casing",
            "state": "agreed",
            "fields": [
                { "id": "prefer-words", "value": ["github -> GitHub"] }
            ],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );
    let world = World::new("github-case");
    let door = load_bundle_door(&world.root, &door_with_entries(entries));
    let ord = make_order(json!({
        "title": "Connect github workspace",
        "summary": "Sync repository from github and keep GitHub tokens safe.",
        "actor": "Developer",
        "goal": "Connected",
        "steps": [{
            "id": "connect",
            "title": "Authorize github app",
            "stage": "arrive",
            "copy": ["Install github app or reuse existing GitHub installation."]
        }],
        "rights": { "holder": "House", "license": "CC-BY-4.0", "territories": ["001"], "audience": "general" }
    }));
    let (plan, md) = run_with_door(&ord, &door);
    assert_eq!(plan["title"], json!("Connect GitHub workspace"));
    assert_eq!(
        plan["summary"],
        json!("Sync repository from GitHub and keep GitHub tokens safe.")
    );
    assert!(md.contains("Install GitHub app or reuse existing GitHub installation."));
}

#[test]
fn person_words_win_over_explicit_brief_fields() {
    let entries = full_entries();
    let world = World::new("words-over-brief");
    let door = load_bundle_door(&world.root, &door_with_entries(entries));
    let mut ord = make_order(json!({
        "title": "Explicit brief vs person words",
        "summary": "Person words must override explicit brief fields.",
        "actor": "Buyer",
        "goal": "Done",
        "progressCue": "count",
        "backtracking": "free",
        "ordering": "sequential",
        "persistence": "session",
        "steps": [
            {
                "id": "step-1",
                "title": "First",
                "stage": "enter",
                "required": "required",
                "choices": [{ "id": "next", "label": "Next", "target": "step-2" }]
            },
            {
                "id": "step-2",
                "title": "Second",
                "stage": "arrive",
                "required": "required"
            }
        ],
        "rights": { "holder": "House", "license": "CC-BY-4.0", "territories": ["001"], "audience": "general" }
    }));
    ord.words =
        Some("progress bar, locked backtracking, strict ordering, saved persistence".to_owned());
    let (plan, md) = run_with_door(&ord, &door);
    assert_eq!(plan["progressCue"], json!("bar"));
    assert_eq!(plan["backtracking"], json!("locked"));
    assert_eq!(plan["ordering"], json!("strict"));
    assert_eq!(plan["persistence"], json!("saved"));
    assert_eq!(plan["design"]["journey"]["progressCue"], json!("bar"));
    assert_eq!(plan["design"]["journey"]["backtracking"], json!("locked"));
    assert_eq!(plan["design"]["journey"]["ordering"], json!("strict"));
    assert_eq!(plan["design"]["journey"]["persistence"], json!("saved"));
    assert!(md.contains("[#-]"));
    assert!(md.contains(
        "ordering `strict`, progress-cue `bar`, backtracking `locked`, persistence `saved`"
    ));
}

#[test]
fn cdsj_guide_sample_with_non_branching_choices_succeeds() {
    let mut entries = BTreeMap::new();
    entries.insert(
        "journey".to_owned(),
        json!({
            "piece": "cdsj",
            "commit": "3333333333333333333333333333333333333333",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000003",
            "asked": "guide-sample",
            "resolved": "guide-sample",
            "about": "First-time visitor tries a self-hosted tool and keeps a workspace.",
            "state": "agreed",
            "fields": [
                { "id": "actor", "value": "Developer arriving from a link" },
                { "id": "goal", "value": "Runs a working trial and keeps or exports the result." },
                { "id": "scope", "value": "flow" },
                { "id": "ordering", "value": "sequential" }
            ],
            "parts": [
                {
                    "id": "land",
                    "about": "Show what the tool does.",
                    "fields": [
                        { "id": "stage", "value": "discover" },
                        { "id": "choices", "value": ["run prefilled example -> try"] }
                    ]
                },
                {
                    "id": "try",
                    "about": "Reach real output quickly.",
                    "fields": [
                        { "id": "stage", "value": "do" },
                        { "id": "choices", "value": ["keep workspace -> keep", "tweak input -> try"] }
                    ]
                },
                {
                    "id": "keep",
                    "about": "Save the workspace once value is proven.",
                    "fields": [
                        { "id": "stage", "value": "arrive" },
                        { "id": "choices", "value": ["open workspace", "export copy"] },
                        { "id": "exits", "value": ["skip saving"] }
                    ]
                }
            ],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );
    let world = World::new("guide-sample");
    let door = load_bundle_door(&world.root, &door_with_entries(entries));
    let ord = make_order(json!({
        "title": "Self-hosted tool trial",
        "summary": "Seeded directly from cdsj/guide.md sample.",
        "steps": [],
        "rights": { "holder": "House", "license": "CC-BY-4.0", "territories": ["001"], "audience": "general" }
    }));
    let (plan, md) = run_with_door(&ord, &door);
    assert_eq!(
        plan["steps"][2]["choices"][0]["label"],
        json!("open workspace")
    );
    assert!(plan["steps"][2]["choices"][0].get("target").is_none());
    assert!(md.contains("- Choice [keep-choice-1]: open workspace\n"));
}

#[test]
fn disjoint_used_fields_and_fallback_chains_report_correctly() {
    let brand_entry = json!({
        "piece": "cdsb",
        "commit": "2222222222222222222222222222222222222222",
        "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000001",
        "asked": "ui-brand",
        "resolved": "ui-brand",
        "about": "UI brand",
        "state": "agreed",
        "fields": [
            { "id": "display-name", "value": "UI Brand" },
            { "id": "short-name", "value": "UIB" }
        ],
        "words": [],
        "examples": [],
        "references": {}
    });
    let look_entry = json!({
        "piece": "cdsl",
        "commit": "9999999999999999999999999999999999999999",
        "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000002",
        "asked": "ui-look",
        "resolved": "ui-look",
        "about": "UI look",
        "state": "agreed",
        "fields": [{ "id": "brand", "value": "ui-brand" }],
        "words": [],
        "examples": [],
        "references": { "ui-brand": brand_entry }
    });
    let motion_entry = json!({
        "piece": "cdsm",
        "commit": "5555555555555555555555555555555555555555",
        "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000005",
        "asked": "ui-motion",
        "resolved": "ui-motion",
        "about": "UI motion",
        "state": "agreed",
        "fields": [
            { "id": "transition", "value": "dissolve" },
            { "id": "stillness", "value": "dominant" }
        ],
        "words": [],
        "examples": [],
        "references": {}
    });

    let mut entries = BTreeMap::new();
    entries.insert(
        "journey".to_owned(),
        json!({
            "piece": "cdsj",
            "commit": "3333333333333333333333333333333333333333",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000003",
            "asked": "mixed-req",
            "resolved": "mixed-req",
            "about": "Mixed required",
            "state": "agreed",
            "fields": [
                { "id": "actor", "value": "Tester" },
                { "id": "goal", "value": "Done" }
            ],
            "parts": [
                { "id": "s1", "about": "One", "fields": [{ "id": "required", "value": "required" }] },
                { "id": "s2", "about": "Two", "fields": [{ "id": "required", "value": "bogus" }] }
            ],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );
    // Unresolvable page.look must fall back to ui.look, and header-place=none suppresses header-content.
    entries.insert(
        "page".to_owned(),
        json!({
            "piece": "cdsp",
            "commit": "6666666666666666666666666666666666666666",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000006",
            "asked": "broken-ref",
            "resolved": "broken-ref",
            "about": "Broken look ref",
            "state": "agreed",
            "fields": [
                { "id": "look", "value": "missing-look" },
                { "id": "header-place", "value": "none" },
                { "id": "header-content", "value": ["document-title"] },
                { "id": "paragraph-gap", "value": -2 }
            ],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );
    entries.insert(
        "ui".to_owned(),
        json!({
            "piece": "cdsu",
            "commit": "4444444444444444444444444444444444444444",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000004",
            "asked": "ui-refs",
            "resolved": "ui-refs",
            "about": "UI with refs",
            "state": "agreed",
            "fields": [
                { "id": "look", "value": "ui-look" },
                { "id": "motion", "value": "ui-motion" }
            ],
            "words": [],
            "examples": [],
            "references": { "ui-look": look_entry, "ui-motion": motion_entry }
        }),
    );
    entries.insert(
        "image".to_owned(),
        json!({
            "piece": "cdsi",
            "commit": "7777777777777777777777777777777777777777",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000007",
            "asked": "unused-img",
            "resolved": "unused-img",
            "about": "Unused aspect",
            "state": "agreed",
            "fields": [{ "id": "aspect", "value": "4:3" }],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );

    let world = World::new("disjoint");
    let door = load_bundle_door(&world.root, &door_with_entries(entries));
    let ord = make_order(json!({
        "title": "Fallback and disjoint test",
        "summary": "Tests ui.look, ui.motion, mixed required, and not_followed.",
        "steps": [],
        "rights": { "holder": "House", "license": "CC-BY-4.0", "territories": ["001"], "audience": "general" }
    }));
    let out = cgs::kit::run(&Journey, &ord, &world.env(&ord, &door)).unwrap();
    assert_eq!(out.state, OrderState::Made, "{out:#?}");

    let nf: BTreeSet<(String, String)> = out
        .not_followed
        .iter()
        .map(|n| (n.category.clone(), n.field.clone()))
        .collect();
    for expected in [
        ("journey", "required"),
        ("page", "look"),
        ("page", "header-content"),
        ("page", "paragraph-gap"),
        ("image", "aspect"),
    ] {
        assert!(
            nf.contains(&(expected.0.to_owned(), expected.1.to_owned())),
            "missing {expected:?} in {nf:?}"
        );
    }

    let md = std::fs::read_to_string(
        world
            .root
            .join("store/works")
            .join(out.work.as_deref().unwrap())
            .join("versions/1/journey.md"),
    )
    .unwrap();
    assert!(!md.contains("UI Brand")); // suppressed by header-place = none
    assert!(md.contains("*UIB · © House*")); // resolved via ui.look -> look.brand!
    assert!(md.contains("transition `dissolve`, stillness `dominant`")); // resolved via ui.motion!
}

#[test]
fn every_followed_field_changes_output_individually() {
    // Baseline bundle + multi-paragraph order + imagePart so every followed field is exercised.
    let mut base_entries = full_entries();
    // Remove look/brand shadowing so we can isolate single-field deltas cleanly.
    base_entries.remove("look");

    let base_brief = json!({
        "title": "Single field delta baseline",
        "summary": "Exercises every followed field individually.",
        "author": "Flow Desk",
        "date": "2027-01-04",
        "slug": "delta-base",
        "steps": [
            {
                "id": "land",
                "title": "Landing",
                "copy": ["First baseline paragraph.", "Second baseline paragraph."],
                "visuals": [{
                    "id": "hero",
                    "caption": "Hero preview",
                    "imagePart": {
                        "role": "hero-img",
                        "brief": { "picture": "Hero", "minWidth": 640 }
                    }
                }]
            },
            {
                "id": "arrive",
                "title": "Done"
            }
        ],
        "rights": { "holder": "House", "license": "CC-BY-4.0", "territories": ["001"], "audience": "general" }
    });

    // Helper to mutate one field in one category.
    fn set_field(entries: &mut BTreeMap<String, Value>, cat: &str, field: &str, val: Value) {
        let arr = entries.get_mut(cat).unwrap()["fields"]
            .as_array_mut()
            .unwrap();
        if let Some(item) = arr.iter_mut().find(|f| f["id"] == field) {
            item["value"] = val;
        } else {
            arr.push(json!({ "id": field, "value": val }));
        }
    }
    fn set_part_field(
        entries: &mut BTreeMap<String, Value>,
        part_idx: usize,
        field: &str,
        val: Value,
    ) {
        let arr = entries.get_mut("journey").unwrap()["parts"][part_idx]["fields"]
            .as_array_mut()
            .unwrap();
        if let Some(item) = arr.iter_mut().find(|f| f["id"] == field) {
            item["value"] = val;
        } else {
            arr.push(json!({ "id": field, "value": val }));
        }
    }

    let base_ord = make_order(base_brief.clone());
    let world = World::new("one-delta");
    let base_door = load_bundle_door(&world.root, &door_with_entries(base_entries.clone()));
    let (base_plan, base_md) = run_with_door(&base_ord, &base_door);

    type FieldMutator = Box<dyn Fn(&mut BTreeMap<String, Value>)>;
    let cases: Vec<(&str, &str, FieldMutator)> = vec![
        (
            "brand",
            "display-name",
            Box::new(|e| set_field(e, "brand", "display-name", json!("Delta Press"))),
        ),
        (
            "brand",
            "slogan",
            Box::new(|e| set_field(e, "brand", "slogan", json!("Delta Slogan"))),
        ),
        (
            "brand",
            "short-name",
            Box::new(|e| set_field(e, "brand", "short-name", json!("DLT"))),
        ),
        (
            "journey",
            "character",
            Box::new(|e| set_field(e, "journey", "character", json!(["calm"]))),
        ),
        (
            "journey",
            "signature",
            Box::new(|e| set_field(e, "journey", "signature", json!("New signature"))),
        ),
        (
            "journey",
            "never",
            Box::new(|e| set_field(e, "journey", "never", json!(["nag users"]))),
        ),
        (
            "journey",
            "actor",
            Box::new(|e| set_field(e, "journey", "actor", json!("New actor"))),
        ),
        (
            "journey",
            "trigger",
            Box::new(|e| set_field(e, "journey", "trigger", json!("New trigger"))),
        ),
        (
            "journey",
            "goal",
            Box::new(|e| set_field(e, "journey", "goal", json!("New goal"))),
        ),
        (
            "journey",
            "scope",
            Box::new(|e| set_field(e, "journey", "scope", json!("lifecycle"))),
        ),
        (
            "journey",
            "ordering",
            Box::new(|e| set_field(e, "journey", "ordering", json!("strict"))),
        ),
        (
            "journey",
            "progress-cue",
            Box::new(|e| set_field(e, "journey", "progress-cue", json!("bar"))),
        ),
        (
            "journey",
            "backtracking",
            Box::new(|e| set_field(e, "journey", "backtracking", json!("locked"))),
        ),
        (
            "journey",
            "persistence",
            Box::new(|e| set_field(e, "journey", "persistence", json!("discard"))),
        ),
        (
            "journey",
            "prerequisites",
            Box::new(|e| set_field(e, "journey", "prerequisites", json!(["SSH key"]))),
        ),
        (
            "journey",
            "time-budget",
            Box::new(|e| set_field(e, "journey", "time-budget", json!(20))),
        ),
        (
            "journey",
            "abandon-rule",
            Box::new(|e| set_field(e, "journey", "abandon-rule", json!(["handoff"]))),
        ),
        (
            "journey.part",
            "stage",
            Box::new(|e| set_part_field(e, 0, "stage", json!("evaluate"))),
        ),
        (
            "journey.part",
            "channel",
            Box::new(|e| set_part_field(e, 0, "channel", json!("cli"))),
        ),
        (
            "journey.part",
            "user-action",
            Box::new(|e| set_part_field(e, 0, "user-action", json!("Run CLI"))),
        ),
        (
            "journey.part",
            "system-response",
            Box::new(|e| set_part_field(e, 0, "system-response", json!("Prints token"))),
        ),
        (
            "journey.part",
            "required",
            Box::new(|e| set_part_field(e, 0, "required", json!("optional"))),
        ),
        (
            "journey.part",
            "when",
            Box::new(|e| set_part_field(e, 0, "when", json!("flag set"))),
        ),
        (
            "journey.part",
            "choices",
            Box::new(|e| set_part_field(e, 0, "choices", json!(["Proceed -> arrive"]))),
        ),
        (
            "journey.part",
            "exits",
            Box::new(|e| set_part_field(e, 0, "exits", json!(["Abort"]))),
        ),
        (
            "journey.part",
            "mindset",
            Box::new(|e| set_part_field(e, 0, "mindset", json!("Is it safe?"))),
        ),
        (
            "journey.part",
            "feeling",
            Box::new(|e| set_part_field(e, 0, "feeling", json!("cautious"))),
        ),
        (
            "ui",
            "navigation",
            Box::new(|e| set_field(e, "ui", "navigation", json!("none"))),
        ),
        (
            "ui",
            "grouping",
            Box::new(|e| set_field(e, "ui", "grouping", json!("cards"))),
        ),
        (
            "ui",
            "destructive-guard",
            Box::new(|e| set_field(e, "ui", "destructive-guard", json!("undo-toast"))),
        ),
        (
            "motion",
            "transition",
            Box::new(|e| set_field(e, "motion", "transition", json!("morph"))),
        ),
        (
            "motion",
            "stillness",
            Box::new(|e| set_field(e, "motion", "stillness", json!("none"))),
        ),
        (
            "page",
            "header-place",
            Box::new(|e| set_field(e, "page", "header-place", json!("none"))),
        ),
        (
            "page",
            "header-content",
            Box::new(|e| set_field(e, "page", "header-content", json!(["reference"]))),
        ),
        (
            "page",
            "footer-place",
            Box::new(|e| set_field(e, "page", "footer-place", json!("none"))),
        ),
        (
            "page",
            "footer-content",
            Box::new(|e| set_field(e, "page", "footer-content", json!(["contact"]))),
        ),
        (
            "page",
            "paragraph-gap",
            Box::new(|e| set_field(e, "page", "paragraph-gap", json!(1))),
        ),
        (
            "tone",
            "language-tag",
            Box::new(|e| set_field(e, "tone", "language-tag", json!("de-CH"))),
        ),
        (
            "tone",
            "prefer-words",
            Box::new(|e| set_field(e, "tone", "prefer-words", json!(["baseline -> core"]))),
        ),
        (
            "tone",
            "heading-case",
            Box::new(|e| set_field(e, "tone", "heading-case", json!("upper"))),
        ),
    ];

    for (cat, field, mutate) in cases {
        let mut altered = base_entries.clone();
        mutate(&mut altered);
        let door = load_bundle_door(&world.root, &door_with_entries(altered));
        let (plan, md) = run_with_door(&base_ord, &door);
        assert!(
            plan != base_plan || md != base_md,
            "mutating {cat}.{field} produced identical plan and markdown!"
        );
    }

    // Also verify image.aspect changes forwarded image.picture brief.
    let seen_aspect = std::sync::Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
    struct CaptureAspect(std::sync::Arc<std::sync::Mutex<Vec<String>>>);
    impl cgs::kit::Generator for CaptureAspect {
        fn declaration(&self) -> cgs::noun::Declaration {
            cgs::noun::Declaration {
                contract: cgs::CONTRACT,
                letter: "i".to_owned(),
                version: "0.1.0".to_owned(),
                kinds: vec![cgs::noun::KindDecl {
                    kind: "image.picture".to_owned(),
                    brief: json!({ "type": "object" }),
                    styles: cgs::noun::Styles::none(),
                    presets: BTreeMap::new(),
                    determinism: cgs::noun::Determinism::Repeatable,
                    needs: Vec::new(),
                    marks: vec![cgs::noun::MarkDecl::new(
                        "frame",
                        cgs::noun::MarkKind::Place,
                    )],
                    rough: true,
                }],
                checks: Vec::new(),
            }
        }
        fn corrects_itself(&self) -> bool {
            false
        }
        fn checks(&self) -> Vec<Box<dyn cgs::kit::Check>> {
            Vec::new()
        }
        fn assemble(&self, make: &cgs::kit::Make<'_>) -> cgs::Result<cgs::kit::Made> {
            let asp = make
                .order
                .brief
                .get("aspect")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned();
            self.0.lock().unwrap().push(asp);
            Ok(cgs::kit::Made {
                outputs: vec![cgs::kit::MadeOutput {
                    role: "picture".to_owned(),
                    bytes: vec![137, 80, 78, 71, 13, 10, 26, 10],
                    media_type: "image/png".to_owned(),
                    pixels: None,
                    duration_ms: None,
                }],
                alt: BTreeMap::from([("en".to_owned(), "Alt".to_owned())]),
                captions: Vec::new(),
                language: Some("en".to_owned()),
                rights: cgs::noun::Rights {
                    holder: "House".to_owned(),
                    license: "CC-BY-4.0".to_owned(),
                    territories: vec!["001".to_owned()],
                    audience: "general".to_owned(),
                    third_party: Vec::new(),
                },
                people: Vec::new(),
                settings: serde_json::Map::new(),
                prompt: None,
                seed: None,
                by: cgs::noun::By::CODE,
                used_fields: BTreeMap::new(),
                not_followed: Vec::new(),
                adjustments: Vec::new(),
                check_results: Vec::new(),
                marks: vec![cgs::noun::Mark {
                    id: "frame".to_owned(),
                    kind: cgs::noun::MarkKind::Place,
                    position: cgs::noun::MarkPosition::Number(1),
                    length: Some(1),
                    words: Some("ok".to_owned()),
                }],
            })
        }
    }
    let parts = cgs::parts::LocalParts::new()
        .route(
            "text.short",
            world.root.join("cgst"),
            world.root.join("store-t-s"),
            crate::common::NullPartGen("t", "text.short"),
        )
        .route(
            "text.passage",
            world.root.join("cgst"),
            world.root.join("store-t-p"),
            crate::common::NullPartGen("t", "text.passage"),
        )
        .route(
            "web.page",
            world.root.join("cgsw"),
            world.root.join("store-w"),
            crate::common::NullPartGen("w", "web.page"),
        )
        .route(
            "image.picture",
            world.root.join("cgsi"),
            world.root.join("store-i"),
            CaptureAspect(seen_aspect.clone()),
        );
    let mut img_entries = base_entries;
    set_field(&mut img_entries, "image", "aspect", json!("21:9"));
    let img_door = load_bundle_door(&world.root, &door_with_entries(img_entries));
    let ord_img = make_order(base_brief);
    let out_img = cgs::kit::run(
        &Journey,
        &ord_img,
        &world.env_with_parts(&ord_img, &img_door, &parts),
    )
    .unwrap();
    assert_eq!(out_img.state, OrderState::Made);
    assert_eq!(seen_aspect.lock().unwrap().as_slice(), &["21:9"]);
}

#[test]
fn page_look_resolves_brand_and_changes_header_footer() {
    let make_entries = |dn: &str, sn: &str| {
        let brand_entry = json!({
            "piece": "cdsb",
            "commit": "2222222222222222222222222222222222222222",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000001",
            "asked": "house-ref",
            "resolved": "house-ref",
            "about": "Referenced brand",
            "state": "agreed",
            "fields": [
                { "id": "display-name", "value": dn },
                { "id": "short-name", "value": sn }
            ],
            "words": [],
            "examples": [],
            "references": {}
        });
        let look_entry = json!({
            "piece": "cdsl",
            "commit": "9999999999999999999999999999999999999999",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000009",
            "asked": "page-look",
            "resolved": "page-look",
            "about": "Page look",
            "state": "agreed",
            "fields": [{ "id": "brand", "value": "house-ref" }],
            "words": [],
            "examples": [],
            "references": { "house-ref": brand_entry }
        });
        BTreeMap::from([(
            "page".to_owned(),
            json!({
                "piece": "cdsp",
                "commit": "6666666666666666666666666666666666666666",
                "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000006",
                "asked": "page-with-look",
                "resolved": "page-with-look",
                "about": "Page with look",
                "state": "agreed",
                "fields": [
                    { "id": "look", "value": "page-look" },
                    { "id": "header-place", "value": "full-width" },
                    { "id": "footer-place", "value": "full-width" }
                ],
                "words": [],
                "examples": [],
                "references": { "page-look": look_entry }
            }),
        )])
    };

    let world = World::new("page-look");
    let ord = make_order(json!({
        "title": "Page look test",
        "summary": "Verifies page.look resolves look.brand.",
        "actor": "Reader",
        "goal": "Read",
        "steps": [{ "id": "s1", "title": "Start" }],
        "rights": { "holder": "House", "license": "CC-BY-4.0", "territories": ["001"], "audience": "general" }
    }));

    let door_a = load_bundle_door(
        &world.root,
        &door_with_entries(make_entries("Alpha Press", "AlphaShort")),
    );
    let out_a = cgs::kit::run(&Journey, &ord, &world.env(&ord, &door_a)).unwrap();
    assert_eq!(out_a.state, OrderState::Made, "{out_a:#?}");
    assert!(
        !out_a
            .not_followed
            .iter()
            .any(|n| n.category == "page" && n.field == "look"),
        "page.look should be followed: {:?}",
        out_a.not_followed
    );
    let md_a = std::fs::read_to_string(
        world
            .root
            .join("store/works")
            .join(out_a.work.as_deref().unwrap())
            .join("versions/1/journey.md"),
    )
    .unwrap();
    assert!(md_a.contains("Alpha Press"), "{md_a}");
    assert!(md_a.contains("AlphaShort"), "{md_a}");

    let door_b = load_bundle_door(
        &world.root,
        &door_with_entries(make_entries("Beta Press", "BetaShort")),
    );
    let ord_b = make_order(Value::Object(ord.brief.clone()));
    let out_b = cgs::kit::run(&Journey, &ord_b, &world.env(&ord_b, &door_b)).unwrap();
    assert_eq!(out_b.state, OrderState::Made);
    let md_b = std::fs::read_to_string(
        world
            .root
            .join("store/works")
            .join(out_b.work.as_deref().unwrap())
            .join("versions/1/journey.md"),
    )
    .unwrap();
    assert!(md_b.contains("Beta Press"), "{md_b}");
    assert!(md_b.contains("BetaShort"), "{md_b}");
    assert_ne!(md_a, md_b);
}

#[test]
fn tone_example_overrides_and_order_language_supersede_tone_field() {
    let entries = BTreeMap::from([(
        "tone".to_owned(),
        json!({
            "piece": "cdst",
            "commit": "8888888888888888888888888888888888888888",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000008",
            "asked": "example-tone",
            "resolved": "example-tone",
            "about": "Tone with example override",
            "state": "agreed",
            "fields": [
                {
                    "id": "language-tag",
                    "example": {
                        "id": "lang-ex",
                        "level": "example-tone",
                        "note": "Prefer house spelling examples."
                    }
                },
                {
                    "id": "heading-case",
                    "example": {
                        "id": "sample-ex",
                        "level": "example-tone",
                        "note": "Match crisp title sample phrasing."
                    }
                }
            ],
            "words": [{
                "level": "example-tone",
                "path": "entries/example-tone/words.md",
                "text": "Keep headings brief."
            }],
            "examples": [],
            "references": {}
        }),
    )]);

    let world = World::new("tone-example");
    let door = load_bundle_door(&world.root, &door_with_entries(entries));
    let mut ord = make_order(json!({
        "title": "Sample Tone Order",
        "summary": "Tests example override and order.language superseding tone.language-tag.",
        "actor": "Reader",
        "goal": "Done",
        "steps": [{ "id": "s1", "title": "First step" }],
        "rights": { "holder": "House", "license": "CC-BY-4.0", "territories": ["001"], "audience": "general" }
    }));
    ord.language = Some("en-US".to_owned());
    ord.words = Some("uppercase headings".to_owned());

    let out = cgs::kit::run(&Journey, &ord, &world.env(&ord, &door)).unwrap();
    assert_eq!(out.state, OrderState::Made, "{out:#?}");
    let at = out.creations[0];
    let chain = cgs::store::Store::chain_of(&world.store, at.creation, at.version)
        .unwrap()
        .unwrap();
    let used_by_cat: BTreeMap<String, Vec<String>> = chain
        .step
        .iter()
        .filter_map(|s| match s {
            cgs::chain::Step::Design { entries, .. } => Some(entries),
            _ => None,
        })
        .flatten()
        .filter(|e| e.kind == "entry")
        .map(|e| (e.part.clone(), e.fields_used.clone()))
        .collect();
    for expected_field in ["language-tag", "heading-case"] {
        assert!(
            out.not_followed
                .iter()
                .any(|n| n.category == "tone" && n.field == expected_field),
            "expected tone.{expected_field} in not_followed when example-backed field is overridden: {:?}",
            out.not_followed
        );
        assert!(
            !used_by_cat
                .get("tone")
                .is_some_and(|fs| fs.iter().any(|f| f == expected_field)),
            "tone.{expected_field} must not remain in fields_used: {used_by_cat:?}",
        );
    }

    let hc_entry = chain
        .step
        .iter()
        .filter_map(|s| match s {
            cgs::chain::Step::Check { checks, .. } => Some(checks),
            _ => None,
        })
        .flatten()
        .find(|c| c.check == "j.tone_heading_case")
        .unwrap();
    assert_eq!(
        hc_entry.effective_status(),
        cgs::reason::CheckStatus::Unproven,
        "example-backed tone.heading-case overridden by words must stay Unproven: {hc_entry:?}"
    );

    let json_bytes = std::fs::read(
        world
            .root
            .join("store/works")
            .join(out.work.as_deref().unwrap())
            .join("versions/1/journey.json"),
    )
    .unwrap();
    let plan: Value = serde_json::from_slice(&json_bytes).unwrap();
    assert_eq!(plan["language"], json!("en-US"));
    assert_eq!(
        plan["design"]["tone"]["words"],
        json!(["Keep headings brief."])
    );
    assert!(
        plan["design"]["exampleOverrides"]
            .get("tone.heading-case")
            .is_some(),
        "expected tone.heading-case in exampleOverrides: {}",
        plan["design"]
    );
}

#[test]
fn unmatched_cdsj_part_fields_move_from_used_fields_to_not_followed() {
    let entries = BTreeMap::from([(
        "journey".to_owned(),
        json!({
            "piece": "cdsj",
            "commit": "3333333333333333333333333333333333333333",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000003",
            "asked": "unmatched-cdsj",
            "resolved": "unmatched-cdsj",
            "about": "Parts whose ids do not match brief.steps",
            "state": "agreed",
            "fields": [
                { "id": "scope", "value": "flow" }
            ],
            "parts": [
                {
                    "id": "land",
                    "about": "Landing",
                    "fields": [
                        { "id": "stage", "value": "discover" },
                        { "id": "channel", "value": "web" },
                        { "id": "user-action", "value": "Open" },
                        { "id": "system-response", "value": "Shown" },
                        { "id": "required", "value": "required" },
                        { "id": "when", "value": "Always" },
                        { "id": "choices", "value": ["Next -> arrive"] },
                        { "id": "exits", "value": ["Quit"] },
                        { "id": "mindset", "value": "Curious" },
                        { "id": "feeling", "value": "calm" }
                    ]
                }
            ],
            "words": [],
            "examples": [],
            "references": {}
        }),
    )]);

    let world = World::new("unmatched-cdsj-parts");
    let door = load_bundle_door(&world.root, &door_with_entries(entries));
    let ord = make_order(json!({
        "title": "Custom Step IDs Only",
        "summary": "No step id matches cdsj parts.",
        "actor": "User",
        "goal": "Arrive",
        "steps": [
            { "id": "start", "title": "Start here", "stage": "discover", "choices": [{ "id": "c1", "label": "Go", "target": "export" }] },
            { "id": "export", "title": "Export done", "stage": "arrive" }
        ],
        "rights": { "holder": "House", "license": "CC-BY-4.0", "territories": ["001"], "audience": "general" }
    }));
    let out = cgs::kit::run(&Journey, &ord, &world.env(&ord, &door)).unwrap();
    assert_eq!(out.state, OrderState::Made, "{out:#?}");
    let at = out.creations[0];
    let chain = cgs::store::Store::chain_of(&world.store, at.creation, at.version)
        .unwrap()
        .unwrap();
    let used_by_cat: BTreeMap<String, Vec<String>> = chain
        .step
        .iter()
        .filter_map(|s| match s {
            cgs::chain::Step::Design { entries, .. } => Some(entries),
            _ => None,
        })
        .flatten()
        .filter(|e| e.kind == "entry")
        .map(|e| (e.part.clone(), e.fields_used.clone()))
        .collect();
    assert_eq!(
        used_by_cat.get("journey").cloned().unwrap_or_default(),
        vec!["scope".to_owned()],
        "unmatched cdsj part fields must not appear in fields_used: {used_by_cat:?}",
    );
    for part_field in [
        "stage",
        "channel",
        "user-action",
        "system-response",
        "required",
        "when",
        "choices",
        "exits",
        "mindset",
        "feeling",
    ] {
        assert!(
            out.not_followed
                .iter()
                .any(|n| n.category == "journey" && n.field == part_field),
            "expected unused journey part field {part_field:?} in not_followed: {:?}",
            out.not_followed
        );
    }
}

#[test]
fn alt_language_selection_prefers_order_language_then_tone_language_tag() {
    use crate::common::NullPartGen;
    use cgs::kit::{Generator, Made, MadeOutput, Make};
    use cgs::noun::{
        By, Declaration, Determinism, KindDecl, Mark, MarkDecl, MarkKind, MarkPosition, Rights,
        Styles,
    };
    use cgs::parts::LocalParts;

    struct LangAltGen(&'static str, &'static str);
    impl Generator for LangAltGen {
        fn declaration(&self) -> Declaration {
            Declaration {
                contract: cgs::CONTRACT,
                letter: self.0.to_owned(),
                version: "0.1.0".to_owned(),
                kinds: vec![KindDecl {
                    kind: self.1.to_owned(),
                    brief: json!({ "type": "object" }),
                    styles: Styles::none(),
                    presets: BTreeMap::new(),
                    determinism: Determinism::Repeatable,
                    needs: Vec::new(),
                    marks: vec![MarkDecl::new(
                        if self.1 == "image.picture" {
                            "frame".to_owned()
                        } else {
                            "section".to_owned()
                        },
                        MarkKind::Place,
                    )],
                    rough: true,
                }],
                checks: Vec::new(),
            }
        }
        fn corrects_itself(&self) -> bool {
            false
        }
        fn checks(&self) -> Vec<Box<dyn cgs::kit::Check>> {
            Vec::new()
        }
        fn assemble(&self, _make: &Make<'_>) -> cgs::Result<Made> {
            let mut alt = BTreeMap::new();
            alt.insert("de".to_owned(), format!("DE {}", self.1));
            alt.insert("en".to_owned(), format!("EN {}", self.1));
            alt.insert("en-GB".to_owned(), format!("EN-GB {}", self.1));
            let (role, bytes, media, mark_id) = if self.1 == "image.picture" {
                (
                    "picture",
                    vec![137, 80, 78, 71, 13, 10, 26, 10],
                    "image/png",
                    "frame",
                )
            } else {
                ("page", b"<main>Hi</main>".to_vec(), "text/html", "section")
            };
            Ok(Made {
                outputs: vec![MadeOutput {
                    role: role.to_owned(),
                    bytes,
                    media_type: media.to_owned(),
                    pixels: None,
                    duration_ms: None,
                }],
                alt,
                captions: Vec::new(),
                language: Some("en".to_owned()),
                rights: Rights {
                    holder: "House".to_owned(),
                    license: "CC-BY-4.0".to_owned(),
                    territories: vec!["001".to_owned()],
                    audience: "general".to_owned(),
                    third_party: Vec::new(),
                },
                people: Vec::new(),
                settings: serde_json::Map::new(),
                prompt: None,
                seed: None,
                by: By::CODE,
                used_fields: BTreeMap::new(),
                not_followed: Vec::new(),
                adjustments: Vec::new(),
                check_results: Vec::new(),
                marks: vec![Mark {
                    id: mark_id.to_owned(),
                    kind: MarkKind::Place,
                    position: MarkPosition::Number(1),
                    length: Some(1),
                    words: None,
                }],
            })
        }
    }

    let world = World::new("alt-lang");
    let parts = LocalParts::new()
        .route(
            "text.short",
            world.root.join("t1"),
            world.root.join("st1"),
            NullPartGen("t", "text.short"),
        )
        .route(
            "text.passage",
            world.root.join("t2"),
            world.root.join("st2"),
            NullPartGen("t", "text.passage"),
        )
        .route(
            "web.page",
            world.root.join("w"),
            world.root.join("sw"),
            LangAltGen("w", "web.page"),
        )
        .route(
            "image.picture",
            world.root.join("i"),
            world.root.join("si"),
            LangAltGen("i", "image.picture"),
        );
    let mut tone_entries = BTreeMap::new();
    tone_entries.insert(
        "tone".to_owned(),
        json!({
            "piece": "cdst",
            "commit": "8888888888888888888888888888888888888888",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000008",
            "asked": "en-tone",
            "resolved": "en-tone",
            "about": "English tone",
            "state": "agreed",
            "fields": [{ "id": "language-tag", "value": "en" }],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );
    let door = load_bundle_door(&world.root, &door_with_entries(tone_entries));
    let mut ord = make_order(json!({
        "title": "Alt Language Selection",
        "summary": "Selects alt matching order language then tone language-tag.",
        "actor": "Visitor",
        "goal": "Arrive",
        "steps": [{
            "id": "s1",
            "title": "Step",
            "stage": "arrive",
            "pagePart": { "role": "p1", "brief": { "title": "P" } },
            "visuals": [{
                "id": "v1",
                "caption": "Vis",
                "imagePart": { "role": "img1", "brief": { "picture": "Pic", "minWidth": 320, "aspect": "16:9" } }
            }]
        }],
        "rights": { "holder": "House", "license": "CC-BY-4.0", "territories": ["001"], "audience": "general" }
    }));

    // Without order.language, tone.language-tag = "en" picks "EN ...".
    let out1 = cgs::kit::run(&Journey, &ord, &world.env_with_parts(&ord, &door, &parts)).unwrap();
    assert_eq!(out1.state, OrderState::Made, "{out1:#?}");
    let plan1: Value = serde_json::from_slice(
        &std::fs::read(
            world
                .root
                .join("store/works")
                .join(out1.work.as_deref().unwrap())
                .join("versions/1/journey.json"),
        )
        .unwrap(),
    )
    .unwrap();
    assert_eq!(
        plan1["steps"][0]["webPage"]["summary"],
        json!("EN web.page")
    );
    assert_eq!(
        plan1["steps"][0]["visuals"][0]["alt"],
        json!("EN image.picture")
    );

    // With order.language = "en-GB", exact match picks "EN-GB ...".
    ord.order = cgs::noun::OrderId::mint().unwrap();
    ord.language = Some("en-GB".to_owned());
    let out2 = cgs::kit::run(&Journey, &ord, &world.env_with_parts(&ord, &door, &parts)).unwrap();
    assert_eq!(out2.state, OrderState::Made, "{out2:#?}");
    let plan2: Value = serde_json::from_slice(
        &std::fs::read(
            world
                .root
                .join("store/works")
                .join(out2.work.as_deref().unwrap())
                .join("versions/1/journey.json"),
        )
        .unwrap(),
    )
    .unwrap();
    assert_eq!(
        plan2["steps"][0]["webPage"]["summary"],
        json!("EN-GB web.page")
    );
    assert_eq!(
        plan2["steps"][0]["visuals"][0]["alt"],
        json!("EN-GB image.picture")
    );
}
