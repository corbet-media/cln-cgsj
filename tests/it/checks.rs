use std::collections::BTreeMap;

use cgs::kit::{Check, Generator, Made, Make};
use cgs::noun::{Declaration, Order};
use cgs::reason::ReasonCode;
use cgs::store::OrderState;
use cgsj::generator::Journey;
use serde_json::{Value, json};

use crate::common::{World, door_with_entries, load_bundle_door, make_order};

struct MutatingJourney<F>(F);

impl<F> Generator for MutatingJourney<F>
where
    F: Fn(&mut Made) + Send + Sync,
{
    fn declaration(&self) -> Declaration {
        Journey.declaration()
    }

    fn corrects_itself(&self) -> bool {
        Journey.corrects_itself()
    }

    fn checks(&self) -> Vec<Box<dyn Check>> {
        Journey.checks()
    }

    fn uses(&self) -> cgs::Result<Option<cgs::descriptions::Uses>> {
        Journey.uses()
    }

    fn tools(&self) -> cgs::Result<Option<cgs::tools::ToolCatalog>> {
        Journey.tools()
    }

    fn assemble(&self, make: &Make<'_>) -> cgs::Result<Made> {
        let mut made = Journey.assemble(make)?;
        (self.0)(&mut made);
        Ok(made)
    }
}

fn minimal_brief() -> Value {
    json!({
        "title": "Check verification funnel",
        "summary": "Verify that code checks measure journey.json and journey.md bytes directly.",
        "actor": "First-time evaluator",
        "trigger": "Clicks trial link",
        "goal": "Completes trial and exports output",
        "steps": [
            {
                "id": "land",
                "title": "Open live sandbox",
                "stage": "discover",
                "channel": "web",
                "userAction": "Pick sample dataset",
                "systemResponse": "Live workspace opens without registration",
                "required": "required",
                "estimatedMinutes": 2,
                "mindset": "Do I need an account?",
                "feeling": "reassured",
                "copy": [
                    "First paragraph explaining sandbox entry.",
                    "Second paragraph with export details."
                ],
                "choices": [
                    { "id": "start-trial", "label": "Run sample", "target": "finish" }
                ],
                "exits": [
                    { "id": "read-docs", "label": "Read docs", "kind": "detour" }
                ]
            },
            {
                "id": "finish",
                "title": "Export output",
                "stage": "arrive",
                "channel": "web",
                "userAction": "Download result",
                "systemResponse": "Archive downloaded",
                "required": "required",
                "estimatedMinutes": 2,
                "feeling": "delighted"
            }
        ],
        "rights": {
            "holder": "House",
            "license": "CC-BY-4.0",
            "territories": ["001"],
            "audience": "general"
        }
    })
}

fn run_mutated_expect_abandoned<F>(
    entries: BTreeMap<String, Value>,
    brief: Value,
    expected_code: ReasonCode,
    expected_check: &str,
    mutate: F,
) where
    F: Fn(&mut Made) + Send + Sync,
{
    let world = World::new("chk-fail");
    let door = load_bundle_door(&world.root, &door_with_entries(entries));
    let ord: Order = make_order(brief);
    let mutator = MutatingJourney(mutate);
    let out = cgs::kit::run(&mutator, &ord, &world.env(&ord, &door)).unwrap();
    assert_eq!(out.state, OrderState::Abandoned, "{out:#?}");
    assert!(
        out.reasons.iter().any(|r| r.code == expected_code),
        "expected {expected_code:?} failure in {:?}",
        out.reasons
    );
    let chain_file = std::fs::read_to_string(
        world
            .root
            .join("store/works")
            .join(out.work.as_deref().unwrap())
            .join("versions/1/chain.toml"),
    )
    .unwrap();
    assert!(
        chain_file.contains(expected_check),
        "expected {expected_check} in chain.toml:\n{chain_file}"
    );
}

#[test]
fn passing_checks_succeed_on_clean_funnel() {
    let world = World::new("chk-pass");
    let door = load_bundle_door(&world.root, &door_with_entries(BTreeMap::new()));
    let ord = make_order(minimal_brief());
    let out = cgs::kit::run(&Journey, &ord, &world.env(&ord, &door)).unwrap();
    assert_eq!(out.state, OrderState::Made, "{out:#?}");
}

