# SPEC-165 — VERIFY prompt: the engine decides whether the page's watermark fits

Cycle: **verify**. Run it in a fresh CLI session, in its own worktree, on **Opus**. The session is
**read-only**. You didn't frame, design or build SPEC-165. Your job is to find what the build's own
evidence can't show. A green CI and 14 met ACs are claims until you drive them.

```
just wt verify/spec-165 -- --model opus
```

Put the worktree on the PR's code. The fresh branch has nothing on it to lose:
```
git fetch origin feat/spec-165-watermark-fit:refs/remotes/origin/feat/spec-165-watermark-fit
git reset --hard origin/feat/spec-165-watermark-fit
```

When this was written, draft PR #275's head was `c631e7c`, a docs-only commit on top of `2977a78`.
- The build reports all 17 non-skipped legs green at `2977a78`.
- At `c631e7c` the orchestrator saw CI still running: DCO, cost-audit, front-matter, cargo-deny and
  the wasm round-trip had passed.

Record the SHA you verify. The maintainer pastes your final message back to the orchestrator, so it
must stand on its own. **Write it as plain lists, not box-drawn tables.**

⛔ **Don't merge PR #275 until this verify has reported.**

## What the build claims
- **ACs:** 14 of 14 met, all ticked.
  - AC-9 (Make fails closed) had no row in the spec. The build added a check to H9 that clicks Make
    while it's stale and still enabled, plus a mutant M12 that turns it red.
- **The engine change:** `refusal_at(bw, bh)` holds the old `refusal` body. Only the line that read
  `img.width()`/`img.height()` became the parameters. No rule changes, and no new `pub`.
- **Parity, in both modes:** `16 table rows, 36 crop rows, 20 replay rows, 26 orientation rows, 2 alpha
  rows, 157 crop-mode rows, 15 fit rows; 0 row failures, 0 other failures, K=1 (cap 78)`. N1–N5
  pass, and R20 measures 67.84 dB.
- **Page:** `ddphotos-page: 11 rows, 0 failed`.
  - The build also ran it once against a delayed HTML body: headers at 8 ms, body at 1,513 ms.
- **Mutations:** all match the spec except two.
  - **M6** is also red on F1–F3, F5, F9, F12, F14, R18 and R19. The build blames its own control
    guard: under M6, the control's size, 6, isn't today's size, 10.
  - **M10** is also red because the preview is a blob, not the published photo.
  - M11 under cargo: `watermark_refusal_matches_native` fails at E2. The test stops at its first
    failure, so it doesn't reach E3–E5.
- **Slim wasm:** brotli 834,585 B on the Mac (+966 B) and 836,841 B on CI.
- **Scope:** the 13 files in `## Outputs` and the spec, plus `scripts/wasm-ci-check.sh` with its
  pinned counts (57 full, 55 slim). The build first broke the wasm round-trip leg, then the
  front-matter leg's `--self-test`, before fixing both.
- **Findings the build reported:**
  - `just decisions-audit` hung past two minutes, so the build stopped it and ran no audit.
  - It says the prompt file "is on this branch, not on main". That's wrong:
    `prompts/SPEC-165-build.md` has been on `main` since `e7150d2`. **Not a finding.**

## Gaps the orchestrator saw
Check each one and classify it. Don't fix any of them.
- **M6's extra reds.** Is the control guard right, so that M6's extra reds are real catches? Or is
  the guard a self-referential check (see the "self-referential control" lesson) that compares the
  plan with itself? Say what the spec's M6 cell should read.
- **M7c's H10 passes.** The spec doesn't say whether it should. Explain why it passes, and whether
  any row catches "Make enabled while blocked" other than H9.
- **`scripts/wasm-ci-check.sh` wasn't in `## Outputs`.** Say whether changing it was required by
  this spec, and whether DEC-119's `affected_scope` should name it.
- **`decisions-audit` hanging.** Run it on `main` and on the branch, each in the background with
  output redirected, and stop each after 3 minutes. Say whether the hang is on `main` too
  (pre-existing, so an idea) or comes from DEC-119 (a punch item). Watch the inline-array
  `affected_scope` trap (HANDOFF trap 7).

## ⛔ Read-only, and the PR stays a draft
- No merge, no `gh pr ready`, no commits, no pushes, no CI reruns. Report; don't fix.
- Run every mutation in a scratch `git worktree` under your scratchpad, with its own
  `CARGO_TARGET_DIR`, and restore it before you finish.
- **Never drive the maintainer's browser.** The page check starts its own headless Chrome.

## Temp folders and large files
- Before the first run, count the system temp folder's `ddphotos-*` folders and their size. Delete
  none of them: some belong to other sessions. The build counted 0.
- Run every harness and page-check command with `TMPDIR` set to a folder in your scratchpad. After
  the first run of each, confirm the folders landed there. Empty the folder after you've read each red
  run.
