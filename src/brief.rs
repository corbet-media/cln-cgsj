//! Brief types, JSON Schema, and all-faults-at-once validation for `journey.funnel`.

use std::collections::{BTreeMap, BTreeSet};

use cgs::noun::{Money, Rights, ThirdParty, is_language, is_plain_name, is_work_path};
use cgs::{Refusal, Result};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

pub const KIND_JOURNEY: &str = "journey.funnel";

fn default_true() -> bool {
    true
}

/// Third-party rights entry declared on the brief.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BriefThirdParty {
    #[schemars(length(min = 1), regex(pattern = r"\S"))]
    pub what: String,
    #[schemars(length(min = 1), regex(pattern = r"\S"))]
    pub license: String,
    #[schemars(length(min = 1), regex(pattern = r"\S"))]
    pub source: String,
}

/// Rights carried into `CreationInfo.rights`, stated explicitly by whoever orders.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BriefRights {
    #[schemars(length(min = 1), regex(pattern = r"\S"))]
    pub holder: String,
    /// An SPDX licence expression.
    #[schemars(length(min = 1), regex(pattern = r"\S"))]
    pub license: String,
    /// ISO 3166-1 alpha-2 codes, or `001` for the world.
    #[schemars(length(min = 1))]
    pub territories: Vec<String>,
    #[schemars(length(min = 1), regex(pattern = r"\S"))]
    pub audience: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub third_party: Vec<BriefThirdParty>,
}

impl BriefRights {
    fn collect_faults(&self, faults: &mut Vec<String>) {
        if self.holder.trim().is_empty() {
            faults.push("rights.holder: must not be blank (state the rights holder)".to_owned());
        }
        if self.license.trim().is_empty() {
            faults.push("rights.license: must not be blank (state an SPDX licence)".to_owned());
        }
        if self.audience.trim().is_empty() {
            faults.push("rights.audience: must not be blank (state intended audience)".to_owned());
        }
        if self.territories.is_empty() || self.territories.iter().any(|t| t.trim().is_empty()) {
            faults.push(
                "rights.territories: list at least one territory (e.g. [\"001\"])".to_owned(),
            );
        }
        for (i, tp) in self.third_party.iter().enumerate() {
            if tp.what.trim().is_empty() {
                faults.push(format!("rights.thirdParty[{i}].what: must not be blank"));
            }
            if tp.license.trim().is_empty() {
                faults.push(format!("rights.thirdParty[{i}].license: must not be blank"));
            }
            if tp.source.trim().is_empty() {
                faults.push(format!("rights.thirdParty[{i}].source: must not be blank"));
            }
        }
    }

    pub fn to_cgs_rights(&self) -> Rights {
        Rights {
            holder: self.holder.clone(),
            license: self.license.clone(),
            territories: self.territories.clone(),
            audience: self.audience.clone(),
            third_party: self
                .third_party
                .iter()
                .map(|tp| ThirdParty {
                    what: tp.what.clone(),
                    license: tp.license.clone(),
                    source: tp.source.clone(),
                })
                .collect(),
        }
    }
}

/// How wide the journey reaches in time and touchpoints (`cdsj.scope`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum ScopeKind {
    Flow,
    Episode,
    Lifecycle,
}

impl ScopeKind {
    pub fn as_str(self) -> &'static str {
        match self {
            ScopeKind::Flow => "flow",
            ScopeKind::Episode => "episode",
            ScopeKind::Lifecycle => "lifecycle",
        }
    }
}

/// Step ordering rule (`cdsj.ordering`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum OrderingKind {
    Strict,
    Sequential,
    Free,
}

impl OrderingKind {
    pub fn as_str(self) -> &'static str {
        match self {
            OrderingKind::Strict => "strict",
            OrderingKind::Sequential => "sequential",
            OrderingKind::Free => "free",
        }
    }
}

/// Step progress orientation indicator (`cdsj.progress-cue`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum ProgressCueKind {
    None,
    Count,
    Steps,
    Bar,
}

impl ProgressCueKind {
    pub fn as_str(self) -> &'static str {
        match self {
            ProgressCueKind::None => "none",
            ProgressCueKind::Count => "count",
            ProgressCueKind::Steps => "steps",
            ProgressCueKind::Bar => "bar",
        }
    }
}

