---
name: cgsj
description: Make primitive funnels (`journey.funnel`) as structured JSON (`journey.json`) and readable Markdown (`journey.md`) with `cds` design rules, contracted parts (`text.short`, `text.passage`, `web.page`, `image.picture`), and `step`/`choice`/`exit` marks.
---

# cgsj: primitive funnels

1. **Look at `works/` first.** Run `cgsj list --store .` and `cgsj find --store . <words>` to inspect earlier funnels and `works/<name>/notes.md`. Where derived `cds` entry fields disagree with the person's verbatim `words`, the person's words win.
2. **Code joins.** `cgsj` compiles and verifies the funnel deterministically in code (`Determinism::Repeatable`). It never calls a model itself. Use `cgst`, `cgsw`, or `cgsi` via `make.parts` when copy, short labels, web pages, or pictures need to be created.

## Kind & borders

| Use `cgsj` (`journey.funnel`) when | Does not belong here |
|---|---|
| Output is a primitive funnel (`journey`, JSON + Markdown) with actor, trigger, goal, ordering, movement rules, steps, `choices`, `exits`, and `step`/`choice`/`exit` marks | Live HTML/CSS/JS pages or sites (`cgsw`), screen UI chrome (`cdsu` / `cgsu`), editorial blog posts (`cgsb`), analytical reports (`cgsr`), work-internal outlines (`cgso`), narrative plots (`cgss`), standalone copy (`cgst`), illustrations (`cgsi`), analytics or email delivery (`cgse`) |

## Brief, `cds`, parts, and `rough`

- **Schema**: `schema/journey.funnel.brief.json` (`cgsj schema journey.funnel`).
- **Required fields**: `title`, `summary`, `rights` (`holder`, SPDX `license`, `territories`, `audience`), plus `actor`, `goal`, and at least one step in `steps` (unless `cdsj` entry provides them or `"rough": true` on the order).
- **Rules**: Every `choice.target` must name a real step `id`. Under `ordering: "strict"`, every step must be `required`. Pair `never` rules with positive alternatives (`proof-first`), declare `prerequisites` before step 1, and keep `abandonRule: ["quiet"]` alone when used.
- **`cds` categories (`uses.toml`)**: Follows all `journey` (`cdsj`) whole-journey and part fields plus applicable `brand`, `look`, `ui`, `motion`, `page`, `image`, and `tone` fields (`cgsj-neutral-flow` fallback). Visual, typography, camera, and print-sheet fields stay in `notFollowed`, while entry names are forwarded to contracted parts.
- **Contracted parts (`make.parts`)**: Attach `headlinePart` (`text.short`), `copyPart` (`text.passage`), `pagePart` (`web.page`), `visuals[].imagePart` (`image.picture`), or `choices[].shortPart` (`text.short`). Hand down `entries` names and `words`, never retellings. Single-part revisions (`order.part`) replace only that part.
- **Rough wholes**: Set `"rough": true` on the order for a complete funnel skeleton (`journey.json`, `journey.md`) and `step`/`choice`/`exit` marks without spending. Rough versions never enter `latest`.

## Examples (`brief` payloads)

### Direct trial onboarding funnel

```json
{
  "title": "Self-hosted trial onboarding",
  "summary": "Developer runs a working trial before choosing whether to keep a workspace.",
  "actor": "Developer arriving from a docs link, cautious of sign-up walls.",
  "trigger": "Follows Try Now link.",
  "goal": "Runs a working trial and keeps or exports the result.",
  "scope": "flow",
  "ordering": "sequential",
  "progressCue": "count",
  "backtracking": "free",
  "persistence": "session",
  "timeBudgetMinutes": 5,
  "abandonRule": ["quiet"],
  "steps": [
    {
      "id": "land",
      "title": "Open live sandbox",
      "stage": "discover",
      "channel": "web",
      "userAction": "Pick a prefilled sample input.",
      "systemResponse": "Live workspace opens without registration.",
      "required": "required",
      "mindset": "Do I need an account before seeing it work?",
      "feeling": "reassured",
      "choices": [{ "id": "run-sample", "label": "Run sample", "target": "arrive" }],
      "exits": [{ "id": "read-docs", "label": "Read docs", "kind": "detour" }]
    },
    {
      "id": "arrive",
      "title": "Export or keep workspace",
      "stage": "arrive",
      "channel": "web",
      "userAction": "Export archive or save workspace link.",
      "systemResponse": "Downloadable archive and workspace URL.",
      "required": "required",
      "feeling": "delighted"
    }
  ],
  "rights": { "holder": "House", "license": "CC-BY-4.0", "territories": ["001"], "audience": "general" }
}
```

### Contracting copy, web page, and picture parts

```json
{
  "title": "Guided workspace setup",
  "summary": "Contract short CTA copy, step prose, web page, and preview visual.",
  "actor": "New team lead",
  "goal": "Workspace ready with first member invited",
  "steps": [
    {
      "id": "welcome",
      "title": "Name your workspace",
      "stage": "enter",
      "channel": "web",
      "headlinePart": { "role": "welcome-head", "brief": { "shortKind": "title", "topic": "Workspace name" } },
      "copyPart": { "role": "welcome-copy", "brief": { "topic": "Explain single-field workspace setup" } },
      "pagePart": { "role": "welcome-page", "brief": { "title": "Welcome setup" } },
      "visuals": [
        {
          "id": "setup-preview",
          "caption": "Workspace setup screen preview.",
          "imagePart": { "role": "setup-img", "brief": { "picture": "Minimal workspace name form", "minWidth": 640, "aspect": "16:9" } }
        }
      ],
      "choices": [
        {
          "id": "next-done",
          "label": "Create workspace",
          "target": "done",
          "shortPart": { "role": "next-cta", "brief": { "shortKind": "label", "topic": "Create workspace" } }
        }
      ]
    },
    {
      "id": "done",
      "title": "Workspace ready",
      "stage": "arrive",
      "channel": "web",
      "userAction": "Open workspace",
      "systemResponse": "Shows live dashboard link",
      "feeling": "confident"
    }
  ],
  "rights": { "holder": "House", "license": "CC-BY-4.0", "territories": ["001"], "audience": "general" }
}
```
