//! Output-measured quality checks for `cgsj`, measuring directly from `journey.json` and
//! `journey.md` bytes.
//!
//! `who = "code"` `cdsq` checks (`brand`, `page`, `tone`) are declared in [`cdsq_answers`];
//! `journey` checks in `cdsq/checks/journey.toml` (`who = "model"` / `"person"`) remain
//! unproven.

use std::collections::{BTreeSet, VecDeque};

use cgs::kit::{Check, Fault, Finding, Made, MadeOutput, Make};
use cgs::noun::{CdsqAnswer, CheckDecl, MarkKind, MarkPosition};
use cgs::reason::ReasonCode;
use cgs_tone::{CheckOptions, CheckOutcome};

use crate::plan::JourneyPlan;
use crate::render::format_progress_cue;
use crate::style::ResolvedJourneyStyle;

pub const CHECKS: [(&str, ReasonCode); 16] = [
    ("j.format", ReasonCode::Format),
    ("j.marks", ReasonCode::Mark),
    ("j.figures_alt", ReasonCode::AltText),
    ("j.brand_header_text", ReasonCode::TextWrong),
    ("j.brand_footer_text", ReasonCode::TextWrong),
    ("j.header_place", ReasonCode::OffStyle),
    ("j.footer_place", ReasonCode::OffStyle),
    ("j.paragraph_gap", ReasonCode::OffStyle),
    ("j.tone_language_tag", ReasonCode::Language),
    ("j.tone_prefer_words", ReasonCode::OffStyle),
    ("j.tone_heading_case", ReasonCode::Type),
    ("j.layout", ReasonCode::OffStyle),
    ("j.journey_structure", ReasonCode::OffStyle),
    ("j.progress_cue", ReasonCode::OffStyle),
    ("j.movement", ReasonCode::OffStyle),
    ("j.journey_rules", ReasonCode::OffBrief),
];

fn ans(category: &str, field: &str, measure: &str) -> CdsqAnswer {
    CdsqAnswer {
        category: category.to_owned(),
        field: field.to_owned(),
        measure: Some(measure.to_owned()),
    }
}

fn tone_cdsq_id(id: &str) -> Option<&'static str> {
    match id {
        "j.tone_language_tag" => Some("cdsq.tone.language-tag"),
        "j.tone_prefer_words" => Some("cdsq.tone.prefer-words"),
        "j.tone_heading_case" => Some("cdsq.tone.heading-case"),
        _ => None,
    }
}

/// Only declares `cdsq` answers whose `who` is `"code"` in `cdsq/checks/*.toml` and that
/// `journey.md` / `journey.json` bytes genuinely measure.
pub fn cdsq_answers(id: &str) -> Vec<CdsqAnswer> {
    if let Some(cdsq_id) = tone_cdsq_id(id)
        && let Some(info) = cgs_tone::CODE_CHECKS.iter().find(|c| c.id == cdsq_id)
    {
        return vec![ans("tone", info.field, info.measure)];
    }
    match id {
        "j.brand_header_text" => vec![
            ans("brand", "display-name", "text.exact_match"),
            ans("brand", "slogan", "text.exact_match"),
        ],
        "j.brand_footer_text" => vec![ans("brand", "short-name", "text.exact_match")],
        "j.header_place" => vec![ans("page", "header-place", "page.margin_place")],
        "j.footer_place" => vec![ans("page", "footer-place", "page.margin_place")],
        "j.paragraph_gap" => vec![ans("page", "paragraph-gap", "text.paragraph_gap")],
        _ => Vec::new(),
    }
}

pub fn declared() -> Vec<CheckDecl> {
    CHECKS
        .iter()
        .map(|&(id, code)| CheckDecl {
            id: id.to_owned(),
            code,
            answers: cdsq_answers(id),
        })
        .collect()
}

struct JCheck(&'static str, ReasonCode);

impl Check for JCheck {
    fn id(&self) -> &str {
        self.0
    }

    fn code(&self) -> ReasonCode {
        self.1
    }

    fn commit(&self) -> Option<String> {
        option_env!("CGS_BUILD_COMMIT").map(str::to_owned)
    }

    fn run(&self, made: &Made, make: &Make<'_>) -> Finding {
        run_check(self.0, made, make)
    }
}

pub fn all() -> Vec<Box<dyn Check>> {
    CHECKS
        .iter()
        .map(|&(id, code)| Box::new(JCheck(id, code)) as Box<dyn Check>)
        .collect()
}

fn find_output<'a>(made: &'a Made, media_type: &str) -> Option<&'a MadeOutput> {
    made.outputs
        .iter()
        .find(|o| o.role == "journey" && o.media_type == media_type)
}