/// Backward navigation policy (`cdsj.backtracking`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum BacktrackingKind {
    Free,
    Confirm,
    Locked,
}

impl BacktrackingKind {
    pub fn as_str(self) -> &'static str {
        match self {
            BacktrackingKind::Free => "free",
            BacktrackingKind::Confirm => "confirm",
            BacktrackingKind::Locked => "locked",
        }
    }
}

/// Mid-journey persistence policy (`cdsj.persistence`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum PersistenceKind {
    Discard,
    Session,
    Saved,
}

impl PersistenceKind {
    pub fn as_str(self) -> &'static str {
        match self {
            PersistenceKind::Discard => "discard",
            PersistenceKind::Session => "session",
            PersistenceKind::Saved => "saved",
        }
    }
}

/// Whether an active step is mandatory or skippable (`cdsj.required`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum RequiredKind {
    Required,
    Optional,
}

impl RequiredKind {
    pub fn as_str(self) -> &'static str {
        match self {
            RequiredKind::Required => "required",
            RequiredKind::Optional => "optional",
        }
    }
}

/// Contracted child part specification (`text.short`, `text.passage`, `web.page`, `image.picture`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PartSpec {
    #[schemars(length(min = 1), regex(pattern = r"^[a-z0-9]+(-[a-z0-9]+)*$"))]
    pub role: String,
    #[serde(default)]
    pub brief: Map<String, Value>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub entries: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub words: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub share: Option<Money>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tier: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rough: Option<bool>,
    #[serde(default)]
    pub optional: bool,
}

/// Visual asset attached to a journey step from an input role or contracted `image.picture` part.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct VisualSpec {
    #[schemars(length(min = 1), regex(pattern = r"^[a-z0-9]+(-[a-z0-9]+)*$"))]
    pub id: String,
    #[schemars(length(min = 1), regex(pattern = r"\S"))]
    pub caption: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_role: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image_part: Option<PartSpec>,
}

/// On-path option or branch offered at a journey step (`cdsj.choices`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ChoiceSpec {
    #[schemars(length(min = 1), regex(pattern = r"^[a-z0-9]+(-[a-z0-9]+)*$"))]
    pub id: String,
    #[schemars(length(min = 1), regex(pattern = r"\S"))]
    pub label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(regex(pattern = r"^[a-z0-9]+(-[a-z0-9]+)*$"))]
    pub target: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub condition: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub short_part: Option<PartSpec>,
}

/// Step-specific pause, detour, or exit path (`cdsj.exits`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ExitSpec {
    #[schemars(length(min = 1), regex(pattern = r"^[a-z0-9]+(-[a-z0-9]+)*$"))]
    pub id: String,
    #[schemars(length(min = 1), regex(pattern = r"\S"))]
    pub label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
}

/// One logical step inside a `journey.funnel`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StepSpec {
    #[schemars(length(min = 1), regex(pattern = r"^[a-z0-9]+(-[a-z0-9]+)*$"))]
    pub id: String,
    #[schemars(length(min = 1), regex(pattern = r"\S"))]
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stage: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub channel: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_action: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub system_response: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub required: Option<RequiredKind>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub estimated_minutes: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mindset: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub feeling: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub headline_part: Option<PartSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub headline_input: Option<String>,
    #[serde(default)]
    pub copy: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copy_part: Option<PartSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copy_input: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_part: Option<PartSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_input: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub visuals: Vec<VisualSpec>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<ChoiceSpec>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exits: Vec<ExitSpec>,
}

/// Order brief for `journey.funnel`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct JourneyBrief {
    #[schemars(length(min = 1), regex(pattern = r"\S"))]
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subtitle: Option<String>,
    #[schemars(length(min = 1), regex(pattern = r"\S"))]
    pub summary: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    #[serde(default = "default_true")]
    pub frontmatter: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub actor: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trigger: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub goal: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope: Option<ScopeKind>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ordering: Option<OrderingKind>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub progress_cue: Option<ProgressCueKind>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub backtracking: Option<BacktrackingKind>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub persistence: Option<PersistenceKind>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub prerequisites: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_budget_minutes: Option<u32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub abandon_rule: Vec<String>,
    #[serde(default)]
    pub steps: Vec<StepSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alt: Option<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub people: Vec<String>,
    pub rights: BriefRights,
}

