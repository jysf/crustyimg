# SPEC-169 — SHIP prompt: gate the slim wasm bundle's size

Cycle: **ship**. The work is:
- bookkeeping;
- the mutation table's new rows, from verify and the punch list;
- STAGE-060's size criterion, and DEC-066's note for the slim baseline;
- one idea in `guidance/ideas.yaml`;
- the reflection, and every session's cost.

Fresh CLI session, own worktree, Sonnet:

```
just wt docs/spec-169-ship -- --model sonnet
```

The maintainer will paste your final message back to the orchestrator, so it must stand on its own.
**Write it as plain lists, not box-drawn tables.**

## Step 0 — check the merge, then get onto current `main`
1. Run `git fetch origin && git checkout --detach origin/main`.
2. ⛔ **Go on only if all of these hold.** Otherwise, stop and report.
   - **PR #284 is merged** as `0ec037bf`, 2026-12-09 03:46 UTC, head `a97a1547`. Check with
     `gh pr view 284 --json state,mergeCommit,mergedAt,headRefOid`.
   - The punch list's last commit is `a97a1547`, so the merged head is the one the orchestrator
     checked. CI passed on it (run 48189085813).
   - **The timeline**
     (`projects/PROJ-017-geometry-as-recipe-steps/specs/SPEC-169-gate-the-slim-wasm-bundle-s-size-timeline.md`)
     has frame, design + build, build, verify and punch list ticked `[x]`, and ship `[ ]`.
3. Confirm the work is on `main`: `scripts/wasm-slim-gate.mjs` exists and has `function reasons`;
   `scripts/lib/wasm-artifact.mjs` has `WASM_SLIM_BROTLI_BASELINE = 836_841`; `ci.yml` has a step named
   `Slim wasm size gate`; the `justfile` runs `scripts/wasm-slim-gate.mjs pkg-slim` in
   `ddphotos-edit-install`. Quote each with `/usr/bin/grep -n`.

## Read first
- `/AGENTS.md` §4 (cost), §13 (ship bookkeeping lands on `main`) and §15 "During ship". §15 gained
  rules from PR #282 on 2026-12-08, before this spec's design: read them as they stand.
- **The spec in full** (`projects/PROJ-017-geometry-as-recipe-steps/specs/SPEC-169-gate-the-slim-wasm-bundle-s-size.md`):
  the Frame with its "Maintainer rulings (2026-12-08)", the Design (D1–D8), the ACs, Build Completion
  with its punch-list block and reflection, the cost block.
- **The timeline**, all of it.
- **STAGE-060** (`projects/PROJ-017-geometry-as-recipe-steps/stages/STAGE-060-ddphotos-edit-page-crops-and-straightens.md`):
  its Success Criteria, `## Spec Backlog` and `**Count:**` line.
- **`decisions/DEC-066-wasm-bundle-size-levers.md`**: front matter and "The ablation table".
- **SPEC-168's `## Reflection (Ship)`** (in `specs/done/`).

## The facts to reflect on (frame to ship)
- **Frame (Opus, $5.07): GO at [S], fix (a), a slim band.** The full gate can't stand in: SPEC-165's
  export moved slim +816 B and full −218/+239 B, and a slim-only regression (profile flags dropped,
  +57%) left the full gate green. Slim brotli 836,841 B on seven `main` CI runs; band 794,999..878,683.
  STAGE-060's own slim growth: +807 B on CI (+185 SPEC-163, +622 SPEC-165), +0.10%.
- **Rulings (2026-12-08):** design and build as **one cycle, on Opus** (the frame recommended Sonnet);
  the install **refuses**; full-gate headroom (13,865 B) **no action now**; the page job **stays
  non-required**.
- **Design (Opus, $1.74)** landed on `main` at `7f7cc270`: D1–D8, an 8-case self-test on synthetic
  bytes, mutants M1–M5.
- **Build (Opus, $2.51 at its last turn; the spec's entry says $2.05, measured before its Build
  Completion commit).** Draft PR #284. Slim gate GREEN at 836,841 B on CI (baseline unmoved); lean and
  full red; M1–M5 killed. One self-inflicted red (the `usage` case's `not` matched the script's own
  name).
