# SPEC-168 timeline

Architect appends as cycles are designed. Executors update status as
they go. Status markers: `[ ]` not started · `[~]` in progress · `[x]` complete · `[?]` blocked.

Cycle prompts live in `prompts/SPEC-168-<cycle>.md`.

## Instructions

- [x] **frame** (`prompts/SPEC-168-frame.md`, Opus, 2026-12-04): GO at [S]. `took` is all worker time (r.ms);
  CI runs it at about 1.9× the Mac, so W's PNG at 400 px sits on the 200 ms bound (probe PR #280, closed unmerged:
  193–201 ms, margin −1 to 8 ms). Recommended: H14 on T at 400 px PNG with an order guard (reply before the
  debounced plan), margin 172–178 ms on CI; M7b red and a slow copy red, driven. Three maintainer questions.
  **Ruled 2026-12-04:** (d) with (b)'s guard (T at 400 px PNG, order not time); a separate design cycle; keep H14.
- [x] **design** (`prompts/SPEC-168-design.md`, Opus, 2026-12-04): H14 on T via `openPhoto`, an injected `ORDER`
  post/reply log (COUNTER untouched), guard = reply before the first `plan` posted after the make. Mac margin
  182–189 ms over 14 runs (W: 97–100). Driven: M7/M7b/M7e, late reply, guard removed, wrong plan, no plan,
  stale document; 58/0 plain and behind the 1,500 ms body. Sonnet build.
- [x] **build** (2026-12-04, `prompts/SPEC-168-build.md`, Sonnet; `just wt test/spec-168-h14-order-guard -- --model sonnet`)
  Draft PR #281: code `dee926af`, spec `12175c44`; diff +52 −16 in two hunks. Mac 58/0, H14 186/15 ms; CI run
  47395362860: H14 margin 178 ms, make 22 ms, 58/0. Every mutant matched the design's table. Build $1.86 at its
  last turn (the spec's entry says $1.69, measured before the cost commit; ship re-prices).
- [x] **verify** (2026-12-04, `prompts/SPEC-168-verify.md`, Opus; `just wt verify/spec-168 -- --model opus`)
  **APPROVED at `12175c44`.** Real row 20/20 on the Mac (margin 180–190 ms); the guard flips at a reply near +200 ms
  and nowhere else (held 170 ms passes, 190 ms red; W 400 passes, W 800 red). `ORDER` dies with H14's document;
  every mutant matched, plus HF (equivalent) and HA (reaches "reply never came back"). CI: 178 and 176 ms. Two
  wording items for ship (the "50 added" miscount, the coverage map's reason); cleanups: the "few tens of ms"
  comment, and a margin under 100 ms passes silently (→ ideas). Verify $3.15.
- [x] **merge** (2026-12-04, maintainer) — PR #281 as 424b5a76, head 41973078 ("Update branch" over the approved 12175c44; no code change).
- [x] **ship** (2026-12-04, Sonnet, `prompts/SPEC-168-ship.md`): merged as 424b5a76 via PR #281; spec corrected, idea `page-check-margin-warnings` filed, reflected, archived. Total cost $18.46 through ship.
