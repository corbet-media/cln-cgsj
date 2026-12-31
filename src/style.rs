//! Resolved `cds` descriptions for fields `cgsj` follows (`brand`, `look`, `journey`, `ui`,
//! `motion`, `page`, `image`, `tone`) and `"cgsj-neutral-flow"` built-in fallback. Unfollowed visual,
//! pixel-layout, camera, and print-sheet fields stay out of `uses.toml` so the root reports them
//! in `notFollowed`.
//!
//! Person's verbatim `words` win over derived `cds` fields whenever they disagree.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use cgs::descriptions::{EntryView, MadeNotFollowed, Uses};
use cgs::door::Usual;
use cgs::noun::PersonNote;
pub use cgs_tone::{ExampleWordsRef, FieldInput, HeadingCase, Tone, ToneSetting, WordSwap};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::usual;

pub const NEUTRAL_DESCRIPTION: &str = "cgsj-neutral-flow";

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrandParams {
    pub display_name: Option<String>,
    pub slogan: Option<String>,
    pub short_name: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LookParams {
    pub brand: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JourneyPartSeed {
    pub id: String,
    pub about: String,
    pub stage: Option<String>,
    pub channel: Option<String>,
    pub user_action: Option<String>,
    pub system_response: Option<String>,
    pub required: Option<String>,
    pub when: Option<String>,
    pub choices: Vec<String>,
    pub exits: Vec<String>,
    pub mindset: Option<String>,
    pub feeling: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JourneyParams {
    pub character: Vec<String>,
    pub signature: Option<String>,
    pub never: Vec<String>,
    pub actor: Option<String>,
    pub trigger: Option<String>,
    pub goal: Option<String>,
    pub scope: String,
    pub ordering: String,
    pub progress_cue: String,
    pub backtracking: String,
    pub persistence: String,
    pub prerequisites: Vec<String>,
    pub time_budget: Option<f64>,
    pub abandon_rule: Vec<String>,
    pub parts: Vec<JourneyPartSeed>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UiParams {
    pub navigation: String,
    pub grouping: String,
    pub destructive_guard: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MotionParams {
    pub transition: String,
    pub stillness: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageParams {
    pub header_place: String,
    pub header_content: Vec<String>,
    pub footer_place: String,
    pub footer_content: Vec<String>,
    pub paragraph_gap_lines: f64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageParams {
    pub aspect: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VerbatimOverrides {
    pub navigation: Option<String>,
    pub grouping: Option<String>,
    pub frontmatter: Option<bool>,
    pub header_place: Option<String>,
    pub footer_place: Option<String>,
    pub backtracking: Option<String>,
    pub progress_cue: Option<String>,
    pub ordering: Option<String>,
    pub persistence: Option<String>,
    pub heading_case: Option<String>,
}

#[derive(Clone, Debug)]
pub struct ResolvedJourneyStyle {
    pub description_name: String,
    pub brand: BrandParams,
    pub look: LookParams,
    pub journey: JourneyParams,
    pub ui: UiParams,
    pub motion: MotionParams,
    pub page: PageParams,
    pub image: ImageParams,
    pub tone: Tone,
    pub tone_words: Vec<String>,
    pub example_overrides: BTreeMap<String, String>,
    pub entry_words: Vec<String>,
    pub person_words: Vec<String>,
    pub verbatim_overrides: Vec<String>,
    pub verbatim: VerbatimOverrides,
    pub used_fields: BTreeMap<String, Vec<String>>,
    pub not_followed: Vec<MadeNotFollowed>,
    journey_part_fields: BTreeSet<&'static str>,
}

fn followed_tone_fields() -> &'static BTreeSet<String> {
    static FIELDS: OnceLock<BTreeSet<String>> = OnceLock::new();
    FIELDS.get_or_init(|| {
        Uses::from_toml(crate::generator::USES_TOML)
            .expect("valid USES_TOML")
            .category
            .get("tone")
            .map(|m| m.keys().cloned().collect())
            .unwrap_or_default()
    })
}

impl ResolvedJourneyStyle {
    /// Resolves journey-relevant `cds` entries and applies verbatim person word overrides.
    pub fn resolve(entries: &BTreeMap<String, EntryView>, person_words: &[PersonNote]) -> Self {
        Self::resolve_for_order(entries, person_words, None, usual::copy())
    }

    /// Resolves `cds` entries for an order (allowing `order.language` to supersede `tone.language-tag`).
    ///
    /// `usual` is what the door says counts when nobody says anything.
    pub fn resolve_for_order(
        entries: &BTreeMap<String, EntryView>,
        person_words: &[PersonNote],
        order_language: Option<&str>,
        usual: &Usual,
    ) -> Self {
        let mut used_fields: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut not_followed: Vec<MadeNotFollowed> = Vec::new();
        let mut entry_words = Vec::new();

        for ev in entries.values() {
            for w in &ev.words {
                if !w.text.trim().is_empty() {
                    entry_words.push(w.text.clone());
                }
            }
        }

        let has_top_brand = entries.contains_key("brand");
        let has_top_look = entries.contains_key("look");
        let has_top_motion = entries.contains_key("motion");

        let mut look = LookParams::default();
        let mut resolved_look: Option<&EntryView> = None;
        let mut page_resolved_look = false;

        if let Some(l) = entries.get("look") {
            resolved_look = Some(l);
            if let Some(raw_brand) = l.value("brand").filter(|v| !v.is_null()) {
                if has_top_brand {
                    not_followed.push(MadeNotFollowed {
                        category: "look".to_owned(),
                        field: "brand".to_owned(),
                        value: raw_brand.clone(),
                        reason: "look.brand is shadowed by top-level brand entry".to_owned(),
                    });
                } else if let Some(b_name) = str_val(Some(raw_brand))
                    && ref_entry(l, "brand").is_some()
                {
                    look.brand = Some(b_name);
                    push_used(&mut used_fields, Some("look"), vec!["brand".to_owned()]);
                } else {
                    not_followed.push(MadeNotFollowed {
                        category: "look".to_owned(),
                        field: "brand".to_owned(),
                        value: raw_brand.clone(),
                        reason: "referenced look.brand entry is absent from references".to_owned(),
                    });
                }
            }
        }
        if resolved_look.is_none()
            && let Some(p) = entries.get("page")
            && let Some(raw_look) = p.value("look").filter(|v| !v.is_null())
        {
            if let Some(l_ref) = ref_entry(p, "look") {
                if has_top_brand {
                    resolved_look = Some(l_ref);
                    page_resolved_look = true;
                    not_followed.push(MadeNotFollowed {
                        category: "page".to_owned(),
                        field: "look".to_owned(),
                        value: raw_look.clone(),
                        reason: "page.look brand fallback is shadowed by top-level brand entry"
                            .to_owned(),
                    });
                } else if let Some(b_name) = str_val(l_ref.value("brand"))
                    && ref_entry(l_ref, "brand").is_some()
                {
                    resolved_look = Some(l_ref);
                    page_resolved_look = true;
                    look.brand = Some(b_name);
                    push_used(&mut used_fields, Some("page"), vec!["look".to_owned()]);
                } else {
                    not_followed.push(MadeNotFollowed {
                        category: "page".to_owned(),
                        field: "look".to_owned(),
                        value: raw_look.clone(),
                        reason: "referenced page.look entry has no resolvable look.brand for journey.funnel".to_owned(),
                    });
                }
            } else {
                not_followed.push(MadeNotFollowed {
                    category: "page".to_owned(),
                    field: "look".to_owned(),
                    value: raw_look.clone(),
                    reason: "referenced page.look entry is absent from references".to_owned(),
                });
            }
        }
        if resolved_look.is_none()
            && let Some(u) = entries.get("ui")
            && let Some(raw_look) = u.value("look").filter(|v| !v.is_null())
        {
            if let Some(l_ref) = ref_entry(u, "look") {
                if has_top_brand {
                    resolved_look = Some(l_ref);
                    not_followed.push(MadeNotFollowed {
                        category: "ui".to_owned(),
                        field: "look".to_owned(),
                        value: raw_look.clone(),
                        reason: "ui.look brand fallback is shadowed by top-level brand entry"
                            .to_owned(),
                    });
                } else if let Some(b_name) = str_val(l_ref.value("brand"))
                    && ref_entry(l_ref, "brand").is_some()
                {
                    resolved_look = Some(l_ref);
                    look.brand = Some(b_name);
                    push_used(&mut used_fields, Some("ui"), vec!["look".to_owned()]);
                } else {
                    not_followed.push(MadeNotFollowed {
                        category: "ui".to_owned(),
                        field: "look".to_owned(),
                        value: raw_look.clone(),
                        reason: "referenced ui.look entry has no resolvable look.brand for journey.funnel".to_owned(),
                    });
                }
            } else {
                not_followed.push(MadeNotFollowed {
                    category: "ui".to_owned(),
                    field: "look".to_owned(),
                    value: raw_look.clone(),
                    reason: "referenced ui.look entry is absent from references".to_owned(),
                });
            }
        }

        let mut brand = BrandParams::default();
        if let Some(b) = entries.get("brand") {
            resolve_brand(b, &mut brand, Some("brand"), &mut used_fields);
        } else if let Some(l) = resolved_look
            && let Some(b_ref) = ref_entry(l, "brand")
        {
            resolve_brand(b_ref, &mut brand, None, &mut used_fields);
        }

        let mut journey: JourneyParams = usual.start(usual::copy(), "journey", |entry, out| {
            resolve_journey(entry, out, &mut BTreeMap::new(), &mut Vec::new());
        });
        let journey_part_fields = if let Some(j) = entries.get("journey") {
            resolve_journey(j, &mut journey, &mut used_fields, &mut not_followed)
        } else {
            BTreeSet::new()
        };

        let mut motion: MotionParams = usual.start(usual::copy(), "motion", |entry, out| {
            resolve_motion(entry, out, None, &mut BTreeMap::new(), &mut Vec::new())
        });
        if let Some(m) = entries.get("motion") {
            resolve_motion(
                m,
                &mut motion,
                Some("motion"),
                &mut used_fields,
                &mut not_followed,
            );
        }

        let mut ui: UiParams = usual.start(usual::copy(), "ui", |entry, out| {
            resolve_ui(entry, out, &mut BTreeMap::new(), &mut Vec::new())
        });
        if let Some(u) = entries.get("ui") {
            let look_shadowed = has_top_look || page_resolved_look;
            if let Some(raw_look) = u.value("look").filter(|v| !v.is_null())
                && look_shadowed
            {
                not_followed.push(MadeNotFollowed {
                    category: "ui".to_owned(),
                    field: "look".to_owned(),
                    value: raw_look.clone(),
                    reason: "ui.look is shadowed by top-level look or page.look entry".to_owned(),
                });
            }
            if let Some(raw_motion) = u.value("motion").filter(|v| !v.is_null()) {
                if has_top_motion {
                    not_followed.push(MadeNotFollowed {
                        category: "ui".to_owned(),
                        field: "motion".to_owned(),
                        value: raw_motion.clone(),
                        reason: "ui.motion is shadowed by top-level motion entry".to_owned(),
                    });
                } else if let Some(m_ref) = ref_entry(u, "motion") {
                    resolve_motion(
                        m_ref,
                        &mut motion,
                        None,
                        &mut used_fields,
                        &mut not_followed,
                    );
                    push_used(&mut used_fields, Some("ui"), vec!["motion".to_owned()]);
                } else {
                    not_followed.push(MadeNotFollowed {
                        category: "ui".to_owned(),
                        field: "motion".to_owned(),
                        value: raw_motion.clone(),
                        reason: "referenced ui.motion entry is absent from references".to_owned(),
                    });
                }
            }
            resolve_ui(u, &mut ui, &mut used_fields, &mut not_followed);
        }

        let mut page: PageParams = usual.start(usual::copy(), "page", |entry, out| {
            resolve_page(entry, out, false, &mut BTreeMap::new(), &mut Vec::new())
        });
        if let Some(p) = entries.get("page") {
            resolve_page(
                p,
                &mut page,
                has_top_look,
                &mut used_fields,
                &mut not_followed,
            );
        }

        let mut image = ImageParams::default();
        if let Some(i) = entries.get("image") {
            resolve_image(i, &mut image, &mut used_fields, &mut not_followed);
        }

        let mut example_overrides = BTreeMap::new();
        let mut tone_words = Vec::new();
        let mut tone = Tone::default();
        if let Some(tone_ev) = entries.get("tone") {
            for w in &tone_ev.words {
                if !w.text.trim().is_empty() {
                    tone_words.push(w.text.clone());
                }
            }
            let followed = followed_tone_fields();
            let inputs = tone_ev
                .fields
                .iter()
                .filter(|f| followed.contains(&f.id))
                .map(|f| {
                    if let Some(ex) = &f.example {
                        example_overrides.insert(
                            format!("tone.{}", f.id),
                            format!("example {:?} ({}): {}", ex.id, ex.level, ex.note),
                        );
                    }
                    FieldInput {
                        id: &f.id,
                        value: f.value.as_ref(),
                        example: f.example.as_ref().map(|ex| ExampleWordsRef {
                            id: &ex.id,
                            level: &ex.level,
                            note: &ex.note,
                        }),
                    }
                });
            let mut read = Tone::read(inputs);
            if let Some(ToneSetting::Value(HeadingCase::Custom(s))) = &read.tone.heading_case {
                let raw_val = tone_ev
                    .value("heading-case")
                    .cloned()
                    .unwrap_or_else(|| json!(s));
                let bad = s.clone();
                read.tone.heading_case = None;
                read.used_fields.retain(|f| f != "heading-case");
                read.not_followed.push(cgs_tone::UnfollowedField {
                    field: "heading-case".to_owned(),
                    value: raw_val,
                    reason: format!("unsupported open heading-case value {bad:?}"),
                });
            }
            tone = read.tone;
            push_used(&mut used_fields, Some("tone"), read.used_fields);
            for nf in read.not_followed {
                not_followed.push(MadeNotFollowed {
                    category: "tone".to_owned(),
                    field: nf.field,
                    value: nf.value,
                    reason: nf.reason,
                });
            }
        }

        let description_name = entries
            .get("journey")
            .or_else(|| entries.get("ui"))
            .or_else(|| entries.get("page"))
            .or_else(|| entries.get("tone"))
            .or_else(|| entries.get("brand"))
            .or_else(|| entries.get("look"))
            .map(|e| e.resolved.clone())
            .unwrap_or_else(|| NEUTRAL_DESCRIPTION.to_owned());

        let pw_strings: Vec<String> = person_words.iter().map(|n| n.text.clone()).collect();
        let mut style = Self {
            description_name,
            brand,
            look,
            journey,
            ui,
            motion,
            page,
            image,
            tone,
            tone_words,
            example_overrides,
            entry_words,
            person_words: pw_strings,
            verbatim_overrides: Vec::new(),
            verbatim: VerbatimOverrides::default(),
            used_fields,
            not_followed,
            journey_part_fields,
        };
        if order_language.is_some() {
            style.mark_not_followed(
                entries,
                "tone",
                "language-tag",
                "overridden by order.language",
            );
        }
        style.apply_verbatim_overrides(entries);
        style.reconcile_hidden_fields(entries);
        style
    }

    pub fn tone_language_tag(&self) -> Option<&str> {
        self.tone
            .language_tag
            .as_ref()
            .and_then(ToneSetting::as_value)
            .map(String::as_str)
    }

    pub fn tone_prefer_words(&self) -> &[WordSwap] {
        self.tone
            .prefer_words
            .as_ref()
            .and_then(ToneSetting::as_value)
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    pub fn tone_heading_case(&self) -> &HeadingCase {
        self.tone
            .heading_case
            .as_ref()
            .and_then(ToneSetting::as_value)
            .unwrap_or(&HeadingCase::Sentence)
    }

    /// Moves a declared entry field out of `used_fields` and into `not_followed` if present
    /// via either a concrete `value` or an `example`.
    pub fn mark_not_followed(
        &mut self,
        entries: &BTreeMap<String, EntryView>,
        cat: &str,
        field: &str,
        reason: &str,
    ) {
        let Some(ev) = entries.get(cat) else {
            return;
        };
        let raw_val = match ev.field(field) {
            Some(f) => match f.value.as_ref().filter(|v| !v.is_null()) {
                Some(v) => v.clone(),
                None => match &f.example {
                    Some(ex) => json!({ "example": ex.id, "note": ex.note }),
                    None => return,
                },
            },
            None => return,
        };
        if let Some(list) = self.used_fields.get_mut(cat) {
            list.retain(|f| f != field);
            if list.is_empty() {
                self.used_fields.remove(cat);
            }
        }
        if !self
            .not_followed
            .iter()
            .any(|nf| nf.category == cat && nf.field == field)
        {
            self.not_followed.push(MadeNotFollowed {
                category: cat.to_owned(),
                field: field.to_owned(),
                value: raw_val,
                reason: reason.to_owned(),
            });
        }
    }

    /// Drops `uses.less_far` category/field pairs declared by the selected tool from
    /// both `used_fields` and `not_followed` (`cgs::kit` emits their `NotFollowed` rows itself).
    pub fn drop_less_far(&mut self, less_far: &BTreeMap<String, String>) {
        for cf in less_far.keys() {
            if let Some((cat, field)) = cf.split_once('.') {
                if let Some(list) = self.used_fields.get_mut(cat) {
                    list.retain(|f| f != field);
                    if list.is_empty() {
                        self.used_fields.remove(cat);
                    }
                }
                self.not_followed
                    .retain(|nf| !(nf.category == cat && nf.field == field));
            }
        }
    }

    /// Moves declared `cdsj` part fields that never contributed to compiled steps out of
    /// `used_fields["journey"]` and into `not_followed`.
    pub fn reconcile_cdsj_part_fields(
        &mut self,
        entries: &BTreeMap<String, EntryView>,
        used_part_fields: &BTreeSet<&'static str>,
    ) {
        let Some(ev) = entries.get("journey") else {
            return;
        };
        let unused: Vec<&'static str> = self
            .journey_part_fields
            .iter()
            .copied()
            .filter(|f| !used_part_fields.contains(f))
            .collect();
        for field in unused {
            if let Some(list) = self.used_fields.get_mut("journey") {
                list.retain(|x| x != field);
                if list.is_empty() {
                    self.used_fields.remove("journey");
                }
            }
            if !self
                .not_followed
                .iter()
                .any(|nf| nf.category == "journey" && nf.field == field)
            {
                let value = ev
                    .parts
                    .iter()
                    .find_map(|p| {
                        p.fields
                            .iter()
                            .find(|pf| pf.id == field)
                            .and_then(|pf| pf.value.as_ref())
                            .filter(|v| !v.is_null())
                    })
                    .cloned()
                    .unwrap_or(Value::Bool(true));
                self.not_followed.push(MadeNotFollowed {
                    category: "journey".to_owned(),
                    field: field.to_owned(),
                    value,
                    reason: "cdsj part field was not matched by any step".to_owned(),
                });
            }
        }
    }

    fn is_used(&self, cat: &str, field: &str) -> bool {
        self.used_fields
            .get(cat)
            .is_some_and(|list| list.iter().any(|f| f == field))
    }

    /// Applies explicit person verbatim instructions so words always win over derived fields.
    fn apply_verbatim_overrides(&mut self, entries: &BTreeMap<String, EntryView>) {
        let mut overridden: Vec<(&'static str, &'static str)> = Vec::new();
        for raw in &self.person_words {
            for clause in raw.split(['.', ',', ';', '\n']) {
                let lower = clause.trim().to_ascii_lowercase();
                if lower.is_empty() {
                    continue;
                }
                if match_positive(
                    &lower,
                    &[
                        "no toc",
                        "without step index",
                        "omit step index",
                        "no step index",
                    ],
                ) {
                    self.ui.navigation = "none".to_owned();
                    self.verbatim.navigation = Some("none".to_owned());
                    self.verbatim_overrides
                        .push("ui.navigation=none".to_owned());
                    overridden.push(("ui", "navigation"));
                } else if match_positive(
                    &lower,
                    &["include step index", "show step index", "with step index"],
                ) {
                    self.ui.navigation = "sidebar".to_owned();
                    self.verbatim.navigation = Some("sidebar".to_owned());
                    self.verbatim_overrides
                        .push("ui.navigation=sidebar".to_owned());
                    overridden.push(("ui", "navigation"));
                }
                if match_positive(
                    &lower,
                    &["no frontmatter", "without frontmatter", "omit frontmatter"],
                ) {
                    self.verbatim.frontmatter = Some(false);
                    self.verbatim_overrides.push("frontmatter=false".to_owned());
                } else if match_positive(&lower, &["with frontmatter", "include frontmatter"]) {
                    self.verbatim.frontmatter = Some(true);
                    self.verbatim_overrides.push("frontmatter=true".to_owned());
                }
                if match_positive(&lower, &["no header", "omit header"]) {
                    self.page.header_place = "none".to_owned();
                    self.verbatim.header_place = Some("none".to_owned());
                    self.verbatim_overrides
                        .push("page.header-place=none".to_owned());
                    overridden.push(("page", "header-place"));
                }
                if match_positive(&lower, &["no footer", "omit footer"]) {
                    self.page.footer_place = "none".to_owned();
                    self.verbatim.footer_place = Some("none".to_owned());
                    self.verbatim_overrides
                        .push("page.footer-place=none".to_owned());
                    overridden.push(("page", "footer-place"));
                }
                if match_positive(&lower, &["no dividers", "without dividers"]) {
                    self.ui.grouping = "whitespace".to_owned();
                    self.verbatim.grouping = Some("whitespace".to_owned());
                    self.verbatim_overrides
                        .push("ui.grouping=whitespace".to_owned());
                    overridden.push(("ui", "grouping"));
                } else if match_positive(&lower, &["with dividers", "step dividers"]) {
                    self.ui.grouping = "dividers".to_owned();
                    self.verbatim.grouping = Some("dividers".to_owned());
                    self.verbatim_overrides
                        .push("ui.grouping=dividers".to_owned());
                    overridden.push(("ui", "grouping"));
                } else if match_positive(&lower, &["card grouping", "as cards"]) {
                    self.ui.grouping = "cards".to_owned();
                    self.verbatim.grouping = Some("cards".to_owned());
                    self.verbatim_overrides.push("ui.grouping=cards".to_owned());
                    overridden.push(("ui", "grouping"));
                }
                if match_positive(&lower, &["free backtracking", "allow going back"]) {
                    self.journey.backtracking = "free".to_owned();
                    self.verbatim.backtracking = Some("free".to_owned());
                    self.verbatim_overrides
                        .push("journey.backtracking=free".to_owned());
                    overridden.push(("journey", "backtracking"));
                } else if match_positive(
                    &lower,
                    &["confirm backtracking", "warn before going back"],
                ) {
                    self.journey.backtracking = "confirm".to_owned();
                    self.verbatim.backtracking = Some("confirm".to_owned());
                    self.verbatim_overrides
                        .push("journey.backtracking=confirm".to_owned());
                    overridden.push(("journey", "backtracking"));
                } else if match_positive(
                    &lower,
                    &["locked backtracking", "no going back", "one-way steps"],
                ) {
                    self.journey.backtracking = "locked".to_owned();
                    self.verbatim.backtracking = Some("locked".to_owned());
                    self.verbatim_overrides
                        .push("journey.backtracking=locked".to_owned());
                    overridden.push(("journey", "backtracking"));
                }
                if match_positive(
                    &lower,
                    &["no progress cue", "hide progress", "no progress bar"],
                ) {
                    self.journey.progress_cue = "none".to_owned();
                    self.verbatim.progress_cue = Some("none".to_owned());
                    self.verbatim_overrides
                        .push("journey.progress-cue=none".to_owned());
                    overridden.push(("journey", "progress-cue"));
                } else if match_positive(&lower, &["count progress", "step count"]) {
                    self.journey.progress_cue = "count".to_owned();
                    self.verbatim.progress_cue = Some("count".to_owned());
                    self.verbatim_overrides
                        .push("journey.progress-cue=count".to_owned());
                    overridden.push(("journey", "progress-cue"));
                } else if match_positive(&lower, &["progress bar", "show progress bar"]) {
                    self.journey.progress_cue = "bar".to_owned();
                    self.verbatim.progress_cue = Some("bar".to_owned());
                    self.verbatim_overrides
                        .push("journey.progress-cue=bar".to_owned());
                    overridden.push(("journey", "progress-cue"));
                }
                if match_positive(&lower, &["strict ordering"]) {
                    self.journey.ordering = "strict".to_owned();
                    self.verbatim.ordering = Some("strict".to_owned());
                    self.verbatim_overrides
                        .push("journey.ordering=strict".to_owned());
                    overridden.push(("journey", "ordering"));
                } else if match_positive(&lower, &["free ordering", "any order"]) {
                    self.journey.ordering = "free".to_owned();
                    self.verbatim.ordering = Some("free".to_owned());
                    self.verbatim_overrides
                        .push("journey.ordering=free".to_owned());
                    overridden.push(("journey", "ordering"));
                }
                if match_positive(&lower, &["save progress", "saved persistence"]) {
                    self.journey.persistence = "saved".to_owned();
                    self.verbatim.persistence = Some("saved".to_owned());
                    self.verbatim_overrides
                        .push("journey.persistence=saved".to_owned());
                    overridden.push(("journey", "persistence"));
                }
                if match_positive(&lower, &["uppercase headings"]) {
                    self.tone.heading_case = Some(ToneSetting::Value(HeadingCase::Upper));
                    self.verbatim.heading_case = Some("upper".to_owned());
                    self.verbatim_overrides
                        .push("tone.heading-case=upper".to_owned());
                    overridden.push(("tone", "heading-case"));
                } else if match_positive(&lower, &["title case headings"]) {
                    self.tone.heading_case = Some(ToneSetting::Value(HeadingCase::TitleAp));
                    self.verbatim.heading_case = Some("title-ap".to_owned());
                    self.verbatim_overrides
                        .push("tone.heading-case=title-ap".to_owned());
                    overridden.push(("tone", "heading-case"));
                }
            }
        }
        for (cat, field) in overridden {
            self.mark_not_followed(entries, cat, field, "overridden by person verbatim words");
        }
    }

    /// Moves header/footer/brand fields suppressed by `header-place = "none"` or `footer-place = "none"`
    /// out of `used_fields` and into `not_followed` so nothing is dropped in silence.
    fn reconcile_hidden_fields(&mut self, entries: &BTreeMap<String, EntryView>) {
        if self.page.header_place == "none" {
            self.mark_not_followed(
                entries,
                "brand",
                "display-name",
                "page.header-place is \"none\"",
            );
            self.mark_not_followed(entries, "brand", "slogan", "page.header-place is \"none\"");
            self.mark_not_followed(
                entries,
                "page",
                "header-content",
                "page.header-place is \"none\"",
            );
        }
        if self.page.footer_place == "none" {
            self.mark_not_followed(
                entries,
                "brand",
                "short-name",
                "page.footer-place is \"none\"",
            );
            self.mark_not_followed(
                entries,
                "page",
                "footer-content",
                "page.footer-place is \"none\"",
            );
        }
        if self.page.header_place == "none" && self.page.footer_place == "none" {
            self.mark_not_followed(
                entries,
                "look",
                "brand",
                "suppressed because page.header-place and page.footer-place are both \"none\"",
            );
            if self.is_used("page", "look") {
                self.mark_not_followed(
                    entries,
                    "page",
                    "look",
                    "suppressed because page.header-place and page.footer-place are both \"none\"",
                );
            }
            if self.is_used("ui", "look") {
                self.mark_not_followed(
                    entries,
                    "ui",
                    "look",
                    "suppressed because page.header-place and page.footer-place are both \"none\"",
                );
            }
        }
    }

    pub fn design_json(&self) -> Value {
        json!({
            "description": self.description_name,
            "brand": self.brand,
            "look": self.look,
            "journey": self.journey,
            "ui": self.ui,
            "motion": self.motion,
            "page": self.page,
            "image": self.image,
            "tone": {
                "languageTag": self.tone_language_tag(),
                "preferWords": self.tone_prefer_words(),
                "headingCase": self.tone_heading_case().label(),
                "words": self.tone_words,
            },
            "exampleOverrides": self.example_overrides,
            "verbatimOverrides": self.verbatim_overrides,
        })
    }
}

fn match_positive(clause_lower: &str, needles: &[&str]) -> bool {
    const NEGATORS: [&str; 10] = [
        "never ",
        "do not ",
        "don't ",
        "dont ",
        "avoid ",
        "not ",
        "must never ",
        "should not ",
        "should never ",
        "keep ",
    ];
    for needle in needles {
        if let Some(pos) = clause_lower.find(needle) {
            let prefix = &clause_lower[..pos];
            if !NEGATORS.iter().any(|neg| prefix.contains(neg)) {
                return true;
            }
        }
    }
    false
}

fn ref_entry<'a>(ev: &'a EntryView, field: &str) -> Option<&'a EntryView> {
    let target = ev.value(field).and_then(Value::as_str)?;
    ev.references.get(target).or_else(|| {
        ev.references
            .iter()
            .find(|(k, _)| k.ends_with(&format!("/{target}")) || *k == target)
            .map(|(_, v)| v)
    })
}

fn push_used(
    used_fields: &mut BTreeMap<String, Vec<String>>,
    cat: Option<&str>,
    fields: Vec<String>,
) {
    if let Some(c) = cat
        && !fields.is_empty()
    {
        used_fields.entry(c.to_owned()).or_default().extend(fields);
    }
}

fn resolve_brand(
    ev: &EntryView,
    out: &mut BrandParams,
    record_cat: Option<&str>,
    used_fields: &mut BTreeMap<String, Vec<String>>,
) {
    let mut used = Vec::new();
    if let Some(v) = str_val(ev.value("display-name")) {
        out.display_name = Some(v);
        used.push("display-name".to_owned());
    }
    if let Some(v) = str_val(ev.value("slogan")) {
        out.slogan = Some(v);
        used.push("slogan".to_owned());
    }
    if let Some(v) = str_val(ev.value("short-name")) {
        out.short_name = Some(v);
        used.push("short-name".to_owned());
    }
    push_used(used_fields, record_cat, used);
}

fn resolve_choice(
    ev: &EntryView,
    cat: &str,
    field: &str,
    allowed: &[&str],
    dst: &mut String,
    used: &mut Vec<String>,
    not_followed: &mut Vec<MadeNotFollowed>,
) {
    if let Some(raw) = ev.value(field).filter(|v| !v.is_null()) {
        if let Some(val) = str_val(Some(raw)) {
            if allowed.contains(&val.as_str()) {
                *dst = val;
                used.push(field.to_owned());
            } else {
                not_followed.push(MadeNotFollowed {
                    category: cat.to_owned(),
                    field: field.to_owned(),
                    value: raw.clone(),
                    reason: format!(
                        "{cat}.{field} supports {} (got {val:?})",
                        allowed.join(", ")
                    ),
                });
            }
        } else {
            not_followed.push(MadeNotFollowed {
                category: cat.to_owned(),
                field: field.to_owned(),
                value: raw.clone(),
                reason: format!(
                    "{cat}.{field} expects a non-empty string among {}",
                    allowed.join(", ")
                ),
            });
        }
    }
}

fn resolve_journey(
    ev: &EntryView,
    out: &mut JourneyParams,
    used_fields: &mut BTreeMap<String, Vec<String>>,
    not_followed: &mut Vec<MadeNotFollowed>,
) -> BTreeSet<&'static str> {
    let mut used = Vec::new();
    if let Some(v) = str_list(ev.value("character")) {
        out.character = v;
        used.push("character".to_owned());
    }
    if let Some(v) = str_val(ev.value("signature")) {
        out.signature = Some(v);
        used.push("signature".to_owned());
    }
    if let Some(v) = str_list(ev.value("never")) {
        out.never = v;
        used.push("never".to_owned());
    }
    if let Some(v) = str_val(ev.value("actor")) {
        out.actor = Some(v);
        used.push("actor".to_owned());
    }
    if let Some(v) = str_val(ev.value("trigger")) {
        out.trigger = Some(v);
        used.push("trigger".to_owned());
    }
    if let Some(v) = str_val(ev.value("goal")) {
        out.goal = Some(v);
        used.push("goal".to_owned());
    }
    resolve_choice(
        ev,
        "journey",
        "scope",
        &["flow", "episode", "lifecycle"],
        &mut out.scope,
        &mut used,
        not_followed,
    );
    resolve_choice(
        ev,
        "journey",
        "ordering",
        &["strict", "sequential", "free"],
        &mut out.ordering,
        &mut used,
        not_followed,
    );
    resolve_choice(
        ev,
        "journey",
        "progress-cue",
        &["none", "count", "steps", "bar"],
        &mut out.progress_cue,
        &mut used,
        not_followed,
    );
    resolve_choice(
        ev,
        "journey",
        "backtracking",
        &["free", "confirm", "locked"],
        &mut out.backtracking,
        &mut used,
        not_followed,
    );
    resolve_choice(
        ev,
        "journey",
        "persistence",
        &["discard", "session", "saved"],
        &mut out.persistence,
        &mut used,
        not_followed,
    );
    if let Some(v) = str_list(ev.value("prerequisites")) {
        out.prerequisites = v;
        used.push("prerequisites".to_owned());
    }
    if let Some(raw_tb) = ev.value("time-budget").filter(|v| !v.is_null()) {
        if let Some(tb) = f64_val(Some(raw_tb))
            && tb >= 0.0
        {
            out.time_budget = Some(tb);
            used.push("time-budget".to_owned());
        } else {
            not_followed.push(MadeNotFollowed {
                category: "journey".to_owned(),
                field: "time-budget".to_owned(),
                value: raw_tb.clone(),
                reason: "journey.time-budget must be a non-negative number in minutes".to_owned(),
            });
        }
    }
    if let Some(raw_ar) = ev.value("abandon-rule").filter(|v| !v.is_null())
        && let Some(items) = str_list(Some(raw_ar))
    {
        if items.is_empty() {
            not_followed.push(MadeNotFollowed {
                category: "journey".to_owned(),
                field: "abandon-rule".to_owned(),
                value: raw_ar.clone(),
                reason: "journey.abandon-rule must not be empty when set".to_owned(),
            });
        } else if items.iter().any(|x| x == "quiet") && items.len() > 1 {
            not_followed.push(MadeNotFollowed {
                category: "journey".to_owned(),
                field: "abandon-rule".to_owned(),
                value: raw_ar.clone(),
                reason: "journey.abandon-rule \"quiet\" must stand alone".to_owned(),
            });
        } else {
            out.abandon_rule = items;
            used.push("abandon-rule".to_owned());
        }
    }

    let mut seen_part_fields: BTreeSet<&'static str> = BTreeSet::new();
    let mut bad_required: Option<Value> = None;
    for part in &ev.parts {
        let pval = |id: &str| -> Option<&Value> {
            part.fields
                .iter()
                .find(|f| f.id == id)
                .and_then(|f| f.value.as_ref())
        };
        let stage = str_val(pval("stage"));
        if stage.is_some() {
            seen_part_fields.insert("stage");
        }
        let channel = str_val(pval("channel"));
        if channel.is_some() {
            seen_part_fields.insert("channel");
        }
        let user_action = str_val(pval("user-action"));
        if user_action.is_some() {
            seen_part_fields.insert("user-action");
        }
        let system_response = str_val(pval("system-response"));
        if system_response.is_some() {
            seen_part_fields.insert("system-response");
        }
        let required = if let Some(raw_req) = pval("required").filter(|v| !v.is_null()) {
            if let Some(r) = str_val(Some(raw_req))
                && matches!(r.as_str(), "required" | "optional")
            {
                seen_part_fields.insert("required");
                Some(r)
            } else {
                if bad_required.is_none() {
                    bad_required = Some(raw_req.clone());
                }
                None
            }
        } else {
            None
        };
        let when = str_val(pval("when"));
        if when.is_some() {
            seen_part_fields.insert("when");
        }
        let choices = str_list(pval("choices")).unwrap_or_default();
        if pval("choices").is_some_and(|v| !v.is_null()) {
            seen_part_fields.insert("choices");
        }
        let exits = str_list(pval("exits")).unwrap_or_default();
        if pval("exits").is_some_and(|v| !v.is_null()) {
            seen_part_fields.insert("exits");
        }
        let mindset = str_val(pval("mindset"));
        if mindset.is_some() {
            seen_part_fields.insert("mindset");
        }
        let feeling = str_val(pval("feeling"));
        if feeling.is_some() {
            seen_part_fields.insert("feeling");
        }
        out.parts.push(JourneyPartSeed {
            id: part.id.clone(),
            about: part.about.clone(),
            stage,
            channel,
            user_action,
            system_response,
            required,
            when,
            choices,
            exits,
            mindset,
            feeling,
        });
    }
    if let Some(raw_req) = bad_required {
        seen_part_fields.remove("required");
        not_followed.push(MadeNotFollowed {
            category: "journey".to_owned(),
            field: "required".to_owned(),
            value: raw_req,
            reason: "journey part required supports \"required\" or \"optional\"".to_owned(),
        });
    }
    for &field in &seen_part_fields {
        used.push(field.to_owned());
    }
    push_used(used_fields, Some("journey"), used);
    seen_part_fields
}

fn resolve_ui(
    ev: &EntryView,
    out: &mut UiParams,
    used_fields: &mut BTreeMap<String, Vec<String>>,
    not_followed: &mut Vec<MadeNotFollowed>,
) {
    let mut used = Vec::new();
    resolve_choice(
        ev,
        "ui",
        "navigation",
        &["none", "top-bar", "sidebar", "breadcrumbs"],
        &mut out.navigation,
        &mut used,
        not_followed,
    );
    resolve_choice(
        ev,
        "ui",
        "grouping",
        &["whitespace", "dividers", "cards"],
        &mut out.grouping,
        &mut used,
        not_followed,
    );
    resolve_choice(
        ev,
        "ui",
        "destructive-guard",
        &[
            "confirm-dialog",
            "type-to-confirm",
            "undo-toast",
            "hold-to-confirm",
            "two-step-inline",
            "none",
        ],
        &mut out.destructive_guard,
        &mut used,
        not_followed,
    );
    push_used(used_fields, Some("ui"), used);
}

fn resolve_motion(
    ev: &EntryView,
    out: &mut MotionParams,
    record_cat: Option<&str>,
    used_fields: &mut BTreeMap<String, Vec<String>>,
    not_followed: &mut Vec<MadeNotFollowed>,
) {
    let mut used = Vec::new();
    let mut local_nf = Vec::new();
    resolve_choice(
        ev,
        "motion",
        "transition",
        &["cut", "dissolve", "fade", "slide", "wipe", "match", "morph"],
        &mut out.transition,
        &mut used,
        &mut local_nf,
    );
    resolve_choice(
        ev,
        "motion",
        "stillness",
        &["none", "brief", "measured", "dominant"],
        &mut out.stillness,
        &mut used,
        &mut local_nf,
    );
    if record_cat.is_some() {
        not_followed.extend(local_nf);
    }
    push_used(used_fields, record_cat, used);
}

fn resolve_page(
    ev: &EntryView,
    out: &mut PageParams,
    has_top_look: bool,
    used_fields: &mut BTreeMap<String, Vec<String>>,
    not_followed: &mut Vec<MadeNotFollowed>,
) {
    let mut used = Vec::new();
    if let Some(raw_look) = ev.value("look").filter(|v| !v.is_null())
        && has_top_look
    {
        not_followed.push(MadeNotFollowed {
            category: "page".to_owned(),
            field: "look".to_owned(),
            value: raw_look.clone(),
            reason: "page.look is shadowed by top-level look entry".to_owned(),
        });
    }
    for (field, dst) in [
        ("header-place", &mut out.header_place),
        ("footer-place", &mut out.footer_place),
    ] {
        resolve_choice(
            ev,
            "page",
            field,
            &["none", "full-width"],
            dst,
            &mut used,
            not_followed,
        );
    }
    if let Some(v) = str_list(ev.value("header-content")) {
        if v.is_empty() {
            out.header_content.clear();
            used.push("header-content".to_owned());
        } else {
            let mut supported = Vec::new();
            let mut unsupported = Vec::new();
            for s in v {
                if matches!(
                    s.as_str(),
                    "document-title" | "author" | "date" | "reference"
                ) {
                    supported.push(s);
                } else {
                    unsupported.push(s);
                }
            }
            out.header_content = supported;
            if !unsupported.is_empty() {
                not_followed.push(MadeNotFollowed {
                    category: "page".to_owned(),
                    field: "header-content".to_owned(),
                    value: Value::Array(unsupported.into_iter().map(Value::String).collect()),
                    reason:
                        "journey.funnel header supports document-title, author, date, and reference"
                            .to_owned(),
                });
            } else {
                used.push("header-content".to_owned());
            }
        }
    }
    if let Some(v) = str_list(ev.value("footer-content")) {
        if v.is_empty() {
            out.footer_content.clear();
            used.push("footer-content".to_owned());
        } else {
            let mut supported = Vec::new();
            let mut unsupported = Vec::new();
            for s in v {
                if matches!(
                    s.as_str(),
                    "copyright" | "date" | "contact" | "document-title" | "reference"
                ) {
                    supported.push(s);
                } else {
                    unsupported.push(s);
                }
            }
            out.footer_content = supported;
            if !unsupported.is_empty() {
                not_followed.push(MadeNotFollowed {
                    category: "page".to_owned(),
                    field: "footer-content".to_owned(),
                    value: Value::Array(unsupported.into_iter().map(Value::String).collect()),
                    reason: "journey.funnel footer supports copyright, date, contact, document-title, and reference".to_owned(),
                });
            } else {
                used.push("footer-content".to_owned());
            }
        }
    }
    if let Some(raw_gap) = ev.value("paragraph-gap").filter(|v| !v.is_null()) {
        if let Some(v) = f64_val(Some(raw_gap))
            && ((v - 1.0).abs() < 1e-6 || (v - 2.0).abs() < 1e-6)
        {
            out.paragraph_gap_lines = if (v - 2.0).abs() < 1e-6 { 2.0 } else { 1.0 };
            used.push("paragraph-gap".to_owned());
        } else {
            not_followed.push(MadeNotFollowed {
                category: "page".to_owned(),
                field: "paragraph-gap".to_owned(),
                value: raw_gap.clone(),
                reason: "journey.funnel Markdown supports paragraph-gap 1 or 2 lines".to_owned(),
            });
        }
    }
    push_used(used_fields, Some("page"), used);
}

fn resolve_image(
    ev: &EntryView,
    out: &mut ImageParams,
    used_fields: &mut BTreeMap<String, Vec<String>>,
    not_followed: &mut Vec<MadeNotFollowed>,
) {
    let mut used = Vec::new();
    if let Some(raw_aspect) = ev.value("aspect").filter(|v| !v.is_null()) {
        if let Some(a) = str_val(Some(raw_aspect)) {
            let valid = a.split_once(':').is_some_and(|(w, h)| {
                !w.is_empty()
                    && !h.is_empty()
                    && !w.starts_with('0')
                    && !h.starts_with('0')
                    && w.bytes().all(|b| b.is_ascii_digit())
                    && h.bytes().all(|b| b.is_ascii_digit())
            });
            if valid {
                out.aspect = Some(a);
                used.push("aspect".to_owned());
            } else {
                not_followed.push(MadeNotFollowed {
                    category: "image".to_owned(),
                    field: "aspect".to_owned(),
                    value: raw_aspect.clone(),
                    reason: format!("image.aspect must be W:H positive integers (got {a:?})"),
                });
            }
        } else {
            not_followed.push(MadeNotFollowed {
                category: "image".to_owned(),
                field: "aspect".to_owned(),
                value: raw_aspect.clone(),
                reason: "image.aspect must be a W:H string".to_owned(),
            });
        }
    }
    push_used(used_fields, Some("image"), used);
}

fn str_val(v: Option<&Value>) -> Option<String> {
    v.and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

fn str_list(v: Option<&Value>) -> Option<Vec<String>> {
    let arr = v?.as_array()?;
    let items: Vec<String> = arr
        .iter()
        .filter_map(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect();
    Some(items)
}

fn f64_val(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64).filter(|n| n.is_finite())
}
