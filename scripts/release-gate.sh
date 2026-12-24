#!/usr/bin/env bash
# Refuse a release tag whose commit has not passed CI on main.
#
#   scripts/release-gate.sh
#   scripts/release-gate.sh --self-test
#
# Runs as the first step of the release pipeline, beside the builds, and stops
# `host` (the GitHub Release) and so every registry publish when it refuses.
# It reads everything from the runner, never from a workflow input: GITHUB_SHA,
# GITHUB_REPOSITORY, GITHUB_EVENT_NAME, GITHUB_REF, GITHUB_REF_TYPE, and a token
# in GH_TOKEN that holds `actions: read` and `contents: read`.
#
# On a tag push it evaluates BOTH checks and prints every refusal before it exits:
#   1. the tagged commit is on main (the compare API says `identical` or `behind`)
#   2. the newest `ci.yml` push run on main for that exact commit completed with
#      conclusion `success`, and every job of that run's LATEST attempt is `success`.
#      A skipped job is not a success: a docs-only commit skips six jobs, so it can
#      never be tagged. Tag the release commit itself.
# It never waits. A run that is still going is a refusal; wait, then re-run the job.
#
# On a pull request it decides nothing. It proves the token can make the two reads a
# tag push needs, prints `GATE: pull request, nothing decided.` and exits 0. It never
# prints GATE PASSED, because no tag was judged. Any other event is refused.
#
# Exit codes: 0 passed (or a pull request), 1 refused, 2 usage. The CLI's own exit
# codes do not apply to these scripts; they follow release-publish-guard.sh.
set -uo pipefail

USAGE='usage: release-gate.sh | --self-test'

# The folder of canned API answers. Only --self-test sets it; the environment never does.
FIXTURE_DIR=""

# api <path>: print the JSON answer. A fixture file stands in for the network.
api() {
  local file
  if [ -n "$FIXTURE_DIR" ]; then
    file="$FIXTURE_DIR/$(printf '%s' "$1" | tr '/?&=' '____').json"
    [ -f "$file" ] || return 1
    cat "$file"
  else
    gh api "$1"
  fi
}

refusals=0
refuse() {
  echo "GATE REFUSED: $*"
  refusals=$((refusals + 1))
}

# check_main <repo> <sha>: the tagged commit is main's tip or behind it.
check_main() {
  local repo="$1" sha="$2" answer status
  if ! answer=$(api "repos/$repo/compare/main...$sha"); then
    refuse "could not compare $sha with main (the compare API call failed). Nothing is published; re-run this job when the API answers."
    return
  fi
  if ! status=$(printf '%s' "$answer" | jq -r '.status // empty'); then
    status=""
  fi
  case "$status" in
    identical | behind)
      echo "on main: $sha is on main (compare status: $status)"
      ;;
    ahead | diverged)
      refuse "$sha is not an ancestor of main (compare status: $status). Tag a commit on main."
      ;;
    *)
      refuse "could not compare $sha with main (the compare API answered '${status:-nothing readable}'). Nothing is published."
      ;;
  esac
}

