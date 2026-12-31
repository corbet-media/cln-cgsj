# Typical mistakes with journeys

Handed to a fresh blind critic only (`cgs` `docs/LAYOUT.md`). Every entry reports what goes wrong, how to spot it, and what to do.

## 1. Gating before proof or hiding prerequisites mid-way
- **what goes wrong**: Funnel demands sign-up, payment, or unstated prerequisites before showing what the product does, or springs surprise requirements after step 1 (`cdsj/guide.md`, `cdsq/checks/journey.toml`).
- **how to spot it**: Trace from `trigger` through the first `discover`/`evaluate` steps: check whether commitment (`enter`/`confirm`) precedes proof, and compare `prerequisites` against what later steps ask for.
- **what to do**: Declare all prerequisites before step 1, let the actor inspect or try value before gating (`proof-first`), and keep `never` vetoes paired with positive alternatives.

## 2. Broken branch targets, dead-end steps, or strict-ordering violations
- **what goes wrong**: A `choice` points to a non-existent step `target`, a required step has no outgoing path to an `arrive` goal, or `ordering = "strict"` includes optional/skippable detours (`cdsj/guide.md`, `cdsj/form.toml`).
- **how to spot it**: Follow every `choice.target` in `journey.json`, trace reachability from step 1 to an `arrive` step, and check `ordering` against `required = "optional"` steps.
- **what to do**: Target only real step IDs in `choices`, ensure every branch either converges downstream or exits cleanly, and keep `strict` journeys strictly required and linear.

## 3. Unsafe backtracking or silent progress loss
- **what goes wrong**: A journey promises `backtracking = "free"` or `persistence = "saved"`, yet drops entered data on back or fails to document confirm warnings and `abandon-rule` recovery (`cdsj/form.toml`, `cdsj/guide.md`).
- **how to spot it**: Compare `backtracking`, `persistence`, `abandon-rule`, and `ui.destructive-guard` in `journey.json` against the step guidance and exits in `journey.md`.
- **what to do**: Match step controls, confirmation guards, and exit/resume affordances to `backtracking`, `persistence`, and `abandon-rule` without silent data loss.

## 4. Onboarding clutter and premature cross-sell CTAs
- **what goes wrong**: Early steps crowd the actor with secondary "Add next" cross-sell links or unrelated detours before the primary step 1 action completes (after `lexicommons` by Imaginative Prompting, AGPL-3.0, https://github.com/Imaginative-Prompting/lexicommons).
- **how to spot it**: Inspect `choices` and `exits` on step 1 (`discover`/`enter`) for secondary upsell or unrelated navigation branches competing with the primary `user-action`.
- **what to do**: Defer secondary suggestions until after the core step succeeds, keeping entry steps focused on one clear `user-action` and `system-response`.

## 5. Missing progress orientation, Peak-End dropoff, or unanswered mindset
- **what goes wrong**: Multi-step flows omit `progress-cue` indicators (`count`, `steps`, `bar`), leave a step's `mindset` doubt unanswered by its `system-response`/`copy`, or end abruptly without confirmation/relief (`cdsj/guide.md`, `cdsq/checks/journey.toml`).
- **how to spot it**: Read each step's `mindset` beside its `system-response` and `copy`, check step headers against `progress-cue`, and inspect the final `arrive` step's `feeling` and deliverables.
- **what to do**: Pair each step's `mindset` with concrete reassuring `system-response` evidence, render `progress-cue` consistently, and give the final `arrive` step a clear Peak-End outcome.

## 6. Rough parts in finished journeys, missing marks, or unfollowed fields
- **what goes wrong**: A finished (`rough: false`) journey embeds a `rough: true` part or `rough://` URI, omits `step`/`choice`/`exit` marks, leaves image `alt` blank, or drops requested brand/header/footer text (`KINDS.md`, `CONCEPT.md`).
- **how to spot it**: Inspect `parts`, `marks`, `notFollowed`, and `used_fields` in `chain.toml`, and check `journey.md` for header/footer brand strips, alt attributes, and `rough://` links.
- **what to do**: Re-order finished parts before finishing, emit exact `step`/`choice`/`exit` marks, keep descriptive `alt` text on every visual, and preserve `notFollowed` reasons explicitly.
