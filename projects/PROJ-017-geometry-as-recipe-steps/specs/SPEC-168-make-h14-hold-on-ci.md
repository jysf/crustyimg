---
# Maps to ContextCore task.* semantic conventions.
# This variant assumes Claude plays every role. The context normally
# in a separate handoff doc lives in the ## Implementation Context
# section below.

task:
  id: SPEC-168
  type: bug                        # epic | story | task | bug | chore
  cycle: design  # frame | design | build | verify | ship
  blocked: false
  priority: high
  complexity: S                    # S | M | L  (L means split it)

project:
  id: PROJ-017
  stage: STAGE-060
repo:
  id: crustyimg

agents:
  architect: claude-opus-4-7
  implementer: claude-opus-4-7     # usually same Claude, different session
  created_at: 2026-12-04

references:
  decisions: [DEC-120]
  constraints: []
  related_specs: [SPEC-166, SPEC-167]

# One sentence on what this spec contributes to its stage's
# value_contribution. For plumbing: "infrastructure enabling
# STAGE-060's <capability>". Optional; null is acceptable.
value_link: "STAGE-060's page check, which proves the edit page shows only the copy of the form on screen, holds on every CI run instead of failing at random on any PR"

# Self-reported AI cost per cycle. Each cycle (design, build, verify,
# ship) appends one entry to sessions[]. Totals are computed at ship.
# Record a REAL tokens_total for metered cycles (build/verify): the
# orchestrator fills it from the Agent result's subagent_tokens at ship
# (or /cost interactively). Only un-metered cycles (design/ship main-loop)
# may be null-with-note. `just cost-audit` enforces this on shipped specs.
# See AGENTS.md §4 and docs/cost-tracking.md. interface: claude-code |
# claude-ai | api | ollama | other.
cost:
  sessions:
    - cycle: frame
      date: 2026-12-04
      model: claude-opus-5-5
      interface: claude-code
      tokens_total: 8329882
      tokens_breakdown:
        input: 132
        cache_creation: 148890
        cache_read: 8136453
        output: 44407
      estimated_usd: 6.11
      rates: "Opus $5/$25 per MTok; cache_creation x1.25, cache_read x0.10 of input"
      note: "Measured at the last turn after the frame push, from the session JSONL found by content, deduped by message.id (max output_tokens); 65 messages, all claude-opus-5-5, no subagents. Excludes this cost commit's own turn."
  totals:
    tokens_total: 0
    estimated_usd: 0
    session_count: 0
---

# SPEC-168: Make H14 hold on CI

## Context

`tests/ddphotos_page.mjs`'s row H14, "a copy that lands inside the debounce is not shown", is red on the
`ddphotos page parity` CI job about half the time, on any PR, whatever it changes. The row changes the size as a
PNG copy at 400 px of W (1600 × 1071) begins, and asserts the copy is dropped. Its guard, that the copy's reply
landed before the page's 200 ms debounce ran the preview for that change, is written as a time bound: `took`, from
the page posting `make` to the button reading idle and enabled, must be under 200 ms. The Mac reads 100–126 ms; CI
read 132–250 ms over 14 timed runs, 8 of them at 200 ms or more. The page is right (DEC-120); the row's set-up is
too slow for the runner. Part of STAGE-060 (PROJ-017); found at SPEC-167's build and verify.

## Goal

H14 passes on every CI run of `main`'s page and still goes red on the bug it guards (SPEC-166's M7b, a
`previewSeq` check in place of the form generation), with its guard stated as the order it names: the copy's reply
landed before the debounced preview started. No page file changes.

## Frame

*Frame cycle, 2026-12-04 (Opus). Everything below was driven on a scratch copy of the harness (and of the page,
through `DDPHOTOS_EDIT_DIR`) against `main` at `6f65d9cd`, or read off CI logs. No page file changes.*

### Verdict: GO, at [S]

Move H14 onto T (64 × 1600, `photo_thin.webp`) at 400 px PNG, and replace "the make took under 200 ms" with the
order the row names: the copy's reply landed before the debounced preview's `plan` was posted. On CI that order
holds by 172–178 ms (the copy takes 22–29 ms), against 1–8 ms (and once −1 ms) for today's W. M7b still turns
the row red, and a slow copy turns it red with "did not test the window".

### Where the time goes

`took` is the worker's own time. The round trip and the main thread add 0–2 ms. The `make` reply carries `r.ms`
(`worker.js`: `ms: Math.round(performance.now() - started)`, from the start of `handle`), so the harness reads it
without a page change.

- **The Mac** (scratch probe, W PNG 400, 10 runs):
  `PROBE H14 #1 took=106 r.ms=106 reply@106 roundtrip-minus-encode=0 main-after-reply=0 debounced-plan@202 preview@202 order-margin=96 row=dropped-ok`.
  All 10: took 103–111, r.ms = took ± 1, debounced plan at +201–202, order margin 91–99 ms.