fn extract_json(made: &Made) -> Result<JourneyPlan, Finding> {
    let Some(out) = find_output(made, "application/json") else {
        return Err(Finding::Faults(vec![Fault::new(
            "missing JSON output with role \"journey\"",
            "emit an application/json output under role \"journey\"",
        )]));
    };
    serde_json::from_slice::<JourneyPlan>(&out.bytes).map_err(|e| {
        Finding::Faults(vec![Fault::new(
            format!("journey JSON output is invalid: {e}"),
            "emit valid JourneyPlan JSON bytes",
        )])
    })
}

fn extract_markdown(made: &Made) -> Result<&str, Finding> {
    let Some(out) = find_output(made, "text/markdown") else {
        return Err(Finding::Faults(vec![Fault::new(
            "missing Markdown output with role \"journey\"",
            "emit a text/markdown output under role \"journey\"",
        )]));
    };
    let text = std::str::from_utf8(&out.bytes).map_err(|e| {
        Finding::Faults(vec![Fault::new(
            format!("journey Markdown output is not valid UTF-8: {e}"),
            "emit valid UTF-8 Markdown bytes",
        )])
    })?;
    if text.trim().is_empty() {
        return Err(Finding::Faults(vec![Fault::new(
            "journey Markdown output is empty",
            "render title, overview, and steps into journey.md",
        )]));
    }
    Ok(text)
}

fn tool_less_far(make: &Make<'_>, key: &str) -> bool {
    make.tool
        .is_some_and(|t| t.spec().uses.less_far.contains_key(key))
}

fn run_check(id: &str, made: &Made, make: &Make<'_>) -> Finding {
    let style = ResolvedJourneyStyle::resolve_for_order(
        make.entries,
        make.person_words,
        make.order.language.as_deref(),
        make.design.usual(),
    );
    if let Some(cdsq_id) = tone_cdsq_id(id) {
        return eval_tone_check(cdsq_id, made, make, &style);
    }
    match id {
        "j.format" => check_format(made, make),
        "j.marks" => check_marks(made, make),
        "j.figures_alt" => check_figures_alt(made),
        "j.brand_header_text" => check_brand_header_text(made, make, &style),
        "j.brand_footer_text" => check_brand_footer_text(made, make, &style),
        "j.header_place" => check_header_place(made, make, &style),
        "j.footer_place" => check_footer_place(made, make, &style),
        "j.paragraph_gap" => check_paragraph_gap(made, make, &style),
        "j.layout" => check_layout(made, make, &style),
        "j.journey_structure" => check_journey_structure(made, make, &style),
        "j.progress_cue" => check_progress_cue(made, make),
        "j.movement" => check_movement(made, make, &style),
        "j.journey_rules" => check_journey_rules(made, make, &style),
        other => Finding::fail(format!("unknown check {other}")),
    }
}

fn eval_tone_check(
    cdsq_id: &str,
    made: &Made,
    make: &Make<'_>,
    style: &ResolvedJourneyStyle,
) -> Finding {
    if let Some(field) = cdsq_id.strip_prefix("cdsq.tone.")
        && (tool_less_far(make, &format!("tone.{field}"))
            || (made
                .not_followed
                .iter()
                .any(|nf| nf.category == "tone" && nf.field == field)
                && !(field == "language-tag" && make.order.language.is_some())))
    {
        return Finding::Unproven {
            note: format!("tone.{field} was not followed"),
        };
    }
    let md = match extract_markdown(made) {
        Ok(s) => s,
        Err(f) => return f,
    };
    let (body, _, _) = split_frontmatter(md);
    let body_text = if cdsq_id == "cdsq.tone.heading-case" {
        body.iter()
            .map(|line| strip_progress_cue_suffix(line))
            .collect::<Vec<_>>()
            .join("\n")
    } else {
        body.join("\n")
    };
    let known_proper: Vec<&str> = [
        style.brand.display_name.as_deref(),
        style.brand.short_name.as_deref(),
    ]
    .into_iter()
    .flatten()
    .collect();
    let opts = CheckOptions {
        language_override: make.order.language.as_deref(),
        bare_title: false,
        is_sung: false,
        known_proper_nouns: &known_proper,
    };
    match cgs_tone::check(cdsq_id, &style.tone, &body_text, &opts) {
        CheckOutcome::Pass => Finding::Pass,
        CheckOutcome::Fail(faults) => Finding::Faults(
            faults
                .into_iter()
                .map(|f| Fault::new(f.note, f.fix).with_place(f.place))
                .collect(),
        ),
        CheckOutcome::Unproven { reason } => Finding::Unproven { note: reason },
    }
}

