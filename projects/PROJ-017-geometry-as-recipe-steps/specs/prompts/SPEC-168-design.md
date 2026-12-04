# SPEC-168 — DESIGN prompt: make H14 hold on CI

Cycle: **design**. Fresh CLI session, own worktree, **Opus**:

```
just wt docs/spec-168-design -- --model opus
```

The spec is `projects/PROJ-017-geometry-as-recipe-steps/specs/SPEC-168-make-h14-hold-on-ci.md`, at
`cycle: design`. Its `## Frame` is done and ruled. Your job is the design: the exact H14 block the build
pastes, its acceptance criteria, its failing tests and its mutation table, each driven on a scratch
copy. The build is a Sonnet session that applies what you write; leave it no decision.

The maintainer will paste your final message back to the orchestrator, so it must stand on its own.
**Write it as plain lists, not box-drawn tables.**

## Rulings (settled — do not re-open)
From the spec's "Maintainer rulings (2026-12-04)":
1. **H14 runs on T at 400 px PNG** (a 16 × 400 copy), through real form options only.
2. **The guard is order, not time:** the copy's reply landed before the debounced preview's `plan` was
   posted. "The make took under 200 ms" goes. (c2), holding the page's timer, is the fallback and is
   not built.
3. **H14 stays** a required row of the page check.
4. A separate design cycle (this one), then a Sonnet build.

Also settled: no page file changes (`edit.js`, `worker.js`, `index.html`, `edit.css`, `recipe.js`);
DEC-120 is unchanged; the debounce stays at 200 ms; no other row changes; skipping or retrying H14 is
not a fix; the scrollbar ruling of 2026-12-03 stands.

## Your calls
Decide each, drive it, and write the result into the spec so the build has nothing left to choose.
1. **How the harness records the two times.** The frame suggests a reply listener and a post log next
   to `afterPost`, or `afterPost` extended. Pick one. Say what it adds to `COUNTER` or the injected
   script, and confirm it doesn't move any other row's literal (`LOADED`, the renders counts, the
   `__plans` counter).
2. **How H14 opens T.** It must prove a new document before its first poll (HANDOFF trap 22), the way
   `openPhoto` does for the crop rows: URL, a fresh counter, `#cli-size`, and `clientWidth === 1200`.
   Say whether H14 calls `openPhoto("T", …)` or a T variant of `openW`.
3. **The row's text.** The pass line and every fail message, exact. The frame's prototype printed
   `PASS H14 a copy that lands inside the debounce is not shown (the reply landed 190 ms before the debounced preview)`
   and, on a late reply, `…: the copy's reply landed at +904 ms, after the debounced preview's plan at +202 ms, so the row did not test the window before the preview's debounce`.
   SPEC-167's AC15 required H14 to print its make time on a pass. Say whether the pass line prints
   the make time, the margin, or both, and keep it to one line.