- **Verify (Opus, $2.34): PUNCH LIST at `3b403f1d`**, two items and two cleanups, none a claim:
  - both CI comments said a failed build could leave an older commit's `pkg-slim` from the cache.
    Wrong: rust-cache deletes every regular file under non-profile target dirs before it saves, and
    saves only on success, so the gate reads `no such file`;
  - the self-test pinned no edge, so V1 (`<` → `<=` at the floor) and V2 (`>` → `>=` at the ceiling)
    survived 8/8, though the gate itself was right at all four edges, driven;
  - uncaught, and left for ship: the `justfile` gate line moved after the copy or removed, and the CI
    step's `--self-test` line dropped. Pointing the CI step at `pkg/` is caught by the gate itself.
- **Punch list (Sonnet, $0.79):** `420222af` + `a97a1547`. A pure `reasons()`; `at-edges` drives
  794998/794999/878683/878684 and name 4096/4097 in-process. V1, V2 and the name `>` → `>=` now go
  red at `at-edges` (7/8); M1 goes red at `under-floor` and `at-edges` (6/8). CLI output
  byte-identical before and after. CI green at `a97a1547`: `slim-gate self-test: 8/8 ok`, GREEN at
  836,841 B. The maintainer marked the PR ready without a re-verify, per AGENTS §15.

## Do, in order
1. **Update the timeline.**
   - Add a merge line after the punch-list line: `- [x] **merge** (2026-12-09, maintainer) — PR #284 as
     0ec037bf, head a97a1547.` Check it against `gh`.
   - Mark ship `[~]`.
2. **Complete the spec.** Find each target by its content. If a target no longer reads as described,
   skip that edit and report the text as it stands. Drive nothing.
   - **The mutation table (D8): add rows** after M5, in the same style, each marked "(added at ship)":
     - **V1** floor `<` → `<=`: survived 8/8 at `3b403f1d` (verify); red at `at-edges`, 7/8, after the
       punch list.
     - **V2** ceiling `>` → `>=`: the same.
     - **Name `>` → `>=`**: red at `at-edges`, 7/8, after the punch list (punch list).
     - **`justfile` gate line moved after the copy, or removed**: uncaught by any check (verify).
     - **CI step's `--self-test` line dropped**: uncaught (verify).
     - **CI step pointed at `pkg/`**: caught by the gate itself, `no such file` (verify).
   - **`at-edges` in Failing Tests** still says it asserts only the two constants. Add one line under
     it: "(at ship: since the punch list it also drives `reasons()` at 794998, 794999, 878683 and
     878684, and name 4096 and 4097.)"
   - The ACs are already ticked. Leave them.
   Nothing else in the spec's body changes, apart from the reflection and the cost block.
3. **STAGE-060's size criterion.** The Success Criteria bullet reads "The wasm bundle stays inside its
   size gate (`just wasm-size`), with the growth from the new ops stated." Rewrite it to say what is
   now true, keeping it a criterion:
   - two gates: the full build's (`scripts/lib/wasm-artifact.mjs`, read by `demo-assemble.mjs` and
     `npm_smoke.mjs`) and the slim build's, which is the bundle the edit page loads
     (`scripts/wasm-slim-gate.mjs`, run in CI's `ddphotos page parity` job and by
     `just ddphotos-edit-install`);
   - the growth so far: slim brotli +807 B on CI from STAGE-060's own specs (+185 SPEC-163, +622
     SPEC-165), +0.10%; later specs add theirs.
   Mark it `(updated at SPEC-169's ship, 2026-12-09)`. Touch no other criterion and don't tick it:
   the stage isn't done.
