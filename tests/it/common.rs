use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use cgs::cal::convention::agent::{Context, IdempotencyKey};
use cgs::cal::convention::envelope::{Actor, Cause};
use cgs::cal::convention::external::External;
use cgs::door::Door;
use cgs::kit::{Check, Env, Generator, Made, MadeOutput, Make};
use cgs::noun::{By, Declaration, Determinism, KindDecl, Order, Rights, Styles};
use cgs::parts::{LocalParts, Parts};
use cgs::sink::MemorySink;
use cgs::store::{FsStore, OrderState, Store as _};
use cgs::tools::CliTools;
use cgsj::generator::Journey;
use serde_json::{Map, Value, json};

pub fn temp_dir(label: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    let p = std::env::temp_dir().join(format!("cgsj-it-{label}-{}-{id}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

pub fn default_tools() -> CliTools {
    CliTools::new()
        .with_letter("j")
        .with_program("own", env!("CARGO_BIN_EXE_cgsj-own"))
}

pub struct World {
    pub root: PathBuf,
    pub store: FsStore,
    pub sink: MemorySink,
    pub parts: LocalParts,
    pub tools: CliTools,
}

impl World {
    pub fn new(label: &str) -> Self {
        let root = temp_dir(label);
        let store = FsStore::new(root.join("store"));
        let sink = MemorySink::default();
        let parts = default_parts(&root);
        let tools = default_tools();
        Self {
            root,
            store,
            sink,
            parts,
            tools,
        }
    }

    pub fn env<'a>(&'a self, order: &Order, door: &'a dyn Door) -> Env<'a> {
        self.env_with_parts(order, door, &self.parts)
    }

    pub fn env_with_parts<'a>(
        &'a self,
        order: &Order,
        door: &'a dyn Door,
        parts: &'a dyn Parts,
    ) -> Env<'a> {
        let mut env = Env::new(
            &self.store,
            &self.sink,
            door,
            Context {
                actor: Actor::rule("cgs.j.test"),
                cause: Cause::Outside(External::new("test", "it", "run").unwrap()),
                run: None,
                key: IdempotencyKey::new(&format!("it/{}", order.order)).unwrap(),
            },
        );
        env.parts = Some(parts);
        env.tools = Some(&self.tools);
        env
    }
}

impl Drop for World {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

pub struct NullPartGen(pub &'static str, pub &'static str);

impl Generator for NullPartGen {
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
                marks: Vec::new(),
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
        let (role, media_type, bytes, mark_id) = match self.1 {
            "text.short" => ("text", "text/plain", b"Stand-in short".to_vec(), "line"),
            "text.passage" => (
                "text",
                "text/markdown",
                b"Stand-in passage paragraph.".to_vec(),
                "paragraph",
            ),
            "web.page" => (
                "page",
                "text/html",
                b"<main>Page</main>".to_vec(),
                "section",
            ),
            "image.picture" => (
                "picture",
                "image/png",
                vec![137, 80, 78, 71, 13, 10, 26, 10],
                "frame",
            ),
            _ => ("out", "text/plain", b"ok".to_vec(), "out"),
        };
        let mut alt = BTreeMap::new();
        if self.1 == "image.picture" {
            alt.insert("en".to_owned(), "Stand-in picture".to_owned());
        }
        Ok(Made {
            outputs: vec![MadeOutput {
                role: role.to_owned(),
                bytes,
                media_type: media_type.to_owned(),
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
            settings: Map::new(),
            prompt: None,
            seed: None,
            by: By::CODE,
            used_fields: BTreeMap::new(),
            not_followed: Vec::new(),
            adjustments: Vec::new(),
            check_results: Vec::new(),
            marks: vec![cgs::noun::Mark {
                id: mark_id.to_owned(),
                kind: cgs::noun::MarkKind::Place,
                position: cgs::noun::MarkPosition::Number(1),
                length: Some(1),
                words: None,
            }],
        })
    }
}

pub fn default_parts(root: &Path) -> LocalParts {
    LocalParts::new()
        .route(
            "text.short",
            root.join("cgst"),
            root.join("null-store-t-short"),
            NullPartGen("t", "text.short"),
        )
        .route(
            "text.passage",
            root.join("cgst"),
            root.join("null-store-t-passage"),
            NullPartGen("t", "text.passage"),
        )
        .route(
            "web.page",
            root.join("cgsw"),
            root.join("null-store-w"),
            NullPartGen("w", "web.page"),
        )
        .route(
            "image.picture",
            root.join("cgsi"),
            root.join("null-store-i"),
            NullPartGen("i", "image.picture"),
        )
}

pub fn make_order(brief: Value) -> Order {
    serde_json::from_value(json!({
        "contract": 1,
        "order": cgs::noun::OrderId::mint().unwrap(),
        "kind": cgsj::brief::KIND_JOURNEY,
        "brief": brief,
        "requestedAt": "2027-01-04T09:00:00.000Z[UTC]"
    }))
    .unwrap()
}

/// Runs an order and returns `(journey_json, journey_md)`.
pub fn run_with_door(order: &Order, door: &dyn Door) -> (Value, String) {
    let world = World::new("run");
    let journey = Journey;
    let outcome = cgs::kit::run(&journey, order, &world.env(order, door)).unwrap();
    assert_eq!(outcome.state, OrderState::Made, "{outcome:#?}");
    let at = outcome.creations[0];
    let info = world
        .store
        .info(at.creation, cgs::store::VersionQuery::Version(at.version))
        .unwrap();
    let json_out = info
        .outputs
        .iter()
        .find(|o| o.role == "journey" && o.descriptor.media_type == "application/json")
        .expect("missing journey JSON output");
    let md_out = info
        .outputs
        .iter()
        .find(|o| o.role == "journey" && o.descriptor.media_type == "text/markdown")
        .expect("missing journey Markdown output");
    let json_bytes = world
        .store
        .read_blob(&json_out.descriptor.digest, 0, None)
        .unwrap();
    let md_bytes = world
        .store
        .read_blob(&md_out.descriptor.digest, 0, None)
        .unwrap();
    let plan: Value = serde_json::from_slice(&json_bytes).unwrap();
    let md = String::from_utf8(md_bytes).unwrap();
    (plan, md)
}

fn normalize_field(f: &mut Value, level: &str) {
    if let Some(obj) = f.as_object_mut() {
        obj.entry("level".to_owned())
            .or_insert_with(|| Value::String(level.to_owned()));
        let id = obj
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or("field")
            .to_owned();
        obj.entry("about".to_owned()).or_insert(Value::String(id));
    }
}

fn normalize_entry(entry: &mut Value) {
    if let Some(obj) = entry.as_object_mut() {
        let level = obj
            .get("resolved")
            .and_then(Value::as_str)
            .unwrap_or("test")
            .to_owned();
        if let Some(fields) = obj.get_mut("fields").and_then(Value::as_array_mut) {
            for f in fields {
                normalize_field(f, &level);
            }
        }
        if let Some(parts) = obj.get_mut("parts").and_then(Value::as_array_mut) {
            for p in parts {
                if let Some(pobj) = p.as_object_mut() {
                    pobj.entry("level".to_owned())
                        .or_insert_with(|| Value::String(level.clone()));
                    if let Some(pfields) = pobj.get_mut("fields").and_then(Value::as_array_mut) {
                        for pf in pfields {
                            normalize_field(pf, &level);
                        }
                    }
                }
            }
        }
        if let Some(refs) = obj.get_mut("references").and_then(Value::as_object_mut) {
            for r in refs.values_mut() {
                normalize_entry(r);
            }
        }
    }
}

pub fn door_with_entries(mut entries: BTreeMap<String, Value>) -> Value {
    for entry in entries.values_mut() {
        normalize_entry(entry);
    }
    let base: Value =
        serde_json::from_str(include_str!("fixtures/door.json")).expect("valid door fixture");
    let mut obj = base.as_object().unwrap().clone();
    obj.insert(
        "entries".to_owned(),
        Value::Object(entries.into_iter().collect()),
    );
    Value::Object(obj)
}

pub fn load_bundle_door(dir: &Path, bundle: &Value) -> cgs::door::FileDoor {
    let p = dir.join("bundle.json");
    std::fs::write(&p, serde_json::to_vec_pretty(bundle).unwrap()).unwrap();
    cgs::door::FileDoor::new(p)
}
