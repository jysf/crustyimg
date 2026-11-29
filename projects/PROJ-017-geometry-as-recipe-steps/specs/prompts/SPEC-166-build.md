# SPEC-166 — BUILD prompt: the stale Make, the double Make and the stale drag

Cycle: **build**. Run it in a fresh CLI session, in its own worktree, on **Sonnet**.

This build is page code and its two harnesses only. No Rust, no wasm, no `index.html`, no
`worker.js`:
- **`edit.js`.**
  - Add `blocked`, `making`, `formGeneration`, `syncMake` and `STALE_COPY`.
  - Bump the generation in the form's `input` listener.
  - Give `makeCopy` its guard, its two generation checks and one `finally`.
  - Turn all four writes of `make.disabled` into `syncMake()`.
- **`recipe.js`.** Add `endDrag`. `swap`, `key-move` and `key-resize` in `cropReducer` end a drag
  when they change the crop, and return the same state when they don't. Update its doc comment.
- **The override.** Both harnesses read `DDPHOTOS_EDIT_DIR`. They print
  `EDIT_DIR overridden: <path>` first and append `OVERRIDDEN` to their summary. A path without
  `edit.js` or `recipe.js` exits 1.
- **The rows.**
  - Parity gets X32–X35, 16 rows, and `MODE_ROW_COUNT` goes 157 → 173.
  - The page check gets H12–H21, and goes from 11 rows to 21.
- **DEC-120**, and two `guidance/ideas.yaml` entries set to `homed`.

The design drove every row, message and mutant on a prototype, through the override. Most of this
build is typing its literals in exactly. Be thorough across every row: sweep thoroughness is
Sonnet's known weak spot.

```
just wt feat/spec-166-stale-make -- --model sonnet
```

You didn't design this. The spec carries the context (AGENTS §15). The maintainer pastes this prompt
into a fresh session, then pastes your final message back to the orchestrator, so that message must
make sense on its own. **Write it as plain lists, not box-drawn tables.**

## Step 0 — get onto current `main`
Run `git fetch origin && git rebase origin/main`, then check that:
- the spec is at `cycle: build`;
- design commit `950c24ee` is in your history;
- the spec has `### Maintainer rulings (2026-11-28)` and `## Design`;
- `decisions/DEC-120-*` doesn't exist yet.

If any check fails, stop and report.

Then run `gh pr list --state open --json number,title,files` and `git branch -r`, and compare them
with the spec's overlap map. Parked PR #237 shares no file with this spec: don't touch it. Redo the
check after every rebase. If a rebase conflicts, stop and report.

## Read in order, before any code
1. **The spec:**
   `projects/PROJ-017-geometry-as-recipe-steps/specs/SPEC-166-crop-on-the-page-the-stale-make-the-double-make-and-the-stale-drag.md`.
   - Read `## Frame` for context. Much of it is about B, the crop box, which is **not** this build.
   - Read `## Design` in full: the corrections to the frame, the form generation, `syncMake`, the
     reducer rule, the override, and DEC-120's content.
   - Read the Outputs, all 11 ACs, every Failing Test with its helpers, the mutation table,
     `## Implementation Context` and `## Notes for the Implementer`.

   **The design calls are settled.** If one turns out wrong, say so in Build Completion and in your
   report. Don't quietly re-decide it.
2. **DECs:** DEC-119 (the blocked plan and `showFit`), DEC-118 and DEC-112.
3. **The page code in full:** `integrations/ddphotos/edit/edit.js`, `recipe.js` and `worker.js`.
   `worker.js` is read, not changed. Its `await avifToPng` is the window H15 pins.
4. **The harnesses:**
   - `tests/ddphotos_parity.mjs`: `EDIT_DIR`, `MODE_ROWS`, `parseAction`, `MODE_ROW_COUNT`,
     `modeChecks` and the summary line;
   - `tests/ddphotos_page.mjs`: `EDIT_DIR`, `open`, `finish`, `waitFor` and H8's place;
   - `scripts/lib/chrome.mjs` and `scripts/serve.mjs`, read only;
   - the `ddphotos-parity` and `ddphotos-page` recipes in the `justfile`;
   - the `ddphotos-parity` job in `.github/workflows/ci.yml`.
5. `projects/PROJ-011-surface-reach-and-predictability/HANDOFF.md`: "Traps this wave paid for".
   Traps 12–14, 19, 21 and 22 bind this build.

## Maintainer rulings (settled — do not re-open)
1. **Split.** This spec is A: the stale Make reply, the double Make, the reducer rule "an action
   that changes the crop ends the drag", and `DDPHOTOS_EDIT_DIR`. It draws no box: no Crop button,
   no handles, no pointer or key input on the page, no ARIA and no README row. The crop box is B,
   the next STAGE-060 entry.