fn strip_progress_cue_suffix(line: &str) -> String {
    let trimmed = line.trim_start();
    if trimmed.starts_with("## ")
        && let Some((head, tail)) = line.rsplit_once(" [")
        && tail.ends_with(']')
    {
        return head.to_owned();
    }
    line.to_owned()
}

fn faults_or_pass(faults: Vec<Fault>) -> Finding {
    if faults.is_empty() {
        Finding::Pass
    } else {
        Finding::Faults(faults)
    }
}

fn split_frontmatter(md: &str) -> (Vec<&str>, usize, bool) {
    let lines: Vec<&str> = md.lines().collect();
    if lines.first().is_some_and(|l| l.trim() == "---") {
        for (idx, &line) in lines.iter().enumerate().skip(1) {
            let trimmed = line.trim();
            if trimmed == "---" {
                return (lines[idx + 1..].to_vec(), idx + 2, false);
            }
            if trimmed.starts_with('#') || trimmed.starts_with("![") {
                return (lines, 1, true);
            }
        }
        return (lines, 1, true);
    }
    (lines, 1, false)
}

fn check_format(made: &Made, make: &Make<'_>) -> Finding {
    let plan = match extract_json(made) {
        Ok(p) => p,
        Err(f) => return f,
    };
    let md = match extract_markdown(made) {
        Ok(s) => s,
        Err(f) => return f,
    };
    let mut faults = Vec::new();
    if !make.order.rough && plan.steps.is_empty() {
        faults.push(Fault::new(
            "finished journey.funnel has zero steps",
            "supply at least one step in journey.json",
        ));
    }
    let (body, start_line, unclosed_fm) = split_frontmatter(md);
    if unclosed_fm {
        faults.push(
            Fault::new(
                "unclosed YAML frontmatter delimiter '---'",
                "close frontmatter with a matching '---' line",
            )
            .with_place("frontmatter"),
        );
    }
    if !body.iter().any(|l| l.starts_with("# ")) {
        faults.push(
            Fault::new(
                "missing top-level '# Title' Markdown heading",
                "render the journey title as '# <title>'",
            )
            .with_place("heading"),
        );
    }
    for (idx, line) in body.iter().enumerate() {
        let line_no = start_line + idx;
        if line.contains("![](") {
            faults.push(
                Fault::new(
                    format!("line {line_no} has image syntax with empty alt text"),
                    "provide descriptive alt text inside ![alt](path)",
                )
                .with_place(format!("line-{line_no}")),
            );
        }
        if !make.order.rough && line.contains("rough://") {
            faults.push(
                Fault::new(
                    format!("line {line_no} contains rough placeholder URI in finished journey"),
                    "omit failed optional parts or supply finished parts before finishing",
                )
                .with_place(format!("line-{line_no}")),
            );
        }
    }
    faults_or_pass(faults)
}

