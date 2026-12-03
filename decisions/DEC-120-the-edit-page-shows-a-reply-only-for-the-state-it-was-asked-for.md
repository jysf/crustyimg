---
# Maps to ContextCore insight.* semantic conventions.

insight:
  id: DEC-120
  type: decision
  confidence: 0.85
  audience:
    - developer
    - agent

agent:
  id: claude-sonnet-5-5
  session_id: null

project:
  id: PROJ-017
repo:
  id: crustyimg

created_at: 2026-11-28
# Stands beside DEC-119 (the blocked plan) and DEC-118 (the box bound); none is changed.
# Supersedes none.
supersedes: null
superseded_by: null

affected_scope:
  - integrations/ddphotos/edit/edit.js
  - integrations/ddphotos/edit/index.html
  - integrations/ddphotos/edit/recipe.js
  - tests/ddphotos_page.mjs
  - tests/ddphotos_parity.mjs

tags:
  - ddphotos
  - crop
  - make
---

# DEC-120: The edit page shows a reply only for the state it was asked for

## Decision

1. **A `make` reply is shown only while the form generation it was asked under is current.** The
   generation is bumped by every form `input`, by every crop change and by Done. `makeCopy` captures it before it plans, and checks it after the plan and after the
   make. A stale plan makes nothing. A stale reply is dropped, with the note "The form changed while
   the copy was being made. Make it again."
2. **Make is enabled only when the plan isn't blocked and no copy is being made**, through one
   function (`syncMake`), the only code that sets the button's `disabled`. The expression also
   requires that the page isn't in crop mode, and Make is the form's only submit button.
3. **An action that changes the crop ends a drag in progress; one that changes nothing returns the
   same state** (`cropReducer`: `swap`, `key-move`, `key-resize`; `drag-move` keeps the drag).
4. **A plan reply is drawn only for the form it was asked for.** `makeCopy` checks the generation
   before it draws its plan: a plan for a form that changed while it was in flight draws neither the
   block nor the fit, and shows the stale-copy note. Entering crop mode drops a preview whose plan is
   in flight. The live plans in crop mode need no check of their own: there is one worker, it replies
   in the order it was asked, and each later state sends a later plan, so the last reply drawn is
   always for the latest state.
5. Each rule has a page or Node row for every operation that can be in flight when the state
   changes: a preview, a plan and a make. The rows are H12–H20, H22, H23, C1–C7, D2b, D5, D8 and T2
   on the page, and X32–X35 in Node.

## Context

DEC-119's "the page never shows a copy without its mark" held for the blocked plan, but not for a reply
that landed after the form changed: the result panel showed the earlier copy beside the new form
(driven for AVIF and JPEG), and a plan landing mid-encode re-enabled Make while the button read
"Encoding…". A Swap or a key press kept a drag's stale start, so the next pointer move put the earlier
box back. These rules generalise that "never" into one rule per in-flight operation.

## Alternatives Considered

- **Compare `previewSeq` instead of a form generation.** Rejected: it advances only when the preview
  runs, 200 ms after the input, so a copy that lands inside that window still shows (driven: a PNG
  copy at 400 px).
- **Bump the generation in `schedulePreview`.** Rejected: a format change never calls it, so a copy
  made before a format change would show.
- **Drop a stale reply silently.** Rejected (ruling 2026-11-28): the person pressed Make and would see
  nothing happen.
- **Option chosen:** a generation bumped in the form's `input` listener, and one `syncMake`.

## Consequences

- **Positive:** the page shows a copy only for the form on screen, and Make cannot be pressed again
  while a copy is being made.
- **Negative:** a form change while a copy encodes wastes that copy, and the person must press Make
  again.
- **Neutral:** no Rust or wasm change.

## Validation

`tests/ddphotos_page.mjs`: H12–H23, C1–C7, D2b, D5, D8 and T2. `tests/ddphotos_parity.mjs`: X32–X35.

Amended 2026-12-02 (SPEC-167): rule 4 settled as the `makeCopy` check; live plans need none (M13
driven green both ways).

## References

- DEC-112, DEC-118, DEC-119
