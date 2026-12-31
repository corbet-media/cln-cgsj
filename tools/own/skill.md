# `own` tool (`cgsj-own`)

Built-in deterministic Rust compiler/renderer for `journey.funnel`. Emits structured `journey.json`, human-readable `journey.md`, and 1-based line `marks` (`step`, `choice`, `exit`) in `result.json` with no external programs on `PATH`.

## Strengths

- Exact line-mark synchronization: `step`, `choice`, and `exit` marks match rendered `journey.md` line numbers byte-for-byte, including wrapped lines under `ui.grouping = "cards"`.
- Full `cds` coverage declared in `uses.toml`: renders `brand` headers/footers, `ui` navigation/grouping/destructive-guard notes, `page` paragraph spacing, `motion` cues, `journey` metadata, and `cdst` heading casing.

## Traps and rules

- **Symlink safety**: `cgsj-own` refuses symbolic links at `--plan` or `--out` (and existing target files) using `O_NOFOLLOW`.
- **Single-line metadata**: step `title`, `stage`, `channel`, choice/exit labels, and brand headers/footers are collapsed to single lines so mark arithmetic stays exact.
- **Line gap**: Markdown represents `paragraph-gap` of `1.0` or `2.0` lines cleanly; unsupported gaps report in `not_followed` before reaching the tool.