fn check_marks(made: &Made, make: &Make<'_>) -> Finding {
    let plan = match extract_json(made) {
        Ok(p) => p,
        Err(f) => return f,
    };
    let md = match extract_markdown(made) {
        Ok(s) => s,
        Err(f) => return f,
    };
    let mut faults = Vec::new();
    for base in ["step", "choice", "exit"] {
        if !made
            .marks
            .iter()
            .any(|m| m.id == base && m.kind == MarkKind::Place)
        {
            faults.push(Fault::new(
                format!("missing base {base:?} mark"),
                format!("emit a Place mark with id {base:?}"),
            ));
        }
    }

    let md_lines: Vec<&str> = md.lines().collect();
    for step in &plan.steps {
        let mid = format!("step:{}", step.id);
        match made
            .marks
            .iter()
            .find(|m| m.id == mid && m.kind == MarkKind::Place)
        {
            None => faults.push(
                Fault::new(
                    format!("missing step mark {mid:?}"),
                    "emit step:<id> mark for every planned step",
                )
                .with_place(step.id.clone()),
            ),
            Some(m) => {
                if let MarkPosition::Number(ln) = m.position {
                    let ok = usize::try_from(ln)
                        .ok()
                        .and_then(|n| md_lines.get(n.saturating_sub(1)))
                        .is_some_and(|line| line.trim_start().starts_with("## "));
                    if !ok {
                        faults.push(
                            Fault::new(
                                format!(
                                    "mark {mid:?} points to line {ln}, which is not a step heading"
                                ),
                                "record exact 1-based step heading line numbers in step marks",
                            )
                            .with_place(step.id.clone()),
                        );
                    }
                }
            }
        }
        for ch in &step.choices {
            let cid = format!("choice:{}", ch.id);
            match made
                .marks
                .iter()
                .find(|m| m.id == cid && m.kind == MarkKind::Place)
            {
                None => faults.push(
                    Fault::new(
                        format!("missing choice mark {cid:?}"),
                        "emit choice:<id> mark for every planned choice",
                    )
                    .with_place(ch.id.clone()),
                ),
                Some(m) => {
                    if let MarkPosition::Number(ln) = m.position {
                        let ok = usize::try_from(ln)
                            .ok()
                            .and_then(|n| md_lines.get(n.saturating_sub(1)))
                            .is_some_and(|line| line.contains(&format!("- Choice [{}]:", ch.id)));
                        if !ok {
                            faults.push(
                                Fault::new(
                                    format!("mark {cid:?} points to line {ln}, which does not match choice line"),
                                    "record exact 1-based choice line numbers in choice marks",
                                )
                                .with_place(ch.id.clone()),
                            );
                        }
                    }
                }
            }
        }
        for ex in &step.exits {
            let eid = format!("exit:{}", ex.id);
            match made
                .marks
                .iter()
                .find(|m| m.id == eid && m.kind == MarkKind::Place)
            {
                None => faults.push(
                    Fault::new(
                        format!("missing exit mark {eid:?}"),
                        "emit exit:<id> mark for every planned exit",
                    )
                    .with_place(ex.id.clone()),
                ),
                Some(m) => {
                    if let MarkPosition::Number(ln) = m.position {
                        let ok = usize::try_from(ln)
                            .ok()
                            .and_then(|n| md_lines.get(n.saturating_sub(1)))
                            .is_some_and(|line| line.contains(&format!("- Exit [{}]:", ex.id)));
                        if !ok {
                            faults.push(
                                Fault::new(
                                    format!("mark {eid:?} points to line {ln}, which does not match exit line"),
                                    "record exact 1-based exit line numbers in exit marks",
                                )
                                .with_place(ex.id.clone()),
                            );
                        }
                    }
                }
            }
        }
    }

    if !make.order.rough {
        for part in &plan.parts {
            if part.rough {
                faults.push(
                    Fault::new(
                        format!(
                            "finished journey.funnel embeds rough part {:?} ({} v{})",
                            part.role, part.work, part.version
                        ),
                        "re-order finished versions of rough contracted parts before finishing",
                    )
                    .with_place(part.role.clone()),
                );
            }
        }
    }
    faults_or_pass(faults)
}

fn check_figures_alt(made: &Made) -> Finding {
    let plan = match extract_json(made) {
        Ok(p) => p,
        Err(f) => return f,
    };
    let md = match extract_markdown(made) {
        Ok(s) => s,
        Err(f) => return f,
    };
    let mut faults = Vec::new();
    for (idx, line) in md.lines().enumerate() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("![") {
            let alt = rest.split_once("](").map(|(a, _)| a).unwrap_or("");
            if alt.trim().is_empty() {
                faults.push(
                    Fault::new(
                        format!("line {} visual has blank alt text", idx + 1),
                        "supply descriptive alt text inside ![alt](target)",
                    )
                    .with_place(format!("line-{}", idx + 1)),
                );
            }
        }
    }
    for step in &plan.steps {
        for vis in &step.visuals {
            if vis.alt.as_deref().is_none_or(|a| a.trim().is_empty()) {
                faults.push(
                    Fault::new(
                        format!("visual {:?} has blank or missing alt text", vis.id),
                        "supply descriptive alt text on every visual or image part",
                    )
                    .with_place(vis.id.clone()),
                );
            }
        }
    }
    faults_or_pass(faults)
}

fn extract_header_strip<'a>(body: &[&'a str]) -> Vec<&'a str> {
    let Some(h1_pos) = body.iter().position(|l| l.starts_with("# ")) else {
        return Vec::new();
    };
    body[..h1_pos]
        .iter()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .collect()
}

fn extract_footer_strip<'a>(body: &[&'a str]) -> Option<(usize, &'a str)> {
    let non_empty: Vec<(usize, &str)> = body
        .iter()
        .enumerate()
        .map(|(i, l)| (i, l.trim()))
        .filter(|(_, l)| !l.is_empty())
        .collect();
    let &(_, last_line) = non_empty.last()?;
    if non_empty.len() >= 2
        && non_empty[non_empty.len() - 2].1 == "---"
        && last_line.starts_with('*')
        && last_line.ends_with('*')
    {
        return Some((non_empty[non_empty.len() - 2].0, last_line));
    }
    None
}