4. **DEC-066.** The slim baseline is a second baseline, not a lever, so it doesn't belong in the lever
   tables.
   - Add `"scripts/wasm-slim-gate.mjs"` and `".github/workflows/ci.yml"` to `affected_scope`.
   - After the "Levers that did nothing" table, add a short subsection,
     `### A second baseline: the slim build (SPEC-169, 2026-12-08)`. In three to five plain sentences:
     the slim build (`--no-default-features --features avif`, `pkg-slim/`) is what the ddphotos edit
     page loads; its brotli baseline is 836,841 B (CI, `brotli -q 11` on seven `main` runs, and the
     gate's node brotli on run 48172880580), with the same ±5% band (794,999..878,683); a lean build
     (558,167 B) falls under the floor, the full build over the ceiling; the full gate never reads
     `pkg-slim/`, which is why it needs its own. Quote each number from the spec or
     `wasm-artifact.mjs`, not from this prompt.
   - Change nothing else in the DEC: not its status, decision or other tables.
5. **File one idea** in `guidance/ideas.yaml`, following the format of the entries around it:
   - `id: slim-gate-wiring-is-unchecked`, `status: proposed`, `source: "2026-12-08 SPEC-169 verify (PR
     #284)"`, `home: null`, `likely_home: "PROJ-017 STAGE-060"`, `gate: null`.
   - `title: "Nothing checks that the slim gate is still wired in"`.
   - `notes`: three mutants verify drove that no check catches: the `justfile` gate line moved after
     the copy in `ddphotos-edit-install`, or removed; and the CI step's `--self-test` line dropped. A
     wiring check (a test that reads the `justfile` recipe and `ci.yml` and asserts the order) would catch
     all three. Not a defect:
     the gate itself is correct and runs today.
   - Run `just ideas proposed` and quote the line that names the new id.
6. **Write `## Reflection (Ship)`.** Outcome-focused: three answers, drawn only from the evidence.
   1. **What would I do differently?** Weigh at least these:
      - **One design+build cycle on Opus**, by ruling. Design $1.74 + build $2.51 = $4.25, against
        SPEC-168's separate design ($6.31) and build ($1.86). Say what the evidence shows one cycle
        cost or saved, and nothing more.
      - **The CI comments' false reason.** The build wrote a claim about the cache action's behaviour
        into two comments without driving or citing it. §15's new rule, "a repo fact shows the command
        that established it", was on `main` before the build: did it apply to a comment, and would it
        have caught this?
      - **The unpinned edges.** The design's `at-edges` asserted two constants and drove no input, so
        the coverage map counted edges a mutant could move freely. What would have caught it at
        design?
      - **Cost.** Total through the punch list, against SPEC-168's and SPEC-167's.
   2. **Does any template, constraint or decision need updating?** Candidates:
      - "A comment that explains why states only what the build drove or cites" (or say §15 already
        covers it).
      - "A boundary check in a self-test drives the value on each side of each edge, not just the
        constant."
      Check AGENTS §15–16, HANDOFF, `guidance/` and SPEC-168's reflection first. Say which of these
      something already covers. **Propose; don't apply.**
   3. **A follow-up spec?** The idea in step 5. STAGE-060's remaining entries are Straighten (waits
      for STAGE-059) and the test-bed round. The full gate's headroom (13,865 B) stays as ruled: the
      next spec that adds Rust to the wasm build measures against it at frame. File nothing else
      unless the evidence names a gap these don't cover.
7. **Cost.** Every session needs an entry in `cost.sessions`: frame, design, build, verify,
   `punchlist`, and your own `ship`.
   - **Re-measure build.** The design+build session wrote design and build as two entries, split at
     the design push (`7f7cc270`). Its build entry ($2.05, 3,030,232 tokens) was taken before its own
     Build Completion commit; it reported $2.51 at its last turn. Measure the build half again, from
     the first message after the design push to the session's end, and record what you measure.
   - **Add verify's entry** ($2.34 reported, Opus) and **the punch list's** ($0.79 reported, Sonnet,
     `cycle: punchlist`). Measure each.
   - **Leave frame and design** as recorded.
   - **The rulings and the merge** get no entry.
   - **Find each transcript by its worktree slug:** `ci-spec-169-slim-wasm-gate` (design+build),
     `verify-spec-169` (verify), `punch-spec-169` (punch list). Confirm each contains
     `SPEC-169 — DESIGN + BUILD prompt`, `SPEC-169 — VERIFY prompt` or `SPEC-169 — PUNCH LIST prompt`
     as fits. Use
     `find ~/.claude/projects -name '*.jsonl' -path '*<slug>*'`.
   - **Dedup by `.message.id`.** Count the three input counts once per id, and take the **MAX**
     `output_tokens`. Include any subagent transcripts under the session's `subagents/` folder.
   - **Price** at `.message.model`: Sonnet $3/$15 per MTok, Opus $5/$25. cache_creation is ×1.25 the
     input rate and cache_read ×0.10.
   - **Recompute `cost.totals`** from every entry, your own included. Measure your own entry **after**
     your push. Run `just cost-audit` and quote its line.