2. **A dropped Make.** The page shows the note "The form changed while the copy was being made.
   Make it again." It never shows a copy made for a form that's no longer on screen.
3. **Rulings 2, 3 and 5 are B's:** the keys and the focusable corner, `pointercancel` keeping the
   last move, and Crop disabled while a copy encodes. Don't build any of them here.

Make stays disabled while a copy is being made, whatever reply arrives meanwhile. That is the
design's `syncMake`, and AC4 pins it.

No comment in the page code, the harnesses or `guidance/` names a spec, stage, DEC or project id.
Only DEC-120's own file names DECs.

## ⚠ Temp folders and mutant copies — set this up before your first run
- **Before the first run,** count the system temp folder's `ddphotos-*` folders and their size, with
  `/bin/ls -d "$(getconf DARWIN_USER_TEMP_DIR)"ddphotos-*`. Delete none of them: other sessions own
  some. Design counted 0.
- **Run every harness and page-check command with `TMPDIR` set to a folder in your scratchpad.**
  Create the folder first. After the first run of each command, confirm its folders landed there. If
  they didn't, stop.
- **Empty that folder after you've read each red run,** with `rm -rf "${SCR:?}"/tmp/*`. The `:?`
  is there so an unset variable can't empty `/`. If you keep a folder for debugging, name it in Build
  Completion.
- **Never run a harness while you're editing files it reads.**
- **Mutants and the red baseline run through `DDPHOTOS_EDIT_DIR=<scratch copy>`, never by editing
  the working files.**
  - The copies live in the scratchpad, for example `<scratch>/edits/<id>/`.
  - After each run, show that `git status --porcelain` is empty.
  - Before you read a run, check that its mutant applied: a byte count or `diff | wc -l` against the
    fixed copy.
- **At the end,** count the system `ddphotos-*` again and report both counts. If the count grew, say
  which run leaked. Delete your `CARGO_TARGET_DIR` and the scratch copies.

## Order, with a pushed checkpoint after each stage
Commit with `git commit -s` and push after each stage below: a long build with no pushed commit has
been lost before. **If a push is refused, stop and report the exact command. Don't work around it.**
Check `git ls-remote` before saying anything landed (trap 21). Make the commit and the push in
**separate** tool calls: a combined call was refused by the permission check twice this week.

0. **The override and the failing rows first.**
   - Add the override to both harnesses, exactly as "The override" describes. It is the tool that
     runs the red baseline, so it lands first.
   - Add X32–X35, `MODE_ROW_COUNT = 173` and its comment, H12–H21 and their helpers (`afterPost`,
     `WATCH`, `settle` and `dropped`).
   - Copy today's `edit.js` and `recipe.js` into a scratch dir. Run both harnesses against them
     through the override, and quote the RED baseline:
     - parity: X32–X34 red, 52 lines, and X35 green. Quote the three first lines the spec quotes;
     - the page: H12, H13, H14, H15, H16 and H20 red with the spec's messages, and H17, H18, H19 and
       H21 green.
     Say if anything else is red, or if a row expected red passes.
   - Open the PR **as a draft** with this commit.
1. **The reducer.** Add `endDrag` and change `swap`, `key-move` and `key-resize`. `toBox` keeps
   `drag: s.drag`: `drag-move` relies on it, and X10–X27 pin it. `just ddphotos-parity` must go green
   in both modes. Quote the summary line: it must read `173 crop-mode rows`. **Checkpoint.**
2. **The page.** `edit.js` gets `syncMake`, the generation and `makeCopy`'s new shape. Indent
   `makeCopy`'s body inside the new outer `try`; the prototype didn't. Then make `just ddphotos-page`
   green with `21 rows, 0 failed`. **Checkpoint.**
   - **AC6:** run `/usr/bin/grep -n 'disabled' integrations/ddphotos/edit/edit.js` and quote it.
     `syncMake` must be the only writer of Make's `disabled`.
   - **Trap 22:** run the check **once** against a scratch copy of `scripts/serve.mjs` that flushes
     the headers at once and delays every `.html` body by 1,500 ms. Prove the delay applied: a
     `fetch` sees the headers in under 50 ms and the body after about 1,500 ms. Quote both times.
     Don't commit the switch.
3. **The docs.** Write DEC-120 from "DEC-120's content", with `agent.id` set to your model and
   `created_at` set to today. Set the two `guidance/ideas.yaml` entries to `status: homed`, with
   "Fixed by SPEC-166 (PR #<n>)." in each `notes`. No CHANGELOG line, as the design rules.

Then **the mutation table, re-driven** (traps 12, 13 and 14):
- Use the fixed page from your pushed head, copied into the scratchpad. Build the slim wasm and the
  binary once, and reuse them for every mutant.