fn check_brand_header_text(made: &Made, make: &Make<'_>, style: &ResolvedJourneyStyle) -> Finding {
    if tool_less_far(make, "page.header-place") {
        return Finding::Unproven {
            note: "page.header-place suppressed by tool uses.less_far".to_owned(),
        };
    }
    let md = match extract_markdown(made) {
        Ok(s) => s,
        Err(f) => return f,
    };
    if style.brand.display_name.is_none() && style.brand.slogan.is_none() {
        return Finding::Unproven {
            note: "no brand header text configured in entry".to_owned(),
        };
    }
    if style.page.header_place == "none" {
        return Finding::Unproven {
            note: "brand header text suppressed because page.header-place is \"none\"".to_owned(),
        };
    }
    let (body, _, _) = split_frontmatter(md);
    let header_joined = extract_header_strip(&body).join("\n");
    let mut faults = Vec::new();
    let suppressed_dn =
        style.brand.display_name.is_some() && tool_less_far(make, "brand.display-name");
    let suppressed_sl = style.brand.slogan.is_some() && tool_less_far(make, "brand.slogan");
    if !suppressed_dn
        && let Some(dn) = &style.brand.display_name
        && !header_joined.contains(dn)
    {
        faults.push(
            Fault::new(
                format!("brand display-name {dn:?} missing from journey.md header strip"),
                "include brand display-name in the header strip before '# Title'",
            )
            .with_place("header"),
        );
    }
    if !suppressed_sl
        && let Some(sl) = &style.brand.slogan
        && !header_joined.contains(sl)
    {
        faults.push(
            Fault::new(
                format!("brand slogan {sl:?} missing from journey.md header strip"),
                "include brand slogan in the header strip before '# Title'",
            )
            .with_place("header"),
        );
    }
    if !faults.is_empty() {
        return Finding::Faults(faults);
    }
    if suppressed_dn || suppressed_sl {
        return Finding::Unproven {
            note: "brand header text suppressed by tool uses.less_far".to_owned(),
        };
    }
    Finding::Pass
}

fn check_brand_footer_text(made: &Made, make: &Make<'_>, style: &ResolvedJourneyStyle) -> Finding {
    if tool_less_far(make, "page.footer-place") || tool_less_far(make, "brand.short-name") {
        return Finding::Unproven {
            note: "brand footer text suppressed by tool uses.less_far".to_owned(),
        };
    }
    let md = match extract_markdown(made) {
        Ok(s) => s,
        Err(f) => return f,
    };
    let Some(sn) = &style.brand.short_name else {
        return Finding::Unproven {
            note: "no brand short-name configured in entry".to_owned(),
        };
    };
    if style.page.footer_place == "none" {
        return Finding::Unproven {
            note: "brand footer text suppressed because page.footer-place is \"none\"".to_owned(),
        };
    }
    let (body, _, _) = split_frontmatter(md);
    let footer_line = extract_footer_strip(&body).map(|(_, l)| l).unwrap_or("");
    if !footer_line.contains(sn) {
        return Finding::Faults(vec![
            Fault::new(
                format!("brand short-name {sn:?} missing from journey.md footer strip"),
                "include brand short-name in the trailing footer strip",
            )
            .with_place("footer"),
        ]);
    }
    Finding::Pass
}

fn page_field_ignored(style: &ResolvedJourneyStyle, field: &str) -> bool {
    style
        .not_followed
        .iter()
        .any(|nf| nf.category == "page" && nf.field == field)
}

fn check_header_place(made: &Made, make: &Make<'_>, style: &ResolvedJourneyStyle) -> Finding {
    if page_field_ignored(style, "header-place") || tool_less_far(make, "page.header-place") {
        return Finding::Unproven {
            note: "page.header-place was not followed or was overridden".to_owned(),
        };
    }
    let plan = match extract_json(made) {
        Ok(p) => p,
        Err(f) => return f,
    };
    let md = match extract_markdown(made) {
        Ok(s) => s,
        Err(f) => return f,
    };
    let (body, _, _) = split_frontmatter(md);
    let before_h1 = extract_header_strip(&body);
    if style.page.header_place == "none" {
        if !before_h1.is_empty() {
            return Finding::Faults(vec![
                Fault::new(
                    "page.header-place is \"none\" but header lines appear before '# Title'",
                    "omit header strip when header-place is \"none\"",
                )
                .with_place("header"),
            ]);
        }
        return Finding::Pass;
    }
    let Some(expected_hdr) = &plan.brand_header else {
        return Finding::Unproven {
            note: "no header items or brand text configured to verify page.header-place".to_owned(),
        };
    };
    let clean_expected = expected_hdr.replace("\r\n", " ").replace(['\r', '\n'], " ");
    if !before_h1.iter().any(|l| l.contains(clean_expected.trim())) {
        return Finding::Faults(vec![
            Fault::new(
                "header strip missing before '# Title' in journey.md",
                "render header strip before '# Title' when header-place is active",
            )
            .with_place("header"),
        ]);
    }
    Finding::Pass
}

