# 0.9.0 — RELEASE NOTES prompt (B4, part 1): migration, guarantees, agent skill, docs

Cycle: **release prep, part 1 of 2** (docs only). Fresh CLI session, own worktree, **Opus**. It is
0.9.0 blocker B4's notes half. Part 2, the cut (bump to `0.9.0-rc.1`, roll the CHANGELOG, release
PR), is a later prompt.

```
just wt docs/release-0-9-0-notes -- --model opus
```

The maintainer pasted this prompt into a fresh session and will paste your final message back to
the orchestrator, so that message must stand on its own. **Write it as plain lists, not box-drawn
tables.**

## Where things stand
- **0.9.0 is everything on `main` since `v0.8.2`, and nothing else.** Three of its five blockers
  have shipped: B3 as SPEC-171 (PR #289), and B1 and B2 as SPEC-172 (PR #294). B4 is this prompt plus
  the cut, and B5 is rc.1, then 0.9.0.
- **The version is settled (maintainer, 2026-12-16 and 2026-12-19). Don't re-open it.**
  - It is a minor bump: `[Unreleased]` carries two library-breaking changes and the `edit` op-order
    change, which `RELEASING.md` puts in a minor.
  - The cut bumps `Cargo.toml` to `0.9.0-rc.1`, and 0.9.0 gets a second bump after rc.1 (SPEC-172's
    Q-M5). cargo-dist refuses a tag whose version no package has.
- **The acceptance bar** is the plan's B4 row (`docs/reviews/2026-12-13-revised-plan.md` §2):
  - a **migration section** that covers:
    - the `edit` op order;
    - `-y`, and `--save-recipe` needing `-y`;
    - the two library API changes;
    - a one-time cache invalidation;
  - release notes that **define the three verification guarantees**, in the plan's wording
    (§2, "The three guarantees, as release notes will state them"). One of them is "not
    available today", and the notes must say so.
- **The release notes are the CHANGELOG.** cargo-dist builds the GitHub Release body from the
  CHANGELOG section that matches the tag. So whatever you write goes into the GitHub Release once
  the cut rolls it.
- **The prior specs' verify cycles drove their own entries.** You don't re-drive every entry: see
  step 3.

## Step 0 — get onto current `main`
1. Run `git fetch origin`, then `git checkout -b docs/release-0-9-0-notes origin/main`. If
   `git status` shows you are in the maintainer's main checkout rather than a worktree, stop and say
   so.
2. Confirm:
   - `Cargo.toml` says `version = "0.8.2"`;
   - `CHANGELOG.md` has a non-empty `## [Unreleased]` and no `## [0.9.0` heading;
   - `git ls-remote --tags origin 'v0.9.0*'` prints nothing.

   If any of these fails, stop and report.

## Read first
- `RELEASING.md`: the versioning policy, and steps 2 and 2a.
- `docs/reviews/2026-12-13-revised-plan.md` §1–§2, all of it. Read it; don't edit it.
- `CHANGELOG.md`: `## [Unreleased]` in full, and `## [0.8.0]` for the house style. Entries are
  bold-lead and behaviour-first, and name the command, the exit code and what the user sees.
- `skills/crustyimg/SKILL.md` and `README.md`, in full.
- The `build` docs: `docs/cli-reference.md`'s `build` section, and any guide under `docs/` that
  explains `build --check` or the lockfile. Find them with `/usr/bin/grep -rln -- '--check' docs README.md`.
- For each spec in the commit map below, its Goal and `## Build Completion` (in
  `projects/PROJ-011-surface-reach-and-predictability/specs/done/`), and the CHANGELOG lines its PR
  wrote (`git show <sha> -- CHANGELOG.md`).

## Do, in order

### 1 — The commit map (RELEASING step 2's pre-roll check)
Run `/usr/bin/git log --oneline v0.8.2..origin/main --no-merges -- src/ Cargo.toml tests/ pkg/ wasm/ integrations/`.
The raw binary matters, because a wrapped `git log` can truncate. Map every commit to an
`[Unreleased]` entry, or to "no user-visible change" with a one-line reason.

The orchestrator counted **20 code-bearing commits** under `src/` and `Cargo.toml`, `4bd5e4d8` (SPEC-171)
down to `8f3a04fe` (the panicking-shortcut lints). These four probably need no entry, but check each:
- `8f3a04fe` (lints);
- `39e68e0a` (wasm clippy);
- `ba1bc781` and `2d7f53e1` (docs that touch `src/`).

`5ac1834f` (SPEC-165, ddphotos) may only touch the browser build: say what a CLI or library user sees,
if anything.

- If a user-visible change has no entry, **write the entry**, in the house style, after reading its
  diff and tests. Drive it on the binary (step 3).
- SPEC-172 changed only CI and release tooling. Decide whether a user would notice it: a release
  that refuses an unverified tag is the maintainer's, not a user's. Recommend; don't write an entry
  unless the evidence says a user sees it.

### 2 — The migration section and the guarantees
Write both inside `## [Unreleased]`, above `### Added`, so they lead the GitHub Release body.
- **`### Migrating from 0.8`.** Write one short item per change a 0.8 user must act on. Each says what
  to do, not the history, and points to the full entry below by its bold lead. At least:
  - `edit` runs its op flags in the order typed: who sees different output (`--invert --resize-max N`),
    and what to type for the old result;
  - `-y` into a directory that can't take new files now exits 5;
  - `edit --save-recipe` needs `-y` to replace an existing recipe;
  - a file replaced with `-y` is a new file: it keeps permissions, but not owner, ACLs, extended
    attributes or hard links. Decide whether this belongs here. It is in `### Fixed` today, but a
    user relying on hard links must act;
  - the two library changes (`ParamKind::UInt { max }`, `IntroducedAlpha { flag }`);
  - the cache: the first `build --check` against a 0.8 lockfile exits 7 and reports every output
    changed, the cache rebuilds once, and the user runs `crustyimg build` once and commits the
    lockfile. A 0.8 binary reading the new lockfile exits 2.

  Any other `### Changed` or `### Breaking` entry a user must act on also goes in. Say which you
  added beyond the list, and why.
- **The library changes are complete?** Run `cargo semver-checks --baseline-rev v0.8.2` (older versions spell it `cargo semver-checks check-release --baseline-rev v0.8.2`)
  (it is installed). Run it in a fresh `CARGO_TARGET_DIR` and redirect its output to a file. Every
  breaking change it reports must be in `### Breaking` and the migration section. If it reports one
  that isn't, write the entry, and report it as a finding. If it can't run, say why and diff the
  `pub` items of `src/lib.rs`'s modules instead, labelling that the weaker check.
- **`### Verification guarantees`** (after the migration section). State the three guarantees in the
  plan's wording, made user-facing:
  - **Input consistency.** `build --check` says the inputs, recipe, version and features are unchanged,
    so every key matches. It holds in any cache state and on any target.
  - **Existing-output verification.** Say plainly that this is **not available yet**: `--check` does
    not read the outputs on disk. No version number or date for when it will be.
  - **Independent regeneration.** `build --check --no-cache` re-encodes and compares with the
    lockfile. On the target that wrote the lockfile, that is byte identity. On another target it
    gives a note, or a failure with `--strict`.

  Then the plan's closing points: the fast cache-backed `--check` stays the default, nothing
  detects CI, and byte assurance on CI needs a lockfile written on CI's own target.
  - **Drive each guarantee you can on the release binary** (step 3), and quote the command, the exit
    code and the line it prints. You can't drive "another target" from a Mac: say "read, not driven"
    for that sentence, cite the code that prints the note (file and line), and don't claim it ran.
  - If the code does not do what the plan's wording says (for example `--no-cache` doesn't
    re-encode, or `--strict` doesn't turn the note into a failure), **don't write the guarantee as
    stated**. Report it as a finding with the evidence.
- **The docs page.** Find where `build --check` is explained for users. If it states a guarantee
  that's stronger than these three, narrow it to match. If no page states them, add a short section
  to the `build` docs with the same text, without repeating the CHANGELOG's history.

### 3 — Drive the claims on a release binary
Build `main` once with `cargo build --release` in a fresh `CARGO_TARGET_DIR` in your scratchpad.
Delete it at the end.
- Drive every migration item and every guarantee you wrote. For each, record the command, the exit
  code and the key line.
- For the cache item, use a 0.8.2 binary for the old side. Install it with
  `cargo install crustyimg --version 0.8.2 --root <scratch>`, or download the release archive with
  `gh release download v0.8.2`. Show its `--version`.
  1. Write a lockfile with 0.8.2.
  2. Run `build --check` with `main`'s binary, then `crustyimg build`, then `build --check` again.
  3. Run 0.8.2's `build --check` against the new lockfile.
- For every other `[Unreleased]` entry, **don't re-drive it**. Check it against its spec's verify
  evidence (the Build Completion and timeline). Drive it only if the entry claims more than that
  evidence shows.
- **Overclaim grep.** Grep `[Unreleased]` for `never`, `always`, `all`, `every`, `any` and `no
  longer`. Each must be true on the binary or in the cited evidence, or be narrowed.
- Say which results are macOS-only.

### 4 — The rc.1 heading (drive it in a scratch copy; change nothing in the repo)
The cut must know which heading cargo-dist reads for `v0.9.0-rc.1`. In a scratch copy of the repo
(`git worktree add --detach <scratchpad>/rc-probe origin/main`):
1. Set `Cargo.toml` to `0.9.0-rc.1`, and refresh the lock with `cargo update -p crustyimg --offline`.
2. Roll `[Unreleased]` into `## [0.9.0-rc.1] - <today>`.
3. Run `dist manifest --tag=v0.9.0-rc.1 --output-format=json`, redirected to a file. Read
   `announcement_title`, `announcement_is_prerelease` and the first lines of
   `announcement_github_body`.
4. Repeat with the heading `## [0.9.0] - <today>` instead, and with no rolled section at all.
5. Run `scripts/release.sh 0.9.0-rc.1` in the probe for each heading form, and quote its CHANGELOG
   line.

Report which heading gives a body with the notes in it, and recommend the cut's heading for rc.1 and
for 0.9.0 (whether 0.9.0 re-rolls the same text). Remove the probe worktree at the end.

### 5 — `skills/crustyimg/SKILL.md` (RELEASING step 2a)
Walk `[Unreleased]`. For every added, renamed or removed command or flag, changed default, or changed
exit code, make sure an agent using the skill won't be surprised. That covers at least:
- the new recipe ops (`crop`, `rotate`, `flip`, `pad`, `trim`) and `orientation = "match"`;
- the new `edit` flags;
- the op order;
- `-y` and `--save-recipe`;
- the signed-hex refusal;
- the `build` refusals;
- `build --check` exiting 7 once after the upgrade.

State what to do, not the history.
- **Leave the "Written against crustyimg 0.8.x" line as it is.** 0.9 isn't released while this sits
  on `main`; the cut bumps it.
- Run **every** command example in the skill on the release binary, not only the ones you touched,
  and record each exit code. A skill example that fails is a bug: fix it.

### 6 — `README.md` and `docs/`
Find sentences that the changes since 0.8.2 made false. Grep at least for:
- `edit` examples with more than one op flag (order);
- `-y` and `--save-recipe`;
- `build --check`, lockfile and cache wording;
- any list of recipe ops, which may now be missing five.

Fix each one.
- **Leave the version pins as they are:** the pre-commit `rev: v0.8.2` in `README.md`,
  `.pre-commit-hooks.yaml` and `docs/github-actions.md`, and `0.8.x` in `docs/recipes.md`. They are
  read on `main` before the tag exists. The orchestrator bumps them after the release.
- **The jysf.org project page and the two GitHub Actions repos are out of your reach.** If a claim
  there is now false, list it for the maintainer.

## Land it
- Commit with `git commit -s`, and end each message with
  `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`. **The DCO sign-off is mandatory.** Use
  one commit per numbered section that changed files, or fewer. Push after each commit, so the work
  is never only local.
- **Push in its own plain call:** `git push -u origin docs/release-0-9-0-notes`, with nothing
  chained before it or piped after it. ⛔ If a permission check refuses the push, stop and report:
  give the commits and the exact command. Don't retry it in another form.
- Open a **draft** PR with `gh pr create --draft`.
  - Title: `docs(release): 0.9.0 release notes, migration and agent skill`.
  - Body: the commit map, the migration list, the guarantees with their driven commands, the rc.1
    heading result, the skill examples run with their exit codes, and the Claude Code footer.
- ⛔ A draft stays a draft. Never mark it ready and never merge.
- **Never poll CI.** Run `gh pr checks <PR> --watch` in the background. When it exits, read one
  snapshot at the head SHA. This PR is docs-only, so expect the docs-only path; say which legs ran.

## Guardrails
- ⛔ No source, test, script or workflow change. No version bump, no `Cargo.toml` or `Cargo.lock`
  change, no CHANGELOG roll, no link-reference change, no tag and no release. Write no version
  number for this release into any file: `[Unreleased]` stays `[Unreleased]`.
- Don't edit the revised plan, `RELEASING.md`'s policy, any DEC or STAGE-063.
- No spec or DEC ids in user-facing text: the CHANGELOG, the skill, `README.md` and `docs/`.
- `cargo test` fails `display_sink_refuses_non_tty` in an interactive terminal, so redirect stdout
  to a file. A piped command reports the pipe's exit code, so redirect and read `$?`.
- zsh does not word-split unquoted parameters; loop with `while IFS= read -r`. macOS has no
  `timeout(1)`. `convert` needs `--format`.
- A target dir shared across worktrees serves a stale library: use a fresh one per binary, and
  never run two differently-featured builds at once.
- Keep scratch files in your session's scratchpad, never in `~`, `/tmp` or the system temp folder.
  Delete scratch target dirs and the probe worktree at the end.
- Don't run `decisions-audit`: it takes over 3 minutes.
- **Budget ~70 exchanges.**

## Measure your own cost
- Your transcript is a JSONL under `~/.claude/projects/<slug>/`. `<slug>` is your working
  directory's absolute path with every `/`, `.` and `_` replaced by `-`; your worktree slug is
  `docs-release-0-9-0-notes`.
- Identify it **by content, not recency**: it contains `0.9.0 — RELEASE NOTES prompt (B4, part 1)`.
- ⚠ **Dedup by `.message.id`.** Take the three input counts once per id and the **MAX**
  `output_tokens`. Include any subagent transcripts under the session's `subagents/` folder.
- Price at `.message.model`: Opus $5/$25 per MTok, Sonnet $3/$15, Haiku $1/$5. cache_creation is
  ×1.25 the input rate and cache_read ×0.10.
- Measure after your last push, and report `tokens_total`, the breakdown and `estimated_usd`.

## Report back (your final message — it is pasted to the orchestrator)
Plain lists only. First line: `0.9.0 notes: draft PR #NNN at <head SHA> — CI <green | red: legs>`.
Then, short, with the evidence inline:
- the commit map: each commit → entry, or "no user-visible change" and why; any entry you wrote;
- the `cargo semver-checks` result, and any breaking change it found that wasn't listed;
- the migration section's items, and any you added beyond the list;
- each guarantee: the command, exit code and key line, or "read, not driven" with the code cited;
  and any place where the code doesn't match the plan's wording;
- the cache run with 0.8.2 and `main`: each command's exit code and key line;
- the overclaim grep and what you narrowed;
- the rc.1 heading probe: what `dist manifest` gave for each form, `release.sh`'s lines, and your
  recommendation for the cut;
- the skill changes, and every skill example's exit code (count, plus any that failed);
- other false sentences you fixed, and any for the maintainer (jysf.org, the Actions repos);
- which results are macOS-only;
- target dirs measured and deleted, and the probe worktree removed;
- any push that was refused, with its exact command;
- your cost: input, cache_creation, cache_read, output, total tokens and dollars, each on its own
  line.