8. **Mark ship `[x]`** with the merge SHA, PR #284, the date and the total cost.
9. **Advance and archive.** Run `just advance-cycle SPEC-169 ship`, then `just archive-spec SPEC-169`.
   - Read STAGE-060's SPEC-169 entry back. It should read
     `- [x] **SPEC-169** (merged 2026-12-09, PR #284) — [S] …`, in the style of SPEC-168's entry.
     `archive-spec` may not rewrite it; fix it by hand if needed, and touch no other entry.
   - Recount the `**Count:**` line with the four greps it names, and show them.
     - Today it reads `9 resolved (8 shipped specs, 1 folded) / 1 active / 2 pending`.
     - Expect `10 resolved (9 shipped specs, 1 folded) / 0 active / 2 pending`, unless another session
       changed the stage meanwhile.
   - ⛔ Don't change STAGE-060's `status` or its reflection.
10. **Commit to `main` directly** (AGENTS §13). Each step below is **its own tool call**: never chain
    the commit, the rebase and the push into one command, and never pipe a push through `tail` or
    `head`.
    1. Commit with `git commit -s -m "ship(SPEC-169): gate the slim wasm bundle's size — reflected,
       archived"` and the trailer `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`. DCO
       sign-off is mandatory.
    2. Run `git fetch origin`, then `git rebase origin/main`. You push only to `main`, so this rebase
       is safe.
    3. Run `git push origin HEAD:main` on its own, with nothing before or after it. On a reject for
       being behind, repeat 2 and 3.
    4. A "Changes must be made through a pull request" notice can still mean the push landed. Check
       with `git ls-remote origin refs/heads/main`.
    5. ⛔ **If a permission check refuses the push, stop and report.** Name the commits and the command
       for the maintainer to run. Don't retry it in another form, and don't claim the push happened.
    6. Read back `git show --stat HEAD`.
    7. Then measure your own cost. If it moved, amend nothing: push one more commit that updates only
       your `ship` entry and `cost.totals`, with the same separate calls.

## Guardrails
- ⛔ No version bump, tag, release or CHANGELOG edit.
- **Edits are limited** to the spec, its timeline, `guidance/ideas.yaml` (step 5's one entry),
  STAGE-060 (the size criterion, the SPEC-169 line and the Count line) and DEC-066 (step 4 only).
  Don't edit code, scripts, tests, CI, the `justfile`, HANDOFF, templates or any other DEC.
- Another session may push to `main` while you work. Rebase; never force.
- **Never poll CI,** and never write your own wait loop.
- **Shell traps:** a piped command reports the pipe's exit code; zsh doesn't word-split unquoted
  parameters; brace `${R}:`.
- `rtk` can truncate `grep`, so count with `/usr/bin/grep` or Python.
- Don't run `decisions-audit`: it takes over 3 minutes. The pre-push hook's checks are enough.
- Write scratch files only in your session's scratchpad, never `/tmp`.
- **Budget ~35 exchanges.**

## Report back (your final message — it is pasted to the orchestrator)
Plain lists only. The first line is `SPEC-169 ship: archived — <commit SHA on main>`. Then:
- the merge SHA, date and merged head;
- step 0's four quoted grep lines;
- step 2's changes, one line each;
- STAGE-060's size criterion as it now reads;
- DEC-066's new subsection and `affected_scope`, as they now read;
- the new idea's id and the `just ideas proposed` line;
- STAGE-060's SPEC-169 line as it now reads, and the recounted `**Count:**` line with its greps;
- the three reflection answers, one line each;
- every cost entry you added or re-measured, old → new;
- `cost.totals` and the `just cost-audit` line;
- any template, constraint or DEC change you propose;
- any push that was refused, with its exact command;
- your measured cost after your last push: input, cache_creation, cache_read, output, total tokens and
  dollars, each on its own line.