fn check_footer_place(made: &Made, make: &Make<'_>, style: &ResolvedJourneyStyle) -> Finding {
    if page_field_ignored(style, "footer-place") || tool_less_far(make, "page.footer-place") {
        return Finding::Unproven {
            note: "page.footer-place was not followed or was overridden".to_owned(),
        };
    }
    let plan = match extract_json(made) {
        Ok(p) => p,
        Err(f) => return f,
    };
    let md = match extract_markdown(made) {
        Ok(s) => s,
        Err(f) => return f,
    };
    let (body, _, _) = split_frontmatter(md);
    let footer_info = extract_footer_strip(&body);
    if style.page.footer_place == "none" {
        if footer_info.is_some() {
            return Finding::Faults(vec![
                Fault::new(
                    "page.footer-place is \"none\" but a trailing footer strip was rendered",
                    "omit footer strip when footer-place is \"none\"",
                )
                .with_place("footer"),
            ]);
        }
        return Finding::Pass;
    }
    let Some(expected_ftr) = &plan.brand_footer else {
        return Finding::Unproven {
            note: "no footer items or brand text configured to verify page.footer-place".to_owned(),
        };
    };
    let clean_expected = expected_ftr.replace("\r\n", " ").replace(['\r', '\n'], " ");
    let ok = footer_info.is_some_and(|(_, line)| line.contains(clean_expected.trim()));
    if !ok {
        return Finding::Faults(vec![
            Fault::new(
                "footer strip missing at end of journey.md",
                "render footer strip when footer-place is active",
            )
            .with_place("footer"),
        ]);
    }
    Finding::Pass
}

fn check_paragraph_gap(made: &Made, make: &Make<'_>, style: &ResolvedJourneyStyle) -> Finding {
    if page_field_ignored(style, "paragraph-gap") || tool_less_far(make, "page.paragraph-gap") {
        return Finding::Unproven {
            note: "page.paragraph-gap was not followed or was overridden".to_owned(),
        };
    }
    let plan = match extract_json(made) {
        Ok(p) => p,
        Err(f) => return f,
    };
    let md = match extract_markdown(made) {
        Ok(s) => s,
        Err(f) => return f,
    };
    let (body, _, _) = split_frontmatter(md);
    let want_two = (style.page.paragraph_gap_lines - 2.0).abs() < 1e-6;
    let mut measured = 0usize;
    let mut search_from = 0usize;
    let mut faults = Vec::new();

    for step in &plan.steps {
        if step.copy.len() < 2 {
            continue;
        }
        let first_norm = step.copy[0].replace("\r\n", "\n");
        let first_last = first_norm
            .split(['\r', '\n'])
            .next_back()
            .unwrap_or("")
            .trim();
        let second_norm = step.copy[1].replace("\r\n", "\n");
        let second_first = second_norm.split(['\r', '\n']).next().unwrap_or("").trim();
        if let Some(rel_p1) = body[search_from..]
            .iter()
            .position(|l| l.trim_start_matches("> ").trim() == first_last)
        {
            let p1 = search_from + rel_p1;
            if let Some(p2) = body[p1 + 1..]
                .iter()
                .position(|l| l.trim_start_matches("> ").trim() == second_first)
            {
                measured += 1;
                search_from = p1 + 1 + p2;
                let blanks = body[p1 + 1..p1 + 1 + p2]
                    .iter()
                    .filter(|l| l.trim().is_empty())
                    .count();
                if want_two && blanks != 2 {
                    faults.push(
                        Fault::new(
                            format!("expected 2 blank lines for paragraph-gap 2, found {blanks}"),
                            "separate step copy paragraphs by 2 blank lines",
                        )
                        .with_place("paragraph-gap"),
                    );
                    break;
                } else if !want_two && blanks != 1 {
                    faults.push(
                        Fault::new(
                            format!("expected 1 blank line between paragraphs, found {blanks}"),
                            "separate step copy paragraphs by 1 blank line",
                        )
                        .with_place("paragraph-gap"),
                    );
                    break;
                }
            }
        }
    }

    if !faults.is_empty() {
        return Finding::Faults(faults);
    }
    if measured == 0 {
        return Finding::Unproven {
            note: "no step has two or more copy paragraphs to measure paragraph-gap".to_owned(),
        };
    }
    Finding::Pass
}

