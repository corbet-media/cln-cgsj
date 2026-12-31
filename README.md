# cgsj: media, journeys

Primitive funnels (`journey.funnel`) planned from `cds` descriptions, optional contracted parts (`text.short`, `text.passage`, `web.page`, `image.picture`), and joined in code to structured JSON (`journey.json`) and a readable walkthrough (`journey.md`) under `role: "journey"` on [cgs](https://git.corbet.ch/corbet-media/cln-cgs).

## What `cgsj` makes — and where the border is

- **Makes**: `journey.funnel` (`Determinism::Repeatable`, `rough: true`) — two outputs under `role: "journey"` (`application/json` as `journey.json` and `text/markdown` as `journey.md`), plus `step`, `choice`, and `exit` (`MarkKind::Place`) marks. Plans and verifies actor, trigger, goal, scope, ordering, progress cues, backtracking, persistence, prerequisites, time budget, abandonment rules, per-step channels/actions/responses/conditions/branches/exits/mindset/feeling, and contracted copy, web page, and picture parts.
- **Does NOT make**:
  - Live HTML/CSS/JS pages or full sites (`cgsw`), or interactive screen/app UI chrome (`cdsu` / `cgsu`).
  - Editorial blog posts (`cgsb`) or analytical reports (`cgsr`).
  - Work-internal content divisions (`cgso` outlines) or narrative plots (`cgss` stories).
  - Standalone short labels/copy (`cgst`), illustrations (`cgsi`), or charts/diagrams (`cgsg`), which `cgsj` contracts out via `make.parts` when needed.
  - Analytics pipelines, runtime statechart execution, or CRM/email dispatch (`cgse`).

## Commands

| Command | What it does |
|---|---|
| `cgsj declaration` | Print the `cgs` declaration JSON (kind, brief schema, marks, `needs`, `cdsq` check answers) |
| `cgsj schema [--write \| --check \| <kind>]` | Print, write, or verify `schema/journey.funnel.brief.json` |
| `cgsj run --order <file> --store <dir> --door <cds or bundle.json>` | Plan, contract parts, assemble `journey.json` + `journey.md`, emit marks, and run code checks |
| `cgsj info \| read \| list \| find \| parts \| note \| offer \| pick \| plan \| send \| approve \| manifest \| reasons \| propose \| conform` | Root `cgs` store and workflow commands |

Exit codes: `0` done, `1` refused, `2` usage, `3` abandoned or stale schema.

## `cds` categories, parts, `words`, and `rough`

| Item | Behaviour |
|---|---|
| `cds` categories (`uses.toml`) | Follows all `journey` (`cdsj`) whole-journey and part fields plus applicable `brand`, `look`, `ui`, `motion`, `page`, `image`, and `tone` fields (`cgsj-neutral-flow` fallback). Person verbatim `words` win over derived entry fields; unfollowed visual, typography, camera, and print-sheet fields are reported in `notFollowed` |
| Parts (`make.parts`) | Contracts `text.short`, `text.passage`, `web.page`, and `image.picture` with `entries`, `words`, required marks (`line`, `paragraph`, `section`, `frame`), and optional `share` / `omittedParts`; single-part revisions (`order.part`) and gradual rough-part promotion keep unchanged parts byte for byte |
| `rough: true` | Builds complete `journey.json`, `journey.md`, and `step`/`choice`/`exit` marks (and rough contracted parts) without spending; `current` points to rough versions, never `latest` |
| `tone` (`cdst`) | Resolves followed `cdst` fields (`language-tag`, `prefer-words`, `heading-case`), `words.md`, and example overrides via shared `cgs-tone`, runs `cgs_tone::check` (`language-tag`, `prefer-words`, `heading-case`), and applies code-level `prefer-words` replacement and `heading-case` formatting in `src/tone.rs` |