- For each of M6a–M6e, M7, M7b–M7e, M8, M8b and M14:
  - apply **the spec's quoted edit**, not your own version. If the quoted line doesn't exist in your
    code, make the closest edit, quote it, and say why;
  - confirm the edit is live: the copy differs from the fixed one, and the run printed
    `EDIT_DIR overridden: <that copy>`. M14 edits a scratch copy of the parity harness, not the page;
  - run the full harness or check with its output redirected, and read `$?`;
  - read the red set **off that run** and compare it with the spec's. Quote the first failure line.
    Call out every row that's red and the spec doesn't list, and any row that's red for a different
    reason, such as a timeout where the spec expects a message (trap 13).
- Empty the scratch `TMPDIR` between rows. The working tree stays clean throughout.
- **Watch for these:**
  - **M7d** is caught only by H17. H18 stays green by design.
  - **M7e** must stay red rows, not a run-stopping timeout. If it times out, `settle` is waiting for
    `#result` or `#error` to show. It must not wait for either.
  - **M8b** has a broader form that stops the run at H10. Drive the spec's narrow form.

Paste each red set into Build Completion, trimmed to the lines that name rows. Where the spec's table
is wrong, correct it in Build Completion and say so. Don't edit the design's table.

## The things most likely to go wrong
- **Expected values from the code under test.** Every crop, step and drag literal in X32–X35 is the
  spec's, typed in. None is read from `recipe.js` (trap 19). The row's 8 columns are in
  `MODE_ROWS`' existing order: `[id, photo, actions, crop, preset, drag, same, step]`.
- **The bump in the wrong place.** The generation goes up in the form's `input` listener, not in
  `schedulePreview`. A format change never calls `schedulePreview`. H20 and M7c pin this.
- **A preview that bumps the generation.** It must not: H17's control would then drop a good copy
  (M7d).
- **`making` must be cleared in a `finally`.** Otherwise a worker error leaves Make disabled for good
  (M8b and H19).
- **H14's speed bound is part of the row.** If the PNG make takes 200 ms or more, the row fails with
  a message saying the window wasn't tested. **Don't relax the bound.** If it fails that way on the
  Mac or on CI, stop and report the measured times. Don't pick a new size: the orchestrator decides.
- **H15 records every button state** through `WATCH`'s `MutationObserver`. Don't replace it with a
  poll: a poll every 100 ms missed the state the design caught 20 times out of 20.
- **H16 and H19 wait their own way.** H16 treats a timeout as no failure, then waits 1,500 ms more.
  H19 polls in a plain loop for up to 30 s, not through `waitFor`, whose error check would fire
  first. Follow the spec's text for each.
- **Trap 22.** Each of H12–H21 opens its own W document and proves it before its first poll:
  - `location.href` is the W URL;
  - `window.__renders` is `LOADED`;
  - `#cli-size` reads `1600 × 1071`.
  Otherwise it throws `Stop`.
- **H21 spawns both harnesses.** Each exits early: on an empty dir, or on `--no-such-flag`. Record
  the page check's total time before and after H21 is added, on the Mac and on CI, so verify can see
  what it costs.

## Guardrails
- **What must not change:**
  - `index.html`, `edit.css`, `worker.js`, `integrations/ddphotos/README.md` and `CHANGELOG.md`;
  - every Rust and wasm file, `.github/workflows/`, the `justfile` and `scripts/`;
  - `planEdit`, `sizeLine`, `toCopyDelta`, `moveBox`, `resizeBox`, `toBox`'s drag and `MIN_CROP`;
  - `TABLE`, `CROP_TABLE`, R1–R20, the orientation, alpha and fit rows, the 157 existing crop-mode
    rows, N1–N5 and H1–H11.

  Paste `git diff --stat origin/main...HEAD -- src tests/*.rs .github justfile scripts CHANGELOG.md
  integrations/ddphotos/edit/index.html integrations/ddphotos/edit/worker.js`. It must be empty. The
  files you change are the spec's `## Outputs` list, plus the spec itself, and no more.
- **CI must not set `DDPHOTOS_EDIT_DIR`.** Read the `ddphotos-parity` log and quote its summary
  lines: neither may say `OVERRIDDEN`.
- No version bump, no release, no tag.
- Don't edit the spec's timeline or STAGE-060. The orchestrator and the ship session keep them.
- **Every commit uses `git commit -s`** and ends with
  `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`. The DCO check fails a PR that has an
  unsigned commit.
- **Never poll CI, and never write your own wait loop.** After a push you need CI for, run
  `gh pr checks <PR> --watch` once, in the background. When it exits, take one snapshot of every leg at
  the PR's head SHA. If it exits with legs still pending, say so; don't call that green.