4. **What "the debounced preview's plan" is,** in the code. The size change that starts the window
   also schedules the preview; name the exact post the guard compares against, and make sure an
   earlier plan (Make's own) can't be mistaken for it.
5. **The comment above H14,** rewritten for T and the order guard. Plain, no spec, DEC or project id
   (rule from SPEC-167's rulings).
6. **Size of the build.** Say the model you recommend in `agents.implementer` (default
   `claude-sonnet-5-5`).

## Things in the frame to check before you build on them
Every claim below is the frame's. Re-drive each on your own scratch copy and paste what you got; where
yours differs, yours goes in the spec and you say so.
- **T's margin on the Mac:** took 12–23 ms, margin 180–190 ms, 5 of 5. Run at least 10.
- **M7b on T is red** (`const generation = previewSeq;`, both checks compare `previewSeq`), with the
  frame's message.
- **The guard turns a late reply red:** the row forced onto W at 1600 px PNG, on the page and under M7b.
- **The CI margin, 172–178 ms**, came from the probe PR #280 (closed). You can't re-run CI; quote it
  from the spec and the job log (`gh run view 47368496776 --log` for job 145164803330) and say that's
  its source.
- **"H14 is the only row that drives DEC-120 rule 1's window"** (the frame's "What H14 proves").
  Read H12, H13, H16, H17 and H20 yourself and say whether you agree.
- **Trap 22 on T:** confirm H14's new document check fails if the row is pointed at a stale document
  (for example, skip the navigation in a scratch copy).

## Tests: each one must be able to fail
- **The red-first evidence for the build.** The page is correct today, so the fixed row passes on it.
  Name what the build shows red before the change lands: the guard firing on a forced late reply, M7b
  on T, and today's row (W, `took < 200`) with its CI history. Give the exact commands and the expected
  first FAIL line for each.
- **Mutation table.** Drive every row through `DDPHOTOS_EDIT_DIR` (page mutants) or a scratch copy of
  the harness (harness mutants). Each cell: the edit, quoted; the expected red set, pasted from your
  run; or "green" with why. At least:
  - SPEC-166's page mutants that H14 catches today (read its mutation table in `specs/done/`: M7,
    M7b and any other with H14 in its red set). Compare each red set on the fixed harness with
    SPEC-166's, and say what moved.
  - **The guard removed** (harness), with a forced late reply: it must go green, which is why the
    guard exists.
  - **The guard compares against the wrong post** (for example Make's own plan, from your call 4).
  - **The row back on W** (harness), to show the margin it loses, as a measured number, not a red.
  - Apply each edit with a script that asserts it matched once, and show the copy differs from the
    original (`cmp` or a byte count) **before** you read its run. SPEC-167's M31 was an identical copy
    twice and was called "green"; that cell must not happen here.
- **The whole page check** on your prototype: `ddphotos-page: 58 rows, 0 failed`, with H14's new pass
  line. Run it once behind the 1,500 ms delayed-body proxy SPEC-167's design used (trap 22).

## Temp folders (set up before the first harness run)
- Before your first run, count the system temp folder's `ddphotos-*` folders and their size, with
  `/bin/ls -d "$(getconf DARWIN_USER_TEMP_DIR)"ddphotos-*`. Don't delete any of them.
- Run every harness command with `TMPDIR` set to a folder in your scratchpad that already exists, and
  confirm the folders landed there. Empty it after each run you've read.
- Report both counts and the space you freed.

## Rules every design session follows
**You are the design cycle only.** You write the spec's design, ACs, Failing Tests, Implementation
Context and Notes. You don't change code, tests or any DEC on `main`.

### Step 0 — get onto current `main`
Run `git fetch origin`, then `git checkout --detach origin/main`. If `git status` shows you are in the
maintainer's main checkout rather than a worktree, stop and say so.

### Read first
1. `/AGENTS.md`: §2, §8, §13, §15 and §16.
2. The spec in full, with its timeline.
3. `projects/PROJ-011-surface-reach-and-predictability/HANDOFF.md`, "Traps this wave paid for",
   especially 12–14, 19 and 22.
4. DEC-120.
5. SPEC-166 and SPEC-167 in `specs/done/`: H14's design, both mutation tables, both ship reflections.
6. `tests/ddphotos_page.mjs` in full around H12–H23, `afterPost`, `WATCH`, `COUNTER`, `__states`,
   `openW`, `openPhoto` and `settle`; `integrations/ddphotos/edit/edit.js` (`makeCopy`,
   `schedulePreview`, `runPreview`); `integrations/ddphotos/edit/worker.js` (`make`, `r.ms`).

### What to write into the spec
- `## Design`, after `## Frame`: your calls with their evidence; the H14 block exactly as the build
  pastes it (a fenced code block), with any helper; the mutation table.
- `## Inputs`, `## Outputs` (the files the build touches: `tests/ddphotos_page.mjs` and the spec;
  everything else listed as unchanged).
- `## Acceptance Criteria`, each naming the evidence that proves it. Include: H14 passes on the Mac
  and on CI with its margin printed; the guard is red on a late reply; M7b red on T; trap 22 holds;
  the other 57 rows unchanged; parity unchanged; no page file changed.
- `## Failing Tests`, `## Implementation Context` and `## Notes for the Implementer`.

### Landing the design
Design commits go straight to `main` (AGENTS §13), with no PR.
1. Run `just advance-cycle SPEC-168 build`.
2. Set `agents.implementer` to the model you recommend.
3. In STAGE-060's backlog, change SPEC-168's marker from `(framed 2026-12-04)` to
   `(designed <date>)`. Touch no other entry.
4. In the timeline, mark design `[x]` with a 2–4 line summary, and put `prompts/SPEC-168-build.md`
   on the build line.
5. Commit with `git commit -s`. **The DCO sign-off is mandatory.** Use the message
   `docs(SPEC-168): design making H14 hold on CI`, with the trailer
   `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.
6. **Push in separate tool calls.** Never chain the commit, the rebase and the push into one command,
   and never pipe a push through `tail` or `head`.
   1. Run `git fetch origin`, then `git rebase origin/main`. You push only to `main`, so the rebase is
      safe.
   2. Run `git push origin HEAD:main` on its own, with nothing before or after it. On a reject for
      being behind, repeat step 1 and then this step.
   3. A "Changes must be made through a pull request" notice can still mean the push landed. Check
      with `git ls-remote origin refs/heads/main`.
   4. ⛔ **If a permission check refuses the push, stop and report it.** Name the commits, and give
      the maintainer the exact command to run. Don't retry it in another form.
7. Read the commit back with `git show --stat HEAD`.

### Guardrails
- ⛔ **What you may change:** the spec, its timeline and the stage file. Nothing else. No pushed probe
  branch, no CI run, no DEC edit, no version bump, no tag, no CHANGELOG edit.
- **Never drive the maintainer's browser.** A headless Chrome you start yourself, with its profile in
  your scratchpad, is fine.
- Never share a `CARGO_TARGET_DIR`; use your own in the scratchpad and delete it at the end, measuring
  it first.
- Don't run `decisions-audit`: it takes over 3 minutes.
- **Shell traps:** a piped command reports the pipe's exit code, so redirect output and read `$?`;
  zsh doesn't word-split unquoted parameters; brace `${R}:`; macOS has no `timeout(1)`. Use
  `/usr/bin/grep`, `/bin/ls` and `/usr/bin/git` for anything you count.
- Keep scratch files in your session's scratchpad, never in `~`, `/tmp` or the system temp folder.
- **Budget ~50 exchanges.**

### Measure your own cost
Your transcript is a JSONL under `~/.claude/projects/<slug>/`. `<slug>` is your working directory's
absolute path with every `/`, `.` and `_` replaced by `-`. Your first message is a short paste line, so
find the transcript by your worktree's slug (`docs-spec-168-design`), and confirm it contains
`SPEC-168 — DESIGN prompt`.
- ⚠ **Dedup by `.message.id`.** Take the input and both cache counts once per id, and the **MAX**
  `output_tokens`. Include any subagent transcripts under the session's `subagents/` folder.
- **Price** at `.message.model`: Opus $5/$25 per MTok, Sonnet $3/$15. cache_creation is ×1.25 the
  input rate, and cache_read ×0.10.
- Measure at your last turn, **after** the push. Append a `design` entry to the spec's
  `cost.sessions` in a final small commit, pushed the same way.

### Report back (your final message — it is pasted to the orchestrator)
Plain lists only. The first line is `SPEC-168 design: DONE`, then the commit SHA on `main`. Then,
short:
- each of your six calls, with its evidence;
- each frame claim you re-drove, with your numbers, and any that differ;
- H14's new pass line and each fail message, exact;
- the mutation table: each cell's edit, red set or green with why, and that each copy differed;
- the red-first evidence the build must show, with its commands and expected lines;
- the whole page check's last line, plain and behind the delayed body;
- the ACs, one line each;
- what the build prompt must carry;
- the `ddphotos-*` counts before and after, and the space freed;
- any push that was refused, with its exact command;
- your cost: input, cache_creation, cache_read, output, total tokens and dollars, each on its own
  line.
