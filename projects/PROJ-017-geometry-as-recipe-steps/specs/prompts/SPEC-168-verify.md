# SPEC-168 — VERIFY prompt: make H14 hold on CI

Cycle: **verify**. Run it in a fresh CLI session, in its own worktree, on **Opus**. The session is
**read-only**. You didn't frame, design or build SPEC-168. Your job is to find what the build's own
evidence can't show. A green CI and 10 met ACs are claims until you drive them.

```
just wt verify/spec-168 -- --model opus
```

Put the worktree on the PR's code. The fresh branch has nothing on it to lose:
```
git fetch origin test/spec-168-h14-order-guard:refs/remotes/origin/test/spec-168-h14-order-guard
git reset --hard origin/test/spec-168-h14-order-guard
```

When this was written, draft PR #281's head was `12175c44`, a spec-only commit on top of the code
commit `dee926af`. The orchestrator read the checks at `12175c44`: everything passed except
`build / test / clippy / fmt (windows-latest)`, still pending. Record the SHA you verify.

The maintainer pastes your final message back to the orchestrator, so it must stand on its own.
**Write it as plain lists, not box-drawn tables.**

⛔ **Don't merge PR #281 until this verify has reported.**

## What the build claims
- **ACs:** 10 of 10 met, ticked in the spec.
- **Diff:** `tests/ddphotos_page.mjs` +52 −16 in two hunks: the `ORDER` script and `replyBeforePlan()`
  after `WATCH`, and H14's comment and block. The spec says "about 50"; the build says the 2 extra lines
  are the blank line before H20, which the paste ate and it restored.
- **Mac:** `ddphotos-page: 58 rows, 0 failed`; H14 "(the reply landed 186 ms before the debounced
  preview's plan; the make took 15 ms)". Behind the 1,500 ms delayed body (headers 9 ms, body 1517 ms):
  58/0, H14 186/16.
- **CI** at `dee926af` (run 47395362860, job 145259472712): H14 margin 178 ms, make 22 ms, 58/0. The
  second CI run, at `12175c44` (run 47397149085), wasn't read by the build. Its page job passed.
- **Mutants**, all matching the spec's table: M7b 7 red (H14, H20, H16, H17, C4, H22, H23); HL H14 only
  (+869 / +202 ms); HGL under M7b H14 PASS with six red; HW H14 only (+11 / +0 ms); HP H14 only; HN stops
  at row 13. Each copy checked with `cmp` and a byte count before its run.
- **Deviation:** `just ddphotos-page` fixes its own target dir, so the build ran its wasm-build step
  with a scratch target and then the same `node` command.
- **Cost:** the spec's entry says $1.69, measured before its own cost commit; the build's report says
  $1.86 at its last turn. Ship re-prices it.

## Gaps the orchestrator saw
Check each one and classify it. Don't fix any of them.
- **`WATCH` is gone from H14.** The old block ran `read(WATCH)` before `afterPost`; the new one runs
  `read(ORDER)` instead. The orchestrator read `dropped()` and `settle()` and found neither reads
  `window.__states`. Confirm that, and say whether anything else H14 asserts depended on `WATCH`
  (Make's state sequence, for example). If a check went vacuous, say which.
- **`ORDER`'s reach.** It's installed with `read()` (a one-off evaluate), not
  `Page.addScriptToEvaluateOnNewDocument`, so it should die with H14's document. Prove it: the rows
  after H14 must not see `window.__posts`, and their `postMessage` must be the counter's wrapper only.
  Say how you checked.
- **The reply listener.** It's added on the **first post after `ORDER` is installed**, which is Make's
  own plan. Confirm from `makeCopy` that this post always comes before the make, and that the listener
  sees the make's reply with the same `id`. What happens if the worker replies without an `id`
  (`e.data?.id` is undefined)? Could `replies.find((r) => r.id === make.id)` match the wrong reply?
- **"The first plan after the make" is the debounced preview's plan.** The design argues it by order.
  Read `makeCopy`, `schedulePreview` and `runPreview`, and say whether any other `plan` can be posted
  between the make and the debounced preview (a second Make, a live plan, Done). Drive one if you can.
- **The pass line under HGL printed "undefined"** for both numbers, because that mutant drops the guard
  from `problem` but not from the pass text. Can the **real** row ever pass and print `undefined`? Read
  `replyBeforePlan()`'s return paths.
- **The margin's headroom.** CI read 172–178 ms (frame probe) and 178 ms (build). What slowdown would
  flip it? Is a margin under 100 ms reported anywhere automatically, or only by a human reading the line?
- **The second CI run.** Read H14's line from run 47397149085 (`gh run view 47397149085 --log`, the
  `ddphotos page parity` job) and windows-latest's result, once.

## ⛔ Read-only, and the PR stays a draft
- No merge, no `gh pr ready`, no commits, no pushes, no CI reruns. Report; don't fix.
- **You push nothing.** If you find yourself about to run `git push`, stop. A refused or attempted
  push is a deviation to report, not something to retry or work around.
- Run every mutation on a scratch copy: page mutants through `DDPHOTOS_EDIT_DIR`, harness mutants in
  the scratch layout the spec's Notes describe. Never edit the working files.
  - Show `git status --porcelain` empty after each run.
  - Check each copy differs (`cmp` and a byte count) **before** you read its run. Write edit JSON from
    Python, not zsh `echo`.
- **Never drive the maintainer's browser.** The page check starts its own headless Chrome.

## Temp folders
- Before the first run, count the system temp folder's `ddphotos-*` folders and their size, with
  `/bin/ls -d "$(getconf DARWIN_USER_TEMP_DIR)"ddphotos-*`. Delete none of them. The build counted 0.