fn is_plain_part_role(s: &str) -> bool {
    !s.is_empty() && !s.contains('/') && is_work_path(s)
}

fn validate_part_common(
    part: &PartSpec,
    prefix: &str,
    parent_rough: bool,
    seen_part_roles: &mut BTreeSet<String>,
    faults: &mut Vec<String>,
) {
    if !is_plain_part_role(&part.role) {
        faults.push(format!(
            "{prefix}.role: {:?} must be a plain lowercase work segment ([a-z0-9-])",
            part.role
        ));
    } else if !seen_part_roles.insert(part.role.clone()) {
        faults.push(format!(
            "{prefix}.role: duplicate part role {:?}",
            part.role
        ));
    }
    if let Some(w) = &part.words
        && w.trim().is_empty()
    {
        faults.push(format!("{prefix}.words: must not be blank when set"));
    }
    if let Some(sh) = &part.share {
        if sh.currency != "USD" && !sh.amount.is_zero() {
            faults.push(format!(
                "{prefix}.share: currency must be USD, got {:?}",
                sh.currency
            ));
        }
        if parent_rough && !sh.amount.is_zero() {
            faults.push(format!(
                "{prefix}.share: rough journey.funnel cannot set a non-zero spending share"
            ));
        }
    }
    if !parent_rough && part.rough == Some(true) {
        faults.push(format!(
            "{prefix}.rough: finished journey.funnel cannot request a rough part"
        ));
    }
}

fn check_opt_nonblank(val: Option<&str>, label: &str, faults: &mut Vec<String>) {
    if let Some(s) = val
        && s.trim().is_empty()
    {
        faults.push(format!("{label}: must not be blank when set"));
    }
}

fn validate_source_pair(
    part: Option<&PartSpec>,
    input: Option<&str>,
    part_label: &str,
    input_label: &str,
    rough: bool,
    seen_part_roles: &mut BTreeSet<String>,
    faults: &mut Vec<String>,
) {
    if part.is_some() && input.is_some() {
        faults.push(format!(
            "specify either {part_label} or {input_label}, not both"
        ));
    }
    if let Some(inp) = input
        && inp.trim().is_empty()
    {
        faults.push(format!("{input_label}: must not be blank"));
    }
    if let Some(p) = part {
        validate_part_common(p, part_label, rough, seen_part_roles, faults);
    }
}

fn validate_visual(
    vis: &VisualSpec,
    prefix: &str,
    rough: bool,
    seen_vis_ids: &mut BTreeSet<String>,
    seen_part_roles: &mut BTreeSet<String>,
    faults: &mut Vec<String>,
) {
    if !is_plain_name(&vis.id) {
        faults.push(format!("{prefix}.id: must be lowercase [a-z0-9-]"));
    } else if !seen_vis_ids.insert(vis.id.clone()) {
        faults.push(format!("{prefix}.id: duplicate visual id {:?}", vis.id));
    }
    if vis.caption.trim().is_empty() {
        faults.push(format!("{prefix}.caption: must not be blank"));
    }
    check_opt_nonblank(vis.alt.as_deref(), &format!("{prefix}.alt"), faults);
    let source_count =
        usize::from(vis.input_role.is_some()) + usize::from(vis.image_part.is_some());
    if source_count > 1 {
        faults.push(format!(
            "{prefix}: specify at most one of inputRole or imagePart"
        ));
    } else if source_count == 0 && !rough {
        faults.push(format!(
            "{prefix}: finished visual needs inputRole or imagePart (or rough=true)"
        ));
    }
    if let Some(ir) = &vis.input_role
        && ir.trim().is_empty()
    {
        faults.push(format!("{prefix}.inputRole: must not be blank"));
    }
    if let Some(ip) = &vis.image_part {
        validate_part_common(
            ip,
            &format!("{prefix}.imagePart"),
            rough,
            seen_part_roles,
            faults,
        );
        if !ip
            .brief
            .get("minWidth")
            .and_then(Value::as_u64)
            .is_some_and(|n| n >= 1)
        {
            faults.push(format!(
                "{prefix}.imagePart.brief.minWidth: require positive integer >= 1 (matches image.picture schema)"
            ));
        }
    }
}

