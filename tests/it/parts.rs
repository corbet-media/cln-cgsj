use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use cgs::cal::convention::agent::{Context, IdempotencyKey};
use cgs::cal::convention::envelope::{Actor, Cause};
use cgs::cal::convention::external::External;
use cgs::cal::convention::time::Instant;
use cgs::door::FileDoor;
use cgs::kit::{Check, Generator, Made, MadeOutput, Make};
use cgs::noun::{
    Amount, By, CreationId, CreationInfo, Declaration, Determinism, Input, KindDecl, Mark,
    MarkDecl, MarkKind, MarkPosition, Money, Order, OrderId, Origin, Rights, Styles, VersionId,
};
use cgs::parts::LocalParts;
use cgs::spend::{From as SpendFrom, NewApproval, Said, SaidAs, Source, StoreApprovals, record};
use cgs::store::{OrderState, Store as _};
use cgs::{Code, Refusal};
use cgsj::brief::KIND_JOURNEY;
use cgsj::generator::Journey;
use serde_json::{Map, Value, json};

use crate::common::{World, make_order};

#[derive(Clone)]
struct StandInPartGen {
    letter: &'static str,
    kind: &'static str,
    role: &'static str,
    media_type: &'static str,
    mark_id: &'static str,
    bytes: Vec<u8>,
    calls: Arc<AtomicUsize>,
}

