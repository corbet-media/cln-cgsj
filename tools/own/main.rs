//! `cgsj-own`: built-in journey.funnel renderer answering `facts` and
//! `build --plan <file> --out <dir>` over the shared `cgsj` library.

#![forbid(unsafe_code)]

use cgs::tools::program::Out;
use cgs::{Refusal, Result};
use cgsj::render::{JourneyToolPlan, ToolOutput, render_tool_plan};
use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    cgs::tools::program::main("cgsj-own", include_str!("tool.toml"), build)
}

fn build(plan: &[u8], _: &Path, out: &mut Out<'_>) -> Result<()> {
    let tool_plan: JourneyToolPlan = serde_json::from_slice(plan)
        .map_err(|e| Refusal::invalid(format!("invalid journey tool plan JSON: {e}")))?;
    let (json_bytes, markdown, marks) = render_tool_plan(&tool_plan)?;

    out.write("journey.json", &json_bytes)?;
    out.write("journey.md", markdown.as_bytes())?;

    let result = ToolOutput {
        json_path: "journey.json".to_owned(),
        markdown_path: "journey.md".to_owned(),
        marks,
    };
    out.result(&result)
}