- **The Mac, inside `r.ms`** (scratch `worker.js` with two extra timestamps; scratch only):
  `PROBE H14 #1 took=105 r.ms=104 (transform=47 optimize=5) ...`. Over 5 runs: `transform` 46–48 ms (decoding the
  1600 × 1071 WebP and resizing), `optimizeDetailed` 5 ms (the PNG encode), and the remaining ~52 ms is the score
  against the edit plus `info()`. The PNG encode itself is 5 ms.
- **CI** (probe PR #280, run 47368496776, job 145164803330, `ubuntu-latest`):
  `PASS H14 a copy that lands inside the debounce is not shown (the make took 192 ms)` (the real row), then
  `PROBE H14 #3 took=201 r.ms=200 reply@201 roundtrip-minus-encode=1 main-after-reply=0 debounced-plan@200 preview@201 order-margin=-1 row=dropped-ok`.
  All 10: took 193–201, r.ms = took ± 1, the debounced plan at +200–201, order margin −1 to 8 ms. CI runs the
  same work at about 1.9× the Mac's time, and today's row sits on the bound.
- **CI history** (the `ddphotos page parity` job's H14 line, 15 runs from 2026-11-29 to 2026-12-04): 132, 141, 143,
  171, 181, 181 ms PASS; 200, 231, 234, 235, 236, 241, 241, 250 ms FAIL; and one PASS before the time was printed
  (job 141212255883). 8 of 14 timed runs red. No other row went red for timing in those logs: the only other FAIL
  lines are the scrollbar rows of 2026-12-03 (D1–D8, E1, T1, T2; settled) and one harness `TypeError` in a build
  commit (job 143994101987).

### What H14 proves

DEC-120 rule 1: a `make` reply is shown only while its form generation is current. H14 is the one row whose make
**reply** lands after an input that schedules a preview and before the debounced preview starts (`runPreview`
bumps `previewSeq` and posts its `plan`). That is the window SPEC-166's frame named for rejecting `previewSeq` as
the check. The neighbours:
- H12, H13: the reply lands long after the debounced preview has run (AVIF, JPEG). They stay green under M7b.
- H16: the same window, but for Make's own **plan**, not its reply. Nothing is made.
- H20: a format change, which schedules no preview at all.
- H17: a control. It changes the size before the click, so the preview runs during the make.

H14 is not the only row that catches M7b today. SPEC-166's verify recorded M7b red on H14, H20, H16 and H17. H17
catches it only as a side effect (a control's copy is dropped), and H20 only because the format path happens not
to touch `previewSeq`. No mutant in SPEC-166's table is caught by H14 alone. **Recommendation: keep H14.** It is
the only row that drives the window DEC-120 rule 1 was written against, and the prompt keeps it required.

### The candidate fixes, with their margins

Margin = the debounced `plan` post minus the copy's reply, from the same run.
- **Today (W PNG 400, `took < 200`):** Mac 91–99 ms; CI −1 to 8 ms. Red on 8 of 14 CI runs.
- **(a) A smaller copy of W (PNG at 100 px, through an `<option>` the harness adds):** Mac took 43–49 ms, margin
  152–159 ms; CI took 77–84 ms, margin 117–123 ms. M7b is red (`the result shows "100 × 67 · PNG · 8 KB · ..."`).
  It loses: the floor is decoding W's 1600 × 1071 source (about 37 ms on the Mac), and the size is one the page
  never offers, so the row drives a form no user can reach.
- **(b) Assert order, not time (alone, on W):** the same CI margin as today, −1 to 8 ms. It keeps the guard (a
  late reply reports "did not test the window", driven below) but only renames the flake: on CI the order flips
  about one run in ten in the probe, and more on a slower runner. Kept as the **guard** in the recommendation.
- **(c1) Hold the debounced preview's posts (`plan`, `preview`) until the reply:** loses the guard. `runPreview`
  bumps `previewSeq` before it posts, so with a slow copy (W at 1600 px PNG, about 860 ms) M7b stays green:
  `PROBE H14 #1 took=865 ... order-margin=1 row=dropped-ok` under M7b. It tests the harness, not the page.
- **(c2) Hold the page's 200 ms timer (a `window.setTimeout` wrapper that runs a 200 ms callback only after the
  reply):** keeps the guard at any speed. With the 860 ms copy, M7b is red
  (`the result shows "1600 × 1071 · PNG · 440 KB · similarity 100.0 / 100 · 1.0 s"; the note is null`) and the
  page is green. On CI it engaged in 2 of 5 runs (plan pushed to +207 and +209 ms). It loses to the recommendation
  because it rewrites the page's own timer: the window is built by the harness, not raced, and it matches the
  timer by its literal 200, so a debounce change makes the hold match nothing (it would need an "engaged once"
  assertion of its own). It is the fallback if T's margin ever thins.
- **(d) A small photo (T at 400 px PNG, 16 × 400), real options only:** Mac took 12–23 ms, margin 180–190 ms; CI
  took 22–29 ms, margin 172–178 ms. Reading the debounce constant instead of typing 200 isn't possible without a
  test hook in the page (`schedulePreview`'s `200` is a literal), and the order guard makes the number unnecessary.

**Recommendation: (d) with (b)'s guard.** H14 runs on T at 400 px PNG, and its guard is "the reply landed before
the debounced preview's plan was posted", read from a post log and a reply listener the harness adds, like
`afterPost`. On the scratch fix, 5 of 5 Mac runs:
`PASS H14 a copy that lands inside the debounce is not shown (the reply landed 190 ms before the debounced preview)`.
CI headroom is about 6× the copy's own time (172 ms margin on a 29 ms copy), so a runner would have to be about 7×
slower than today's CI to flip it, and then the row says so.

### Other wall-clock bounds

Grep: `/usr/bin/grep -c -E 'ms|took|Date\.now|performance\.now|setTimeout|200'` gives 114 lines in
`tests/ddphotos_page.mjs` and 51 in `tests/ddphotos_parity.mjs` (mostly `ms` in names and literals). The narrower
`/usr/bin/grep -c -E 'took|Date\.now|performance\.now|setTimeout|sleep\('` gives 47 and 0. Its scope is those two
files only. What they are:
- **H14's `took >= 200`** (`ddphotos_page.mjs:681`): the only assertion on elapsed time. This spec.
- **H23's `blockAfterMs = 150`**: the block must not show before +150 ms. The correct block comes from the 200 ms
  timer, which never fires early, so a slow runner can't turn the fixed page red. It can make the stale draw
  (a few ms on the bug) land after 150 ms and the row miss its mutant (a false green). No CI run went red on it.
- **`waitFor` and `open` deadlines (`Date.now()`, 15–120 s):** timeouts, far above any CI time seen.
- **28 fixed `sleep`s (100–1500 ms)** used as "wait for nothing else to happen" before a count. A slow runner can
  only delay a render past the sleep, which makes a "renders nothing" row miss (false green); a row that expects
  a debounced preview by then (H16's 1500 ms, H22's 1500 ms, C2's 700 ms) needs only the 200 ms timer and a
  few-ms plan. **C2** (`setTimeout(..., 20)` then Crop) races the 200 ms debounce with 180 ms to spare and no
  CPU work in between. None of these went red in the 15 CI logs.
- `ddphotos_parity.mjs` has none: it runs in Node with no timers.

### Negative controls (driven on the scratch fix, Mac)

- **SPEC-166's M7b** (`const generation = previewSeq;`, both checks compare `previewSeq`; scratch copy of
  `edit.js` through `DDPHOTOS_EDIT_DIR`), T at 400: red, 2 of 2:
  `FAIL H14 a copy that lands inside the debounce is not shown: the result shows "16 × 400 · PNG · 9 KB · similarity 100.0 / 100 · 0.0 s"; the note is null`.
- **The fix's own failure mode, a copy that lands after the preview** (the same row forced onto W at 1600 px PNG,
  about 900 ms), on the page:
  `FAIL H14 a copy that lands inside the debounce is not shown: the copy's reply landed at +904 ms, after the debounced preview's plan at +202 ms, so the row did not test the window before the preview's debounce`.
- **The same slow copy under M7b:** the drop check alone passes there (the plan has bumped `previewSeq`), and the
  guard is what keeps it red:
  `FAIL H14 ...: the copy's reply landed at +916 ms, after the debounced preview's plan at +202 ms, so the row did not test the window before the preview's debounce`.

### Size and scope

**[S], one cycle's worth of harness change.** One row's set-up and guard in one test file, with a driven
prototype, three driven controls and CI margins already in hand.
- **In:** H14's photo, size and guard in `tests/ddphotos_page.mjs`; its comment; a reply listener and post log
  (or `afterPost` extended to record the reply time); the row's pass line printing the margin.
- **Out:** see "Out of scope" below.

### Rough build file list

- `tests/ddphotos_page.mjs`: H14's block (about 25 lines) and its comment; maybe a small helper next to
  `afterPost`.
- This spec and its timeline. DEC-120 rule 5 lists H14 by name and needs no change.

### Maintainer questions

1. **Take (d) with (b)'s guard (T at 400 px PNG, order not time)?** Recommend yes. (c2) is the fallback.
2. **Design and build as one cycle?** The fix is prototyped and driven here; design would re-derive the row text
   and the three controls above. Recommend yes, one build cycle with a Sonnet builder and an Opus verify, if the
   orchestrator agrees. Not merged here.
3. **Keep H14 though M7b is also caught by H16, H17 and H20?** Recommend keep (above).

### Maintainer rulings (2026-12-04)

1. **(d) with (b)'s guard.** H14 runs on T at 400 px PNG, and its guard is the order the row names: the copy's
   reply landed before the debounced preview's `plan` was posted. (c2) stays the fallback, not built.
2. **A separate design cycle** (Opus), then a Sonnet build. Not folded.
3. **Keep H14.**

## Inputs

- **Files to read:** `path/to/file.ext` — why
- **External APIs:** <name, docs link, auth>
- **Related code paths:** `src/some/module/`

## Outputs

- **Files created:** `path/to/new.ext` — purpose
- **Files modified:** `path/to/existing.ext` — what changes
- **New exports:** <names and signatures>
- **Database changes:** <migrations>

## Acceptance Criteria

Testable outcomes. Cover happy path, error cases, edge cases.

- [ ] Criterion 1 (testable)
- [ ] Criterion 2 (testable)

## Failing Tests

Written during **design**, BEFORE build. The implementer's job in
**build** is to make these pass.

- **`path/to/test.file`**
  - `"test description 1"` — asserts: ...

## Implementation Context

*Read this section (and the files it points to) before starting
the build cycle. It is the equivalent of a handoff document, folded
into the spec since there is no separate receiving agent.*

### Decisions that apply

- `DEC-NNN` — <one-line summary of why this matters here>
- `DEC-MMM` — <one-line summary>

### Constraints that apply

These constraints apply to the paths touched by this task (see
`/guidance/constraints.yaml` for full text):

- `constraint-id-1` — <one-line summary>
- `constraint-id-2` — <one-line summary>

### Overlap with other open work

Design writes this map from the other work's actual file lists, never from their specs or from
memory: `gh pr list --state open --json number,title,files` and `git branch -r` (diff each pushed
feature branch against `main`). Record the date and time it was taken. Open PRs keep changing, so
the build re-runs both commands at its Step 0 and records any file the map missed.

- `PR #NNN` (`<branch>`) — touches `<file>` that this spec also touches; <how they meet>
- (or: none, as of <date time>)

### Prior related work

- `SPEC-YYY` (shipped) — <one-line summary, if relevant>
- `PR #NNN` — <link, if relevant>

### Out of scope (for this spec specifically)

Explicit list of what this spec does NOT include. If any of these feel
necessary during build, create a new spec rather than expanding this one.

- Any page change: `edit.js`, `worker.js` and `recipe.js` stay as they are (DEC-120; the debounce stays 200 ms).
- Any other row of the page check, and the scrollbar ruling of 2026-12-03.
- Skipping H14 on CI, or retrying it until it passes.
- Holding the page's timer (c2) unless the maintainer picks it over the recommendation.
- Skipping the score for a lossless copy (filed as the idea `edit-page-png-make-scores-a-lossless-copy`).
- The 28 fixed `sleep`s and H23's 150 ms bound: none can turn the fixed page red on a slow runner (above).

## Notes for the Implementer

Gotchas, style preferences, reuse opportunities.

---

## Build Completion

*Filled in at the end of the **build** cycle, before advancing to verify.*

- **Branch:**
- **PR (if applicable):**
- **All acceptance criteria met?** yes/no
- **New decisions emitted:**
  - `DEC-NNN` — <title> (if any)
- **Files this diff touches** — **list every one**, with a phrase on what changed
  in each. Not "src/foo and tests": the enumeration is what a verify cycle diffs
  the real change against, and what tells you whether every affected `DEC-*` has
  the path in its `affected_scope`. SPEC-122's Deviations claimed "`src/operation`
  and `tests/` only" and was wrong by two `scripts/` files, which left
  `affected_scope` blind; SPEC-124's build added this section by hand after that
  lesson and still listed 8 of its 9 files. It is a checklist because it is easy
  to get wrong from memory — build it from `git diff --name-only`, not recall.
  - `path/to/file` — <what changed>
- **Deviations from spec:**
  - [list]
- **Follow-up work identified:**
  - [any new specs for the stage's backlog]

### Build-phase reflection (3 questions, short answers)

Process-focused: how did the build go? What friction did the spec create?

1. **What was unclear in the spec that slowed you down?**
   — <answer>

2. **Was there a constraint or decision that should have been listed but wasn't?**
   — <answer>

3. **If you did this task again, what would you do differently?**
   — <answer>

---

## Reflection (Ship)

*Appended during the **ship** cycle. Outcome-focused reflection, distinct
from the process-focused build reflection above.*

1. **What would I do differently next time?**
   — <answer>

2. **Does any template, constraint, or decision need updating?**
   — <answer>

3. **Is there a follow-up spec I should write now before I forget?**
   — <answer>