impl Generator for StandInPartGen {
    fn declaration(&self) -> Declaration {
        Declaration {
            contract: cgs::CONTRACT,
            letter: self.letter.to_owned(),
            version: "0.1.0".to_owned(),
            kinds: vec![KindDecl {
                kind: self.kind.to_owned(),
                brief: json!({ "type": "object" }),
                styles: Styles::none(),
                presets: BTreeMap::new(),
                determinism: Determinism::Repeatable,
                needs: Vec::new(),
                marks: vec![MarkDecl::new(self.mark_id.to_owned(), MarkKind::Place)],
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

    fn assemble(&self, make: &Make<'_>) -> cgs::Result<Made> {
        self.calls.fetch_add(1, Ordering::Relaxed);

        if make.order.brief.get("forceFail").and_then(Value::as_bool) == Some(true) {
            return Err(Refusal::unavailable("forced optional part failure"));
        }

        // Enforce real neighbour contracts (`cgst`, `cgsi`, `cgsw`).
        if self.kind == "text.short" {
            for req in ["shortKind", "topic", "rights"] {
                if !make.order.brief.contains_key(req) {
                    return Err(Refusal::invalid(format!(
                        "text.short brief missing required {req:?}"
                    )));
                }
            }
        }
        if self.kind == "text.passage" {
            for req in ["topic", "rights"] {
                if !make.order.brief.contains_key(req) {
                    return Err(Refusal::invalid(format!(
                        "text.passage brief missing required {req:?}"
                    )));
                }
            }
        }
        if self.kind == "image.picture" {
            for req in ["title", "picture", "minWidth", "alt", "rights", "people"] {
                if !make.order.brief.contains_key(req) {
                    return Err(Refusal::invalid(format!(
                        "image.picture brief missing required {req:?}"
                    )));
                }
            }
            if let Some(people) = make.order.brief.get("people").and_then(Value::as_array)
                && !people.is_empty()
            {
                return Err(Refusal::invalid(
                    "funnel-wide people leaked onto image.picture brief",
                ));
            }
        }

        let rev_tag = make
            .order
            .brief
            .get("revisionTag")
            .and_then(Value::as_str)
            .unwrap_or("v1");
        let payload = if self.media_type.starts_with("text/") {
            String::from_utf8_lossy(&self.bytes)
                .replace("{REV}", rev_tag)
                .into_bytes()
        } else {
            self.bytes.clone()
        };

        Ok(Made {
            outputs: vec![MadeOutput {
                role: self.role.to_owned(),
                bytes: payload,
                media_type: self.media_type.to_owned(),
                pixels: None,
                duration_ms: None,
            }],
            alt: BTreeMap::from([("en".to_owned(), format!("Part {} ({rev_tag})", self.kind))]),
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
            settings: Map::new(),
            prompt: None,
            seed: None,
            by: By::CODE,
            used_fields: BTreeMap::new(),
            not_followed: Vec::new(),
            adjustments: Vec::new(),
            check_results: Vec::new(),
            marks: vec![Mark {
                id: self.mark_id.to_owned(),
                kind: MarkKind::Place,
                position: MarkPosition::Number(1),
                length: Some(1),
                words: Some(format!("{} mark ({rev_tag})", self.kind)),
            }],
        })
    }
}

fn build_parts_host(root: &Path, calls: Arc<AtomicUsize>) -> LocalParts {
    let tiny_png = vec![137, 80, 78, 71, 13, 10, 26, 10];
    LocalParts::new()
        .route(
            "text.short",
            root.join("cgst"),
            root.join("store-t-short"),
            StandInPartGen {
                letter: "t",
                kind: "text.short",
                role: "text",
                media_type: "text/plain",
                mark_id: "line",
                bytes: b"Try live sandbox ({REV})".to_vec(),
                calls: calls.clone(),
            },
        )
        .route(
            "text.passage",
            root.join("cgst"),
            root.join("store-t-passage"),
            StandInPartGen {
                letter: "t",
                kind: "text.passage",
                role: "text",
                media_type: "text/markdown",
                mark_id: "paragraph",
                bytes: b"Contracted step guidance ({REV}).".to_vec(),
                calls: calls.clone(),
            },
        )
        .route(
            "web.page",
            root.join("cgsw"),
            root.join("store-w"),
            StandInPartGen {
                letter: "w",
                kind: "web.page",
                role: "page",
                media_type: "text/html",
                mark_id: "section",
                bytes: b"<main><h1>Sandbox {REV}</h1></main>".to_vec(),
                calls: calls.clone(),
            },
        )
        .route(
            "image.picture",
            root.join("cgsi"),
            root.join("store-i"),
            StandInPartGen {
                letter: "i",
                kind: "image.picture",
                role: "picture",
                media_type: "image/png",
                mark_id: "frame",
                bytes: tiny_png,
                calls,
            },
        )
}

fn approve_order(
    world: &World,
    order_id: OrderId,
    amount: &str,
    key: &str,
) -> cgs::cal::convention::agent::ApprovalId {
    let app_ctx = Context {
        actor: Actor::rule("cgs.j.test"),
        cause: Cause::Outside(External::new("test", "it", "approve").unwrap()),
        run: None,
        key: IdempotencyKey::new(key).unwrap(),
    };
    record(
        &world.store,
        &world.sink,
        &app_ctx,
        "j",
        NewApproval {
            from: SpendFrom::Owner(Said {
                words: format!("approve {amount} USD"),
                source: Source {
                    session: "test".to_owned(),
                    message: OrderId::mint().unwrap().to_string(),
                    form: SaidAs::User,
                    at: Instant::parse("2027-01-04T09:04:00Z").unwrap(),
                },
            }),
            order: Some(order_id),
            ceiling: Money {
                amount: Amount::parse(amount).unwrap(),
                currency: "USD".to_owned(),
            },
            model: None,
        },
    )
    .unwrap()
    .id
}

#[test]
fn contracts_all_four_needs_supports_rough_and_single_part_revision() {
    let door = FileDoor::new(Path::new("tests/it/fixtures/door.json").to_path_buf());
    let world = World::new("parts");
    let calls = Arc::new(AtomicUsize::new(0));
    let parts = build_parts_host(&world.root, calls.clone());
    let journey = Journey;

    // 1. Rough whole with contracted parts (`rough: true` forwards down to parts).
    let rough_order: Order = serde_json::from_value(json!({
        "contract": 1,
        "order": OrderId::mint().unwrap(),
        "kind": KIND_JOURNEY,
        "work": "trial-funnel",
        "rough": true,
        "brief": {
            "title": "Self-hosted trial funnel",
            "summary": "Combines contracted short label, passage, web page, and picture.",
            "actor": "Developer arriving from link",
            "trigger": "Clicks Try Now",
            "goal": "Keeps or exports trial output",
            "people": ["Alex (engineer, consent on-file)"],
            "steps": [
                {
                    "id": "land",
                    "title": "Landing step",
                    "stage": "discover",
                    "channel": "web",
                    "headlinePart": {
                        "role": "step-headline",
                        "brief": { "shortKind": "title", "topic": "Try live sandbox", "revisionTag": "r0" }
                    },
                    "copyPart": {
                        "role": "step-copy",
                        "brief": { "topic": "Explain zero-signup trial", "revisionTag": "r0" }
                    },
                    "pagePart": {
                        "role": "step-page",
                        "brief": { "title": "Landing page", "revisionTag": "r0" }
                    },
                    "visuals": [
                        {
                            "id": "sandbox-preview",
                            "caption": "Interactive sandbox preview",
                            "imagePart": {
                                "role": "step-preview",
                                "brief": { "picture": "Clean sandbox terminal preview", "minWidth": 640 }
                            }
                        }
                    ],
                    "choices": [
                        {
                            "id": "run-demo",
                            "label": "Run sample",
                            "target": "arrive",
                            "shortPart": {
                                "role": "cta-label",
                                "brief": { "shortKind": "label", "topic": "Run sample", "revisionTag": "r0" }
                            }
                        }
                    ]
                },
                {
                    "id": "arrive",
                    "title": "Keep or export",
                    "stage": "arrive",
                    "channel": "web",
                    "userAction": "Export archive",
                    "systemResponse": "Downloaded archive"
                }
            ],
            "rights": { "holder": "House", "license": "CC-BY-4.0", "territories": ["001"], "audience": "general" }
        },
        "requestedAt": "2027-01-04T09:00:00.000Z[UTC]"
    }))
    .unwrap();
    let r_out = cgs::kit::run(
        &journey,
        &rough_order,
        &world.env_with_parts(&rough_order, &door, &parts),
    )
    .unwrap();
    assert_eq!(r_out.state, OrderState::Made, "{r_out:#?}");
    assert!(r_out.rough);
    let v1 = r_out.creations[0];

    // 2. Finished whole with paid part shares + optional failing visual omitted.
    let fin_order_id = OrderId::mint().unwrap();
    let app_id = approve_order(&world, fin_order_id, "1.00", "it/approve-fin");
    let fin_order: Order = serde_json::from_value(json!({
        "contract": 1,
        "order": fin_order_id,
        "kind": KIND_JOURNEY,
        "revises": { "creation": v1.creation, "version": v1.version },
        "approval": app_id,
        "limits": { "costLimit": { "amount": "1.00", "currency": "USD" } },
        "brief": {
            "title": "Self-hosted trial funnel",
            "summary": "Combines contracted short label, passage, web page, and picture.",
            "actor": "Developer arriving from link",
            "trigger": "Clicks Try Now",
            "goal": "Keeps or exports trial output",
            "steps": [
                {
                    "id": "land",
                    "title": "Landing step",
                    "stage": "discover",
                    "channel": "web",
                    "headlinePart": {
                        "role": "step-headline",
                        "brief": { "shortKind": "title", "topic": "Try live sandbox", "revisionTag": "v1" }
                    },
                    "copyPart": {
                        "role": "step-copy",
                        "share": { "amount": "0.02", "currency": "USD" },
                        "brief": { "topic": "Explain zero-signup trial", "revisionTag": "v1" }
                    },
                    "pagePart": {
                        "role": "step-page",
                        "brief": { "title": "Landing page", "revisionTag": "v1" }
                    },
                    "visuals": [
                        {
                            "id": "sandbox-preview",
                            "caption": "Interactive sandbox preview",
                            "imagePart": {
                                "role": "step-preview",
                                "share": { "amount": "0.04", "currency": "USD" },
                                "brief": { "picture": "Clean sandbox terminal preview", "minWidth": 640 }
                            }
                        },
                        {
                            "id": "opt-banner",
                            "caption": "Optional banner",
                            "alt": "Optional banner placeholder",
                            "imagePart": {
                                "role": "step-opt-banner",
                                "optional": true,
                                "brief": { "picture": "Banner", "minWidth": 640, "forceFail": true }
                            }
                        }
                    ],
                    "choices": [
                        {
                            "id": "run-demo",
                            "label": "Run sample",
                            "target": "arrive",
                            "shortPart": {
                                "role": "cta-label",
                                "brief": { "shortKind": "label", "topic": "Run sample", "revisionTag": "v1" }
                            }
                        }
                    ]
                },
                {
                    "id": "arrive",
                    "title": "Keep or export",
                    "stage": "arrive",
                    "channel": "web",
                    "userAction": "Export archive",
                    "systemResponse": "Downloaded archive"
                }
            ],
            "rights": { "holder": "House", "license": "CC-BY-4.0", "territories": ["001"], "audience": "general" }
        },
        "requestedAt": "2027-01-04T09:05:00.000Z[UTC]"
    }))
    .unwrap();
    let approvals = StoreApprovals(&world.store);
    let mut fin_env = world.env_with_parts(&fin_order, &door, &parts);
    fin_env.approvals = &approvals;
    let f_out = cgs::kit::run(&journey, &fin_order, &fin_env).unwrap();
    assert_eq!(f_out.state, OrderState::Made, "{f_out:#?}");
    assert!(!f_out.rough);
    let v2 = f_out.creations[0];

    let md_v2 = std::fs::read_to_string(
        world
            .root
            .join("store/works/trial-funnel/versions/2/journey.md"),
    )
    .unwrap();
    assert!(md_v2.contains("Contracted step guidance (v1)."));
    assert!(md_v2.contains("cgs://w/"));
    assert!(md_v2.contains("cgs://i/"));
    assert!(!md_v2.contains("rough://"));

    // 3. Single-part revision (`order.part = "step-copy"`): only step-copy updates; other parts stay.
    let calls_before = calls.load(Ordering::Relaxed);
    let rev_part_order: Order = serde_json::from_value(json!({
        "contract": 1,
        "order": OrderId::mint().unwrap(),
        "kind": KIND_JOURNEY,
        "revises": { "creation": v2.creation, "version": v2.version },
        "part": "step-copy",
        "brief": {
            "title": "Self-hosted trial funnel",
            "summary": "Combines contracted short label, passage, web page, and picture.",
            "actor": "Developer arriving from link",
            "trigger": "Clicks Try Now",
            "goal": "Keeps or exports trial output",
            "steps": [
                {
                    "id": "land",
                    "title": "Landing step",
                    "stage": "discover",
                    "channel": "web",
                    "headlinePart": {
                        "role": "step-headline",
                        "brief": { "shortKind": "title", "topic": "Try live sandbox", "revisionTag": "v1" }
                    },
                    "copyPart": {
                        "role": "step-copy",
                        "brief": { "topic": "Explain zero-signup trial", "revisionTag": "v2" }
                    },
                    "pagePart": {
                        "role": "step-page",
                        "brief": { "title": "Landing page", "revisionTag": "v1" }
                    },
                    "visuals": [
                        {
                            "id": "sandbox-preview",
                            "caption": "Interactive sandbox preview",
                            "imagePart": {
                                "role": "step-preview",
                                "brief": { "picture": "Clean sandbox terminal preview", "minWidth": 640 }
                            }
                        }
                    ],
                    "choices": [
                        {
                            "id": "run-demo",
                            "label": "Run sample",
                            "target": "arrive",
                            "shortPart": {
                                "role": "cta-label",
                                "brief": { "shortKind": "label", "topic": "Run sample", "revisionTag": "v1" }
                            }
                        }
                    ]
                },
                {
                    "id": "arrive",
                    "title": "Keep or export",
                    "stage": "arrive",
                    "channel": "web",
                    "userAction": "Export archive",
                    "systemResponse": "Downloaded archive"
                }
            ],
            "rights": { "holder": "House", "license": "CC-BY-4.0", "territories": ["001"], "audience": "general" }
        },
        "requestedAt": "2027-01-04T09:10:00.000Z[UTC]"
    }))
    .unwrap();
    let rev_out = cgs::kit::run(
        &journey,
        &rev_part_order,
        &world.env_with_parts(&rev_part_order, &door, &parts),
    )
    .unwrap();
    assert_eq!(rev_out.state, OrderState::Made, "{rev_out:#?}");
    let calls_after = calls.load(Ordering::Relaxed);
    assert_eq!(
        calls_after - calls_before,
        1,
        "only revised part step-copy should re-run"
    );
    let md_v3 = std::fs::read_to_string(
        world
            .root
            .join("store/works/trial-funnel/versions/3/journey.md"),
    )
    .unwrap();
    assert!(md_v3.contains("Contracted step guidance (v2)."));

    // 4. Paid share without approval is refused with NeedsApproval.
    let unpaid_order = make_order(json!({
        "title": "Unpaid funnel",
        "summary": "Tests spending gate.",
        "actor": "Visitor",
        "goal": "Arrive",
        "steps": [
            {
                "id": "s1",
                "title": "Step 1",
                "stage": "arrive",
                "copyPart": {
                    "role": "paid-copy",
                    "share": { "amount": "0.05", "currency": "USD" },
                    "brief": { "topic": "copy" }
                }
            }
        ],
        "rights": { "holder": "House", "license": "CC-BY-4.0", "territories": ["001"], "audience": "general" }
    }));
    let err = cgs::kit::run(
        &journey,
        &unpaid_order,
        &world.env_with_parts(&unpaid_order, &door, &parts),
    )
    .unwrap_err();
    assert_eq!(err.code, Code::NeedsApproval);
}

#[test]
fn web_page_section_mark_with_leading_hash_does_not_double_hash() {
    struct HashWebPageGen;
    impl Generator for HashWebPageGen {
        fn declaration(&self) -> Declaration {
            Declaration {
                contract: cgs::CONTRACT,
                letter: "w".to_owned(),
                version: "0.1.0".to_owned(),
                kinds: vec![KindDecl {
                    kind: "web.page".to_owned(),
                    brief: json!({ "type": "object" }),
                    styles: Styles::none(),
                    presets: BTreeMap::new(),
                    determinism: Determinism::Repeatable,
                    needs: Vec::new(),
                    marks: vec![MarkDecl::new("section", MarkKind::Place)],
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
            Ok(Made {
                outputs: vec![MadeOutput {
                    role: "page".to_owned(),
                    bytes: b"<main><section id=\"section\">Hi</section></main>".to_vec(),
                    media_type: "text/html".to_owned(),
                    pixels: None,
                    duration_ms: None,
                }],
                alt: BTreeMap::new(),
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
                settings: Map::new(),
                prompt: None,
                seed: None,
                by: By::CODE,
                used_fields: BTreeMap::new(),
                not_followed: Vec::new(),
                adjustments: Vec::new(),
                check_results: Vec::new(),
                marks: vec![Mark {
                    id: "section".to_owned(),
                    kind: MarkKind::Place,
                    position: MarkPosition::Text("#section".to_owned()),
                    length: Some(1),
                    words: Some("Hero".to_owned()),
                }],
            })
        }
    }

    let world = World::new("hash-webpage");
    let parts = LocalParts::new()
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
            world.root.join("cgsw"),
            world.root.join("store-w"),
            HashWebPageGen,
        );
    let bundle_path = world.root.join("door.json");
    std::fs::write(&bundle_path, include_str!("fixtures/door.json")).unwrap();
    let door = FileDoor::new(bundle_path);
    let ord = make_order(json!({
        "title": "Landing Hash Check",
        "summary": "Ensures leading hash fragment stays single.",
        "actor": "Visitor",
        "goal": "Arrive",
        "steps": [{
            "id": "land",
            "title": "Land",
            "stage": "arrive",
            "pagePart": { "role": "landing-page", "brief": { "title": "Landing" } }
        }],
        "rights": { "holder": "House", "license": "CC-BY-4.0", "territories": ["001"], "audience": "general" }
    }));
    let out = cgs::kit::run(&Journey, &ord, &world.env_with_parts(&ord, &door, &parts)).unwrap();
    assert_eq!(out.state, OrderState::Made, "{out:#?}");
    let json_bytes = std::fs::read(
        world
            .root
            .join("store/works")
            .join(out.work.as_deref().unwrap())
            .join("versions/1/journey.json"),
    )
    .unwrap();
    let plan: Value = serde_json::from_slice(&json_bytes).unwrap();
    let uri = plan["steps"][0]["webPage"]["uri"].as_str().unwrap();
    assert!(
        uri.ends_with("/page#section") && !uri.contains("##"),
        "expected single #section fragment, got {uri:?}"
    );
    let md = std::fs::read_to_string(
        world
            .root
            .join("store/works")
            .join(out.work.as_deref().unwrap())
            .join("versions/1/journey.md"),
    )
    .unwrap();
    assert!(
        md.contains("/page#section") && !md.contains("##section"),
        "{md}"
    );
}

#[test]
fn rough_parts_exchange_one_by_one_until_finished() {
    let door = FileDoor::new(Path::new("tests/it/fixtures/door.json").to_path_buf());
    let world = World::new("rough-exchange");
    let calls = Arc::new(AtomicUsize::new(0));
    let parts = build_parts_host(&world.root, calls.clone());
    let journey = Journey;

    let mut base_brief = json!({
        "title": "Gradual rough-to-finished funnel",
        "summary": "Exchange rough parts one at a time while keeping the whole rough until ready.",
        "actor": "Evaluator",
        "goal": "Export output",
        "steps": [
            {
                "id": "land",
                "title": "Open sandbox",
                "stage": "discover",
                "channel": "web",
                "headlinePart": {
                    "role": "step-headline",
                    "brief": { "shortKind": "title", "topic": "Try live sandbox", "revisionTag": "r0" }
                },
                "copyPart": {
                    "role": "step-copy",
                    "brief": { "topic": "Explain trial", "revisionTag": "r0" }
                },
                "pagePart": {
                    "role": "step-page",
                    "brief": { "title": "Landing page", "revisionTag": "r0" }
                },
                "visuals": [
                    {
                        "id": "sandbox-preview",
                        "caption": "Sandbox preview",
                        "imagePart": {
                            "role": "step-preview",
                            "brief": { "picture": "Sandbox terminal", "minWidth": 640 }
                        }
                    }
                ],
                "choices": [{ "id": "go", "label": "Continue", "target": "arrive" }]
            },
            {
                "id": "arrive",
                "title": "Export",
                "stage": "arrive",
                "channel": "web"
            }
        ],
        "rights": { "holder": "House", "license": "CC-BY-4.0", "territories": ["001"], "audience": "general" }
    });

    // v1: rough whole with all 4 rough parts.
    let o1: Order = serde_json::from_value(json!({
        "contract": 1,
        "order": OrderId::mint().unwrap(),
        "kind": KIND_JOURNEY,
        "work": "gradual-funnel",
        "rough": true,
        "brief": base_brief,
        "requestedAt": "2027-01-04T09:00:00.000Z[UTC]"
    }))
    .unwrap();
    let r1 = cgs::kit::run(&journey, &o1, &world.env_with_parts(&o1, &door, &parts)).unwrap();
    assert!(r1.rough);
    let mut prev = r1.creations[0];

    // Exchange step-copy alone (`rough: false` on copyPart while parent stays `rough: true`).
    base_brief["steps"][0]["copyPart"]["rough"] = json!(false);
    base_brief["steps"][0]["copyPart"]["brief"]["revisionTag"] = json!("fin-copy");
    let o2: Order = serde_json::from_value(json!({
        "contract": 1,
        "order": OrderId::mint().unwrap(),
        "kind": KIND_JOURNEY,
        "revises": { "creation": prev.creation, "version": prev.version },
        "part": "step-copy",
        "rough": true,
        "brief": base_brief,
        "requestedAt": "2027-01-04T09:01:00.000Z[UTC]"
    }))
    .unwrap();
    let r2 = cgs::kit::run(&journey, &o2, &world.env_with_parts(&o2, &door, &parts)).unwrap();
    assert!(
        r2.rough,
        "whole must remain rough while other parts are rough"
    );
    prev = r2.creations[0];

    // Exchange the remaining three parts one by one.
    base_brief["steps"][0]["headlinePart"]["rough"] = json!(false);
    base_brief["steps"][0]["headlinePart"]["brief"]["revisionTag"] = json!("fin-head");
    let o3: Order = serde_json::from_value(json!({
        "contract": 1,
        "order": OrderId::mint().unwrap(),
        "kind": KIND_JOURNEY,
        "revises": { "creation": prev.creation, "version": prev.version },
        "part": "step-headline",
        "rough": true,
        "brief": base_brief,
        "requestedAt": "2027-01-04T09:02:00.000Z[UTC]"
    }))
    .unwrap();
    let r3 = cgs::kit::run(&journey, &o3, &world.env_with_parts(&o3, &door, &parts)).unwrap();
    assert!(r3.rough);
    prev = r3.creations[0];

    base_brief["steps"][0]["pagePart"]["rough"] = json!(false);
    base_brief["steps"][0]["pagePart"]["brief"]["revisionTag"] = json!("fin-page");
    let o4: Order = serde_json::from_value(json!({
        "contract": 1,
        "order": OrderId::mint().unwrap(),
        "kind": KIND_JOURNEY,
        "revises": { "creation": prev.creation, "version": prev.version },
        "part": "step-page",
        "rough": true,
        "brief": base_brief,
        "requestedAt": "2027-01-04T09:03:00.000Z[UTC]"
    }))
    .unwrap();
    let r4 = cgs::kit::run(&journey, &o4, &world.env_with_parts(&o4, &door, &parts)).unwrap();
    assert!(r4.rough);
    prev = r4.creations[0];

    base_brief["steps"][0]["visuals"][0]["imagePart"]["rough"] = json!(false);
    let o5: Order = serde_json::from_value(json!({
        "contract": 1,
        "order": OrderId::mint().unwrap(),
        "kind": KIND_JOURNEY,
        "revises": { "creation": prev.creation, "version": prev.version },
        "part": "step-preview",
        "rough": true,
        "brief": base_brief,
        "requestedAt": "2027-01-04T09:04:00.000Z[UTC]"
    }))
    .unwrap();
    let r5 = cgs::kit::run(&journey, &o5, &world.env_with_parts(&o5, &door, &parts)).unwrap();
    assert!(r5.rough);
    prev = r5.creations[0];

    // Now promote the whole to finished (`rough: false`) with all parts already finished.
    let o6: Order = serde_json::from_value(json!({
        "contract": 1,
        "order": OrderId::mint().unwrap(),
        "kind": KIND_JOURNEY,
        "revises": { "creation": prev.creation, "version": prev.version },
        "rough": false,
        "brief": base_brief,
        "requestedAt": "2027-01-04T09:05:00.000Z[UTC]"
    }))
    .unwrap();
    let r6 = cgs::kit::run(&journey, &o6, &world.env_with_parts(&o6, &door, &parts)).unwrap();
    assert_eq!(r6.state, OrderState::Made);
    assert!(!r6.rough);
    let md = std::fs::read_to_string(
        world
            .root
            .join("store/works/gradual-funnel/versions/6/journey.md"),
    )
    .unwrap();
    assert!(md.contains("Try live sandbox (fin-head)"));
    assert!(md.contains("Contracted step guidance (fin-copy)."));
}

#[test]
fn static_brief_faults_refuse_before_spending_on_paid_parts() {
    let door = FileDoor::new(Path::new("tests/it/fixtures/door.json").to_path_buf());
    let world = World::new("precheck-spend");
    let calls = Arc::new(AtomicUsize::new(0));
    let parts = build_parts_host(&world.root, calls.clone());
    let journey = Journey;

    let order_id = OrderId::mint().unwrap();
    let app_id = approve_order(&world, order_id, "1.00", "it/approve-precheck");
    let bad_target_order: Order = serde_json::from_value(json!({
        "contract": 1,
        "order": order_id,
        "kind": KIND_JOURNEY,
        "approval": app_id,
        "limits": { "costLimit": { "amount": "1.00", "currency": "USD" } },
        "brief": {
            "title": "Bad target with paid part",
            "summary": "Must refuse before calling paid imagePart.",
            "actor": "Buyer",
            "goal": "Done",
            "steps": [
                {
                    "id": "s1",
                    "title": "Step 1",
                    "visuals": [{
                        "id": "v1",
                        "caption": "Paid photo",
                        "imagePart": {
                            "role": "paid-pic",
                            "share": { "amount": "0.05", "currency": "USD" },
                            "brief": { "picture": "Photo", "minWidth": 640 }
                        }
                    }],
                    "choices": [{ "id": "c1", "label": "Next", "target": "missing-step" }]
                }
            ],
            "rights": { "holder": "House", "license": "CC-BY-4.0", "territories": ["001"], "audience": "general" }
        },
        "requestedAt": "2027-01-04T09:00:00.000Z[UTC]"
    }))
    .unwrap();
    let approvals = StoreApprovals(&world.store);
    let mut env = world.env_with_parts(&bad_target_order, &door, &parts);
    env.approvals = &approvals;
    let err = cgs::kit::run(&journey, &bad_target_order, &env).unwrap_err();
    assert_eq!(err.code, Code::Invalid);
    assert_eq!(
        calls.load(Ordering::Relaxed),
        0,
        "static brief fault must refuse before contracting paid parts"
    );

    // Unreachable step after an arrive step must also refuse before spending on paid parts.
    let order_id2 = OrderId::mint().unwrap();
    let app_id2 = approve_order(&world, order_id2, "1.00", "it/approve-precheck-reach");
    let unreachable_order: Order = serde_json::from_value(json!({
        "contract": 1,
        "order": order_id2,
        "kind": KIND_JOURNEY,
        "approval": app_id2,
        "limits": { "costLimit": { "amount": "1.00", "currency": "USD" } },
        "brief": {
            "title": "Unreachable step with paid part",
            "summary": "Must refuse unreachable step before calling paid imagePart.",
            "actor": "Buyer",
            "goal": "Done",
            "steps": [
                {
                    "id": "s1",
                    "title": "Step 1",
                    "stage": "arrive",
                    "visuals": [{
                        "id": "v1",
                        "caption": "Paid photo",
                        "imagePart": {
                            "role": "paid-pic-reach",
                            "share": { "amount": "0.05", "currency": "USD" },
                            "brief": { "picture": "Photo", "minWidth": 640 }
                        }
                    }],
                    "choices": []
                },
                {
                    "id": "after",
                    "title": "Unreachable",
                    "stage": "do"
                }
            ],
            "rights": { "holder": "House", "license": "CC-BY-4.0", "territories": ["001"], "audience": "general" }
        },
        "requestedAt": "2027-01-04T09:00:00.000Z[UTC]"
    }))
    .unwrap();
    let mut env2 = world.env_with_parts(&unreachable_order, &door, &parts);
    env2.approvals = &approvals;
    let err2 = cgs::kit::run(&journey, &unreachable_order, &env2).unwrap_err();
    assert_eq!(err2.code, Code::Invalid);
    assert_eq!(
        calls.load(Ordering::Relaxed),
        0,
        "unreachable step with contracted paid parts must refuse before calling make.parts"
    );
}

#[test]
fn newline_stage_channel_and_fragment_mark_do_not_corrupt_marks_or_links() {
    struct FragWebGen;
    impl Generator for FragWebGen {
        fn declaration(&self) -> Declaration {
            Declaration {
                contract: cgs::CONTRACT,
                letter: "w".to_owned(),
                version: "0.1.0".to_owned(),
                kinds: vec![KindDecl {
                    kind: "web.page".to_owned(),
                    brief: json!({ "type": "object" }),
                    styles: Styles::none(),
                    presets: BTreeMap::new(),
                    determinism: Determinism::Repeatable,
                    needs: Vec::new(),
                    marks: vec![MarkDecl::new("section", MarkKind::Place)],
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
            Ok(Made {
                outputs: vec![MadeOutput {
                    role: "page".to_owned(),
                    bytes: b"<main>Ok</main>".to_vec(),
                    media_type: "text/html".to_owned(),
                    pixels: None,
                    duration_ms: None,
                }],
                alt: BTreeMap::from([("en".to_owned(), "Frag page".to_owned())]),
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
                settings: Map::new(),
                prompt: None,
                seed: None,
                by: By::CODE,
                used_fields: BTreeMap::new(),
                not_followed: Vec::new(),
                adjustments: Vec::new(),
                check_results: Vec::new(),
                marks: vec![Mark {
                    id: "section".to_owned(),
                    kind: MarkKind::Place,
                    position: MarkPosition::Text("sec)\nbreak".to_owned()),
                    length: Some(1),
                    words: None,
                }],
            })
        }
    }

    let door = FileDoor::new(Path::new("tests/it/fixtures/door.json").to_path_buf());
    let world = World::new("sanitize-stage-frag");
    let parts = LocalParts::new()
        .route(
            "text.short",
            world.root.join("cgst"),
            world.root.join("st"),
            crate::common::NullPartGen("t", "text.short"),
        )
        .route(
            "text.passage",
            world.root.join("cgst"),
            world.root.join("sp"),
            crate::common::NullPartGen("t", "text.passage"),
        )
        .route(
            "web.page",
            world.root.join("cgsw"),
            world.root.join("sw"),
            FragWebGen,
        )
        .route(
            "image.picture",
            world.root.join("cgsi"),
            world.root.join("si"),
            crate::common::NullPartGen("i", "image.picture"),
        );

    let ord = make_order(json!({
        "title": "Sanitization funnel",
        "summary": "Tests stage/channel newlines and fragment mark escaping.",
        "actor": "User",
        "goal": "Done",
        "steps": [
            {
                "id": "s1",
                "title": "Step 1",
                "stage": "discover\nextra",
                "channel": "web\napp",
                "pagePart": { "role": "p1", "brief": { "title": "P1" } },
                "choices": [{ "id": "c1", "label": "Next", "target": "s2" }],
                "exits": [{ "id": "e1", "label": "Quit" }]
            },
            {
                "id": "s2",
                "title": "Step 2",
                "stage": "arrive"
            }
        ],
        "rights": { "holder": "House", "license": "CC-BY-4.0", "territories": ["001"], "audience": "general" }
    }));
    let out = cgs::kit::run(&Journey, &ord, &world.env_with_parts(&ord, &door, &parts)).unwrap();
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
        md.contains("Stage: discover extra · Channel: web app"),
        "{md}"
    );
    assert!(md.contains("#sec%29%20break)"), "{md}");
}

#[test]
fn input_blobs_and_optional_non_image_omitted_parts_work() {
    let door = FileDoor::new(Path::new("tests/it/fixtures/door.json").to_path_buf());
    let world = World::new("inputs-and-omitted");
    let calls = Arc::new(AtomicUsize::new(0));
    let parts = build_parts_host(&world.root, calls);
    let journey = Journey;

    let stage_creation =
        |bytes: &[u8], media: &str, role: &str, kind: &str, alt: Option<&str>| -> Input {
            let desc = world.store.put_blob(bytes, media).unwrap();
            let cid = CreationId::mint().unwrap();
            let vid = VersionId::mint().unwrap();
            let mut alt_map = BTreeMap::new();
            if let Some(a) = alt {
                alt_map.insert("en".to_owned(), a.to_owned());
            }
            let info = CreationInfo {
                contract: cgs::CONTRACT,
                creation: cid,
                version: vid,
                previous: None,
                kind: kind.to_owned(),
                style: None,
                preset: None,
                profile: None,
                made_at: Instant::parse("2027-01-04T08:00:00Z").unwrap(),
                outputs: vec![cgs::noun::Output {
                    role: role.to_owned(),
                    descriptor: desc.clone(),
                    pixels: None,
                    duration_ms: None,
                }],
                alt: alt_map,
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
                origin: Origin {
                    generator: "cgst".to_owned(),
                    generator_version: "0.1.0".to_owned(),
                    order: OrderId::mint().unwrap(),
                },
                tool: None,
                parents: Vec::new(),
                rough: false,
                unproven_checks: Vec::new(),
            };
            world
                .store
                .put(
                    &info,
                    &cgs::noun::Recipe {
                        contract: cgs::CONTRACT,
                        creation: Some(cid),
                        version: Some(vid),
                        order: {
                            let mut ord = make_order(json!({ "seed": role }));
                            ord.order = OrderId::mint().unwrap();
                            ord.work = Some(format!("input-{role}"));
                            ord
                        },
                        layers: cgs::noun::Layers {
                            root: "0.1.0".to_owned(),
                            generator: cgs::noun::GeneratorLayer {
                                piece: "cgst".to_owned(),
                                version: "0.1.0".to_owned(),
                            },
                            loading: None,
                            design: Vec::new(),
                            style: None,
                            skills: Vec::new(),
                            story: None,
                            outline: None,
                        },
                        rounds: Vec::new(),
                        result: cgs::noun::Ended::Accepted,
                        determinism: Determinism::Repeatable,
                    },
                )
                .unwrap();
            Input::Creation {
                role: role.to_owned(),
                creation: cid,
                version: vid,
            }
        };

    let head_in = stage_creation(
        b"Custom Step Heading",
        "text/plain",
        "head-in",
        "text.short",
        None,
    );
    let copy_in = stage_creation(
        b"First input paragraph.\n\nSecond input paragraph.",
        "text/markdown",
        "copy-in",
        "text.passage",
        None,
    );
    let page_in = stage_creation(
        b"<main>Page input</main>",
        "text/html",
        "page-in",
        "web.page",
        None,
    );
    let pic_in = stage_creation(
        &[137, 80, 78, 71, 13, 10, 26, 10],
        "image/png",
        "pic-in",
        "image.picture",
        Some("Input diagram alt text"),
    );

    let ord: Order = serde_json::from_value(json!({
        "contract": 1,
        "order": OrderId::mint().unwrap(),
        "kind": KIND_JOURNEY,
        "work": "inputs-omitted-work",
        "inputs": [head_in, copy_in, page_in, pic_in],
        "brief": {
            "title": "Input and optional parts test",
            "summary": "Exercises all four input roles and optional failing non-image parts.",
            "actor": "Tester",
            "goal": "Verified",
            "steps": [
                {
                    "id": "step-inputs",
                    "title": "Fallback title",
                    "stage": "discover",
                    "channel": "web",
                    "headlineInput": "head-in",
                    "copyInput": "copy-in",
                    "pageInput": "page-in",
                    "visuals": [{
                        "id": "vis-in",
                        "caption": "Input visual",
                        "inputRole": "pic-in"
                    }],
                    "choices": [{
                        "id": "opt-cta",
                        "label": "Fallback CTA",
                        "target": "step-opt-parts",
                        "shortPart": {
                            "role": "opt-cta-part",
                            "optional": true,
                            "brief": { "shortKind": "label", "topic": "x", "forceFail": true }
                        }
                    }]
                },
                {
                    "id": "step-opt-parts",
                    "title": "Optional failing parts",
                    "stage": "arrive",
                    "channel": "web",
                    "headlinePart": {
                        "role": "opt-head",
                        "optional": true,
                        "brief": { "shortKind": "title", "topic": "x", "forceFail": true }
                    },
                    "copyPart": {
                        "role": "opt-copy",
                        "optional": true,
                        "brief": { "topic": "x", "forceFail": true }
                    },
                    "pagePart": {
                        "role": "opt-page",
                        "optional": true,
                        "brief": { "title": "x", "forceFail": true }
                    }
                }
            ],
            "rights": { "holder": "House", "license": "CC-BY-4.0", "territories": ["001"], "audience": "general" }
        },
        "requestedAt": "2027-01-04T09:00:00.000Z[UTC]"
    }))
    .unwrap();
    let out = cgs::kit::run(&journey, &ord, &world.env_with_parts(&ord, &door, &parts)).unwrap();
    assert_eq!(out.state, OrderState::Made, "{out:#?}");

    let json_bytes = std::fs::read(
        world
            .root
            .join("store/works/inputs-omitted-work/versions/1/journey.json"),
    )
    .unwrap();
    let plan: Value = serde_json::from_slice(&json_bytes).unwrap();
    assert_eq!(plan["steps"][0]["title"], json!("Custom Step Heading"));
    assert_eq!(
        plan["steps"][0]["copy"],
        json!(["First input paragraph.", "Second input paragraph."])
    );
    assert!(
        plan["steps"][0]["webPage"]["uri"]
            .as_str()
            .unwrap()
            .starts_with("cgs://blob/")
    );
    assert!(
        plan["steps"][0]["visuals"][0]["targetUri"]
            .as_str()
            .unwrap()
            .starts_with("cgs://blob/")
    );
    let omitted = plan["omittedParts"]
        .as_array()
        .expect("expected omittedParts array");
    let omitted_roles: Vec<&str> = omitted.iter().filter_map(|p| p["role"].as_str()).collect();
    for expected in ["opt-cta-part", "opt-head", "opt-copy", "opt-page"] {
        assert!(
            omitted_roles.contains(&expected),
            "expected omitted part {expected:?} in {omitted:#?}"
        );
    }
}
