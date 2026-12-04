# SPEC-168 — FRAME prompt: make H14 hold on CI

Cycle: **frame**. Fresh CLI session, own worktree, **Opus**:

```
just wt docs/spec-168-frame -- --model opus
```

**Reserved: SPEC-168.** The highest spec id on `main` is SPEC-167. Before you allocate, confirm
SPEC-168 is unused:

```
for b in $(git for-each-ref --format='%(refname)' refs/heads refs/remotes); do /usr/bin/git grep -l 'SPEC-168' "$b" -- . ; done
```

The expected hits are this prompt, STAGE-060's reservation line and `prompts/SPEC-167-frame.md`,
which names the id only as an example. If a spec file or another reservation uses SPEC-168, stop and
report, and don't pick another number. If you recommend a DEC, it takes the next free id on `main`;
recommend its content, don't write it.

Your item is the STAGE-060 Spec Backlog entry "**Make H14 hold on CI.**" Read it in full. Touch no
other item except as this prompt says.

## The problem
`tests/ddphotos_page.mjs`'s row H14, "a copy that lands inside the debounce is not shown", fails
when the make takes 200 ms or more. It measures `took`: from the page posting `make` (the
`afterPost` hook's `window.__hookAt`) to the first `window.__states` record after it that reads
`idle+enabled`, which `makeCopy`'s `finally` writes. So `took` is the worker's PNG encode at 400 px,
plus the round trip, plus the main thread.

The bound is not arbitrary. The row changes the size as the make begins; the page's debounce runs
that preview 200 ms later. If the copy's reply lands first, the row tests "a reply for a form no
longer on screen is dropped" inside the debounce window. If it lands later, the debounced preview has
already run, and the row tests a different order. The time check is the row's guard that it hit the
window it names (a harness that exercises nothing reports green).

What it read:
- **The Mac:** 102–126 ms over about 20 runs (SPEC-167's build and verify).
- **CI, the `ddphotos page parity` job on `ubuntu-latest`:** 234 ms (PR #277's first run), 241 ms
  (#277 at `29f706c6`), 241 ms (#278, a `Cargo.lock`-only PR, so `main`'s own code), 181 ms (#277 at
  `19314987`) and 143 ms (`main` at `9d43738a`, run 47143145600). Three of five red.

So the page leg fails at random on any PR. SPEC-166 named a smaller copy as the fallback; verify
suggested measuring the encode first, and asserting order rather than time.

## Questions this frame must answer
1. **Where does the time go on CI?** Split `took` into the worker's own encode time (the `make`
   reply's `r.ms`, if the worker reports one; read `worker.js` and `makeCopy` to find out), the
   round trip and the main thread. Do it on the Mac first, then on CI (see "The CI probe").
2. **What does H14 have to prove?** Read H12, H13, H14, H20 and the stale-reply rows around them,
   DEC-120 rules 1 and 5, and SPEC-166's design for H14. Say exactly which ordering H14 alone covers
   that no other row does. If another row already covers it, say whether H14 should stay.
3. **The candidate fixes.** Drive each on a scratch copy of the harness (never the working file),
   against `main`'s page, and give each a measured margin on the Mac and on CI:
   - **(a) A smaller copy.** The size and format at which the encode is far under 200 ms on CI, for
     example PNG or JPEG at 100 px. Does the row still test the same window? Is the guard still
     asserted?
   - **(b) Assert order, not time.** Replace "took under 200 ms" with "the reply landed before the
     debounced preview was posted" (the render or plan counters, or `__states`). Does that keep the
     guard, or does it only rename the flake? On a slow runner the order flips anyway; say what the
     row then reports.
   - **(c) Hold the preview, not the clock.** A harness hook that keeps the debounced preview from
     posting until the make reply has landed, so the order is fixed whatever the runner's speed. Say
     whether this still tests the page (the page's own timer and generation), or only the harness.
     Driving it may need `Page.addScriptToEvaluateOnNewDocument`; keep it to H14's document.
   - **(d) Anything else** the code suggests, such as reading the debounce constant rather than
     typing 200.
   Recommend one, and say why the others lose.
4. **Other wall-clock bounds.** Sweep `tests/ddphotos_page.mjs` and `tests/ddphotos_parity.mjs` for
   every assertion on elapsed time, a `setTimeout` race or a fixed wait (`/usr/bin/grep -n` for `ms`,
   `took`, `Date.now`, `performance.now`, `setTimeout`, `200`). For each, say whether CI's slower
   runner could flip it, from the CI logs. List the grep and its count (its scope is a claim too).
5. **The negative control.** Whatever the fix, the row must still go red on the bug it guards. Re-drive
   SPEC-166's mutant for H14 (its mutation table names it) against the fix, through
   `DDPHOTOS_EDIT_DIR`, and quote the red line. Then drive the fix's own failure mode: a copy slow
   enough to land after the preview (for (a), force a large size). Quote what the row says.

## The CI probe
The time split on CI can't be measured locally. You may push **one probe branch** to measure it:
- Branch `probe/spec-168-h14-timing` from `main`. The only change: in `tests/ddphotos_page.mjs`, log
  H14's parts (`r.ms` if available, `took`, and the timestamps you need) on every run, and optionally
  run H14's scenario 10 times in a loop, logging each. Change nothing else, no page file, no workflow.
- Open it as a **draft** PR titled `probe(SPEC-168): H14 timing on CI — DO NOT MERGE`, with a body
  saying it will be closed unmerged.
- Run `gh pr checks <N> --watch` once, in the background. Never poll, and never write your own wait
  loop. When it exits, read the `ddphotos page parity` job's log once, and paste the timing lines.
- Then `gh pr close <N> --delete-branch`. Confirm with `git ls-remote --heads origin
  probe/spec-168-h14-timing` that the branch is gone.
- Commits use `git commit -s`, with the trailer `Co-Authored-By: Claude Opus 5.5
  <noreply@anthropic.com>`. Push in its own plain tool call, with nothing chained or piped. On a
  refusal, stop and report the exact command.
- If the probe needs a second round, push one more commit to the same branch; at most two CI runs.

## Settled; don't re-open
- **The page's behaviour** (DEC-120): a copy for a form no longer on screen is never shown, and the
  debounce stays at 200 ms. This is a test fix, not a page change. If the evidence says the page must
  change, stop and say so as a maintainer question.
- **The page check's other rows**, and the scrollbar ruling of 2026-12-03 (hidden scrollbars,
  `clientWidth === 1200`).
- **H14 stays a required part of the page leg.** Skipping it on CI, or retrying it until it passes,
  is not a fix. Say so if you find no other way, as a maintainer question.

## Rules every frame session follows
**You are the frame cycle only.** Your job is a go/no-go plus a correctly sized, correctly scoped spec
stub. You don't write acceptance criteria, failing tests, Implementation Context or any DEC.

The maintainer will paste this prompt into a fresh CLI session and paste your final message back to
the orchestrator, so your final message must stand on its own. **Write it as plain lists, not
box-drawn tables.**

### Step 0 — get onto current `main`
Run `git fetch origin`, then `git checkout --detach origin/main`. If `git status` shows you are in
the maintainer's main checkout rather than a worktree, stop and say so.

### Read first
1. `/AGENTS.md`: §2 sizing, §8 cycles, §10 backlog, §13 git, §15 and §16 habit 6 (no CI wait loops).
2. STAGE-060
   (`projects/PROJ-017-geometry-as-recipe-steps/stages/STAGE-060-ddphotos-edit-page-crops-and-straightens.md`):
   your item and its `**Count:**` line.
3. `projects/PROJ-011-surface-reach-and-predictability/HANDOFF.md`, "Traps this wave paid for",
   especially 12–14 and 22.
4. DEC-120.
5. SPEC-166 and SPEC-167 in `specs/done/`: H14's design, the mutation tables, Build Completion and
   the ship reflections (SPEC-167's proposes "no time bound on a CPU encode on a shared runner
   without a measured margin there").
6. `tests/ddphotos_page.mjs` (H12–H14, H20, `afterPost`, `WATCH`, `__states`, `settle`),
   `integrations/ddphotos/edit/edit.js` (`makeCopy`, `schedulePreview`, the debounce) and
   `integrations/ddphotos/edit/worker.js` (`make`).
7. The CI logs. Find the page leg's runs with `gh run list --workflow CI --limit 30` and read the
   `ddphotos page parity` job's H14 line in each run you can find, beyond the five above.

### Temp folders and build dirs
- Before your first harness run, count the system temp folder's `ddphotos-*` folders and their size,
  with `/bin/ls -d "$(getconf DARWIN_USER_TEMP_DIR)"ddphotos-*`. Don't delete any of them.
- Run every harness command with `TMPDIR` set to a folder in your scratchpad that already exists, and
  confirm the folders landed there. Empty it after each run you've read.
- Use your own `CARGO_TARGET_DIR` in the scratchpad, never shared, and delete it at the end, measuring
  it first.
- Report both `ddphotos-*` counts and the space you freed.

### Allocate the id
Run `just new-spec "Make H14 hold on CI" STAGE-060 PROJ-017`.
- If it gives anything other than SPEC-168, `git mv` the spec and its timeline to SPEC-168, and fix
  the id inside both.
- Then run `just advance-cycle SPEC-168 frame`.

### What to write into the stub
- **Front matter:** `type`, `priority` and `complexity` (your sizing); `value_link`; `references`:
  DEC-120, SPEC-166, SPEC-167; `cycle: frame`.
- **`## Context` and `## Goal`:** what fails today and what holds when this ships.
- **A `## Frame` section directly after `## Goal`:** the verdict; the time split (Mac and CI, pasted
  from runs); what H14 proves; each candidate fix with its measured margin; the recommendation; the
  other wall-clock bounds; the negative controls with their red lines; sizing; scope in and out; the
  rough build file list; the open maintainer questions, each with your recommendation.
- **`### Out of scope (for this spec specifically)`**, filled from your scope boundary.
- Leave Acceptance Criteria, Failing Tests and Implementation Context as template placeholders.
- **The timeline:** mark **frame** `[x]` with a 2–4 line summary. Add `[ ]` lines for design
  (`prompts/SPEC-168-design.md`), build, verify and ship. If the fix is small enough that design and
  build could be one cycle, say so as a maintainer question; don't merge the cycles yourself.

### Landing the frame
Frame commits go to `main` directly (AGENTS §13), with no PR.
1. On **go**, run `just advance-cycle SPEC-168 design`. On no-go, leave `cycle: frame`.
2. In STAGE-060's backlog, change your item's `- [ ] (not yet written)` marker to
   `- [ ] **SPEC-168** (framed <date>)`.
   - File any out-of-spec finding as a new `- [ ] (not yet written)` entry in the stage it belongs to,
     or in `guidance/ideas.yaml` if it has no stage (AGENTS §10).
   - Update the `**Count:**` line with greps you've just run, and show them. Today it reads
     `8 resolved (7 shipped specs, 1 folded) / 0 active / 4 pending`. Expect
     `8 resolved (7 shipped specs, 1 folded) / 1 active / 3 pending`.
3. Commit with `git commit -s`. **The DCO sign-off is mandatory.** Use the message
   `docs(SPEC-168): frame making H14 hold on CI`, with the trailer
   `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.
4. **Push in separate tool calls.** Never chain the commit, the rebase and the push into one command,
   and never pipe a push through `tail` or `head`.
   1. Run `git fetch origin`, then `git rebase origin/main`. You push only to `main` here, so the
      rebase is safe.
   2. Run `git push origin HEAD:main` on its own, with nothing before or after it. On a reject for
      being behind, repeat step 1 and then this step.
   3. A "Changes must be made through a pull request" notice can still mean the push landed. Check
      with `git ls-remote origin refs/heads/main`.
   4. ⛔ **If a permission check refuses the push, stop and report.** Name the commits and the
      command for the maintainer. Don't retry it in another form, and don't claim the push happened.
5. Read back what you pushed: `git show --stat HEAD` and the STAGE-060 diff.

### Guardrails
- ⛔ No code or test change on `main`, no DEC, no version bump, no tag, no CHANGELOG edit. The only
  code that leaves your scratchpad is the probe branch, which is closed unmerged.
- Don't move or close any other STAGE-060 entry, and don't change STAGE-060's status.
- **Never drive the maintainer's browser.** A headless Chrome you start yourself is fine.
- Never share a `CARGO_TARGET_DIR`.
- Don't run `decisions-audit`: it takes over 3 minutes.
- **Shell traps:** a piped command reports the pipe's exit code, so redirect output and read `$?`;
  zsh doesn't word-split unquoted parameters; brace `${R}:`; macOS has no `timeout(1)`.
- `rtk` can truncate `grep` and `git log`, so use `/usr/bin/grep` and `/usr/bin/git` for anything you
  count.
- Keep scratch files in your session's scratchpad, never in `~`, `/tmp` or the system temp folder.
- **Budget ~50 exchanges.**

### Measure your own cost
Your transcript is a JSONL under `~/.claude/projects/<slug>/`. `<slug>` is your working directory's
absolute path with every `/`, `.` and `_` replaced by `-`. Your first message is a short paste line,
so find the transcript by your worktree's slug (`docs-spec-168-frame`), and confirm it contains
`SPEC-168 — FRAME prompt`.
- ⚠ **Dedup by `.message.id`.** Take the input and both cache counts once per id, and the **MAX**
  `output_tokens`. Include any subagent transcripts under the session's `subagents/` folder.
- **Price** at `.message.model`: Opus $5/$25 per MTok, Sonnet $3/$15. cache_creation is ×1.25 the
  input rate, and cache_read ×0.10.
- Measure at your last turn, **after** the push. Append a `frame` entry to the spec's `cost.sessions`
  in a final small commit, pushed the same way.

### Report back (your final message — it is pasted to the orchestrator)
Plain lists only. The first line is `SPEC-168 frame: GO | NO-GO`, then the commit SHA on `main`.
Then, short:
- the time split on the Mac and on CI, with the pasted lines;
- the probe PR's number, its CI run, and confirmation it is closed and its branch deleted;
- what H14 alone proves;
- each candidate fix with its margin, and the recommendation;
- the other wall-clock bounds you found, with the grep and its count;
- the negative controls, with their red lines;
- size and why, scope in and out;
- the rough build file list;
- maintainer questions, each with your recommendation;
- any out-of-spec findings, and where you filed them;
- the `ddphotos-*` counts before and after, and the space freed;
- any push that was refused, with its exact command;
- your cost: input, cache_creation, cache_read, output, total tokens and dollars, each on its own
  line.
