# SPEC-169 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-169-<cycle>.md`.

## Instructions

- [x] **frame** (`prompts/SPEC-169-frame.md`, Opus, 2026-12-08): GO at [S], fix (a). Slim brotli 836,841 B on
  CI (7 `main` runs, deterministic), 837,346 B on the Mac; full 1,315,149 B CI, 13,865 B under its ceiling.
  Full gate does not stand in: SPEC-165's export, same toolchain, +816 B slim vs −218/+239 B full, and a slim-only
  regression (flags dropped, +57%) leaves it green. Slim band 794,999..878,683 B: lean, full and stock profile all
  red, real slim green. Stage growth +807 B on CI. Four maintainer questions (one: merge design and build).
- [x] **design + build** (`prompts/SPEC-169-build.md`, Opus, one cycle by the maintainer's ruling of 2026-12-08)
  Design landed on `main` 2026-12-08: new `scripts/wasm-slim-gate.mjs` with `--self-test` (8 cases, synthetic bytes), slim
  constants in `wasm-artifact.mjs`, a CI step after the page step, a gate line in `ddphotos-edit-install`, mutants M1–M5.
- [x] build: draft PR #284 (code `e20bc66c`, head `3b403f1d`), CI green at both; slim gate GREEN 836,841 B on CI
  (node brotli = CLI, baseline unmoved); self-test 8/8; lean and full red; M1–M5 killed; install refusal driven by hand.
- [x] **verify** (`prompts/SPEC-169-verify.md`, Opus, 2026-12-08): PUNCH LIST at `3b403f1d`, 2 items + 2 cleanups,
  none a claim. The CI comments wrongly say the cache can bring back a stale `pkg-slim` (rust-cache empties it);
  the self-test pins no edge, so `<=`/`>=` at the floor and ceiling survive 8/8. Gate correct at all four edges, driven.
- [x] **punch list** (`prompts/SPEC-169-punchlist.md`, Sonnet, 2026-12-08): `420222af` + `a97a1547` on PR #284.
  Both CI comments corrected; the decision is now a pure `reasons()`, and `at-edges` drives 794998/794999/878683/878684
  and name 4096/4097 in-process. V1, V2 and the name `>=` mutant now go red; CLI output byte-identical. $0.79.
- [x] **merge** (2026-12-09, maintainer) — PR #284 as 0ec037bf, head 6ec91c44 (a merge of `main` into the branch; no code differs from a97a1547, the punch list's last commit).
- [x] **ship** (`prompts/SPEC-169-ship.md`, Sonnet, 2026-12-09): merged as 0ec037bf, PR #284; total cost $14.18 through ship.