- **Rebase onto `main` before each push**, and redo the overlap check after each rebase.
- **Shell traps:**
  - A piped command reports the **pipe's** exit code, so redirect output and read `$?`.
  - zsh doesn't word-split unquoted parameters, and `${H}:` needs braces.
  - macOS has no `timeout(1)`.
  - Use `/usr/bin/grep`, `/bin/ls` and `/usr/bin/git` for anything you count.
- **Shared state:**
  - Never share a `CARGO_TARGET_DIR` with another session, and delete yours when you're done.
  - Write scratch files only in your session's scratchpad.
  - Don't leave PR-body files behind.
- **Never drive the maintainer's browser.** The page check starts its own headless Chrome.
- **Budget ~100 exchanges.** If you're past budget with everything green, stop and report what's
  left.

## When you finish
1. **Fill in `## Build Completion`:**
   - every file, from `git diff --name-only origin/main...HEAD`, not from memory, each with a phrase
     on what changed. Give the count, and say whether it includes the spec;
   - the RED baseline through the override, quoted;
   - every AC, one line each: met, or not and why. Tick the met ones (`- [x]`);
   - the AC6 grep;
   - the parity summary line in both modes, the self-test's PASS count, the `ddphotos-page` last line,
     and the delayed-body run with its two timings;
   - H14's measured make time, Mac and CI;
   - the page check's total time with and without H21, Mac and CI;
   - every mutation row: the edit you applied, and its red set against the spec's, with every mismatch
     called out;
   - the demo smoke's result;
   - the CI legs, with `ddphotos-parity`'s two summary lines;
   - the overlap check after your last rebase;
   - the temp folders: the system `ddphotos-*` count before and after, and the space you freed, per
     item;
   - the build-phase reflection: write each answer, and name any design call that turned out wrong.
   - **Before your last push,** check that the spec has no `— <answer>` left in Build Completion and
     no unticked AC that you met.
2. **Measure your own cost at your last turn, after the last push.**
   - Your transcript is a JSONL under `~/.claude/projects/<slug>/`, where `<slug>` is your working
     directory's absolute path with every `/`, `.` and `_` replaced by `-`.
   - **Find it by its content, not by which file is newest:**
     `/usr/bin/grep -l "SPEC-166 — BUILD prompt" ~/.claude/projects/<slug>/*.jsonl`.
   - **Dedup by `.message.id`.** Take the input and both cache counts once per id, and the **MAX**
     `output_tokens`. Include any `subagents/` transcripts.
   - **Price** at the model in `.message.model`: Sonnet is $3/$15 per MTok, Opus $5/$25.
     cache_creation costs ×1.25 the input rate, and cache_read ×0.10.
   - Append a `build` entry to `cost.sessions` with `tokens_total`, a `tokens_breakdown`,
     `estimated_usd` and the rate anchors.
3. **Advance, and leave the PR as a draft.**
   - Run `just advance-cycle SPEC-166 verify`, then commit and push.
   - ⛔ The PR stays a **draft**. A separate verify session approves it, and the orchestrator marks it
     ready. Never mark it ready yourself.
   - Title: `fix(ddphotos): the edit page drops a copy made from an earlier form (SPEC-166)`.
   - Body, per AGENTS §13:
     - a summary: the page no longer shows a copy made from a form that has since changed, Make
       stays disabled while a copy is being made, and a crop change ends a drag in progress;
     - the spec metadata;
     - the decisions referenced: DEC-112, DEC-118 and DEC-119;
     - the constraints checked;
     - the new decision: DEC-120;
     - breaking: none;
     - the Claude Code footer at the end.

## Report back (your final message — it is pasted to the orchestrator)
First line: `SPEC-166 build: draft PR #NNN at <head SHA> — CI <green | red: legs | pending>`. Then,
briefly, as plain lists:
- the RED baseline through the override;
- AC completion as a count, plus any AC not met;
- the parity summary line in both modes, the self-test count, the `ddphotos-page` last line, and the
  delayed-body timings;
- H14's make time, and the page check's time with and without H21, Mac and CI;
- each mutation's red set against the spec's, any edit that differed from the quoted one, and every
  cell that turned out wrong;
- the AC6 grep, in one line;
- the CI legs, with `ddphotos-parity`'s two summary lines, neither saying `OVERRIDDEN`;
- the overlap check after your last rebase;
- the files changed, against the spec's `## Outputs`, and the empty `git diff --stat` for the paths
  that must not change;
- the temp folders: the system `ddphotos-*` count before and after, and the space freed per item;
- any design call that turned out wrong, and any finding outside the spec;
- your measured cost: input, cache_creation, cache_read, output, total tokens and dollars, each on its
  own line.