- Run every harness with `TMPDIR` set to a folder in your scratchpad that already exists, and confirm
  the folders land there. Empty it after each run you've read.
- At the end, count again and report both counts and the space freed.

## Read first
1. The spec on the PR branch, in full:
   `projects/PROJ-017-geometry-as-recipe-steps/specs/SPEC-168-make-h14-hold-on-ci.md` — the Frame and
   its rulings, the Design (the six calls, the code, the coverage map, the mutation table), the ACs,
   the Failing Tests, the Notes and Build Completion.
2. DEC-120.
3. `projects/PROJ-011-surface-reach-and-predictability/HANDOFF.md`: traps 12–14, 19 and 22.
4. AGENTS §15: a bound or "can't happen" is a claim until its worst input is driven, and every finding
   is classified.

## Check, in order
1. **Scope.** `git diff --name-only origin/main...HEAD` against `## Outputs`: only
   `tests/ddphotos_page.mjs` and the spec (and its timeline, if touched). Every page file,
   `tests/ddphotos_parity.mjs`, `scripts/`, `.github/`, the `justfile` and every DEC have an empty
   diff. Every commit is signed off; the PR merges cleanly onto current `main`. Run
   `gh pr list --state open --json number,files` once.
2. **The paste.** Compare the two hunks with the spec's two code blocks: any difference other than the
   restored blank line is a deviation. Confirm every other row's name and literal is byte-identical to
   `main`.
3. **The guard, adversarially.** Drive on scratch copies, each quoting H14's line:
   - the real row 20 times in a loop on the Mac: the margin and make-time range;
   - a slow copy at a few sizes on W and T (for example T at 1600 px, W at 800 and 1600) to find where
     the order flips, and confirm the row says so each time;
   - the worker's reply delayed in the harness by a fixed amount (for example 150, 190, 210 ms), to
     show the guard flips at the debounce and not elsewhere;
   - the gaps above (`ORDER`'s reach, the listener, "the first plan").
   Report what you drove as a sample, not a bound.
4. **The mutants.** Re-drive M7, M7b, M7e, HL, HGL, HW, HP and HN with the spec's quoted edits, and
   compare each red set with the spec's table. Add one of your own the design didn't drive: for
   example, `replyBeforePlan()` reading the **last** plan instead of the first, or the listener added
   after the make instead of before. Say what it shows.
5. **The page check, driven by you.** `just ddphotos-page` (or its `node` command with your own
   target dir), output redirected, `$?` read; quote the last line and H14's line. Run it once behind
   the 1,500 ms delayed body.
6. **The parity harness.** Run `just ddphotos-parity` once; quote the summary line.
7. **Comments.** `/usr/bin/grep -n -E 'SPEC-|STAGE-|DEC-|PROJ-'` over every added line. Read the new
   comments for any that describe history rather than code, or that state a number the code doesn't
   assert ("a few tens of milliseconds").
8. **CI.** Run `gh pr checks 281` once at the head. Name any leg still pending. Read the page job's log
   from each run once, and paste H14's line from each.

## Classify every finding (AGENTS §15)
Give each punch item and optional cleanup one of these kinds:
- **wording:** a doc, comment, spec cell or table cell that misstates what the code already does;
- **assert:** a missing or loose assertion, where the behaviour is already right;
- **claim:** a fix that would change what a doc or test claims is true, or how the code behaves.

Only a **claim** needs a re-verify after its punch list. For every bound, count or "can't happen" in
the spec, say whether it was driven, by whom, and over what range ("172–178 ms on CI", "the first plan
after the make is the debounced preview's", "`ORDER` dies with H14's document").

## Guardrails
- A piped command reports the pipe's exit code, so redirect output and read `$?`.
- zsh doesn't word-split unquoted parameters, and `${H}:` needs braces. macOS has no `timeout(1)`.
- Use `/usr/bin/grep`, `/bin/ls` and `/usr/bin/git` for anything you count.
- Never share a `CARGO_TARGET_DIR` with another session; delete yours at the end, measuring it first.
- **Never poll CI, and never write your own wait loop.**
- Write scratch files only in your session's scratchpad. Leave the tree clean.
- **Budget ~60 exchanges.**

## Measure your own cost
Your transcript is a JSONL under `~/.claude/projects/<slug>/`, where `<slug>` is your working
directory's absolute path with every `/`, `.` and `_` replaced by `-`. Your first message is a short
paste line, so find it by your worktree's slug (`verify-spec-168`), and confirm it contains
`SPEC-168 — VERIFY prompt`.
- Dedup by `.message.id`: the input and both cache counts once per id, and the **MAX**
  `output_tokens`. Include any subagent transcripts.
- Price at Opus: $5 per MTok input and $25 output, cache_creation ×1.25 and cache_read ×0.10. Measure
  at your last turn. You're read-only, so report the numbers; ship writes them into `cost.sessions`.

## Report back (your final message — it is pasted to the orchestrator)
Plain lists only. The first line is exactly one of:
- `✅ APPROVED — merge PR #281 at commit <SHA>.`
- `⚠ PUNCH LIST — PR #281 at <SHA> needs: <one-line summary>.`
- `❌ REJECTED — <reason>.`

Then:
- items 1–8, one or two lines each, with the evidence;
- the seven gaps the orchestrator saw, each with its kind;
- the punch items, numbered, each with its kind, its evidence, the fix you'd expect, and whether it
  lands on the PR or on `main`;
- optional cleanups, listed separately, each with its kind;
- the mutation-table cells ship should correct, one line each;
- out-of-spec findings, each with where it belongs (a stage entry or `guidance/ideas.yaml`);
- the system temp folder's `ddphotos-*` counts before and after, and the space freed;
- your cost: input, cache_creation, cache_read, output, total tokens and dollars, each on its own line.