impl JourneyBrief {
    /// Parses `brief` and reports all validation faults at once.
    pub fn from_map(map: &Map<String, Value>, rough: bool) -> Result<Self> {
        let parsed: Self = serde_json::from_value(Value::Object(map.clone()))
            .map_err(|e| Refusal::invalid(format!("brief: {e}")))?;

        let mut faults = Vec::new();
        if parsed.title.trim().is_empty() {
            faults.push("title: must not be blank (provide a clear journey title)".to_owned());
        }
        if parsed.summary.trim().is_empty() {
            faults.push("summary: must not be blank (state what this funnel does)".to_owned());
        }
        if let Some(slug) = &parsed.slug
            && !is_plain_name(slug)
        {
            faults.push(
                "slug: must be lowercase [a-z0-9-] without leading/trailing hyphen".to_owned(),
            );
        }
        check_opt_nonblank(parsed.actor.as_deref(), "actor", &mut faults);
        check_opt_nonblank(parsed.trigger.as_deref(), "trigger", &mut faults);
        check_opt_nonblank(parsed.goal.as_deref(), "goal", &mut faults);
        for (i, tag) in parsed.tags.iter().enumerate() {
            if tag.trim().is_empty() {
                faults.push(format!("tags[{i}]: must not be blank"));
            }
        }
        for (i, req) in parsed.prerequisites.iter().enumerate() {
            if req.trim().is_empty() {
                faults.push(format!("prerequisites[{i}]: must not be blank"));
            }
        }
        if parsed.abandon_rule.iter().any(|r| r.trim().is_empty()) {
            faults.push("abandonRule: entries must not be blank".to_owned());
        } else if parsed.abandon_rule.iter().any(|r| r.trim() == "quiet")
            && parsed.abandon_rule.len() > 1
        {
            faults.push(
                "abandonRule: \"quiet\" must stand alone without other abandon rules".to_owned(),
            );
        }

        let mut seen_part_roles = BTreeSet::new();
        let mut seen_step_ids = BTreeSet::new();
        let mut seen_choice_ids = BTreeSet::new();
        let mut seen_exit_ids = BTreeSet::new();
        let mut seen_vis_ids = BTreeSet::new();

        for (si, step) in parsed.steps.iter().enumerate() {
            if !is_plain_name(&step.id) {
                faults.push(format!("steps[{si}].id: must be lowercase [a-z0-9-]"));
            } else if !seen_step_ids.insert(step.id.clone()) {
                faults.push(format!("steps[{si}].id: duplicate step id {:?}", step.id));
            }
            if step.title.trim().is_empty() {
                faults.push(format!("steps[{si}].title: must not be blank"));
            }
            check_opt_nonblank(
                step.stage.as_deref(),
                &format!("steps[{si}].stage"),
                &mut faults,
            );
            check_opt_nonblank(
                step.channel.as_deref(),
                &format!("steps[{si}].channel"),
                &mut faults,
            );
            check_opt_nonblank(
                step.user_action.as_deref(),
                &format!("steps[{si}].userAction"),
                &mut faults,
            );
            check_opt_nonblank(
                step.system_response.as_deref(),
                &format!("steps[{si}].systemResponse"),
                &mut faults,
            );
            check_opt_nonblank(
                step.when.as_deref(),
                &format!("steps[{si}].when"),
                &mut faults,
            );
            check_opt_nonblank(
                step.mindset.as_deref(),
                &format!("steps[{si}].mindset"),
                &mut faults,
            );
            check_opt_nonblank(
                step.feeling.as_deref(),
                &format!("steps[{si}].feeling"),
                &mut faults,
            );

            validate_source_pair(
                step.headline_part.as_ref(),
                step.headline_input.as_deref(),
                &format!("steps[{si}].headlinePart"),
                &format!("steps[{si}].headlineInput"),
                rough,
                &mut seen_part_roles,
                &mut faults,
            );
            validate_source_pair(
                step.copy_part.as_ref(),
                step.copy_input.as_deref(),
                &format!("steps[{si}].copyPart"),
                &format!("steps[{si}].copyInput"),
                rough,
                &mut seen_part_roles,
                &mut faults,
            );
            validate_source_pair(
                step.page_part.as_ref(),
                step.page_input.as_deref(),
                &format!("steps[{si}].pagePart"),
                &format!("steps[{si}].pageInput"),
                rough,
                &mut seen_part_roles,
                &mut faults,
            );

            for (vi, vis) in step.visuals.iter().enumerate() {
                validate_visual(
                    vis,
                    &format!("steps[{si}].visuals[{vi}]"),
                    rough,
                    &mut seen_vis_ids,
                    &mut seen_part_roles,
                    &mut faults,
                );
            }
            for (ci, ch) in step.choices.iter().enumerate() {
                if !is_plain_name(&ch.id) {
                    faults.push(format!(
                        "steps[{si}].choices[{ci}].id: must be lowercase [a-z0-9-]"
                    ));
                } else if !seen_choice_ids.insert(ch.id.clone()) {
                    faults.push(format!(
                        "steps[{si}].choices[{ci}].id: duplicate choice id {:?}",
                        ch.id
                    ));
                }
                if ch.label.trim().is_empty() {
                    faults.push(format!(
                        "steps[{si}].choices[{ci}].label: must not be blank"
                    ));
                }
                if let Some(target) = &ch.target
                    && !is_plain_name(target)
                {
                    faults.push(format!(
                        "steps[{si}].choices[{ci}].target: must be a lowercase step id [a-z0-9-]"
                    ));
                }
                check_opt_nonblank(
                    ch.condition.as_deref(),
                    &format!("steps[{si}].choices[{ci}].condition"),
                    &mut faults,
                );
                if let Some(sp) = &ch.short_part {
                    validate_part_common(
                        sp,
                        &format!("steps[{si}].choices[{ci}].shortPart"),
                        rough,
                        &mut seen_part_roles,
                        &mut faults,
                    );
                }
            }
            for (ei, ex) in step.exits.iter().enumerate() {
                if !is_plain_name(&ex.id) {
                    faults.push(format!(
                        "steps[{si}].exits[{ei}].id: must be lowercase [a-z0-9-]"
                    ));
                } else if !seen_exit_ids.insert(ex.id.clone()) {
                    faults.push(format!(
                        "steps[{si}].exits[{ei}].id: duplicate exit id {:?}",
                        ex.id
                    ));
                }
                if ex.label.trim().is_empty() {
                    faults.push(format!("steps[{si}].exits[{ei}].label: must not be blank"));
                }
                check_opt_nonblank(
                    ex.kind.as_deref(),
                    &format!("steps[{si}].exits[{ei}].kind"),
                    &mut faults,
                );
                check_opt_nonblank(
                    ex.action.as_deref(),
                    &format!("steps[{si}].exits[{ei}].action"),
                    &mut faults,
                );
            }
        }

        if let Some(alt_map) = &parsed.alt {
            for (lang, txt) in alt_map {
                if !is_language(lang) || txt.trim().is_empty() {
                    faults.push(
                        "alt: language tags must be BCP 47 and alt texts must not be blank"
                            .to_owned(),
                    );
                    break;
                }
            }
        }
        for (i, p) in parsed.people.iter().enumerate() {
            if p.trim().is_empty() {
                faults.push(format!("people[{i}]: consent reference must not be blank"));
            }
        }
        parsed.rights.collect_faults(&mut faults);

        if !faults.is_empty() {
            return Err(Refusal::invalid(faults.join("; ")));
        }
        Ok(parsed)
    }
}

/// Returns the JSON Schema (draft 2020-12) for `kind`.
pub fn schema_for(kind: &str) -> Result<Value> {
    if kind != KIND_JOURNEY {
        return Err(Refusal::invalid(format!("cgsj has no schema for {kind:?}")));
    }
    let schema = schemars::schema_for!(JourneyBrief);
    let mut val = serde_json::to_value(schema)
        .map_err(|e| Refusal::unavailable(format!("cannot serialize schema: {e}")))?;
    if let Some(obj) = val.as_object_mut() {
        obj.insert(
            "$schema".to_owned(),
            Value::String("https://json-schema.org/draft/2020-12/schema".to_owned()),
        );
    }
    Ok(val)
}

/// Returns `(filename, pretty_json)` pairs for `schema --write` / `schema --check`.
pub fn schema_files() -> Vec<(&'static str, String)> {
    let val = schema_for(KIND_JOURNEY).expect("valid journey brief schema");
    let mut txt = serde_json::to_string_pretty(&val).expect("serialize schema");
    txt.push('\n');
    vec![("journey.funnel.brief.json", txt)]
}
