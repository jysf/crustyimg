# SPEC-167 — BUILD prompt: crop on the page, the crop box

Cycle: **build**. Run it in a fresh CLI session, in its own worktree, on **Sonnet**.

This build is page code, the page check and two docs. No Rust, no wasm, no `recipe.js`, no `worker.js`,
no parity harness:
- **`index.html`.** The crop view, base image, box and its 8 handles inside `.frame` (now `id="frame"`), and
  the tool row after the caption, outside the form, every button `type="button"`.
- **`edit.css`.** The crop block, appended.
- **`edit.js`.** The crop-mode section (`cropDispatch`, `drawCrop`, `planLive`, `announce`, `enterCrop`,
  `leaveCrop`, `cropRatio`, `endGesture`, `listenCrop`), plus the changes to `readEdit`, `showFit`, `syncMake`,
  `makeCopy`'s guard and order, the base image's blob URL, the form's `input` branch, and `showEditor`.
- **`tests/ddphotos_page.mjs`.** P and S on the fake site, the `__plans` counter, H14's pass line, the crop
  helpers and 37 new rows: the check goes from 21 rows to 58.
- **`integrations/ddphotos/README.md`** (three texts) and **DEC-120** (rule 4 amended, rules 1, 2 and 5 updated).

The design built the whole page as a prototype and drove all 58 rows and 30 mutants through
`DDPHOTOS_EDIT_DIR`. The spec carries the prototype's code and every row's code. Most of this build is
typing them in exactly. Be thorough across every row: sweep thoroughness is Sonnet's known weak spot.

```
just wt feat/spec-167-crop-box -- --model sonnet
```

You didn't design this. The spec carries the context (AGENTS §15). The maintainer pastes this prompt into a
fresh session, then pastes your final message back to the orchestrator, so that message must make sense on its
own. **Write it as plain lists, not box-drawn tables.**