fn check_layout(made: &Made, make: &Make<'_>, style: &ResolvedJourneyStyle) -> Finding {
    let plan = match extract_json(made) {
        Ok(p) => p,
        Err(f) => return f,
    };
    let md = match extract_markdown(made) {
        Ok(s) => s,
        Err(f) => return f,
    };
    let (body, _, _) = split_frontmatter(md);
    let mut faults = Vec::new();
    let footer_info = extract_footer_strip(&body);

    if !tool_less_far(make, "ui.navigation") {
        let has_nav = body
            .iter()
            .any(|l| l.trim().eq_ignore_ascii_case("## steps"));
        if style.ui.navigation != "none" && !plan.steps.is_empty() && !has_nav {
            faults.push(
                Fault::new(
                    "ui.navigation is enabled but '## Steps' index is absent",
                    "render '## Steps' index when ui.navigation != \"none\"",
                )
                .with_place("navigation"),
            );
        }
        if style.ui.navigation == "none" && has_nav {
            faults.push(
                Fault::new(
                    "ui.navigation is \"none\" but '## Steps' index was rendered",
                    "omit '## Steps' index when ui.navigation is \"none\"",
                )
                .with_place("navigation"),
            );
        }
    }

    if tool_less_far(make, "ui.grouping") {
        // Selected tool declared ui.grouping in uses.less_far; do not enforce grouping rules.
    } else if style.ui.grouping == "dividers" && plan.steps.len() > 1 {
        let footer_rule_idx = footer_info.map(|(idx, _)| idx);
        let divider_count = body
            .iter()
            .enumerate()
            .filter(|&(idx, l)| l.trim() == "---" && footer_rule_idx != Some(idx))
            .count();
        let expected_min = plan.steps.len() - 1;
        if divider_count < expected_min {
            faults.push(
                Fault::new(
                    format!(
                        "ui.grouping is \"dividers\" expecting >= {expected_min} step rules, found {divider_count}"
                    ),
                    "emit '---' between steps when ui.grouping is \"dividers\"",
                )
                .with_place("grouping"),
            );
        }
    } else if style.ui.grouping == "cards" && !plan.steps.is_empty() {
        let has_cards = body.iter().any(|l| l.starts_with("> Stage:"));
        if !has_cards {
            faults.push(
                Fault::new(
                    "ui.grouping is \"cards\" but quoted card step blocks are absent",
                    "prefix step blocks with '> ' when ui.grouping is \"cards\"",
                )
                .with_place("grouping"),
            );
        }
        for step in &plan.steps {
            for para in &step.copy {
                for line in para.replace("\r\n", "\n").split(['\r', '\n']) {
                    let expected_prefixed = format!("> {line}");
                    if !body.iter().any(|b| *b == expected_prefixed) {
                        faults.push(
                            Fault::new(
                                format!(
                                    "ui.grouping is \"cards\" but copy line {:?} in step {:?} lacks '> ' prefix",
                                    line, step.id
                                ),
                                "prefix every physical line of step copy with '> ' under card grouping",
                            )
                            .with_place("grouping"),
                        );
                        break;
                    }
                }
            }
        }
    }

    faults_or_pass(faults)
}

fn check_journey_structure(made: &Made, make: &Make<'_>, _style: &ResolvedJourneyStyle) -> Finding {
    let plan = match extract_json(made) {
        Ok(p) => p,
        Err(f) => return f,
    };
    let mut faults = Vec::new();
    if !matches!(plan.scope.as_str(), "flow" | "episode" | "lifecycle") {
        faults.push(Fault::new(
            format!("unsupported journey scope {:?}", plan.scope),
            "use flow, episode, or lifecycle for journey.scope",
        ));
    }
    if plan.ordering == "strict" {
        for step in &plan.steps {
            if step.required == "optional" {
                faults.push(
                    Fault::new(
                        format!(
                            "ordering is \"strict\" but step {:?} is marked optional",
                            step.id
                        ),
                        "make all steps required under strict ordering, or switch ordering to sequential/free",
                    )
                    .with_place(step.id.clone()),
                );
            }
        }
    }
    if !make.order.rough && !plan.steps.is_empty() {
        let step_ids: BTreeSet<&str> = plan.steps.iter().map(|s| s.id.as_str()).collect();
        let idx_by_id: std::collections::BTreeMap<&str, usize> = plan
            .steps
            .iter()
            .enumerate()
            .map(|(i, s)| (s.id.as_str(), i))
            .collect();
        for step in &plan.steps {
            for ch in &step.choices {
                if let Some(target) = &ch.target
                    && !step_ids.contains(target.as_str())
                {
                    faults.push(
                        Fault::new(
                            format!(
                                "step {:?} choice {:?} targets missing step {target:?}",
                                step.id, ch.id
                            ),
                            "point every choice target to an existing step id",
                        )
                        .with_place(ch.id.clone()),
                    );
                }
            }
        }
        if plan.ordering != "free" && plan.steps.len() > 1 {
            // BFS from step 0 through explicit choices or linear next step.
            let mut visited = BTreeSet::new();
            let mut queue = VecDeque::new();
            visited.insert(0usize);
            queue.push_back(0usize);
            while let Some(i) = queue.pop_front() {
                let s = &plan.steps[i];
                for ch in &s.choices {
                    if let Some(target) = &ch.target
                        && let Some(&target_idx) = idx_by_id.get(target.as_str())
                        && visited.insert(target_idx)
                    {
                        queue.push_back(target_idx);
                    }
                }
                if i + 1 < plan.steps.len() && s.stage != "arrive" && visited.insert(i + 1) {
                    queue.push_back(i + 1);
                }
            }
            for (i, step) in plan.steps.iter().enumerate() {
                if !visited.contains(&i) {
                    faults.push(
                        Fault::new(
                            format!("step {:?} is unreachable from step 1", step.id),
                            "connect step via sequential order or a choice branch",
                        )
                        .with_place(step.id.clone()),
                    );
                }
            }
        }
    }
    faults_or_pass(faults)
}