- The 6000×4016 and 4016×6000 originals, any venv and your target dirs live in the scratchpad only.
- At the end, count the system `ddphotos-*` folders again, and report both counts and the space you
  freed.

## Read first
1. The spec, on the PR branch, in full:
   `projects/PROJ-017-geometry-as-recipe-steps/specs/SPEC-165-the-watermark-s-fit-on-a-small-or-thin-crop.md`.
   - `## Frame`, its "Maintainer rulings (2026-11-28)", and `## Design`, including its corrections,
     the blocked state, the plan's shape, the export, the rows, the texts and the mutation table;
   - the ACs, the Failing Tests, the Notes and Build Completion.
2. DEC-119 on the branch. Then DEC-045, DEC-104, DEC-110 and DEC-118 on `main`.
3. `projects/PROJ-011-surface-reach-and-predictability/HANDOFF.md`: "Traps this wave paid for",
   especially 7, 11–14 and 19–22.
4. AGENTS §15: a bound or "can't happen" is a claim until its worst input is driven, and every finding
   is classified.

## Maintainer rulings the build had to honour
1. **When no size fits, Make is blocked.** If the watermark is on, the page never produces an unmarked
   copy, recipe or preview, and the message names the three ways out.
2. **The engine decides, through the wasm export.** No JS restates the 5 % cap, the fit check, the
   margin rule or glyph widths.
3. **One spec.**
4. **No readable floor.**
5. **Out of scope:** `MIN_CROP` stays 64, there's no crop DOM, and no engine rule changes.
6. No comment names a spec, stage, DEC or project id. DEC-119's own file is the exception.

## Check, in order
1. **Scope.**
   - Compare `git diff --name-only origin/main...HEAD` with `## Outputs`. Give the real count, and name
     every file outside the list.
   - Confirm `recipes/` and `CHANGELOG.md` have an empty diff.
   - Check that every commit is signed off, and that the PR merges cleanly onto current `main`.
   - Run `gh pr list --state open --json number,files` once.
2. **No rule change (AC-2).** Diff the old `refusal` body against `refusal_at` token for token. Only the
   size read may differ. Run every existing refusal test, and the lean `--no-default-features` build
   and clippy.
3. **The export, adversarially (AC-1, and `no-unwrap-on-recoverable-paths`).**
   - Check E1–E5 against native `apply`'s stderr yourself.
   - Then go past the table. Over a few hundred random cases, compare `watermarkRefusal` (real slim
     wasm, in Node) with native `apply` on a blank image of that size. Use texts of 1–120 characters,
     including non-Latin-1; sizes 1–200; every gravity the engine accepts; margins 0–64; and sizes down
     to 1×1. Give the agreement count and every mismatch.
   - Drive bad input: empty text, size 0, negative, `NaN`, `Infinity`, an unknown gravity, a bad
     colour, width or height 0, and `u32::MAX`. A panic in wasm aborts the page's engine, so each
     must return text or `undefined`, never throw a `RuntimeError`. Quote what each returns.
4. **The rule (AC-3, AC-4) against your own model.**
   - Write your own model of the descent **from the spec's `## Design` text**, never from
     `recipe.js`. It descends from `watermarkSize`'s ceiling down to 1, accepts a size only on both
     (outW, outH) and (max(1, outW−2), max(1, outH−2)), and blocks when none passes.
   - Use the real wasm export as your model's oracle. Compare it with `planEdit` over thousands of
     random edits on W, P, R, S and the thin photo T: every size, gravity, text and crop box down to
     64 px.
   - Check F1–F15 and R18–R20 against it.
   - Grep `recipe.js` for `0.05`, `5`, a margin comparison or an em table used by the new rule.
     Ruling 2 forbids each.
5. **The headroom claim.** DEC-119 says the CLI recipe on the original takes the mark the copy took,
   within DEC-118's bound.
   - Re-drive R18–R20 natively on the 3.75× originals, landscape and portrait.
   - Then try to break it: about 30 accepted edits at the edge, on a fractional original under 2× (for
     example 1.5×), landscape and portrait, where the copy's mark is accepted at the smallest headroom.
     Does the CLI ever refuse?
   - Report what you drove as a sample, not a bound.
6. **Ruling 1: no unmarked output, on every path.** Read `edit.js` and `worker.js` for any way to get
   a preview, a copy or a recipe without the mark while the watermark is on:
   - the 200 ms debounce racing Make;
   - a `plan` reply arriving after a newer form change. Does an old unblocked reply re-enable Make?
   - `#result` left showing from an earlier successful Make when a later edit blocks;
   - the published-photo preview being mistaken for a made copy;
   - a worker error during `plan`.

   Drive at least the race and the stale `#result` cases in headless Chrome, and quote what you saw.