## Step 0 — get onto current `main`
Run `git fetch origin && git rebase origin/main`, then check that:
- the spec is at `cycle: build`;
- design commit `f5bdaec3` and cost commit `d72a5601` are in your history;
- the spec has `### Maintainer rulings (2026-12-02)` and `## Design`;
- `decisions/DEC-120-*` exists (you amend it; you don't create a DEC).

If any check fails, stop and report.

Then run `gh pr list --state open --json number,title,files` and `git branch -r`, and compare them with the
spec's overlap map (no open PR at design). Redo the check after every rebase. If a rebase conflicts, stop and
report.

## Read in order, before any code
1. **The spec:** `projects/PROJ-017-geometry-as-recipe-steps/specs/SPEC-167-crop-on-the-page-the-crop-box.md`.
   - Read `## Frame` for context, and `### Maintainer rulings (2026-12-02)`.
   - Read `## Design` in full: the corrections to the frame, the DOM, the CSS, the handle size, the wiring,
     every transition, DEC-120's rule 4, the README and the mutation table.
   - Read the Outputs, all 18 ACs, `## Failing Tests` with its helpers and rows, "On today's page", the
     behaviour sentences, `## Implementation Context` (with "The code" and "Build notes") and
     `## Notes for the Implementer`.

   **The design calls are settled.** If one turns out wrong, say so in Build Completion and in your report.
   Don't quietly re-decide it.
2. **DECs:** DEC-120 (which you amend), DEC-119, DEC-118 and DEC-112.
3. **The page code in full:** `integrations/ddphotos/edit/edit.js`, `index.html`, `edit.css`, `recipe.js` and
   `worker.js`. `recipe.js` and `worker.js` are read, not changed.
4. **The harness:** `tests/ddphotos_page.mjs` in full (`EDIT_DIR`, `buildSite`, `COUNTER`, `open`, `runHarness`,
   H14 and H8's place); `scripts/lib/chrome.mjs` and `scripts/serve.mjs`, read only; the `ddphotos-page` and
   `ddphotos-parity` recipes in the `justfile`; the `ddphotos-parity` job in `.github/workflows/ci.yml`.
5. `projects/PROJ-011-surface-reach-and-predictability/HANDOFF.md`: "Traps this wave paid for". Traps 12–14,
   19, 20, 21 and 22 bind this build.

## Maintainer rulings (settled — do not re-open)
1. **One spec at [M].** No split.
2. **DEC-120 rule 4 is amended,** with the design's wording: the generation check sits in `makeCopy`, above
   `showFit`. No sequence check on the live plans (M13 is equivalent). You edit DEC-120's file.
3. **Escape has no binding.** No Cancel or revert.
4. **Arrow keys step 1 copy pixel, Shift+arrow 10.**
5. **H23 (the format change) is in.**

No comment in `edit.js`, `index.html`, `edit.css` or the page check names a spec, stage, DEC or project id.
Only DEC-120's own file names DECs.

## ⚠ Temp folders and mutant copies — set this up before your first run
The spec's "Build notes" are binding. In short:
- **Before the first run,** count the system temp's `ddphotos-*` folders with
  `/bin/ls -d "$(getconf DARWIN_USER_TEMP_DIR)"ddphotos-* 2>/dev/null | wc -l`. Delete none: other sessions own
  some. Design counted 0.
- **Run every harness and headless command with `TMPDIR=<scratchpad>/tmp/<run>`,** a folder per run, created
  first. After the first run, confirm the folders landed there. If they didn't, stop.
- **Remove each run's folder by its full name** after you've read it. In zsh, `rm -rf "${SCR:?}"/tmp/*` on an
  empty folder is a "no matches found" error that stops a `&&` chain, so don't chain on it.
- **Never run the check while you're editing files it reads.**
- **Mutants and the red baseline run through `DDPHOTOS_EDIT_DIR=<scratch copy>`, never by editing the working
  files.** After each run, show `git status --porcelain` empty. Check each mutant applied (byte count or `cmp`
  against the fixed copy) before reading its run. On macOS `xargs -I` refuses a command over 255 bytes, so run
  mutants from a small script.
- **Parallel runs:** at most three at a time. If H14 fails on a loaded machine, re-run that mutant alone before
  reading it as red.
- **At the end,** count the system `ddphotos-*` again and report both counts. If the count grew, say which run
  leaked. Delete your `CARGO_TARGET_DIR` and the scratch copies.

## Order, with a pushed checkpoint after each stage
Commit with `git commit -s` and push after each stage below: a long build with no pushed commit has been lost
before.

**Every push is a plain `git push` in its own tool call.** Commit in one call, rebase in another, push in a
third. Never chain a push with `&&`, `;` or `| tail`, and never pipe its output: a chained push was refused by
the permission check three times in two weeks. **If a push is refused, stop and report the exact command. Don't
work around it.** Check `git ls-remote origin <branch>` before saying anything landed (trap 21).

0. **The rows first, red on today's page.**
   - In `tests/ddphotos_page.mjs`: P and S in `buildSite` (count 3 → 5, appended as photos 4 and 5, the header
     comment updated), `__plans` in `COUNTER`, H14's pass line with its time, the helpers after `runHarness`,
     and the 37 rows after H21 and before H8, all from the spec, literals typed in (trap 19).
   - Copy today's `integrations/ddphotos/edit/` into a scratch dir and run `just ddphotos-page` against it
     through the override. Quote the stopping line. Design read
     `ddphotos-page: 20 rows, 1 failed` with `FAIL Error: TypeError: Cannot read properties of null (reading
     'click')` at D1. Say if anything before D1 is red, or if the run stops elsewhere.
   - Open the PR **as a draft** with this commit.
1. **The page.** `index.html`, `edit.css` and `edit.js`, from "The DOM", "The CSS", "The wiring" and "The code".
   Then make `just ddphotos-page` green with `ddphotos-page: 58 rows, 0 failed`. **Checkpoint.**
   - **AC18's grep:** run `/usr/bin/grep -n 'disabled =' integrations/ddphotos/edit/edit.js` and quote it. It
     must read three lines: Make's and Crop's in `syncMake`, Swap's in `drawCrop`.
   - **Trap 22:** run the check **once** against a scratch copy of `scripts/serve.mjs` that flushes the headers
     at once and delays every `.html` body by 1,500 ms. Prove the delay applied: a `fetch` sees the headers in
     under 50 ms and the body after about 1,500 ms. Quote both times and the last line. Don't commit the switch.
   - **The parity harness and the demo smoke** must stay green, though nothing they read changes. Run
     `just ddphotos-parity` and quote its summary: it must read exactly
     `16 table rows, 36 crop rows, 20 replay rows, 26 orientation rows, 2 alpha rows, 173 crop-mode rows, 15
     fit rows; 0 row failures, 0 other failures, K=1 (cap 78)`. Run its `--self-test` and quote the PASS
     count. Run `just demo-smoke` and quote its result.
2. **The docs.** The README's three texts from "The README", and DEC-120 from "DEC-120's rule 4, amended":
   rule 4's new wording, rules 1 and 2 in the present tense, rule 5's new rows, `index.html` in
   `affected_scope`, and the Validation line with today's date. No CHANGELOG line. **Checkpoint.**

Then **the mutation table, re-driven** (traps 12, 13 and 14):
- Use the fixed page from your pushed head, copied into the scratchpad. Build the slim wasm once and reuse it
  for every mutant.
- Drive all 30: M1, M2, M3, M4, M5a, M5b, M9, M10, M11, M12, M12b, M13, M15, M16, M17, M18, M18b, M19, M20,
  M21, M22, M23, M24, M25, M26, M27, M28, M30, M31 and M32. For each:
  - apply **the spec's quoted edit**, not your own version. If the quoted line doesn't exist in your code,
    make the closest edit, quote it, and say why. M5b also edits a scratch copy of `recipe.js`; M13 adds code;
    M31 adds a rule; M32 moves the blob URL after `ask("load")`;
  - confirm the edit is live: the copy differs from the fixed one, and the run printed
    `EDIT_DIR overridden: <that copy>`;
  - run the full check with its output redirected, and read `$?`;
  - read the red set **off that run** and compare it with the spec's. Quote the first failure line. Call out
    every row that's red and the spec doesn't list, and any row that's red for a different reason, such as a
    timeout where the spec expects a message (trap 13).
- **The five green mutants** (M5a, M13, M18, M18b, M31) must read `58 rows, 0 failed`. If one goes red, report
  it: the design called it equivalent.
- **Watch for these:**
  - **M4** is red on D2b, D8 and T2, not D4.
  - **M20** is red on C3 only. C6 stays green: implicit submission does nothing while Make is disabled.
  - **M10** must turn the rewritten D6 red (`{"x":130,…}`, expected `{"x":261,…}`). If D6 stays green, your D6
    isn't the spec's.
  - **M28** is today's `showFit` line. A2 reads 6 changes, expected 1.
  - **M32** turns 26 rows red. Count them.

Paste each red set into Build Completion, trimmed to the lines that name rows. Where the spec's table is
wrong, correct it in Build Completion and say so. Don't edit the design's table.

## The things most likely to go wrong
- **Expected values from the code under test.** Every crop, ratio, line and size literal in the 37 rows is the
  spec's, typed in. None is read from `recipe.js` or `edit.js` (trap 19).
- **A crop button without `type="button"`,** or the tool row inside `#controls`. Either makes it a submit
  button and changes the form's default button (C6).
- **Crop enabled in the HTML.** It starts `disabled`; `syncMake` enables it at the end of `showEditor`.
- **The blob URL after `ask("load")`.** The transfer detaches `bytes` (M32, 26 rows).
- **`cropDispatch` planning on every action.** It bumps the generation and plans only when `crop` changed, not
  on `drag-start` or `drag-end` (K4, D2).
- **`showFit` simplified back to an unconditional `hidden` write** (A2, M28).
- **The ratio read from `#preview`.** It is hidden in crop mode, and below the photo's size its natural size is
  the copy's (M2).
- **A sequence check on the live plans.** Don't add one (M13, rule 4).
- **H14's speed bound is part of the row.** If the PNG make takes 200 ms or more, the row fails with a message
  saying the window wasn't tested. **Don't relax the bound.** If it fails that way on the Mac or on CI, stop and
  report the measured times. The orchestrator decides.
- **Trap 22.** Each of the 37 rows opens its own document through `openPhoto(which, label)`, which throws
  `Stop` unless `location.href`, `window.__renders === LOADED` and `#cli-size` are that photo's. D7 also reads
  `window.devicePixelRatio === 2`, and resets the override to 1 afterwards.
- **Trap 20.** O1–O4 each take a preset in both written orders. Don't drop one as redundant.

## Guardrails
- **What must not change:**
  - `recipe.js`, `worker.js`, `tests/ddphotos_parity.mjs` and `CHANGELOG.md`;
  - every Rust and wasm file, `.github/workflows/`, the `justfile` and `scripts/`;
  - H1–H21's code and literals, except H14's pass line gaining its time.

  Paste `git diff --stat origin/main...HEAD -- src tests/*.rs tests/ddphotos_parity.mjs .github justfile scripts
  CHANGELOG.md integrations/ddphotos/edit/recipe.js integrations/ddphotos/edit/worker.js`. It must be empty. The
  files you change are the spec's `## Outputs` list, plus the spec itself, and no more.
- **CI must not set `DDPHOTOS_EDIT_DIR`.** Read the `ddphotos-parity` log and quote its two summary lines (parity
  and page): neither may say `OVERRIDDEN`.
- No version bump, no release, no tag.
- Don't edit the spec's timeline or STAGE-060. The orchestrator and the ship session keep them.
- **Every commit uses `git commit -s`** and ends with
  `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`. The DCO check fails a PR that has an unsigned
  commit.
- **Never poll CI, and never write your own wait loop.** After a push you need CI for, run
  `gh pr checks <PR> --watch` once, in the background. When it exits, take one snapshot of every leg at the PR's
  head SHA. If it exits with legs still pending, say so; don't call that green.
- **Rebase onto `main` before each push,** in its own call, and redo the overlap check after each rebase.
- **Shell traps:**
  - A piped command reports the **pipe's** exit code, so redirect output and read `$?`.
  - zsh doesn't word-split unquoted parameters, and `${H}:` needs braces.
  - macOS has no `timeout(1)`.
  - Use `/usr/bin/grep`, `/bin/ls` and `/usr/bin/git` for anything you count.
- **Shared state:**
  - Never share a `CARGO_TARGET_DIR` with another session, and delete yours when you're done.
  - Write scratch files only in your session's scratchpad.
  - Don't leave PR-body files behind.
- **Never drive the maintainer's browser.** The page check starts its own headless Chrome, profile under
  `TMPDIR`.
- **Budget ~110 exchanges.** If you're past budget with everything green, stop and report what's left.

## When you finish
1. **Fill in `## Build Completion`:**
   - every file, from `git diff --name-only origin/main...HEAD`, not from memory, each with a phrase on what
     changed. Give the count, and say whether it includes the spec;
   - the red baseline through the override, quoted;
   - every AC, one line each: met, or not and why. Tick the met ones (`- [x]`);
   - the `disabled =` grep;
   - the `ddphotos-page` last line, the delayed-body run with its two timings, the parity summary, the
     self-test's PASS count and the demo smoke;
   - H14's measured make time and the page check's total time, Mac and CI;
   - every mutation row: the edit you applied, and its red set against the spec's, with every mismatch called
     out;
   - the CI legs, with `ddphotos-parity`'s two summary lines;
   - the overlap check after your last rebase;
   - the temp folders: the system `ddphotos-*` count before and after, and the space you freed, per item;
   - the build-phase reflection: write each answer, and name any design call that turned out wrong.
   - **Before your last push,** check that the spec has no `— <answer>` left in Build Completion and no
     unticked AC that you met.
2. **Measure your own cost at your last turn, after the last push.**
   - Your transcript is a JSONL under `~/.claude/projects/<slug>/`, where `<slug>` is your working directory's
     absolute path with every `/`, `.` and `_` replaced by `-`.
   - **Find it by its content, not by which file is newest:**
     `/usr/bin/grep -l "SPEC-167 — BUILD prompt" ~/.claude/projects/<slug>/*.jsonl`.
   - **Dedup by `.message.id`.** Take the input and both cache counts once per id, and the **MAX**
     `output_tokens`. Include any `subagents/` transcripts.
   - **Price** at the model in `.message.model`: Sonnet is $3/$15 per MTok, Opus $5/$25. cache_creation costs
     ×1.25 the input rate, and cache_read ×0.10.
   - Append a `build` entry to `cost.sessions` with `tokens_total`, a `tokens_breakdown`, `estimated_usd` and
     the rate anchors.
3. **Advance, and leave the PR as a draft.**
   - Run `just advance-cycle SPEC-167 verify`, then commit, then push, each in its own call.
   - ⛔ The PR stays a **draft**. A separate verify session approves it, and the orchestrator marks it ready.
     Never mark it ready yourself.
   - Title: `feat(ddphotos): crop on the edit page with a drag box (SPEC-167)`.
   - Body, per AGENTS §13:
     - a summary: the edit page gets a Crop button with a box you drag, resize, set from a preset or move with
       the keys; the size line updates as you go; Done shows the finished preview; Make is off while cropping,
       and Crop while a copy is made; a plan for a form that changed in flight is never drawn;
     - the spec metadata;
     - the decisions referenced: DEC-112, DEC-118, DEC-119 and DEC-120 (amended, rule 4);
     - the constraints checked;
     - new decisions: none;
     - breaking: none;
     - the Claude Code footer at the end.

## Report back (your final message — it is pasted to the orchestrator)
First line: `SPEC-167 build: draft PR #NNN at <head SHA> — CI <green | red: legs | pending>`. Then, briefly, as
plain lists:
- the red baseline through the override;
- AC completion as a count, plus any AC not met;
- the `ddphotos-page` last line, the delayed-body timings, the parity summary, the self-test count and the demo
  smoke;
- H14's make time and the page check's total time, Mac and CI;
- each mutation's red set against the spec's, any edit that differed from the quoted one, and every cell that
  turned out wrong;
- the `disabled =` grep, in one line;
- the CI legs, with `ddphotos-parity`'s two summary lines, neither saying `OVERRIDDEN`;
- the overlap check after your last rebase;
- the files changed, against the spec's `## Outputs`, and the empty `git diff --stat` for the paths that must
  not change;
- the temp folders: the system `ddphotos-*` count before and after, and the space freed per item;
- every push: landed (ls-remote) or refused, with the exact command if refused;
- any design call that turned out wrong, and any finding outside the spec;
- your measured cost: input, cache_creation, cache_read, output, total tokens and dollars, each on its own line.