fn check_progress_cue(made: &Made, make: &Make<'_>) -> Finding {
    if tool_less_far(make, "journey.progress-cue") {
        return Finding::Unproven {
            note: "journey.progress-cue suppressed by tool uses.less_far".to_owned(),
        };
    }
    let plan = match extract_json(made) {
        Ok(p) => p,
        Err(f) => return f,
    };
    let md = match extract_markdown(made) {
        Ok(s) => s,
        Err(f) => return f,
    };
    let mut faults = Vec::new();
    for (idx, step) in plan.steps.iter().enumerate() {
        let step_title = step.title.replace("\r\n", " ").replace(['\r', '\n'], " ");
        let expected_cue = format_progress_cue(&plan, idx, step);
        let expected_heading = format!("## {}{expected_cue}", step_title.trim());
        if !md.lines().any(|l| l == expected_heading) {
            faults.push(
                Fault::new(
                    format!(
                        "step {:?} heading in journey.md does not match progress-cue {:?}",
                        step.id, plan.progress_cue
                    ),
                    format!("render step heading as {expected_heading:?}"),
                )
                .with_place(step.id.clone()),
            );
        }
    }
    faults_or_pass(faults)
}

fn check_movement(made: &Made, make: &Make<'_>, _style: &ResolvedJourneyStyle) -> Finding {
    let plan = match extract_json(made) {
        Ok(p) => p,
        Err(f) => return f,
    };
    let md = match extract_markdown(made) {
        Ok(s) => s,
        Err(f) => return f,
    };
    let mut faults = Vec::new();
    let skip_budget = tool_less_far(make, "journey.time-budget");
    let skip_bt = tool_less_far(make, "journey.backtracking");
    let skip_pers = tool_less_far(make, "journey.persistence");
    if !skip_budget && let Some(budget) = plan.time_budget_minutes {
        let total_est: u32 = plan.steps.iter().filter_map(|s| s.estimated_minutes).sum();
        if f64::from(total_est) > budget + f64::EPSILON {
            faults.push(
                Fault::new(
                    format!(
                        "sum of step estimatedMinutes ({total_est} min) exceeds time-budget ({budget} min)"
                    ),
                    "reduce step estimatedMinutes or raise time-budget",
                )
                .with_place("time-budget"),
            );
        }
    }
    let missing_bt = !skip_bt && !md.contains(&format!("backtracking `{}`", plan.backtracking));
    let missing_pers = !skip_pers && !md.contains(&format!("persistence `{}`", plan.persistence));
    if missing_bt || missing_pers {
        faults.push(
            Fault::new(
                "journey.md overview missing backtracking or persistence policy",
                "render active backtracking and persistence settings in Journey Overview",
            )
            .with_place("overview"),
        );
    }
    if !faults.is_empty() {
        return Finding::Faults(faults);
    }
    if (plan.time_budget_minutes.is_some() && skip_budget) || skip_bt || skip_pers {
        return Finding::Unproven {
            note: "journey movement field suppressed by tool uses.less_far".to_owned(),
        };
    }
    Finding::Pass
}

fn check_journey_rules(made: &Made, make: &Make<'_>, style: &ResolvedJourneyStyle) -> Finding {
    if tool_less_far(make, "journey.never") {
        return Finding::Unproven {
            note: "journey.never suppressed by tool uses.less_far".to_owned(),
        };
    }
    let plan = match extract_json(made) {
        Ok(p) => p,
        Err(f) => return f,
    };
    let md = match extract_markdown(made) {
        Ok(s) => s,
        Err(f) => return f,
    };
    let mut faults = Vec::new();
    for item in &style.journey.never {
        if !plan.never.contains(item) || !md.contains(item) {
            faults.push(
                Fault::new(
                    format!("journey safeguard {item:?} missing from journey.json or journey.md"),
                    "preserve every cdsj.never prohibition in journey.json and Safeguards list",
                )
                .with_place("safeguards"),
            );
        }
    }
    faults_or_pass(faults)
}