7. **The page check, driven by you.**
   - Run `just ddphotos-page` (own `CARGO_TARGET_DIR`), redirect its output, read `$?`, and quote its
     last line.
   - Read H9–H11. Does each navigation go through `open()` (trap 22)? Does H9 assert all six facts of
     AC-7, plus the render count `{"load":1,"preview":1,"make":0}`?
   - Re-drive M7c, M7d, M9, M10 and the build's M12 with their quoted edits. Quote each red line.
8. **The parity harness and N5.**
   - Run `just ddphotos-parity` once in each mode. Redirect output, read `$?`, and quote both summary
     lines.
   - Confirm that `ctx.refuses` is the real wasm export and not a JS function (trap 19), and that
     `checkModules` pins the `worker.js` line.
   - Re-drive M1, M2, M3, M4 and M6 with their quoted edits, and read each red set off its run. Quote
     the first failure line.
9. **The fixture.** Regenerate `photo_thin.webp` from the README's formula with Pillow 12.3.0, and
   compare it with the committed file byte for byte. Check that it decodes natively as 64×1600.
10. **Nothing else changed (AC-11).** Diff `TABLE`, `CROP_TABLE`, R1–R17, the orientation and alpha
    rows, the 157 crop-mode rows, the golden texts and N1–N4 against `main`.
11. **Sentences and docs (AC-12, AC-13).**
    - Check the `#wm-capped` text, the `#make-blocked` text, the README's Watermark row and the
      `recipe.js` doc comments against the spec's quoted text.
    - Check DEC-119's content and `affected_scope` against the files the diff touches.
12. **Comments.** Run `/usr/bin/grep` for `SPEC-`, `STAGE-`, `DEC-` and `PROJ-` over every added line
    outside the spec and DEC-119. Also read the new comments for any that describe the spec's history
    rather than the code.
13. **CI.** Run `gh pr checks 275` once, at the head. Say whether every leg is green, and name any that
    are still pending. Read the `ddphotos-parity` log once, and quote its summary line, the H9–H11
    lines and the slim wasm size line.

## Classify every finding (AGENTS §15)
Give each punch item and optional cleanup one of these kinds:
- **wording:** a doc, comment, spec cell or table cell that misstates what the code already does;
- **assert:** a missing or loose assertion, where the behaviour is already right;
- **claim:** a fix that would change what a doc or test claims is true, or how the code behaves.

Only a **claim** needs a re-verify after its punch list.

For every bound, count or "can't happen" in the spec, say whether it was driven, by whom, and over
what range. Examples: "the CLI takes the copy's mark within DEC-118's bound", "no unmarked output while
the watermark is on", "the export never panics", "+966 B".

## Guardrails
- A piped command reports the pipe's exit code, so redirect output and read `$?`.
- zsh doesn't word-split unquoted parameters, and `${H}:` needs braces.
- macOS has no `timeout(1)`.
- Use `/usr/bin/grep` and `/usr/bin/git` for anything you count.
- Never share a `CARGO_TARGET_DIR` with another session.
- **Never poll CI, and never write your own wait loop.**
- Write scratch files only in your session's scratchpad. Delete the scratch target dirs, worktrees and
  originals, measuring them first, and say how much space that freed. Leave the tree clean.
- **Budget ~90 exchanges.**

## Measure your own cost
- Your transcript is a JSONL under `~/.claude/projects/<slug>/`. The `<slug>` is your working
  directory's absolute path with every `/`, `.` and `_` replaced by `-`.
- Find it by its content: `/usr/bin/grep -l "SPEC-165 — VERIFY prompt" ~/.claude/projects/<slug>/*.jsonl`.
- Dedup by `.message.id`. Take the input and both cache counts once per id, and the **MAX**
  `output_tokens`. Include any subagent transcripts.
- Price at Opus: $5 per MTok input and $25 output, with cache_creation at ×1.25 and cache_read at
  ×0.10. Measure at your last turn. You're read-only, so report the numbers; ship writes them into
  `cost.sessions`.

## Report back (your final message — it is pasted to the orchestrator)
Plain lists only, no box-drawn tables. The first line is exactly one of:
- `✅ APPROVED — merge PR #275 at commit <SHA>.`
- `⚠ PUNCH LIST — PR #275 at <SHA> needs: <one-line summary>.`
- `❌ REJECTED — <reason>.`

Then:
- items 1–13, one or two lines each, with the evidence;
- the four gaps the orchestrator saw, each with its kind;
- the punch items, numbered, each with its kind (wording / assert / claim), its evidence, the fix
  you'd expect, and whether it lands on the PR or on `main`;
- optional cleanups, listed separately, each with its kind;
- the mutation-table cells ship should correct, one line each;
- out-of-spec findings, each with where it belongs (a stage, or `guidance/ideas.yaml`);
- the system temp folder's `ddphotos-*` counts before and after, and the space freed;
- your cost: input, cache_creation, cache_read, output, total tokens and dollars, each on its own
  line.