#[test]
fn detects_corrupted_marks_and_empty_alt() {
    run_mutated_expect_abandoned(
        BTreeMap::new(),
        minimal_brief(),
        ReasonCode::Mark,
        "j.marks",
        |made| {
            made.marks.retain(|m| m.id != "choice:start-trial");
        },
    );

    run_mutated_expect_abandoned(
        BTreeMap::new(),
        minimal_brief(),
        ReasonCode::AltText,
        "j.figures_alt",
        |made| {
            if let Some(md) = made
                .outputs
                .iter_mut()
                .find(|o| o.media_type == "text/markdown")
            {
                let mut text = String::from_utf8(md.bytes.clone()).unwrap();
                text.push_str("\n![](cgs://blob/sha256:bad)\n");
                md.bytes = text.into_bytes();
            }
        },
    );
}

#[test]
fn detects_missing_brand_text_layout_drift_and_time_budget_overrun() {
    let mut entries = BTreeMap::new();
    entries.insert(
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
                { "id": "display-name", "value": "Harbor House" },
                { "id": "slogan", "value": "Built to trace" },
                { "id": "short-name", "value": "Harbor" }
            ],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );
    entries.insert(
        "journey".to_owned(),
        json!({
            "piece": "cdsj",
            "commit": "3333333333333333333333333333333333333333",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000002",
            "asked": "trial",
            "resolved": "trial",
            "about": "Trial",
            "state": "agreed",
            "fields": [
                { "id": "progress-cue", "value": "bar" },
                { "id": "time-budget", "value": 3 }
            ],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );

    // Overrun time-budget (2 + 2 = 4 > 3 minutes) abandons on j.movement.
    run_mutated_expect_abandoned(
        entries.clone(),
        minimal_brief(),
        ReasonCode::OffStyle,
        "j.movement",
        |_| {},
    );

    // Drop brand header text -> abandons on j.brand_header_text.
    let mut ok_brief = minimal_brief();
    ok_brief["timeBudgetMinutes"] = json!(5);
    run_mutated_expect_abandoned(
        entries.clone(),
        ok_brief.clone(),
        ReasonCode::TextWrong,
        "j.brand_header_text",
        |made| {
            if let Some(md) = made
                .outputs
                .iter_mut()
                .find(|o| o.media_type == "text/markdown")
            {
                let text = String::from_utf8(md.bytes.clone())
                    .unwrap()
                    .replace("Harbor House", "Wrong Brand");
                md.bytes = text.into_bytes();
            }
        },
    );

    // Drop progress bar indicator -> abandons on j.progress_cue.
    run_mutated_expect_abandoned(
        entries,
        ok_brief,
        ReasonCode::OffStyle,
        "j.progress_cue",
        |made| {
            if let Some(md) = made
                .outputs
                .iter_mut()
                .find(|o| o.media_type == "text/markdown")
            {
                let text = String::from_utf8(md.bytes.clone())
                    .unwrap()
                    .replace('[', "(")
                    .replace(']', ")");
                md.bytes = text.into_bytes();
            }
        },
    );
}

#[test]
fn detects_strict_ordering_with_optional_step_and_unreachable_goal() {
    let mut strict_opt = minimal_brief();
    strict_opt["ordering"] = json!("strict");
    strict_opt["steps"][0]["required"] = json!("optional");
    run_mutated_expect_abandoned(
        BTreeMap::new(),
        strict_opt,
        ReasonCode::OffStyle,
        "j.journey_structure",
        |_| {},
    );

    // Unreachable step after an arrive step without any choice targeting it.
    let mut unreachable = minimal_brief();
    unreachable["steps"][0]["stage"] = json!("arrive");
    unreachable["steps"][0]["choices"] = json!([]);
    run_mutated_expect_abandoned(
        BTreeMap::new(),
        unreachable,
        ReasonCode::OffStyle,
        "j.journey_structure",
        |_| {},
    );
}

#[test]
fn detects_format_footer_layout_paragraph_gap_and_journey_rules_failures() {
    // 1. j.format: remove '# Title'.
    run_mutated_expect_abandoned(
        BTreeMap::new(),
        minimal_brief(),
        ReasonCode::Format,
        "j.format",
        |made| {
            if let Some(md) = made
                .outputs
                .iter_mut()
                .find(|o| o.media_type == "text/markdown")
            {
                let text = String::from_utf8(md.bytes.clone())
                    .unwrap()
                    .replace("# Check verification funnel", "Check verification funnel");
                md.bytes = text.into_bytes();
            }
        },
    );

    let mut brand_and_page = BTreeMap::new();
    brand_and_page.insert(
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
                { "id": "display-name", "value": "Harbor House" },
                { "id": "short-name", "value": "Harbor" }
            ],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );
    brand_and_page.insert(
        "page".to_owned(),
        json!({
            "piece": "cdsp",
            "commit": "6666666666666666666666666666666666666666",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000006",
            "asked": "two-gap",
            "resolved": "two-gap",
            "about": "Two gap",
            "state": "agreed",
            "fields": [
                { "id": "header-place", "value": "full-width" },
                { "id": "footer-place", "value": "full-width" },
                { "id": "paragraph-gap", "value": 2 }
            ],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );
    brand_and_page.insert(
        "ui".to_owned(),
        json!({
            "piece": "cdsu",
            "commit": "4444444444444444444444444444444444444444",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000004",
            "asked": "nav-div",
            "resolved": "nav-div",
            "about": "Nav dividers",
            "state": "agreed",
            "fields": [
                { "id": "navigation", "value": "sidebar" },
                { "id": "grouping", "value": "dividers" }
            ],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );
    brand_and_page.insert(
        "journey".to_owned(),
        json!({
            "piece": "cdsj",
            "commit": "3333333333333333333333333333333333333333",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000003",
            "asked": "rules",
            "resolved": "rules",
            "about": "Rules",
            "state": "agreed",
            "fields": [
                { "id": "never", "value": ["gate before proof"] }
            ],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );

    // 2. j.brand_footer_text: strip short-name from footer.
    run_mutated_expect_abandoned(
        brand_and_page.clone(),
        minimal_brief(),
        ReasonCode::TextWrong,
        "j.brand_footer_text",
        |made| {
            if let Some(md) = made
                .outputs
                .iter_mut()
                .find(|o| o.media_type == "text/markdown")
            {
                let text = String::from_utf8(md.bytes.clone())
                    .unwrap()
                    .replace("*Harbor ·", "*Wrong ·");
                md.bytes = text.into_bytes();
            }
        },
    );

    // 3. j.layout: strip '## Steps'.
    run_mutated_expect_abandoned(
        brand_and_page.clone(),
        minimal_brief(),
        ReasonCode::OffStyle,
        "j.layout",
        |made| {
            if let Some(md) = made
                .outputs
                .iter_mut()
                .find(|o| o.media_type == "text/markdown")
            {
                let text = String::from_utf8(md.bytes.clone())
                    .unwrap()
                    .replace("## Steps", "## Index");
                md.bytes = text.into_bytes();
            }
        },
    );

    // 4. j.paragraph_gap: collapse double blank line to single blank line.
    run_mutated_expect_abandoned(
        brand_and_page.clone(),
        minimal_brief(),
        ReasonCode::OffStyle,
        "j.paragraph_gap",
        |made| {
            if let Some(md) = made
                .outputs
                .iter_mut()
                .find(|o| o.media_type == "text/markdown")
            {
                let text = String::from_utf8(md.bytes.clone()).unwrap().replace(
                    "First paragraph explaining sandbox entry.\n\n\nSecond paragraph",
                    "First paragraph explaining sandbox entry.\n\nSecond paragraph",
                );
                md.bytes = text.into_bytes();
            }
        },
    );

    // 5. j.journey_rules: strip safeguard from journey.md.
    run_mutated_expect_abandoned(
        brand_and_page,
        minimal_brief(),
        ReasonCode::OffBrief,
        "j.journey_rules",
        |made| {
            if let Some(md) = made
                .outputs
                .iter_mut()
                .find(|o| o.media_type == "text/markdown")
            {
                let text = String::from_utf8(md.bytes.clone())
                    .unwrap()
                    .replace("gate before proof", "removed");
                md.bytes = text.into_bytes();
            }
        },
    );
}

#[test]
fn paragraph_gap_and_empty_header_footer_stay_unproven_when_unmeasured() {
    let mut entries = BTreeMap::new();
    entries.insert(
        "page".to_owned(),
        json!({
            "piece": "cdsp",
            "commit": "6666666666666666666666666666666666666666",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000006",
            "asked": "empty-furniture",
            "resolved": "empty-furniture",
            "about": "Empty furniture",
            "state": "agreed",
            "fields": [
                { "id": "header-place", "value": "full-width" },
                { "id": "header-content", "value": [] },
                { "id": "footer-place", "value": "full-width" },
                { "id": "footer-content", "value": [] },
                { "id": "paragraph-gap", "value": 2 }
            ],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );

    let mut single_para = minimal_brief();
    single_para["steps"][0]["copy"] = json!(["Only one paragraph in this step."]);

    let world = World::new("unproven-layout");
    let door = load_bundle_door(&world.root, &door_with_entries(entries));
    let ord = make_order(single_para);
    let out = cgs::kit::run(&Journey, &ord, &world.env(&ord, &door)).unwrap();
    assert_eq!(out.state, OrderState::Made);

    let at = out.creations[0];
    let chain_text = std::fs::read_to_string(
        world
            .root
            .join("store/works")
            .join(out.work.as_deref().unwrap())
            .join("versions/1/chain.toml"),
    )
    .unwrap();
    let _ = at;
    for check_id in ["j.header_place", "j.footer_place", "j.paragraph_gap"] {
        assert!(
            chain_text.contains(check_id),
            "expected {check_id} in chain.toml:\n{chain_text}"
        );
    }
    // None of those three may be recorded as passed: true when nothing was measured.
    let chain = cgs::store::Store::chain_of(&world.store, at.creation, at.version)
        .unwrap()
        .unwrap();
    let checks: Vec<_> = chain
        .step
        .iter()
        .filter_map(|s| match s {
            cgs::chain::Step::Check { checks, .. } => Some(checks),
            _ => None,
        })
        .flatten()
        .collect();
    for cid in ["j.header_place", "j.footer_place", "j.paragraph_gap"] {
        let entry = checks.iter().find(|c| c.check == cid).unwrap();
        assert!(
            !entry.passed,
            "{cid} must be unproven (not passed) when nothing was measured: {entry:?}"
        );
    }
}

#[test]
fn multiline_copy_keeps_cards_prefixes_and_exact_mark_lines() {
    let mut entries = BTreeMap::new();
    entries.insert(
        "ui".to_owned(),
        json!({
            "piece": "cdsu",
            "commit": "4444444444444444444444444444444444444444",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000004",
            "asked": "cards-ui",
            "resolved": "cards-ui",
            "about": "Cards",
            "state": "agreed",
            "fields": [{ "id": "grouping", "value": "cards" }],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );
    let mut brief = minimal_brief();
    brief["steps"][0]["copy"] = json!(["Steps:\n- Check token\n- Save archive"]);
    let world = World::new("multiline-cards");
    let door = load_bundle_door(&world.root, &door_with_entries(entries));
    let ord = make_order(brief);
    let out = cgs::kit::run(&Journey, &ord, &world.env(&ord, &door)).unwrap();
    assert_eq!(out.state, OrderState::Made, "{out:#?}");
    let md = std::fs::read_to_string(
        world
            .root
            .join("store/works")
            .join(out.work.as_deref().unwrap())
            .join("versions/1/journey.md"),
    )
    .unwrap();
    assert!(
        md.contains("> Steps:\n> - Check token\n> - Save archive"),
        "{md}"
    );
}

#[test]
fn detects_header_place_and_footer_place_failures() {
    let mut entries = BTreeMap::new();
    entries.insert(
        "page".to_owned(),
        json!({
            "piece": "cdsp",
            "commit": "6666666666666666666666666666666666666666",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000006",
            "asked": "places",
            "resolved": "places",
            "about": "Places",
            "state": "agreed",
            "fields": [
                { "id": "header-place", "value": "full-width" },
                { "id": "header-content", "value": ["document-title"] },
                { "id": "footer-place", "value": "full-width" },
                { "id": "footer-content", "value": ["copyright"] }
            ],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );

    // 1. Missing header strip when header-place = "full-width" fails j.header_place.
    run_mutated_expect_abandoned(
        entries.clone(),
        minimal_brief(),
        ReasonCode::OffStyle,
        "j.header_place",
        |made| {
            if let Some(md) = made
                .outputs
                .iter_mut()
                .find(|o| o.media_type == "text/markdown")
            {
                let text = String::from_utf8(md.bytes.clone()).unwrap().replacen(
                    "*Check verification funnel*\n\n",
                    "",
                    1,
                );
                md.bytes = text.into_bytes();
            }
        },
    );

    // 2. Missing footer strip when footer-place = "full-width" fails j.footer_place.
    run_mutated_expect_abandoned(
        entries.clone(),
        minimal_brief(),
        ReasonCode::OffStyle,
        "j.footer_place",
        |made| {
            if let Some(md) = made
                .outputs
                .iter_mut()
                .find(|o| o.media_type == "text/markdown")
            {
                let text = String::from_utf8(md.bytes.clone())
                    .unwrap()
                    .replace("*© House*", "");
                md.bytes = text.into_bytes();
            }
        },
    );

    // 3. Header present before '# Title' when header-place = "none" fails j.header_place.
    let mut none_entries = entries;
    none_entries.get_mut("page").unwrap()["fields"] = json!([
        { "id": "header-place", "value": "none" },
        { "id": "footer-place", "value": "none" }
    ]);
    run_mutated_expect_abandoned(
        none_entries.clone(),
        minimal_brief(),
        ReasonCode::OffStyle,
        "j.header_place",
        |made| {
            if let Some(md) = made
                .outputs
                .iter_mut()
                .find(|o| o.media_type == "text/markdown")
            {
                let text = String::from_utf8(md.bytes.clone()).unwrap().replacen(
                    "# ",
                    "*Unexpected Header*\n\n# ",
                    1,
                );
                md.bytes = text.into_bytes();
            }
        },
    );

    // 4. Footer present at end when footer-place = "none" fails j.footer_place.
    run_mutated_expect_abandoned(
        none_entries,
        minimal_brief(),
        ReasonCode::OffStyle,
        "j.footer_place",
        |made| {
            if let Some(md) = made
                .outputs
                .iter_mut()
                .find(|o| o.media_type == "text/markdown")
            {
                let mut text = String::from_utf8(md.bytes.clone()).unwrap();
                text.push_str("\n---\n\n*Unexpected Footer*\n");
                md.bytes = text.into_bytes();
            }
        },
    );
}

#[test]
fn unfollowed_or_overridden_page_fields_stay_unproven() {
    let mut entries = BTreeMap::new();
    entries.insert(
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
                { "id": "display-name", "value": "Harbor House" },
                { "id": "short-name", "value": "Harbor" }
            ],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );
    entries.insert(
        "page".to_owned(),
        json!({
            "piece": "cdsp",
            "commit": "6666666666666666666666666666666666666666",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000006",
            "asked": "unsupported-page",
            "resolved": "unsupported-page",
            "about": "Unsupported page places and gap",
            "state": "agreed",
            "fields": [
                { "id": "header-place", "value": "split" },
                { "id": "footer-place", "value": "outer" },
                { "id": "paragraph-gap", "value": 3 }
            ],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );

    let mut two_para = minimal_brief();
    two_para["steps"][0]["copy"] = json!(["Para one.", "Para two."]);
    let world = World::new("unproven-not-followed");
    let door = load_bundle_door(&world.root, &door_with_entries(entries.clone()));
    let ord = make_order(two_para.clone());
    let out = cgs::kit::run(&Journey, &ord, &world.env(&ord, &door)).unwrap();
    assert_eq!(out.state, OrderState::Made);

    let at = out.creations[0];
    let chain = cgs::store::Store::chain_of(&world.store, at.creation, at.version)
        .unwrap()
        .unwrap();
    let checks: Vec<_> = chain
        .step
        .iter()
        .filter_map(|s| match s {
            cgs::chain::Step::Check { checks, .. } => Some(checks),
            _ => None,
        })
        .flatten()
        .collect();
    for cid in ["j.header_place", "j.footer_place", "j.paragraph_gap"] {
        let entry = checks.iter().find(|c| c.check == cid).unwrap();
        assert!(
            !entry.passed && entry.effective_status() == cgs::reason::CheckStatus::Unproven,
            "{cid} must be unproven when rejected into not_followed: {entry:?}"
        );
    }

    // Person words overriding page.header-place also keeps j.header_place unproven.
    entries.get_mut("page").unwrap()["fields"] = json!([
        { "id": "header-place", "value": "full-width" }
    ]);
    let door_ov = load_bundle_door(&world.root, &door_with_entries(entries));
    let mut ord_ov = make_order(two_para);
    ord_ov.words = Some("no header".to_owned());
    let out_ov = cgs::kit::run(&Journey, &ord_ov, &world.env(&ord_ov, &door_ov)).unwrap();
    assert_eq!(out_ov.state, OrderState::Made);
    let at_ov = out_ov.creations[0];
    let chain_ov = cgs::store::Store::chain_of(&world.store, at_ov.creation, at_ov.version)
        .unwrap()
        .unwrap();
    let hdr_entry = chain_ov
        .step
        .iter()
        .filter_map(|s| match s {
            cgs::chain::Step::Check { checks, .. } => Some(checks),
            _ => None,
        })
        .flatten()
        .find(|c| c.check == "j.header_place")
        .unwrap();
    assert!(
        !hdr_entry.passed && hdr_entry.effective_status() == cgs::reason::CheckStatus::Unproven,
        "j.header_place must be unproven when overridden by order.words: {hdr_entry:?}"
    );
}

#[test]
fn detects_tone_prefer_words_heading_case_and_language_tag_failures() {
    let mut tone_entries = BTreeMap::new();
    tone_entries.insert(
        "tone".to_owned(),
        json!({
            "piece": "cdst",
            "commit": "8888888888888888888888888888888888888888",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000008",
            "asked": "strict-tone",
            "resolved": "strict-tone",
            "about": "Strict tone checks",
            "state": "agreed",
            "fields": [
                { "id": "language-tag", "value": "en-GB" },
                { "id": "prefer-words", "value": ["utilize -> use"] },
                { "id": "heading-case", "value": "upper" }
            ],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );

    // 1. j.tone_prefer_words catches avoided term left in rendered markdown.
    run_mutated_expect_abandoned(
        tone_entries.clone(),
        minimal_brief(),
        ReasonCode::OffStyle,
        "j.tone_prefer_words",
        |made| {
            if let Some(md) = made
                .outputs
                .iter_mut()
                .find(|o| o.media_type == "text/markdown")
            {
                let text = String::from_utf8(md.bytes.clone())
                    .unwrap()
                    .replace("explaining", "utilize");
                md.bytes = text.into_bytes();
            }
        },
    );

    // 2. j.tone_heading_case catches lowercase heading under heading-case = "upper".
    run_mutated_expect_abandoned(
        tone_entries.clone(),
        minimal_brief(),
        ReasonCode::Type,
        "j.tone_heading_case",
        |made| {
            if let Some(md) = made
                .outputs
                .iter_mut()
                .find(|o| o.media_type == "text/markdown")
            {
                let text = String::from_utf8(md.bytes.clone())
                    .unwrap()
                    .replace("# CHECK VERIFICATION FUNNEL", "# check verification funnel");
                md.bytes = text.into_bytes();
            }
        },
    );

    // 3. j.tone_language_tag catches US spelling under language-tag = "en-GB".
    run_mutated_expect_abandoned(
        tone_entries,
        minimal_brief(),
        ReasonCode::Language,
        "j.tone_language_tag",
        |made| {
            if let Some(md) = made
                .outputs
                .iter_mut()
                .find(|o| o.media_type == "text/markdown")
            {
                let text = String::from_utf8(md.bytes.clone())
                    .unwrap()
                    .replace("export details", "color details");
                md.bytes = text.into_bytes();
            }
        },
    );
}

#[test]
fn declaration_advertises_tone_cdsq_answers() {
    let decl = Journey.declaration();
    for (check_id, expected_field) in [
        ("j.tone_language_tag", "language-tag"),
        ("j.tone_prefer_words", "prefer-words"),
        ("j.tone_heading_case", "heading-case"),
    ] {
        let check = decl
            .checks
            .iter()
            .find(|c| c.id == check_id)
            .unwrap_or_else(|| panic!("missing check {check_id}"));
        assert!(
            check
                .answers
                .iter()
                .any(|a| a.category == "tone" && a.field == expected_field),
            "check {check_id} missing tone.{expected_field} CdsqAnswer: {:?}",
            check.answers
        );
    }
}

#[test]
fn format_heading_matches_cgs_tone_and_passes_tone_checks() {
    use cgs_tone::HeadingCase;
    use cgsj::tone::{apply_prefer_words, format_heading};

    assert_eq!(format_heading("Sign in", &HeadingCase::TitleAp), "Sign In");
    assert_eq!(
        format_heading("Trial: the guide", &HeadingCase::TitleAp),
        "Trial: The Guide"
    );
    assert_eq!(
        format_heading("Set up workspace", &HeadingCase::TitleAp),
        "Set up Workspace"
    );
    assert_eq!(
        format_heading("OPEN SANDBOX", &HeadingCase::TitleAp),
        "Open Sandbox"
    );
    assert_eq!(
        format_heading("Export from sandbox", &HeadingCase::TitleChicago),
        "Export from Sandbox"
    );
    let swapped = apply_prefer_words(
        "Execute the first test",
        &[cgs_tone::WordSwap {
            avoid: "execute".to_owned(),
            prefer: "run".to_owned(),
        }],
    );
    assert_eq!(
        format_heading(&swapped, &HeadingCase::Sentence),
        "Run the first test"
    );

    // End-to-end verification against cgs-tone via Journey.assemble:
    for (case_val, heading_input) in [
        ("sentence", "Execute the first test"),
        ("title-ap", "Set up workspace"),
        ("title-chicago", "Export from sandbox"),
        ("title-ap", "OPEN SANDBOX"),
        ("sentence", "Trial: the guide"),
    ] {
        let mut entries = BTreeMap::new();
        entries.insert(
            "tone".to_owned(),
            json!({
                "piece": "cdst",
                "commit": "8888888888888888888888888888888888888888",
                "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000008",
                "asked": "clear",
                "resolved": "clear",
                "about": "Clear tone",
                "state": "agreed",
                "fields": [
                    { "id": "prefer-words", "value": ["execute -> run"] },
                    { "id": "heading-case", "value": case_val }
                ],
                "words": [],
                "examples": [],
                "references": {}
            }),
        );
        let world = World::new("heading-case-e2e");
        let door = load_bundle_door(&world.root, &door_with_entries(entries));
        let mut brief = minimal_brief();
        brief["title"] = json!(heading_input);
        brief["steps"][0]["title"] = json!(heading_input);
        let ord = make_order(brief);
        let out = cgs::kit::run(&Journey, &ord, &world.env(&ord, &door)).unwrap();
        assert_eq!(
            out.state,
            OrderState::Made,
            "heading {heading_input:?} under {case_val} failed: {out:#?}"
        );
    }
}

#[test]
fn prefer_words_rewrites_all_journey_md_prose_fields() {
    let mut entries = BTreeMap::new();
    entries.insert(
        "tone".to_owned(),
        json!({
            "piece": "cdst",
            "commit": "8888888888888888888888888888888888888888",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000008",
            "asked": "clear",
            "resolved": "clear",
            "about": "Prefer words everywhere",
            "state": "agreed",
            "fields": [
                {
                    "id": "prefer-words",
                    "value": ["utilize -> use", "execute -> run", "complete -> finish"]
                }
            ],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );
    entries.insert(
        "journey".to_owned(),
        json!({
            "piece": "cdsj",
            "commit": "3333333333333333333333333333333333333333",
            "digest": "sha256:0000000000000000000000000000000000000000000000000000000000000003",
            "asked": "trial-cdsj",
            "resolved": "trial-cdsj",
            "about": "cdsj signature and mindset",
            "state": "agreed",
            "fields": [
                { "id": "signature", "value": "Always utilize live preview" }
            ],
            "parts": [
                {
                    "id": "seed-one",
                    "about": "Seed one",
                    "fields": [
                        { "id": "mindset", "value": "Ready to execute commands" },
                        { "id": "stage", "value": "arrive" }
                    ]
                }
            ],
            "words": [],
            "examples": [],
            "references": {}
        }),
    );

    let world = World::new("prefer-words-all");
    let door = load_bundle_door(&world.root, &door_with_entries(entries.clone()));

    let mut ord = serde_json::from_value::<Order>(json!({
        "contract": 1,
        "order": cgs::noun::OrderId::mint().unwrap(),
        "kind": cgsj::brief::KIND_JOURNEY,
        "brief": {
            "title": "Runner funnel",
            "summary": "Keep wording clean.",
            "actor": "User",
            "goal": "Goal",
            "prerequisites": ["Ability to execute CLI commands"],
            "steps": [
                {
                    "id": "seed-one",
                    "title": "Seed one",
                    "stage": "arrive",
                    "when": "Before users utilize tools",
                    "copy": ["Simple paragraph."],
                    "pagePart": {
                        "role": "landing-page",
                        "brief": { "title": "Landing" }
                    },
                    "choices": [
                        { "id": "c1", "label": "Next", "target": "seed-one", "condition": "can execute script" }
                    ]
                }
            ],
            "rights": { "holder": "House", "license": "CC-BY-4.0", "territories": ["001"], "audience": "general" }
        },
        "requestedAt": "2027-01-04T09:00:00.000Z[UTC]"
    }))
    .unwrap();
    let _ = &mut ord;
    // Also cover web_page.summary from a web.page part alt string containing "utilize".
    struct UtilPageGen;
    impl Generator for UtilPageGen {
        fn declaration(&self) -> Declaration {
            Declaration {
                contract: cgs::CONTRACT,
                letter: "w".to_owned(),
                version: "0.1.0".to_owned(),
                kinds: vec![cgs::noun::KindDecl {
                    kind: "web.page".to_owned(),
                    brief: json!({ "type": "object" }),
                    styles: cgs::noun::Styles::none(),
                    presets: BTreeMap::new(),
                    determinism: cgs::noun::Determinism::Repeatable,
                    needs: Vec::new(),
                    marks: vec![cgs::noun::MarkDecl::new(
                        "section",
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
        fn checks(&self) -> Vec<Box<dyn Check>> {
            Vec::new()
        }
        fn assemble(&self, _make: &Make<'_>) -> cgs::Result<Made> {
            let mut alt = BTreeMap::new();
            alt.insert("en".to_owned(), "Page summary to utilize now".to_owned());
            Ok(Made {
                outputs: vec![cgs::kit::MadeOutput {
                    role: "page".to_owned(),
                    bytes: b"<main>Hi</main>".to_vec(),
                    media_type: "text/html".to_owned(),
                    pixels: None,
                    duration_ms: None,
                }],
                alt,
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
                    id: "section".to_owned(),
                    kind: cgs::noun::MarkKind::Place,
                    position: cgs::noun::MarkPosition::Number(1),
                    length: Some(1),
                    words: None,
                }],
            })
        }
    }
    let util_parts = cgs::parts::LocalParts::new()
        .route(
            "text.short",
            world.root.join("t1"),
            world.root.join("st1"),
            crate::common::NullPartGen("t", "text.short"),
        )
        .route(
            "text.passage",
            world.root.join("t2"),
            world.root.join("st2"),
            crate::common::NullPartGen("t", "text.passage"),
        )
        .route(
            "image.picture",
            world.root.join("i"),
            world.root.join("si"),
            crate::common::NullPartGen("i", "image.picture"),
        )
        .route(
            "web.page",
            world.root.join("w"),
            world.root.join("sw"),
            UtilPageGen,
        );
    let out = cgs::kit::run(
        &Journey,
        &ord,
        &world.env_with_parts(&ord, &door, &util_parts),
    )
    .unwrap();
    assert_eq!(out.state, OrderState::Made, "{out:#?}");

    // Also cover cdsj-seeded steps (empty brief.steps) and rough default steps (empty steps + no cdsj parts).
    let empty_steps_ord = make_order(json!({
        "title": "Seeded steps funnel",
        "summary": "Clean summary.",
        "actor": "User",
        "goal": "Goal",
        "steps": [],
        "rights": { "holder": "House", "license": "CC-BY-4.0", "territories": ["001"], "audience": "general" }
    }));
    let out_seeded = cgs::kit::run(
        &Journey,
        &empty_steps_ord,
        &world.env(&empty_steps_ord, &door),
    )
    .unwrap();
    assert_eq!(out_seeded.state, OrderState::Made, "{out_seeded:#?}");

    entries.remove("journey");
    let rough_door = load_bundle_door(&world.root, &door_with_entries(entries));
    let mut rough_ord = make_order(json!({
        "title": "Rough default steps funnel",
        "summary": "Clean summary.",
        "actor": "User",
        "goal": "Goal",
        "steps": [],
        "rights": { "holder": "House", "license": "CC-BY-4.0", "territories": ["001"], "audience": "general" }
    }));
    rough_ord.rough = true;
    let out_rough =
        cgs::kit::run(&Journey, &rough_ord, &world.env(&rough_ord, &rough_door)).unwrap();
    assert_eq!(out_rough.state, OrderState::Made, "{out_rough:#?}");
    let rough_md = std::fs::read_to_string(
        world
            .root
            .join("store/works")
            .join(out_rough.work.as_deref().unwrap())
            .join("versions/1/journey.md"),
    )
    .unwrap();
    assert!(
        !rough_md.to_ascii_lowercase().contains("complete"),
        "{rough_md}"
    );
}