# check_ci <repo> <sha>: the newest ci.yml push run on main for this exact commit
# passed, and so did every job of its latest attempt.
check_ci() {
  local repo="$1" sha="$2"
  local runs newest id attempt status conclusion jobs total listed bad n
  if ! runs=$(api "repos/$repo/actions/workflows/ci.yml/runs?head_sha=$sha&event=push&branch=main&per_page=100"); then
    refuse "could not list ci.yml runs for $sha (the Actions API call failed). Nothing is published; re-run this job when the API answers."
    return
  fi
  # Filter again here, whatever the query asked for. The newest run is the highest
  # run_number: a re-run keeps its number and raises run_attempt.
  if ! newest=$(printf '%s' "$runs" | jq -c --arg sha "$sha" '
      [ (.workflow_runs // error("no workflow_runs"))[]
        | select(.event == "push" and .head_branch == "main" and .head_sha == $sha) ]
      | (max_by(.run_number) // empty)'); then
    refuse "could not list ci.yml runs for $sha (the answer was not readable). Nothing is published."
    return
  fi
  if [ -z "$newest" ]; then
    refuse "no ci.yml push run on main for $sha. Push the commit to main and wait for ci.yml, or tag a commit that has one."
    return
  fi
  id=$(printf '%s' "$newest" | jq -r '.id')
  attempt=$(printf '%s' "$newest" | jq -r '.run_attempt')
  status=$(printf '%s' "$newest" | jq -r '.status')
  conclusion=$(printf '%s' "$newest" | jq -r '.conclusion // "none"')
  echo "ci.yml run $id attempt $attempt: $status/$conclusion"
  if [ "$status" != "completed" ]; then
    refuse "ci.yml run $id on $sha is $status, not completed. Wait for it to finish, then use Re-run failed jobs on this Release run."
    return
  fi
  if [ "$conclusion" != "success" ]; then
    refuse "ci.yml run $id on $sha concluded $conclusion, not success. Fix main, or re-run ci.yml until it passes, then use Re-run failed jobs on this Release run."
    return
  fi

  # The latest attempt's list is complete: jobs that were not re-run are listed again.
  if ! jobs=$(api "repos/$repo/actions/runs/$id/attempts/$attempt/jobs?per_page=100"); then
    refuse "could not list the jobs of ci.yml run $id attempt $attempt. Nothing is published; re-run this job when the API answers."
    return
  fi
  if ! total=$(printf '%s' "$jobs" | jq -r '.total_count') \
    || ! listed=$(printf '%s' "$jobs" | jq -r '.jobs | length'); then
    refuse "could not read the jobs of ci.yml run $id attempt $attempt. Nothing is published."
    return
  fi
  if [ "$total" != "$listed" ]; then
    refuse "ci.yml run $id attempt $attempt reports $total jobs but lists $listed; refusing to judge a partial list."
    return
  fi
  if [ "$listed" -eq 0 ]; then
    refuse "ci.yml run $id on $sha has no jobs, so nothing was tested."
    return
  fi
  bad=$(printf '%s' "$jobs" | jq -r '.jobs[] | select(.conclusion != "success") | "\(.conclusion // "none"): \(.name)"')
  if [ -z "$bad" ]; then
    CI_SUMMARY="all $listed ci.yml jobs succeeded in run $id attempt $attempt"
    return
  fi
  n=$(printf '%s\n' "$bad" | grep -vc '^skipped: ' || true)
  if [ "$n" -eq 0 ]; then
    refuse "$sha is a docs-only commit: ci.yml run $id passed but skipped these jobs:"
    printf '%s\n' "$bad" | sed 's/^/  /'
    echo "Tag the release commit itself, the last commit whose ci.yml ran every job, not a later docs-only commit."
  else
    refuse "not every ci.yml job on $sha succeeded (of $listed):"
    printf '%s\n' "$bad" | sed 's/^/  /'
  fi
}

# A pull request judges no tag. It proves the token can make the two reads a tag push
# needs, so a missing permission shows up on the PR and not on the release.
pull_request_probe() {
  local repo="$1" bad=0
  if api "repos/$repo/compare/main...main" > /dev/null; then
    echo "token check: compare API readable"
  else
    echo "GATE REFUSED: cannot read the compare API with this token (needs contents: read)."
    bad=1
  fi
  if api "repos/$repo/actions/workflows/ci.yml/runs?per_page=1" > /dev/null; then
    echo "token check: Actions API readable"
  else
    echo "GATE REFUSED: cannot read the Actions API with this token (needs actions: read)."
    bad=1
  fi
  if [ "$bad" -ne 0 ]; then
    return 1
  fi
  echo "GATE: pull request, nothing decided."
}

gate_main() {
  local event="${GITHUB_EVENT_NAME:-}" ref="${GITHUB_REF:-}" ref_type="${GITHUB_REF_TYPE:-}"
  local sha="${GITHUB_SHA:-}" repo="${GITHUB_REPOSITORY:-}"
  refusals=0
  CI_SUMMARY=""

  if ! [[ "$sha" =~ ^[0-9a-f]{40}$ ]]; then
    refuse "'$sha' is not a full 40-character SHA."
    return 1
  fi
  if ! [[ "$repo" =~ ^[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+$ ]]; then
    refuse "repository '$repo' is not owner/name."
    return 1
  fi

  case "$event" in
    push)
      if [ "$ref_type" != "tag" ] || [[ "$ref" != refs/tags/* ]]; then
        refuse "a push to $ref is not a tag push. Only a tag push is judged."
        return 1
      fi
      ;;
    pull_request)
      if [[ "$ref" != refs/pull/* ]]; then
        refuse "event pull_request has ref $ref, which is not refs/pull/*."
        return 1
      fi
      echo "NOT A TAG PUSH: pull request ($ref); no tag is judged here."
      pull_request_probe "$repo"
      return $?
      ;;
    *)
      refuse "event ${event:-none} is not a tag push or a pull request."
      return 1
      ;;
  esac

  echo "release gate: ${ref#refs/tags/} -> $sha in $repo"
  check_main "$repo" "$sha"
  check_ci "$repo" "$sha"
  if [ "$refusals" -ne 0 ]; then
    echo "GATE: $refusals refusal(s); nothing is published."
    return 1
  fi
  echo "GATE PASSED: $sha is on main and $CI_SUMMARY"
}

self_test() {
  local rows=0 failed=0
  local REPO=jysf/crustyimg
  local SHA_OK=5a91230200000000000000000000000000000000
  local SHA_DOCS=889c6b62998628d12a083e6f0495a7bc094bde48
  local SHA_OFF=1a1e7de0a78b755986bb6330404925790524deb6
  local FX E_EVENT E_REFTYPE E_REF E_SHA E_REPO
  FX=$(mktemp -d)
  # shellcheck disable=SC2064  # expand $FX now, while it is set
  trap "rm -rf '$FX'" EXIT

  # new_row: a tag push of SHA_OK on the real repository, and an empty fixture folder.
  new_row() {
    rm -rf "$FX"
    mkdir -p "$FX"
    E_EVENT=push
    E_REFTYPE=tag
    E_REF=refs/tags/v0.8.2
    E_SHA=$SHA_OK
    E_REPO=$REPO
  }
  fx_put() {
    printf '%s\n' "$2" > "$FX/$(printf '%s' "$1" | tr '/?&=' '____').json"
  }
  fx_compare() { fx_put "repos/$REPO/compare/main...$1" "{\"status\":\"$2\"}"; }
  fx_runs() {
    fx_put "repos/$REPO/actions/workflows/ci.yml/runs?head_sha=$1&event=push&branch=main&per_page=100" \
      "{\"total_count\":1,\"workflow_runs\":$2}"
  }
  # run_obj <id> <run_number> <attempt> <status> <conclusion|null> <sha> [event] [branch]
  run_obj() {
    jq -nc --argjson id "$1" --argjson n "$2" --argjson a "$3" --arg status "$4" \
      --arg conc "$5" --arg sha "$6" --arg ev "${7:-push}" --arg br "${8:-main}" \
      '{id:$id, run_number:$n, run_attempt:$a, status:$status,
        conclusion:(if $conc == "null" then null else $conc end),
        event:$ev, head_branch:$br, head_sha:$sha}'
  }
  fx_jobs() { # <run id> <attempt> <total_count> <jobs json>
    fx_put "repos/$REPO/actions/runs/$1/attempts/$2/jobs?per_page=100" \
      "{\"total_count\":$3,\"jobs\":$4}"
  }
  jobs_ok() { jq -nc --argjson n "$1" '[range(1; $n + 1) | {name: "job \(.)", conclusion: "success"}]'; }
  # one_job <name> <conclusion>: a jobs array of n-1 successes plus this job.
  jobs_with() { # <n> <name> <conclusion>
    jq -nc --argjson n "$1" --arg name "$2" --arg c "$3" \
      '[range(1; $n) | {name: "job \(.)", conclusion: "success"}] + [{name: $name, conclusion: $c}]'
  }

  # row <id> <want exit> <expectation>...
  # An expectation is `+text` (the output holds it) or `-text` (it does not).
  row() {
    local id="$1" want="$2" out code bad=0 e
    shift 2
    out=$(
      export GITHUB_EVENT_NAME="$E_EVENT" GITHUB_REF_TYPE="$E_REFTYPE" GITHUB_REF="$E_REF" \
        GITHUB_SHA="$E_SHA" GITHUB_REPOSITORY="$E_REPO"
      FIXTURE_DIR="$FX"
      gate_main 2>&1
    ) && code=0 || code=$?
    rows=$((rows + 1))
    [ "$code" = "$want" ] || { bad=1; echo "FAIL $id: exit $code, expected $want"; }
    for e in "$@"; do
      case "$e" in
        +*) [[ "$out" == *"${e#+}"* ]] || { bad=1; echo "FAIL $id: output lacks '${e#+}'"; } ;;
        -*) [[ "$out" != *"${e#-}"* ]] || { bad=1; echo "FAIL $id: output has '${e#-}'"; } ;;
      esac
    done
    if [ "$bad" -eq 0 ]; then
      echo "ok $id"
    else
      failed=$((failed + 1))
      printf '%s\n' "$out" | sed 's/^/    | /'
    fi
  }

  local green="$SHA_OK is on main"

  new_row; fx_compare "$SHA_OK" behind
  fx_runs "$SHA_OK" "[$(run_obj 41251294850 77 1 completed success "$SHA_OK")]"
  fx_jobs 41251294850 1 13 "$(jobs_ok 13)"
  row G1-all-success 0 "+on main: $green (compare status: behind)" \
    "+all 13 ci.yml jobs succeeded in run 41251294850 attempt 1" "+GATE PASSED"

  new_row; fx_compare "$SHA_OK" identical
  fx_runs "$SHA_OK" "[$(run_obj 41251294850 77 1 completed success "$SHA_OK")]"
  fx_jobs 41251294850 1 13 "$(jobs_ok 13)"
  row G2-identical-passes 0 "+(compare status: identical)" "+GATE PASSED"

  new_row; fx_compare "$SHA_OK" behind
  fx_runs "$SHA_OK" "[$(run_obj 47245572013 60 1 completed failure "$SHA_OK")]"
  row G3-run-failure 1 "+ci.yml run 47245572013 on $SHA_OK concluded failure, not success" \
    "+GATE: 1 refusal(s); nothing is published." "-GATE PASSED"

  new_row; fx_compare "$SHA_OK" behind
  fx_runs "$SHA_OK" "[$(run_obj 47245572013 60 1 completed success "$SHA_OK")]"
  fx_jobs 47245572013 1 13 "$(jobs_with 13 'ddphotos page parity (native vs wasm)' failure)"
  row G4-one-job-failure 1 "+not every ci.yml job on $SHA_OK succeeded (of 13):" \
    "+failure: ddphotos page parity (native vs wasm)" "-is a docs-only commit" "-GATE PASSED"

  new_row; E_SHA=$SHA_DOCS; fx_compare "$SHA_DOCS" identical
  fx_runs "$SHA_DOCS" "[$(run_obj 50456154883 900 1 completed success "$SHA_DOCS")]"
  fx_jobs 50456154883 1 13 "$(jq -nc '
    [range(1; 8) | {name: "job \(.)", conclusion: "success"}]
    + ["wasm round-trip tests (Node)", "lean build (--no-default-features)",
       "heic feature (build / test / clippy, system libheif)",
       "webp-lossy feature (build / test / clippy)", "msrv (rust 1.90.0)",
       "ddphotos page parity (native vs wasm)"]
      | map(if type == "string" then {name: ., conclusion: "skipped"} else . end)')"
  row G5-skipped-only 1 \
    "+$SHA_DOCS is a docs-only commit: ci.yml run 50456154883 passed but skipped these jobs:" \
    "+  skipped: wasm round-trip tests (Node)" "+  skipped: ddphotos page parity (native vs wasm)" \
    "+Tag the release commit itself, the last commit whose ci.yml ran every job, not a later docs-only commit." \
    "-not every ci.yml job" "-GATE PASSED"

  new_row; fx_compare "$SHA_OK" behind
  fx_runs "$SHA_OK" "[$(run_obj 47245572013 60 1 completed success "$SHA_OK")]"
  fx_jobs 47245572013 1 13 "$(jq -nc '
    [range(1; 11) | {name: "job \(.)", conclusion: "success"}]
    + [{name: "wasm round-trip tests (Node)", conclusion: "skipped"},
       {name: "lean build (--no-default-features)", conclusion: "failure"},
       {name: "msrv (rust 1.90.0)", conclusion: "skipped"}]')"
  row G6-skipped-and-failure 1 "+not every ci.yml job on $SHA_OK succeeded (of 13):" \
    "+skipped: wasm round-trip tests (Node)" "+failure: lean build" "-is a docs-only commit" "-GATE PASSED"

  new_row; fx_compare "$SHA_OK" behind
  fx_runs "$SHA_OK" "[$(run_obj 48223905581 500 1 completed success "$SHA_OK")]"
  fx_jobs 48223905581 1 0 '[]'
  row G7-zero-jobs 1 "+has no jobs, so nothing was tested" "-GATE PASSED"

  new_row; fx_compare "$SHA_OK" behind
  fx_runs "$SHA_OK" "[$(run_obj 48223905581 500 1 completed cancelled "$SHA_OK")]"
  row G8-cancelled 1 "+ci.yml run 48223905581 on $SHA_OK concluded cancelled, not success" \
    "-GATE PASSED"

  new_row; fx_compare "$SHA_OK" behind
  fx_runs "$SHA_OK" "[$(run_obj 9 9 1 in_progress null "$SHA_OK")]"
  row G9-in-progress 1 "+ci.yml run 9 on $SHA_OK is in_progress, not completed." \
    "+Wait for it to finish, then use Re-run failed jobs" "-GATE PASSED"

  new_row; fx_compare "$SHA_OK" behind; fx_runs "$SHA_OK" '[]'
  row G10-no-run 1 "+no ci.yml push run on main for $SHA_OK" "-GATE PASSED"

  # Three green runs, each failing exactly one of the three filter clauses.
  new_row; fx_compare "$SHA_OK" behind
  fx_runs "$SHA_OK" "[$(run_obj 21 21 1 completed success "$SHA_OK" pull_request main),
    $(run_obj 22 22 1 completed success "$SHA_OK" push some-branch),
    $(run_obj 23 23 1 completed success "$SHA_DOCS" push main)]"
  fx_jobs 21 1 2 "$(jobs_ok 2)"; fx_jobs 22 1 2 "$(jobs_ok 2)"; fx_jobs 23 1 2 "$(jobs_ok 2)"
  row G11-other-runs-ignored 1 "+no ci.yml push run on main for $SHA_OK" "-GATE PASSED"

  new_row; fx_compare "$SHA_OK" ahead
  fx_runs "$SHA_OK" "[$(run_obj 10 10 1 completed success "$SHA_OK")]"; fx_jobs 10 1 2 "$(jobs_ok 2)"
  row G12a-compare-ahead 1 "+$SHA_OK is not an ancestor of main (compare status: ahead). Tag a commit on main." \
    "+GATE: 1 refusal(s); nothing is published." "-GATE PASSED"

  new_row; fx_compare "$SHA_OK" diverged
  fx_runs "$SHA_OK" "[$(run_obj 10 10 1 completed success "$SHA_OK")]"; fx_jobs 10 1 2 "$(jobs_ok 2)"
  row G12b-compare-diverged 1 "+is not an ancestor of main (compare status: diverged)" "-GATE PASSED"

  new_row; E_SHA=$SHA_OFF; fx_compare "$SHA_OFF" ahead; fx_runs "$SHA_OFF" '[]'
  row G13-both-refusals 1 "+$SHA_OFF is not an ancestor of main (compare status: ahead)" \
    "+no ci.yml push run on main for $SHA_OFF" "+GATE: 2 refusal(s); nothing is published." \
    "-GATE PASSED"

  # Re-run failed jobs: attempt 1 had a cancelled job, attempt 3 is all green.
  new_row; fx_compare "$SHA_OK" behind
  fx_runs "$SHA_OK" "[$(run_obj 41251779509 70 3 completed success "$SHA_OK")]"
  fx_jobs 41251779509 1 9 "$(jobs_with 9 'build (aarch64)' cancelled)"
  fx_jobs 41251779509 3 9 "$(jobs_ok 9)"
  row G14-latest-attempt-read 0 "+all 9 ci.yml jobs succeeded in run 41251779509 attempt 3" "+GATE PASSED"

  new_row; fx_compare "$SHA_OK" behind
  fx_runs "$SHA_OK" "[$(run_obj 41251779509 70 1 completed success "$SHA_OK")]"
  fx_jobs 41251779509 1 9 "$(jobs_with 9 'build (aarch64)' cancelled)"
  row G15-attempt-1-cancelled-job 1 "+cancelled: build (aarch64)" "-GATE PASSED"

  new_row; fx_compare "$SHA_OK" behind
  fx_runs "$SHA_OK" "[$(run_obj 11 11 1 completed failure "$SHA_OK"), $(run_obj 10 10 1 completed success "$SHA_OK")]"
  fx_jobs 10 1 2 "$(jobs_ok 2)"
  row G16-newest-run-newest-first 1 "+ci.yml run 11 on $SHA_OK concluded failure" "-GATE PASSED"

  new_row; fx_compare "$SHA_OK" behind
  fx_runs "$SHA_OK" "[$(run_obj 10 10 1 completed success "$SHA_OK"), $(run_obj 11 11 1 completed failure "$SHA_OK")]"
  fx_jobs 10 1 2 "$(jobs_ok 2)"
  row G16-newest-run-newest-last 1 "+ci.yml run 11 on $SHA_OK concluded failure" "-GATE PASSED"

  new_row; fx_compare "$SHA_OK" behind
  fx_runs "$SHA_OK" "[$(run_obj 12 12 1 completed success "$SHA_OK")]"
  fx_jobs 12 1 101 "$(jobs_ok 1)"
  row G17-job-count-mismatch 1 "+reports 101 jobs but lists 1" "-GATE PASSED"

  new_row
  row G18-api-unreadable 1 "+could not compare $SHA_OK with main" "+could not list ci.yml runs for $SHA_OK" \
    "+GATE: 2 refusal(s)" "-GATE PASSED"

  new_row; E_SHA=5a912302
  row G19-short-sha 1 "+'5a912302' is not a full 40-character SHA" "-GATE PASSED"

  # A pull request decides nothing: it proves the token can make the two reads.
  new_row; E_EVENT=pull_request; E_REFTYPE=branch; E_REF=refs/pull/293/merge
  fx_compare main identical
  fx_put "repos/$REPO/actions/workflows/ci.yml/runs?per_page=1" '{"total_count":0,"workflow_runs":[]}'
  row G20-pull-request 0 "+NOT A TAG PUSH: pull request (refs/pull/293/merge)" \
    "+token check: compare API readable" "+token check: Actions API readable" \
    "+GATE: pull request, nothing decided." "-GATE PASSED"

  new_row; E_EVENT=pull_request; E_REFTYPE=branch; E_REF=refs/pull/293/merge
  row G20b-pr-token-cannot-read 1 "+cannot read the compare API" "+needs actions: read" \
    "-GATE PASSED" "-nothing decided"

  new_row; E_EVENT=pull_request
  row G21-pr-with-tag-ref 1 "+event pull_request has ref refs/tags/v0.8.2, which is not refs/pull/*" \
    "-GATE PASSED" "-nothing decided"

  new_row; E_REFTYPE=branch; E_REF=refs/heads/main
  row G22-branch-push 1 "+a push to refs/heads/main is not a tag push" "-GATE PASSED"

  # A tag-shaped ref on a branch push is not a tag push: both halves of the check count.
  new_row; E_REFTYPE=branch; E_REF=refs/tags/v0.9.0
  row G25-tag-ref-on-branch-push 1 "+a push to refs/tags/v0.9.0 is not a tag push" "-GATE PASSED"

  new_row; E_EVENT=workflow_dispatch; E_REFTYPE=branch; E_REF=refs/heads/main
  row G23-dispatch 1 "+event workflow_dispatch is not a tag push or a pull request" "-GATE PASSED"

  new_row; E_REPO=bad
  row G24-bad-repository 1 "+repository 'bad' is not owner/name" "-GATE PASSED"

  echo "$rows rows, $failed failed"
  [ "$failed" -eq 0 ]
}

if [ "${1:-}" = "--self-test" ]; then
  if [ "$#" -ne 1 ]; then
    echo "$USAGE" >&2
    exit 2
  fi
  self_test
  exit $?
fi
if [ "$#" -ne 0 ]; then
  echo "$USAGE" >&2
  exit 2
fi
gate_main
exit $?
