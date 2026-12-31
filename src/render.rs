//! Deterministic Markdown renderer and `step`/`choice`/`exit` mark emitter for [`JourneyPlan`].

use cgs::noun::{Mark, MarkKind, MarkPosition};
use cgs::{Refusal, Result};
use cgs_tone::HeadingCase;
use serde::{Deserialize, Serialize};

use crate::plan::{JourneyPlan, PlannedStep};
use crate::style::ResolvedJourneyStyle;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderStyle {
    pub paragraph_gap_lines: f64,
    pub navigation: String,
    pub grouping: String,
    pub destructive_guard: String,
    pub motion_transition: String,
    pub motion_stillness: String,
    pub heading_case: HeadingCase,
}

impl RenderStyle {
    pub fn from_resolved(style: &ResolvedJourneyStyle) -> Self {
        Self {
            paragraph_gap_lines: style.page.paragraph_gap_lines,
            navigation: style.ui.navigation.clone(),
            grouping: style.ui.grouping.clone(),
            destructive_guard: style.ui.destructive_guard.clone(),
            motion_transition: style.motion.transition.clone(),
            motion_stillness: style.motion.stillness.clone(),
            heading_case: style.tone_heading_case().clone(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JourneyToolPlan {
    pub contract: u16,
    pub kind: String,
    pub plan: JourneyPlan,
    pub style: RenderStyle,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolOutput {
    pub json_path: String,
    pub markdown_path: String,
    pub marks: Vec<Mark>,
}

/// Renders `journey.json`, `journey.md`, and exact `step`/`choice`/`exit` marks for a tool plan.
pub fn render_tool_plan(tool_plan: &JourneyToolPlan) -> Result<(Vec<u8>, String, Vec<Mark>)> {
    let mut json_bytes = serde_json::to_vec_pretty(&tool_plan.plan)
        .map_err(|e| Refusal::unavailable(format!("cannot serialize journey JSON: {e}")))?;
    json_bytes.push(b'\n');
    let (markdown, marks) = render_markdown_with_style(&tool_plan.plan, &tool_plan.style);
    Ok((json_bytes, markdown, marks))
}

/// Renders `journey.md` and collects exact 1-based line marks for `step`, `choice`, and `exit`.
pub fn render_markdown(plan: &JourneyPlan, style: &ResolvedJourneyStyle) -> (String, Vec<Mark>) {
    render_markdown_with_style(plan, &RenderStyle::from_resolved(style))
}

fn render_markdown_with_style(plan: &JourneyPlan, style: &RenderStyle) -> (String, Vec<Mark>) {
    let mut lines: Vec<String> = Vec::new();
    let para_blanks = if style.paragraph_gap_lines >= 2.0 {
        2usize
    } else {
        1usize
    };

    if plan.frontmatter {
        lines.push("---".to_owned());
        lines.push(format!("title: {}", yaml_quote(&plan.title)));
        if let Some(sub) = &plan.subtitle {
            lines.push(format!("subtitle: {}", yaml_quote(sub)));
        }
        lines.push(format!("summary: {}", yaml_quote(&plan.summary)));
        if let Some(slug) = &plan.slug {
            lines.push(format!("slug: {}", yaml_quote(slug)));
        }
        if let Some(author) = &plan.author {
            lines.push(format!("author: {}", yaml_quote(author)));
        }
        if let Some(date) = &plan.date {
            lines.push(format!("date: {}", yaml_quote(date)));
        }
        if !plan.tags.is_empty() {
            let quoted: Vec<String> = plan.tags.iter().map(|t| yaml_quote(t)).collect();
            lines.push(format!("tags: [{}]", quoted.join(", ")));
        }
        lines.push(format!("actor: {}", yaml_quote(&plan.actor)));
        lines.push(format!("goal: {}", yaml_quote(&plan.goal)));
        lines.push(format!("scope: {}", yaml_quote(&plan.scope)));
        lines.push(format!("ordering: {}", yaml_quote(&plan.ordering)));
        lines.push(format!("progress_cue: {}", yaml_quote(&plan.progress_cue)));
        lines.push(format!("backtracking: {}", yaml_quote(&plan.backtracking)));
        lines.push(format!("persistence: {}", yaml_quote(&plan.persistence)));
        if let Some(tb) = plan.time_budget_minutes {
            lines.push(format!("time_budget_minutes: {tb}"));
        }
        if let Some(lang) = &plan.language {
            lines.push(format!("language: {}", yaml_quote(lang)));
        }
        lines.push(format!("rough: {}", plan.rough));
        lines.push(format!("navigation: {}", yaml_quote(&style.navigation)));
        lines.push(format!("grouping: {}", yaml_quote(&style.grouping)));
        lines.push("---".to_owned());
        lines.push(String::new());
    }

    if let Some(header) = &plan.brand_header {
        lines.push(format!("*{}*", single_line(header)));
        lines.push(String::new());
    }

    lines.push(format!("# {}", single_line(&plan.title)));
    if let Some(sub) = &plan.subtitle {
        lines.push(String::new());
        lines.push(format!("*{}*", single_line(sub)));
    }
    lines.push(String::new());
    for line in plan.summary.replace("\r\n", "\n").split(['\r', '\n']) {
        lines.push(line.to_owned());
    }
    lines.push(String::new());

    let hc = &style.heading_case;
    let overview_heading = match hc {
        cgs_tone::HeadingCase::Sentence => "Journey overview".to_owned(),
        _ => crate::tone::format_heading("Journey overview", hc),
    };
    lines.push(format!("## {overview_heading}"));
    lines.push(String::new());
    lines.push(format!("- Actor: {}", single_line(&plan.actor)));
    if let Some(trig) = &plan.trigger {
        lines.push(format!("- Trigger: {}", single_line(trig)));
    }
    lines.push(format!("- Goal: {}", single_line(&plan.goal)));
    lines.push(format!(
        "- Flow: scope `{}`, ordering `{}`, progress-cue `{}`, backtracking `{}`, persistence `{}`",
        plan.scope, plan.ordering, plan.progress_cue, plan.backtracking, plan.persistence
    ));
    if let Some(tb) = plan.time_budget_minutes {
        lines.push(format!("- Time budget: {tb} minutes"));
    }
    lines.push(format!(
        "- Abandon rule: {} (destructive guard: `{}`)",
        single_line(&plan.abandon_rule.join(", ")),
        style.destructive_guard
    ));
    lines.push(format!(
        "- Motion: transition `{}`, stillness `{}`",
        style.motion_transition, style.motion_stillness
    ));
    if !plan.character.is_empty() {
        lines.push(format!(
            "- Character: {}",
            single_line(&plan.character.join(", "))
        ));
    }
    if let Some(sig) = &plan.signature {
        lines.push(format!("- Signature: {}", single_line(sig)));
    }
    if !plan.never.is_empty() {
        lines.push(format!(
            "- Safeguards (never): {}",
            single_line(&plan.never.join("; "))
        ));
    }
    if !plan.prerequisites.is_empty() {
        lines.push(format!(
            "- Prerequisites: {}",
            single_line(&plan.prerequisites.join("; "))
        ));
    }
    lines.push(String::new());

    if style.navigation != "none" && !plan.steps.is_empty() {
        let steps_heading = crate::tone::format_heading("Steps", hc);
        lines.push(format!("## {steps_heading}"));
        lines.push(String::new());
        for (idx, step) in plan.steps.iter().enumerate() {
            let step_title = single_line(&step.title);
            let cue = format_progress_cue(plan, idx, step);
            let heading = format!("{step_title}{cue}");
            let anchor = github_heading_slug(&heading);
            lines.push(format!(
                "{}. [{}](#{anchor}) (`{}`)",
                idx + 1,
                step_title,
                single_line(&step.stage)
            ));
        }
        lines.push(String::new());
    }

    let mut marks: Vec<Mark> = Vec::new();
    let mut first_step_line: Option<i64> = None;
    let mut first_choice: Option<(i64, String)> = None;
    let mut first_exit: Option<(i64, String)> = None;
    let mut choice_count = 0u64;
    let mut exit_count = 0u64;

    let card_prefix = if style.grouping == "cards" { "> " } else { "" };

    for (idx, step) in plan.steps.iter().enumerate() {
        if idx > 0 && style.grouping == "dividers" {
            lines.push("---".to_owned());
            lines.push(String::new());
        }

        let heading_line = i64::try_from(lines.len() + 1).unwrap_or(1);
        if first_step_line.is_none() {
            first_step_line = Some(heading_line);
        }
        let step_title = single_line(&step.title);
        let cue = format_progress_cue(plan, idx, step);
        lines.push(format!("## {step_title}{cue}"));
        lines.push(String::new());

        let mut meta = format!(
            "{card_prefix}Stage: {} · Channel: {} · Required: {}",
            single_line(&step.stage),
            single_line(&step.channel),
            step.required
        );
        if let Some(w) = &step.when {
            meta.push_str(&format!(" · When: {}", single_line(w)));
        }
        if let Some(mins) = step.estimated_minutes {
            meta.push_str(&format!(" · Est: {mins} min"));
        }
        if let Some(feel) = &step.feeling {
            meta.push_str(&format!(" · Feeling: {}", single_line(feel)));
        }
        lines.push(meta);
        if let Some(mindset) = &step.mindset {
            lines.push(format!("{card_prefix}Mindset: {}", single_line(mindset)));
        }
        if let Some(act) = &step.user_action {
            lines.push(format!("{card_prefix}Action: {}", single_line(act)));
        }
        if let Some(resp) = &step.system_response {
            lines.push(format!("{card_prefix}Response: {}", single_line(resp)));
        }
        lines.push(String::new());

        if !step.copy.is_empty() {
            for para in &step.copy {
                for raw_line in para.replace("\r\n", "\n").split(['\r', '\n']) {
                    if card_prefix.is_empty() {
                        lines.push(raw_line.to_owned());
                    } else {
                        lines.push(format!("{card_prefix}{raw_line}"));
                    }
                }
                for _ in 0..para_blanks {
                    lines.push(String::new());
                }
            }
        }

        if let Some(wp) = &step.web_page {
            lines.push(format!(
                "{card_prefix}Web page ({}): [{}]({}) — {}",
                single_line(&wp.role),
                single_line(&wp.role),
                escape_md_target(&single_line(&wp.uri)),
                single_line(&wp.summary)
            ));
            lines.push(String::new());
        }

        for vis in &step.visuals {
            let raw_alt = vis.alt.as_deref().unwrap_or(&vis.caption);
            let alt = escape_md_alt(raw_alt);
            let target = escape_md_target(&vis.target_uri);
            lines.push(format!("![{alt}]({target})"));
            lines.push(format!(
                "*Visual ({}): {}*",
                vis.id,
                single_line(&vis.caption)
            ));
            lines.push(String::new());
        }

        for ch in &step.choices {
            let line_no = i64::try_from(lines.len() + 1).unwrap_or(1);
            choice_count += 1;
            let label = single_line(&ch.label);
            let summary = match &ch.target {
                Some(t) => format!("{label} -> {t}"),
                None => label,
            };
            if first_choice.is_none() {
                first_choice = Some((line_no, summary.clone()));
            }
            let cond = ch
                .condition
                .as_deref()
                .map(|c| format!(" (when: {})", single_line(c)))
                .unwrap_or_default();
            lines.push(format!("- Choice [{}]: {}{cond}", ch.id, summary));
            marks.push(Mark {
                id: format!("choice:{}", ch.id),
                kind: MarkKind::Place,
                position: MarkPosition::Number(line_no),
                length: Some(1),
                words: Some(summary),
            });
        }
        if !step.choices.is_empty() {
            lines.push(String::new());
        }

        for ex in &step.exits {
            let line_no = i64::try_from(lines.len() + 1).unwrap_or(1);
            exit_count += 1;
            let label = single_line(&ex.label);
            if first_exit.is_none() {
                first_exit = Some((line_no, label.clone()));
            }
            let detail = match (&ex.kind, &ex.action) {
                (Some(k), Some(a)) => format!(" ({}: {})", single_line(k), single_line(a)),
                (Some(k), None) => format!(" ({})", single_line(k)),
                (None, Some(a)) => format!(" ({})", single_line(a)),
                (None, None) => String::new(),
            };
            lines.push(format!("- Exit [{}]: {}{detail}", ex.id, label));
            marks.push(Mark {
                id: format!("exit:{}", ex.id),
                kind: MarkKind::Place,
                position: MarkPosition::Number(line_no),
                length: Some(1),
                words: Some(label),
            });
        }
        if !step.exits.is_empty() {
            lines.push(String::new());
        }

        let step_words = step_word_count(step);
        marks.push(Mark {
            id: format!("step:{}", step.id),
            kind: MarkKind::Place,
            position: MarkPosition::Number(heading_line),
            length: Some(u64::from(step_words)),
            words: Some(step_title),
        });
    }

    if let Some(footer) = &plan.brand_footer {
        lines.push("---".to_owned());
        lines.push(String::new());
        lines.push(format!("*{}*", single_line(footer)));
        lines.push(String::new());
    }

    let mut ordered_marks = Vec::new();
    ordered_marks.push(Mark {
        id: "step".to_owned(),
        kind: MarkKind::Place,
        position: MarkPosition::Number(first_step_line.unwrap_or(1)),
        length: Some(u64::try_from(plan.steps.len()).unwrap_or(0)),
        words: Some(single_line(&plan.title)),
    });
    let (ch_pos, ch_words) = match first_choice {
        Some((ln, w)) => (MarkPosition::Number(ln), Some(w)),
        None => (
            MarkPosition::Text("none".to_owned()),
            Some("no choices in journey".to_owned()),
        ),
    };
    ordered_marks.push(Mark {
        id: "choice".to_owned(),
        kind: MarkKind::Place,
        position: ch_pos,
        length: Some(choice_count),
        words: ch_words,
    });
    let (ex_pos, ex_words) = match first_exit {
        Some((ln, w)) => (MarkPosition::Number(ln), Some(w)),
        None => (
            MarkPosition::Text("none".to_owned()),
            Some("no exits in journey".to_owned()),
        ),
    };
    ordered_marks.push(Mark {
        id: "exit".to_owned(),
        kind: MarkKind::Place,
        position: ex_pos,
        length: Some(exit_count),
        words: ex_words,
    });
    ordered_marks.extend(marks);

    let mut out = lines.join("\n");
    while out.ends_with("\n\n") {
        out.pop();
    }
    if !out.ends_with('\n') {
        out.push('\n');
    }
    (out, ordered_marks)
}

pub fn format_progress_cue(plan: &JourneyPlan, idx: usize, step: &PlannedStep) -> String {
    let total = plan.steps.len().max(1);
    let current = idx + 1;
    match plan.progress_cue.as_str() {
        "count" => format!(" [Step {current}/{total}]"),
        "steps" => format!(" [Stage: {}]", single_line(&step.stage)),
        "bar" => {
            let filled = "#".repeat(current);
            let rest = "-".repeat(total.saturating_sub(current));
            format!(" [{filled}{rest}]")
        }
        _ => String::new(),
    }
}

fn step_word_count(step: &PlannedStep) -> u32 {
    let mut count = step.title.split_whitespace().count();
    for p in &step.copy {
        count += p.split_whitespace().count();
    }
    if let Some(a) = &step.user_action {
        count += a.split_whitespace().count();
    }
    if let Some(r) = &step.system_response {
        count += r.split_whitespace().count();
    }
    u32::try_from(count).unwrap_or(u32::MAX)
}

fn github_heading_slug(title: &str) -> String {
    let slug: String = title
        .to_ascii_lowercase()
        .chars()
        .filter_map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                Some(c)
            } else if c.is_ascii_whitespace() {
                Some('-')
            } else {
                None
            }
        })
        .collect();
    if slug.is_empty() {
        "step".to_owned()
    } else {
        slug
    }
}

fn single_line(s: &str) -> String {
    s.replace("\r\n", " ")
        .replace(['\r', '\n'], " ")
        .trim()
        .to_owned()
}

fn escape_md_alt(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('[', "\\[")
        .replace(']', "\\]")
        .replace(['\r', '\n'], " ")
}

fn escape_md_target(s: &str) -> String {
    s.replace(' ', "%20")
        .replace('(', "%28")
        .replace(')', "%29")
}

fn yaml_quote(s: &str) -> String {
    let escaped = s
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\r', "\\r")
        .replace('\n', "\\n")
        .replace('\t', "\\t");
    format!("\"{escaped}\"")
}
