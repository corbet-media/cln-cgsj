//! Compiles a `journey.funnel` brief + resolved `cds` style + inputs + contracted parts
//! (`text.short`, `text.passage`, `web.page`, `image.picture`) into a deterministic [`JourneyPlan`].

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use cgs::kit::{InputBlob, Make, PartsCall};
use cgs::noun::{Mark, MarkKind};
use cgs::parts::{PartOrder, PartWork};
use cgs::{Refusal, Result};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::brief::{
    BriefRights, ChoiceSpec, ExitSpec, JourneyBrief, PartSpec, StepSpec, VisualSpec,
};
use crate::style::{JourneyPartSeed, ResolvedJourneyStyle};
use crate::tone;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanInput {
    pub role: String,
    pub media_type: String,
    pub digest: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AttachedPart {
    pub role: String,
    pub kind: String,
    pub work: String,
    pub version: u32,
    pub rough: bool,
    pub media_type: String,
    pub digest: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub marks: Vec<Mark>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OmittedPart {
    pub id: String,
    pub role: String,
    pub kind: String,
    pub reason: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlannedVisual {
    pub id: String,
    pub caption: String,
    pub alt: Option<String>,
    pub target_uri: String,
    pub part_work: Option<String>,
    pub part_version: Option<u32>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlannedChoice {
    pub id: String,
    pub label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub condition: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part_work: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part_version: Option<u32>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlannedExit {
    pub id: String,
    pub label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlannedWebPage {
    pub role: String,
    pub uri: String,
    pub summary: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part_work: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part_version: Option<u32>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlannedStep {
    pub id: String,
    pub title: String,
    pub stage: String,
    pub channel: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_action: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub system_response: Option<String>,
    pub required: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub estimated_minutes: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mindset: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub feeling: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub copy: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub web_page: Option<PlannedWebPage>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub visuals: Vec<PlannedVisual>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<PlannedChoice>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exits: Vec<PlannedExit>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JourneyPlan {
    pub contract: u16,
    pub kind: String,
    pub rough: bool,
    pub title: String,
    pub subtitle: Option<String>,
    pub summary: String,
    pub slug: Option<String>,
    pub author: Option<String>,
    pub date: Option<String>,
    pub tags: Vec<String>,
    pub frontmatter: bool,
    pub language: Option<String>,
    pub actor: String,
    pub trigger: Option<String>,
    pub goal: String,
    pub scope: String,
    pub ordering: String,
    pub progress_cue: String,
    pub backtracking: String,
    pub persistence: String,
    pub prerequisites: Vec<String>,
    pub time_budget_minutes: Option<f64>,
    pub abandon_rule: Vec<String>,
    pub character: Vec<String>,
    pub signature: Option<String>,
    pub never: Vec<String>,
    pub steps: Vec<PlannedStep>,
    pub parts: Vec<AttachedPart>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub omitted_parts: Vec<OmittedPart>,
    pub inputs: Vec<PlanInput>,
    pub design: Value,
    pub words: Vec<String>,
    pub brand_header: Option<String>,
    pub brand_footer: Option<String>,
}

pub struct CompiledJourney {
    pub plan: JourneyPlan,
    pub brief_alt: Option<BTreeMap<String, String>>,
    pub people: Vec<String>,
}

pub fn compile(make: &Make<'_>, style: &mut ResolvedJourneyStyle) -> Result<CompiledJourney> {
    let brief = JourneyBrief::from_map(&make.order.brief, make.order.rough)?;
    let staged_inputs = collect_inputs(make.inputs)?;
    validate_preconditions(make, &brief, style, &staged_inputs)?;

    let mut words: Vec<String> = make.person_words.iter().map(|n| n.text.clone()).collect();
    words.extend(style.entry_words.iter().cloned());

    let mut attached_parts = Vec::new();
    let mut omitted_parts = Vec::new();
    let mut used_image_aspect = false;
    let mut used_part_fields = BTreeSet::new();
    let steps = resolve_steps_and_parts(
        make,
        &brief,
        style,
        &staged_inputs,
        &mut attached_parts,
        &mut omitted_parts,
        &mut used_image_aspect,
        &mut used_part_fields,
    )?;

    style.reconcile_cdsj_part_fields(make.entries, &used_part_fields);

    if !used_image_aspect {
        style.mark_not_followed(
            make.entries,
            "image",
            "aspect",
            "order has no image.picture part defaulting aspect from cds image entry",
        );
    }

    if !make.order.rough {
        let step_ids: BTreeSet<&str> = steps.iter().map(|s| s.id.as_str()).collect();
        for step in &steps {
            for ch in &step.choices {
                if let Some(target) = &ch.target
                    && !step_ids.contains(target.as_str())
                {
                    return Err(Refusal::invalid(format!(
                        "step {:?} choice {:?} targets unknown step {target:?}",
                        step.id, ch.id
                    )));
                }
            }
        }
    }

    let frontmatter = style.verbatim.frontmatter.unwrap_or(brief.frontmatter);
    let language = make
        .order
        .language
        .clone()
        .or_else(|| style.tone_language_tag().map(str::to_owned));

    let actor = brief
        .actor
        .clone()
        .or_else(|| style.journey.actor.clone())
        .unwrap_or_else(|| "Prospective visitor".to_owned());
    let trigger = brief
        .trigger
        .clone()
        .or_else(|| style.journey.trigger.clone());
    let goal = brief
        .goal
        .clone()
        .or_else(|| style.journey.goal.clone())
        .unwrap_or_else(|| "Reach the intended journey outcome".to_owned());

    let scope = brief
        .scope
        .map(|s| s.as_str().to_owned())
        .unwrap_or_else(|| style.journey.scope.clone());
    let ordering = style
        .verbatim
        .ordering
        .clone()
        .or_else(|| brief.ordering.map(|o| o.as_str().to_owned()))
        .unwrap_or_else(|| style.journey.ordering.clone());
    let progress_cue = style
        .verbatim
        .progress_cue
        .clone()
        .or_else(|| brief.progress_cue.map(|p| p.as_str().to_owned()))
        .unwrap_or_else(|| style.journey.progress_cue.clone());
    let backtracking = style
        .verbatim
        .backtracking
        .clone()
        .or_else(|| brief.backtracking.map(|b| b.as_str().to_owned()))
        .unwrap_or_else(|| style.journey.backtracking.clone());
    let persistence = style
        .verbatim
        .persistence
        .clone()
        .or_else(|| brief.persistence.map(|p| p.as_str().to_owned()))
        .unwrap_or_else(|| style.journey.persistence.clone());
    let prerequisites: Vec<String> = if brief.prerequisites.is_empty() {
        &style.journey.prerequisites
    } else {
        &brief.prerequisites
    }
    .iter()
    .map(|p| tone::apply_prefer_words(p, style.tone_prefer_words()))
    .collect();
    let time_budget_minutes = brief
        .time_budget_minutes
        .map(f64::from)
        .or(style.journey.time_budget);
    let abandon_rule: Vec<String> = if brief.abandon_rule.is_empty() {
        &style.journey.abandon_rule
    } else {
        &brief.abandon_rule
    }
    .iter()
    .map(|r| tone::apply_prefer_words(r, style.tone_prefer_words()))
    .collect();
    let character: Vec<String> = style
        .journey
        .character
        .iter()
        .map(|c| tone::apply_prefer_words(c, style.tone_prefer_words()))
        .collect();
    let signature = style
        .journey
        .signature
        .as_deref()
        .map(|s| tone::apply_prefer_words(s, style.tone_prefer_words()));
    let never: Vec<String> = style
        .journey
        .never
        .iter()
        .map(|n| tone::apply_prefer_words(n, style.tone_prefer_words()))
        .collect();

    let brand_header = build_brand_header(make, &brief, style);
    let brand_footer = build_brand_footer(make, &brief, style);

    let plan = JourneyPlan {
        contract: cgs::CONTRACT,
        kind: make.order.kind.clone(),
        rough: make.order.rough,
        title: format_doc_text(&brief.title, style),
        subtitle: brief
            .subtitle
            .as_deref()
            .map(|s| tone::apply_prefer_words(s, style.tone_prefer_words())),
        summary: tone::apply_prefer_words(&brief.summary, style.tone_prefer_words()),
        slug: brief.slug.clone(),
        author: brief.author.clone(),
        date: brief.date.clone(),
        tags: brief.tags.clone(),
        frontmatter,
        language,
        actor: tone::apply_prefer_words(&actor, style.tone_prefer_words()),
        trigger: trigger
            .as_deref()
            .map(|t| tone::apply_prefer_words(t, style.tone_prefer_words())),
        goal: tone::apply_prefer_words(&goal, style.tone_prefer_words()),
        scope,
        ordering,
        progress_cue,
        backtracking,
        persistence,
        prerequisites,
        time_budget_minutes,
        abandon_rule,
        character,
        signature,
        never,
        steps,
        parts: attached_parts,
        omitted_parts,
        inputs: staged_inputs.into_values().collect(),
        design: style.design_json(),
        words,
        brand_header,
        brand_footer,
    };

    Ok(CompiledJourney {
        plan,
        brief_alt: brief.alt.clone(),
        people: brief.people.clone(),
    })
}

fn format_doc_text(raw: &str, style: &ResolvedJourneyStyle) -> String {
    let swapped = tone::apply_prefer_words(raw, style.tone_prefer_words());
    tone::format_heading(&swapped, style.tone_heading_case())
}

fn collect_inputs(
    inputs: &BTreeMap<String, Vec<InputBlob>>,
) -> Result<BTreeMap<String, PlanInput>> {
    let mut out = BTreeMap::new();
    for (role, blobs) in inputs {
        if blobs.len() > 1 {
            return Err(Refusal::invalid(format!(
                "input {role:?}: expected 1 blob, got {} (multi-blob inputs are not supported)",
                blobs.len()
            )));
        }
        if let Some(blob) = blobs.first() {
            if blob.bytes.is_empty() {
                return Err(Refusal::invalid(format!(
                    "input {role:?}: stored blob is empty"
                )));
            }
            out.insert(
                role.clone(),
                PlanInput {
                    role: role.clone(),
                    media_type: blob.descriptor.media_type.clone(),
                    digest: blob.descriptor.digest.to_string(),
                },
            );
        }
    }
    Ok(out)
}

fn validate_preconditions(
    make: &Make<'_>,
    brief: &JourneyBrief,
    style: &ResolvedJourneyStyle,
    staged_inputs: &BTreeMap<String, PlanInput>,
) -> Result<()> {
    if !make.order.rough {
        if brief.actor.is_none() && style.journey.actor.is_none() {
            return Err(Refusal::invalid(
                "actor: finished journey.funnel requires actor in brief or cdsj entry",
            ));
        }
        if brief.goal.is_none() && style.journey.goal.is_none() {
            return Err(Refusal::invalid(
                "goal: finished journey.funnel requires goal in brief or cdsj entry",
            ));
        }
        if brief.steps.is_empty() && style.journey.parts.is_empty() {
            return Err(Refusal::invalid(
                "steps: supply at least one step, a cdsj entry with parts, or rough=true",
            ));
        }
    }

    let check_text_input = |role: &str, step_id: &str, field: &str| -> Result<()> {
        let blob = make
            .inputs
            .get(role)
            .and_then(|v| v.first())
            .ok_or_else(|| {
                Refusal::invalid(format!("step {step_id:?}: unknown {field} {role:?}"))
            })?;
        let txt = std::str::from_utf8(&blob.bytes).map_err(|e| {
            Refusal::invalid(format!("step {step_id:?} {field} {role:?} not UTF-8: {e}"))
        })?;
        if txt.trim().is_empty() {
            return Err(Refusal::invalid(format!(
                "step {step_id:?} {field} {role:?} is blank"
            )));
        }
        Ok(())
    };

    for step in &brief.steps {
        if let Some(ir) = &step.headline_input {
            check_text_input(ir, &step.id, "headlineInput")?;
        }
        if let Some(ir) = &step.copy_input {
            check_text_input(ir, &step.id, "copyInput")?;
        }
        if let Some(ir) = &step.page_input
            && !staged_inputs.contains_key(ir)
        {
            return Err(Refusal::invalid(format!(
                "step {:?}: unknown pageInput {ir:?}",
                step.id
            )));
        }
        for vis in &step.visuals {
            if let Some(ir) = &vis.input_role {
                let blob = make.inputs.get(ir).and_then(|v| v.first()).ok_or_else(|| {
                    Refusal::invalid(format!("visual {:?}: unknown inputRole {ir:?}", vis.id))
                })?;
                let has_alt = vis.alt.as_deref().is_some_and(|a| !a.trim().is_empty())
                    || !blob.creation.alt.is_empty();
                if !has_alt {
                    return Err(Refusal::invalid(format!(
                        "visual {:?}: inputRole {ir:?} has no visual.alt and creation.alt is empty",
                        vis.id
                    )));
                }
            }
        }
    }

    if !make.order.rough && !brief.steps.is_empty() {
        let step_ids: BTreeSet<&str> = brief.steps.iter().map(|s| s.id.as_str()).collect();
        let has_contracted_parts = brief.steps.iter().any(|s| {
            s.headline_part.is_some()
                || s.copy_part.is_some()
                || s.page_part.is_some()
                || s.visuals.iter().any(|v| v.image_part.is_some())
                || s.choices.iter().any(|c| c.short_part.is_some())
        });
        let effective_ordering = style
            .verbatim
            .ordering
            .clone()
            .or_else(|| brief.ordering.map(|o| o.as_str().to_owned()))
            .unwrap_or_else(|| style.journey.ordering.clone());
        let budget = brief
            .time_budget_minutes
            .map(f64::from)
            .or(style.journey.time_budget);
        let mut total_minutes = 0u64;

        for step in &brief.steps {
            for ch in &step.choices {
                if let Some(target) = &ch.target
                    && !step_ids.contains(target.as_str())
                {
                    return Err(Refusal::invalid(format!(
                        "step {:?} choice {:?} targets unknown step {target:?}",
                        step.id, ch.id
                    )));
                }
            }
            if has_contracted_parts {
                let seed = style.journey.parts.iter().find(|p| p.id == step.id);
                let req = step
                    .required
                    .map(|r| r.as_str().to_owned())
                    .or_else(|| seed.and_then(|s| s.required.clone()))
                    .unwrap_or_else(|| "required".to_owned());
                if effective_ordering == "strict" && req == "optional" {
                    return Err(Refusal::invalid(format!(
                        "step {:?}: ordering \"strict\" does not allow optional steps",
                        step.id
                    )));
                }
                if let Some(mins) = step.estimated_minutes {
                    total_minutes = total_minutes.saturating_add(u64::from(mins));
                }
            }
        }
        if has_contracted_parts
            && let Some(limit) = budget
            && (total_minutes as f64) > limit
        {
            return Err(Refusal::invalid(format!(
                "estimatedMinutes sum ({total_minutes}) exceeds timeBudgetMinutes ({limit})"
            )));
        }
        if has_contracted_parts && effective_ordering != "free" && brief.steps.len() > 1 {
            let idx_by_id: BTreeMap<&str, usize> = brief
                .steps
                .iter()
                .enumerate()
                .map(|(i, s)| (s.id.as_str(), i))
                .collect();
            let mut visited = BTreeSet::new();
            let mut queue = VecDeque::new();
            visited.insert(0usize);
            queue.push_back(0usize);
            while let Some(i) = queue.pop_front() {
                let s = &brief.steps[i];
                for ch in &s.choices {
                    if let Some(target) = &ch.target
                        && let Some(&target_idx) = idx_by_id.get(target.as_str())
                        && visited.insert(target_idx)
                    {
                        queue.push_back(target_idx);
                    }
                }
                let stage = s
                    .stage
                    .as_deref()
                    .or_else(|| {
                        style
                            .journey
                            .parts
                            .iter()
                            .find(|p| p.id == s.id)
                            .and_then(|p| p.stage.as_deref())
                    })
                    .unwrap_or("do");
                if i + 1 < brief.steps.len() && stage != "arrive" && visited.insert(i + 1) {
                    queue.push_back(i + 1);
                }
            }
            for (i, step) in brief.steps.iter().enumerate() {
                if !visited.contains(&i) {
                    return Err(Refusal::invalid(format!(
                        "step {:?} is unreachable from step 1",
                        step.id
                    )));
                }
            }
        }
    }

    Ok(())
}

fn ensure_rights(brief_map: &mut Map<String, Value>, rights: &BriefRights) {
    if !brief_map.contains_key("rights") {
        brief_map.insert(
            "rights".to_owned(),
            json!({
                "holder": rights.holder,
                "license": rights.license,
                "territories": rights.territories,
                "audience": rights.audience,
            }),
        );
    }
}

fn build_part_order(
    make: &Make<'_>,
    spec: &PartSpec,
    kind: &str,
    brief_map: Map<String, Value>,
    mark_id: &str,
    rights: &BriefRights,
) -> PartOrder {
    let mut brief_map = brief_map;
    ensure_rights(&mut brief_map, rights);
    let mut po = PartOrder::new(&spec.role, kind)
        .with_brief(brief_map)
        .with_need_mark(mark_id, Some(MarkKind::Place));
    for (cat, expr) in &spec.entries {
        po = po.with_entry(cat, expr);
    }
    if let Some(w) = &spec.words {
        po = po.with_words(w);
    } else if let Some(w) = &make.order.words {
        po = po.with_words(w);
    }
    if let Some(m) = &spec.model {
        po = po.with_model(m);
    }
    if let Some(t) = &spec.tier {
        po = po.with_tier(t);
    }
    let child_rough = spec.rough.unwrap_or(make.order.rough);
    if child_rough {
        po = po.rough();
    } else if let Some(sh) = &spec.share {
        po = po.with_share(sh.clone());
    }
    if spec.optional {
        po = po.optional();
    }
    po
}

#[allow(clippy::too_many_arguments)]
fn resolve_steps_and_parts(
    make: &Make<'_>,
    brief: &JourneyBrief,
    style: &ResolvedJourneyStyle,
    staged_inputs: &BTreeMap<String, PlanInput>,
    attached_parts: &mut Vec<AttachedPart>,
    omitted_parts: &mut Vec<OmittedPart>,
    used_image_aspect: &mut bool,
    used_part_fields: &mut BTreeSet<&'static str>,
) -> Result<Vec<PlannedStep>> {
    let mut part_orders: Vec<PartOrder> = Vec::new();
    let mut part_kinds: BTreeMap<String, String> = BTreeMap::new();

    for step in &brief.steps {
        if let Some(hp) = &step.headline_part {
            let mut bm = hp.brief.clone();
            bm.entry("shortKind".to_owned())
                .or_insert_with(|| json!("title"));
            bm.entry("topic".to_owned())
                .or_insert_with(|| json!(step.title));
            bm.entry("singleLine".to_owned())
                .or_insert_with(|| json!(true));
            part_kinds.insert(hp.role.clone(), "text.short".to_owned());
            part_orders.push(build_part_order(
                make,
                hp,
                "text.short",
                bm,
                "line",
                &brief.rights,
            ));
        }
        if let Some(cp) = &step.copy_part {
            let mut bm = cp.brief.clone();
            bm.entry("topic".to_owned())
                .or_insert_with(|| json!(step.title));
            bm.entry("format".to_owned())
                .or_insert_with(|| json!("prose"));
            part_kinds.insert(cp.role.clone(), "text.passage".to_owned());
            part_orders.push(build_part_order(
                make,
                cp,
                "text.passage",
                bm,
                "paragraph",
                &brief.rights,
            ));
        }
        if let Some(wp) = &step.page_part {
            let mut bm = wp.brief.clone();
            bm.entry("title".to_owned())
                .or_insert_with(|| json!(step.title));
            part_kinds.insert(wp.role.clone(), "web.page".to_owned());
            part_orders.push(build_part_order(
                make,
                wp,
                "web.page",
                bm,
                "section",
                &brief.rights,
            ));
        }
        for vis in &step.visuals {
            if let Some(ip) = &vis.image_part {
                let mut bm = ip.brief.clone();
                bm.entry("title".to_owned())
                    .or_insert_with(|| json!(vis.id));
                bm.entry("picture".to_owned())
                    .or_insert_with(|| json!(vis.caption));
                bm.entry("people".to_owned()).or_insert_with(|| json!([]));
                if !bm.contains_key("alt") {
                    let lang = make
                        .order
                        .language
                        .as_deref()
                        .or_else(|| style.tone_language_tag())
                        .unwrap_or("und");
                    let alt_txt = vis.alt.as_deref().unwrap_or(&vis.caption);
                    bm.insert("alt".to_owned(), json!({ lang: alt_txt }));
                }
                if !bm.contains_key("aspect")
                    && let Some(asp) = &style.image.aspect
                {
                    bm.insert("aspect".to_owned(), json!(asp));
                    *used_image_aspect = true;
                }
                part_kinds.insert(ip.role.clone(), "image.picture".to_owned());
                part_orders.push(build_part_order(
                    make,
                    ip,
                    "image.picture",
                    bm,
                    "frame",
                    &brief.rights,
                ));
            }
        }
        for ch in &step.choices {
            if let Some(sp) = &ch.short_part {
                let mut bm = sp.brief.clone();
                bm.entry("shortKind".to_owned())
                    .or_insert_with(|| json!("label"));
                bm.entry("topic".to_owned())
                    .or_insert_with(|| json!(ch.label));
                bm.entry("singleLine".to_owned())
                    .or_insert_with(|| json!(true));
                part_kinds.insert(sp.role.clone(), "text.short".to_owned());
                part_orders.push(build_part_order(
                    make,
                    sp,
                    "text.short",
                    bm,
                    "line",
                    &brief.rights,
                ));
            }
        }
    }

    let mut part_works: BTreeMap<String, PartWork> = BTreeMap::new();
    let mut part_missing: BTreeMap<String, Refusal> = BTreeMap::new();
    if !part_orders.is_empty() {
        let call: &PartsCall<'_> = make.parts.ok_or_else(|| {
            Refusal::unavailable(
                "brief contracts parts via make.parts, but host gave no route list (--routes)",
            )
        })?;
        let results = call.order(&part_orders)?;
        part_works = results.works;
        part_missing = results.missing;
    }

    if brief.steps.is_empty() {
        if !style.journey.parts.is_empty() {
            return Ok(steps_from_cdsj_parts(
                &style.journey.parts,
                style,
                used_part_fields,
            ));
        }
        return Ok(rough_default_steps(style));
    }

    let mut out = Vec::with_capacity(brief.steps.len());
    for step in &brief.steps {
        let seed = style.journey.parts.iter().find(|p| p.id == step.id);
        out.push(resolve_one_step(
            step,
            seed,
            make,
            style,
            staged_inputs,
            &part_works,
            &part_missing,
            &part_kinds,
            attached_parts,
            omitted_parts,
            used_part_fields,
        )?);
    }
    Ok(out)
}

fn steps_from_cdsj_parts(
    seeds: &[JourneyPartSeed],
    style: &ResolvedJourneyStyle,
    used_part_fields: &mut BTreeSet<&'static str>,
) -> Vec<PlannedStep> {
    let pref = style.tone_prefer_words();
    seeds
        .iter()
        .map(|p| {
            if p.stage.is_some() {
                used_part_fields.insert("stage");
            }
            if p.channel.is_some() {
                used_part_fields.insert("channel");
            }
            if p.user_action.is_some() {
                used_part_fields.insert("user-action");
            }
            if p.system_response.is_some() {
                used_part_fields.insert("system-response");
            }
            if p.required.is_some() {
                used_part_fields.insert("required");
            }
            if p.when.is_some() {
                used_part_fields.insert("when");
            }
            if !p.choices.is_empty() {
                used_part_fields.insert("choices");
            }
            if !p.exits.is_empty() {
                used_part_fields.insert("exits");
            }
            if p.mindset.is_some() {
                used_part_fields.insert("mindset");
            }
            if p.feeling.is_some() {
                used_part_fields.insert("feeling");
            }
            let title = if p.about.trim().is_empty() {
                p.id.clone()
            } else {
                p.about.clone()
            };
            let choices = parse_seed_choices(&p.id, &p.choices, style);
            let exits = parse_seed_exits(&p.id, &p.exits, style);
            PlannedStep {
                id: p.id.clone(),
                title: format_doc_text(&title, style),
                stage: p.stage.clone().unwrap_or_else(|| "do".to_owned()),
                channel: p.channel.clone().unwrap_or_else(|| "web".to_owned()),
                user_action: p
                    .user_action
                    .as_deref()
                    .map(|s| tone::apply_prefer_words(s, pref)),
                system_response: p
                    .system_response
                    .as_deref()
                    .map(|s| tone::apply_prefer_words(s, pref)),
                required: p.required.clone().unwrap_or_else(|| "required".to_owned()),
                when: p.when.as_deref().map(|s| tone::apply_prefer_words(s, pref)),
                estimated_minutes: None,
                mindset: p
                    .mindset
                    .as_deref()
                    .map(|s| tone::apply_prefer_words(s, pref)),
                feeling: p
                    .feeling
                    .as_deref()
                    .map(|s| tone::apply_prefer_words(s, pref)),
                copy: Vec::new(),
                web_page: None,
                visuals: Vec::new(),
                choices,
                exits,
            }
        })
        .collect()
}

fn rough_default_steps(style: &ResolvedJourneyStyle) -> Vec<PlannedStep> {
    let pref = style.tone_prefer_words();
    vec![
        PlannedStep {
            id: "enter".to_owned(),
            title: format_doc_text("Entry", style),
            stage: "discover".to_owned(),
            channel: "web".to_owned(),
            user_action: Some(tone::apply_prefer_words("Open entry point", pref)),
            system_response: Some(tone::apply_prefer_words(
                "Present primary journey path",
                pref,
            )),
            required: "required".to_owned(),
            when: None,
            estimated_minutes: None,
            mindset: None,
            feeling: Some(tone::apply_prefer_words("reassured", pref)),
            copy: Vec::new(),
            web_page: None,
            visuals: Vec::new(),
            choices: vec![PlannedChoice {
                id: "proceed".to_owned(),
                label: tone::apply_prefer_words("Continue", pref),
                target: Some("arrive".to_owned()),
                condition: None,
                part_work: None,
                part_version: None,
            }],
            exits: vec![PlannedExit {
                id: "leave".to_owned(),
                label: tone::apply_prefer_words("Leave", pref),
                kind: Some("abandon".to_owned()),
                action: None,
            }],
        },
        PlannedStep {
            id: "arrive".to_owned(),
            title: format_doc_text("Arrival", style),
            stage: "arrive".to_owned(),
            channel: "web".to_owned(),
            user_action: Some(tone::apply_prefer_words("Complete goal", pref)),
            system_response: Some(tone::apply_prefer_words("Confirm outcome", pref)),
            required: "required".to_owned(),
            when: None,
            estimated_minutes: None,
            mindset: None,
            feeling: Some(tone::apply_prefer_words("confident", pref)),
            copy: Vec::new(),
            web_page: None,
            visuals: Vec::new(),
            choices: Vec::new(),
            exits: Vec::new(),
        },
    ]
}

fn slug_part(raw: &str, fallback: &str) -> String {
    let s: String = raw
        .to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|x| !x.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    if s.is_empty() { fallback.to_owned() } else { s }
}

fn parse_seed_choices(
    step_id: &str,
    raw: &[String],
    style: &ResolvedJourneyStyle,
) -> Vec<PlannedChoice> {
    raw.iter()
        .enumerate()
        .filter_map(|(idx, item)| {
            let (label, target) = match item.split_once("->") {
                Some((l, t)) => {
                    let l = l.trim();
                    let t = t.trim();
                    if l.is_empty() || t.is_empty() {
                        return None;
                    }
                    (l, Some(slug_part(t, t)))
                }
                None => {
                    let l = item.trim();
                    if l.is_empty() {
                        return None;
                    }
                    (l, None)
                }
            };
            let id = format!("{}-choice-{}", step_id, idx + 1);
            Some(PlannedChoice {
                id,
                label: tone::apply_prefer_words(label, style.tone_prefer_words()),
                target,
                condition: None,
                part_work: None,
                part_version: None,
            })
        })
        .collect()
}

fn parse_seed_exits(
    step_id: &str,
    raw: &[String],
    style: &ResolvedJourneyStyle,
) -> Vec<PlannedExit> {
    raw.iter()
        .enumerate()
        .filter_map(|(idx, item)| {
            let label = item.trim();
            if label.is_empty() {
                return None;
            }
            Some(PlannedExit {
                id: format!("{}-exit-{}", step_id, idx + 1),
                label: tone::apply_prefer_words(label, style.tone_prefer_words()),
                kind: None,
                action: None,
            })
        })
        .collect()
}

fn read_text_part<'a>(
    pw: &'a PartWork,
    role: &str,
    kind: &str,
    expected_mark: &str,
    parent_rough: bool,
    attached_parts: &mut Vec<AttachedPart>,
) -> Result<(String, &'a Mark)> {
    if !parent_rough && pw.info.rough {
        return Err(Refusal::invalid(format!(
            "finished journey.funnel cannot embed rough {kind} part {role:?}"
        )));
    }
    let out_meta = pw
        .info
        .outputs
        .iter()
        .find(|o| matches!(o.role.as_str(), "text" | "page"))
        .or_else(|| pw.info.outputs.first())
        .ok_or_else(|| Refusal::unavailable(format!("{kind} part {role:?} produced no output")))?;
    let bytes = pw.read_output(&out_meta.role)?;
    let text = String::from_utf8(bytes).map_err(|e| {
        Refusal::unavailable(format!("{kind} part {role:?} output is not UTF-8: {e}"))
    })?;
    let mark = pw.require_mark(expected_mark, None)?;
    attached_parts.push(AttachedPart {
        role: role.to_owned(),
        kind: kind.to_owned(),
        work: pw.work.clone(),
        version: pw.version,
        rough: pw.info.rough,
        media_type: out_meta.descriptor.media_type.clone(),
        digest: out_meta.descriptor.digest.to_string(),
        marks: pw.marks.clone(),
    });
    Ok((text, mark))
}

fn missing_reason(part_missing: &BTreeMap<String, Refusal>, role: &str, kind: &str) -> String {
    part_missing
        .get(role)
        .map(|r| format!("{:?}: {}", r.code, r.reason))
        .unwrap_or_else(|| format!("optional {kind} part unavailable"))
}

fn select_alt_text(
    alt_map: &BTreeMap<String, String>,
    order_language: Option<&str>,
    tone_language: Option<&str>,
) -> Option<String> {
    for pref in [order_language, tone_language]
        .into_iter()
        .flatten()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        if let Some((_, val)) = alt_map
            .iter()
            .find(|(k, v)| !v.trim().is_empty() && k.eq_ignore_ascii_case(pref))
        {
            return Some(val.clone());
        }
        let pref_primary = pref.split(['-', '_']).next().unwrap_or(pref);
        if let Some((_, val)) = alt_map.iter().find(|(k, v)| {
            !v.trim().is_empty()
                && k.split(['-', '_'])
                    .next()
                    .unwrap_or(k)
                    .eq_ignore_ascii_case(pref_primary)
        }) {
            return Some(val.clone());
        }
    }
    alt_map.values().find(|v| !v.trim().is_empty()).cloned()
}

#[allow(clippy::too_many_arguments)]
fn resolve_one_step(
    step: &StepSpec,
    seed: Option<&JourneyPartSeed>,
    make: &Make<'_>,
    style: &ResolvedJourneyStyle,
    staged_inputs: &BTreeMap<String, PlanInput>,
    part_works: &BTreeMap<String, PartWork>,
    part_missing: &BTreeMap<String, Refusal>,
    part_kinds: &BTreeMap<String, String>,
    attached_parts: &mut Vec<AttachedPart>,
    omitted_parts: &mut Vec<OmittedPart>,
    used_part_fields: &mut BTreeSet<&'static str>,
) -> Result<PlannedStep> {
    let mut raw_title = step.title.clone();
    if let Some(ir) = &step.headline_input
        && let Some(blob) = make.inputs.get(ir).and_then(|v| v.first())
    {
        let txt = String::from_utf8_lossy(&blob.bytes).trim().to_owned();
        if !txt.is_empty() {
            raw_title = txt;
        }
    } else if let Some(hp) = &step.headline_part {
        if let Some(pw) = part_works.get(&hp.role) {
            let (txt, _mark) = read_text_part(
                pw,
                &hp.role,
                "text.short",
                "line",
                make.order.rough,
                attached_parts,
            )?;
            let trimmed = txt.trim();
            if !trimmed.is_empty() {
                raw_title = trimmed.to_owned();
            }
        } else if hp.optional || part_missing.contains_key(&hp.role) {
            omitted_parts.push(OmittedPart {
                id: step.id.clone(),
                role: hp.role.clone(),
                kind: "text.short".to_owned(),
                reason: missing_reason(part_missing, &hp.role, "text.short"),
            });
        }
    }

    let mut copy: Vec<String> = step
        .copy
        .iter()
        .map(|p| tone::apply_prefer_words(p, style.tone_prefer_words()))
        .collect();
    if let Some(ir) = &step.copy_input
        && let Some(blob) = make.inputs.get(ir).and_then(|v| v.first())
    {
        let txt = String::from_utf8_lossy(&blob.bytes);
        copy.extend(split_paragraphs(&txt, style));
    } else if let Some(cp) = &step.copy_part {
        if let Some(pw) = part_works.get(&cp.role) {
            let (txt, _mark) = read_text_part(
                pw,
                &cp.role,
                "text.passage",
                "paragraph",
                make.order.rough,
                attached_parts,
            )?;
            copy.extend(split_paragraphs(&txt, style));
        } else if cp.optional || part_missing.contains_key(&cp.role) {
            omitted_parts.push(OmittedPart {
                id: step.id.clone(),
                role: cp.role.clone(),
                kind: "text.passage".to_owned(),
                reason: missing_reason(part_missing, &cp.role, "text.passage"),
            });
        }
    }

    let web_page = if let Some(ir) = &step.page_input {
        let staged = staged_inputs.get(ir).ok_or_else(|| {
            Refusal::invalid(format!("step {:?}: unknown pageInput {ir:?}", step.id))
        })?;
        Some(PlannedWebPage {
            role: ir.clone(),
            uri: format!("cgs://blob/{}", staged.digest),
            summary: format!("Input web page ({})", staged.media_type),
            part_work: None,
            part_version: None,
        })
    } else if let Some(wp) = &step.page_part {
        if let Some(pw) = part_works.get(&wp.role) {
            let (txt, sec_mark) = read_text_part(
                pw,
                &wp.role,
                "web.page",
                "section",
                make.order.rough,
                attached_parts,
            )?;
            let raw_summary = select_alt_text(
                &pw.info.alt,
                make.order.language.as_deref(),
                style.tone_language_tag(),
            )
            .or_else(|| sec_mark.words.clone())
            .unwrap_or_else(|| format!("Web page ({} bytes)", txt.len()));
            let summary = tone::apply_prefer_words(&raw_summary, style.tone_prefer_words());
            let out_role = pw
                .info
                .outputs
                .iter()
                .find(|o| o.role == "page")
                .or_else(|| pw.info.outputs.first())
                .map(|o| o.role.as_str())
                .unwrap_or("page");
            let uri = match &sec_mark.position {
                cgs::noun::MarkPosition::Text(frag) => {
                    let clean = frag.trim().trim_start_matches('#');
                    if clean.is_empty() {
                        format!("cgs://w/{}/v{}/{out_role}", pw.work, pw.version)
                    } else {
                        format!("cgs://w/{}/v{}/{out_role}#{clean}", pw.work, pw.version)
                    }
                }
                _ => format!("cgs://w/{}/v{}/{out_role}", pw.work, pw.version),
            };
            Some(PlannedWebPage {
                role: wp.role.clone(),
                uri,
                summary,
                part_work: Some(pw.work.clone()),
                part_version: Some(pw.version),
            })
        } else if wp.optional || part_missing.contains_key(&wp.role) {
            omitted_parts.push(OmittedPart {
                id: step.id.clone(),
                role: wp.role.clone(),
                kind: "web.page".to_owned(),
                reason: missing_reason(part_missing, &wp.role, "web.page"),
            });
            None
        } else if make.order.rough {
            Some(PlannedWebPage {
                role: wp.role.clone(),
                uri: format!("rough://page/{}", step.id),
                summary: "Rough web page placeholder".to_owned(),
                part_work: None,
                part_version: None,
            })
        } else {
            None
        }
    } else {
        None
    };

    let mut visuals = Vec::new();
    for vis in &step.visuals {
        if let Some(resolved) = resolve_visual(
            vis,
            make,
            style,
            staged_inputs,
            part_works,
            part_missing,
            part_kinds,
            attached_parts,
            omitted_parts,
        )? {
            visuals.push(resolved);
        }
    }

    let choices = if step.choices.is_empty() {
        if let Some(s) = seed.filter(|s| !s.choices.is_empty()) {
            used_part_fields.insert("choices");
            parse_seed_choices(&step.id, &s.choices, style)
        } else {
            Vec::new()
        }
    } else {
        let mut list = Vec::with_capacity(step.choices.len());
        for ch in &step.choices {
            list.push(resolve_choice(
                ch,
                make,
                style,
                part_works,
                part_missing,
                attached_parts,
                omitted_parts,
            )?);
        }
        list
    };

    let exits = if step.exits.is_empty() {
        if let Some(s) = seed.filter(|s| !s.exits.is_empty()) {
            used_part_fields.insert("exits");
            parse_seed_exits(&step.id, &s.exits, style)
        } else {
            Vec::new()
        }
    } else {
        step.exits
            .iter()
            .map(|ex| resolve_exit(ex, style))
            .collect()
    };

    let stage = step
        .stage
        .clone()
        .or_else(|| {
            let v = seed.and_then(|s| s.stage.clone())?;
            used_part_fields.insert("stage");
            Some(v)
        })
        .unwrap_or_else(|| "do".to_owned());
    let channel = step
        .channel
        .clone()
        .or_else(|| {
            let v = seed.and_then(|s| s.channel.clone())?;
            used_part_fields.insert("channel");
            Some(v)
        })
        .unwrap_or_else(|| "web".to_owned());
    let user_action = step
        .user_action
        .clone()
        .or_else(|| {
            let v = seed.and_then(|s| s.user_action.clone())?;
            used_part_fields.insert("user-action");
            Some(v)
        })
        .map(|s| tone::apply_prefer_words(&s, style.tone_prefer_words()));
    let system_response = step
        .system_response
        .clone()
        .or_else(|| {
            let v = seed.and_then(|s| s.system_response.clone())?;
            used_part_fields.insert("system-response");
            Some(v)
        })
        .map(|s| tone::apply_prefer_words(&s, style.tone_prefer_words()));
    let required = step
        .required
        .map(|r| r.as_str().to_owned())
        .or_else(|| {
            let v = seed.and_then(|s| s.required.clone())?;
            used_part_fields.insert("required");
            Some(v)
        })
        .unwrap_or_else(|| "required".to_owned());
    let when = step
        .when
        .clone()
        .or_else(|| {
            let v = seed.and_then(|s| s.when.clone())?;
            used_part_fields.insert("when");
            Some(v)
        })
        .map(|s| tone::apply_prefer_words(&s, style.tone_prefer_words()));
    let mindset = step
        .mindset
        .clone()
        .or_else(|| {
            let v = seed.and_then(|s| s.mindset.clone())?;
            used_part_fields.insert("mindset");
            Some(v)
        })
        .map(|s| tone::apply_prefer_words(&s, style.tone_prefer_words()));
    let feeling = step
        .feeling
        .clone()
        .or_else(|| {
            let v = seed.and_then(|s| s.feeling.clone())?;
            used_part_fields.insert("feeling");
            Some(v)
        })
        .map(|s| tone::apply_prefer_words(&s, style.tone_prefer_words()));

    Ok(PlannedStep {
        id: step.id.clone(),
        title: format_doc_text(&raw_title, style),
        stage,
        channel,
        user_action,
        system_response,
        required,
        when,
        estimated_minutes: step.estimated_minutes,
        mindset,
        feeling,
        copy,
        web_page,
        visuals,
        choices,
        exits,
    })
}

fn resolve_choice(
    ch: &ChoiceSpec,
    make: &Make<'_>,
    style: &ResolvedJourneyStyle,
    part_works: &BTreeMap<String, PartWork>,
    part_missing: &BTreeMap<String, Refusal>,
    attached_parts: &mut Vec<AttachedPart>,
    omitted_parts: &mut Vec<OmittedPart>,
) -> Result<PlannedChoice> {
    let mut raw_label = ch.label.clone();
    let mut part_work = None;
    let mut part_version = None;
    if let Some(sp) = &ch.short_part {
        if let Some(pw) = part_works.get(&sp.role) {
            let (txt, _mark) = read_text_part(
                pw,
                &sp.role,
                "text.short",
                "line",
                make.order.rough,
                attached_parts,
            )?;
            let trimmed = txt.trim();
            if !trimmed.is_empty() {
                raw_label = trimmed.to_owned();
            }
            part_work = Some(pw.work.clone());
            part_version = Some(pw.version);
        } else if sp.optional || part_missing.contains_key(&sp.role) {
            omitted_parts.push(OmittedPart {
                id: ch.id.clone(),
                role: sp.role.clone(),
                kind: "text.short".to_owned(),
                reason: missing_reason(part_missing, &sp.role, "text.short"),
            });
        }
    }
    Ok(PlannedChoice {
        id: ch.id.clone(),
        label: tone::apply_prefer_words(&raw_label, style.tone_prefer_words()),
        target: ch.target.clone(),
        condition: ch
            .condition
            .as_deref()
            .map(|c| tone::apply_prefer_words(c, style.tone_prefer_words())),
        part_work,
        part_version,
    })
}

fn resolve_exit(ex: &ExitSpec, style: &ResolvedJourneyStyle) -> PlannedExit {
    PlannedExit {
        id: ex.id.clone(),
        label: tone::apply_prefer_words(&ex.label, style.tone_prefer_words()),
        kind: ex.kind.clone(),
        action: ex
            .action
            .as_deref()
            .map(|a| tone::apply_prefer_words(a, style.tone_prefer_words())),
    }
}

#[allow(clippy::too_many_arguments)]
fn resolve_visual(
    vis: &VisualSpec,
    make: &Make<'_>,
    style: &ResolvedJourneyStyle,
    staged_inputs: &BTreeMap<String, PlanInput>,
    part_works: &BTreeMap<String, PartWork>,
    part_missing: &BTreeMap<String, Refusal>,
    _part_kinds: &BTreeMap<String, String>,
    attached_parts: &mut Vec<AttachedPart>,
    omitted_parts: &mut Vec<OmittedPart>,
) -> Result<Option<PlannedVisual>> {
    let caption = tone::apply_prefer_words(&vis.caption, style.tone_prefer_words());
    if let Some(ir) = &vis.input_role {
        let staged = staged_inputs.get(ir).ok_or_else(|| {
            Refusal::invalid(format!("visual {:?}: unknown inputRole {ir:?}", vis.id))
        })?;
        let blob = make.inputs.get(ir).and_then(|v| v.first()).ok_or_else(|| {
            Refusal::invalid(format!("visual {:?}: unknown inputRole {ir:?}", vis.id))
        })?;
        let alt = vis.alt.clone().or_else(|| {
            select_alt_text(
                &blob.creation.alt,
                make.order.language.as_deref(),
                style.tone_language_tag(),
            )
        });
        return Ok(Some(PlannedVisual {
            id: vis.id.clone(),
            caption,
            alt,
            target_uri: format!("cgs://blob/{}", staged.digest),
            part_work: None,
            part_version: None,
        }));
    }
    if let Some(ip) = &vis.image_part {
        if let Some(pw) = part_works.get(&ip.role) {
            if !make.order.rough && pw.info.rough {
                return Err(Refusal::invalid(format!(
                    "finished journey.funnel cannot embed rough image.picture part {:?}",
                    ip.role
                )));
            }
            let out_meta = pw
                .info
                .outputs
                .iter()
                .find(|o| o.role == "picture")
                .or_else(|| pw.info.outputs.first())
                .ok_or_else(|| {
                    Refusal::unavailable(format!("image part {:?} produced no output", ip.role))
                })?;
            let bytes = pw.read_output(&out_meta.role)?;
            if bytes.is_empty() {
                return Err(Refusal::unavailable(format!(
                    "image part {:?} output is empty",
                    ip.role
                )));
            }
            let frame_mark = pw.require_mark("frame", None)?;
            let alt = vis
                .alt
                .clone()
                .or_else(|| {
                    select_alt_text(
                        &pw.info.alt,
                        make.order.language.as_deref(),
                        style.tone_language_tag(),
                    )
                })
                .or_else(|| frame_mark.words.clone());
            attached_parts.push(AttachedPart {
                role: ip.role.clone(),
                kind: "image.picture".to_owned(),
                work: pw.work.clone(),
                version: pw.version,
                rough: pw.info.rough,
                media_type: out_meta.descriptor.media_type.clone(),
                digest: out_meta.descriptor.digest.to_string(),
                marks: pw.marks.clone(),
            });
            return Ok(Some(PlannedVisual {
                id: vis.id.clone(),
                caption,
                alt,
                target_uri: format!("cgs://i/{}/v{}/{}", pw.work, pw.version, out_meta.role),
                part_work: Some(pw.work.clone()),
                part_version: Some(pw.version),
            }));
        }
        if !make.order.rough || ip.optional || part_missing.contains_key(&ip.role) {
            omitted_parts.push(OmittedPart {
                id: vis.id.clone(),
                role: ip.role.clone(),
                kind: "image.picture".to_owned(),
                reason: missing_reason(part_missing, &ip.role, "image.picture"),
            });
            return Ok(None);
        }
    }
    let alt = vis.alt.clone().or_else(|| Some(caption.clone()));
    Ok(Some(PlannedVisual {
        id: vis.id.clone(),
        caption,
        alt,
        target_uri: format!("rough://visual/{}", vis.id),
        part_work: None,
        part_version: None,
    }))
}

fn split_paragraphs(raw: &str, style: &ResolvedJourneyStyle) -> Vec<String> {
    raw.split("\n\n")
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .map(|p| tone::apply_prefer_words(p, style.tone_prefer_words()))
        .collect()
}

fn build_brand_header(
    make: &Make<'_>,
    brief: &JourneyBrief,
    style: &ResolvedJourneyStyle,
) -> Option<String> {
    if style.page.header_place == "none" {
        return None;
    }
    let formatted_title = format_doc_text(&brief.title, style);
    let mut parts = Vec::new();
    for item in &style.page.header_content {
        match item.as_str() {
            "document-title" => parts.push(formatted_title.clone()),
            "author" => {
                if let Some(a) = &brief.author {
                    parts.push(a.clone());
                }
            }
            "date" => {
                if let Some(d) = &brief.date {
                    parts.push(d.clone());
                }
            }
            "reference" => {
                let r = brief
                    .slug
                    .clone()
                    .unwrap_or_else(|| make.order.order.to_string());
                parts.push(r);
            }
            _ => {}
        }
    }
    if let Some(dn) = &style.brand.display_name
        && !parts.iter().any(|p| p == dn)
    {
        parts.insert(0, dn.clone());
    }
    if let Some(slogan) = &style.brand.slogan {
        parts.push(slogan.clone());
    }
    (!parts.is_empty()).then(|| parts.join(" · "))
}

fn build_brand_footer(
    make: &Make<'_>,
    brief: &JourneyBrief,
    style: &ResolvedJourneyStyle,
) -> Option<String> {
    if style.page.footer_place == "none" {
        return None;
    }
    let formatted_title = format_doc_text(&brief.title, style);
    let mut parts = Vec::new();
    if let Some(sn) = &style.brand.short_name {
        parts.push(sn.clone());
    }
    for item in &style.page.footer_content {
        match item.as_str() {
            "copyright" => parts.push(format!("© {}", brief.rights.holder)),
            "date" => {
                if let Some(d) = &brief.date {
                    parts.push(d.clone());
                }
            }
            "contact" => {
                let c = brief
                    .author
                    .clone()
                    .unwrap_or_else(|| brief.rights.holder.clone());
                parts.push(c);
            }
            "document-title" => parts.push(formatted_title.clone()),
            "reference" => {
                let r = brief
                    .slug
                    .clone()
                    .unwrap_or_else(|| make.order.order.to_string());
                parts.push(r);
            }
            _ => {}
        }
    }
    (!parts.is_empty()).then(|| parts.join(" · "))
}
