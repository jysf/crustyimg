#!/usr/bin/env bash
# Unpack one packaged release archive and run it, on a runner of its own OS and arch.
#
#   scripts/release-smoke.sh <target> <artifact-dir> <plan.json>
#   scripts/release-smoke.sh --self-test
#
# Run from the repo root, once per target, after the builds and before `host`. It
# proves the archive that would be published is not a pile of bytes: it unpacks, the
# binary starts, reports the version being released, and converts a real AVIF to a PNG
# that an independent reader (scripts/png-check.py) accepts.
#
# Steps, each a SMOKE FAIL (exit 1) if it does not hold:
#   1. python 3.8+ and jq are on PATH
#   2. the expected version: the tag without its `v` on a tag push; Cargo.toml's
#      version on a pull request; any other event is refused
#   3. the archive: the manifest's ONE `executable-zip` for this target. Never a glob,
#      so a sibling target's archive can never stand in for a missing one
#   4. unpack it with Python's standard library (`tar` may not read a zip on Windows)
#   5. the binary is in the archive, as `<archive name>/<exe>` or at the root
#   6. `--version` is exactly `crustyimg <version>`
#   7. `convert --format png` of tests/fixtures/avif/photo_128.avif exits 0 and writes a
#      128x128 PNG that png-check.py can read
#
# The work folder is smoke-work/ under the repo root, not a temp dir: on Windows the
# native python.exe and crustyimg.exe both get a plain relative path.
#
# Exit codes: 0 ok, 1 failed, 2 usage.
set -uo pipefail

USAGE='usage: release-smoke.sh <target> <artifact-dir> <plan.json> | --self-test'
FIXTURE=tests/fixtures/avif/photo_128.avif
WORK=smoke-work

# fail <message>: print and exit. Never call it inside $( ... ): the message would be
# captured and lost. Set a global instead and call fail from the top level.
fail() {
  echo "SMOKE FAIL: $*"
  exit 1
}

# find_python: set PY to a python 3.8+ on PATH, or fail. Sets a global and never runs
# inside $( ... ), so its failure message reaches the log.
PY=""
find_python() {
  local candidate
  for candidate in python3 python; do
    if command -v "$candidate" > /dev/null 2>&1 \
      && "$candidate" -c 'import sys; sys.exit(0 if sys.version_info >= (3, 8) else 1)' > /dev/null 2>&1; then
      PY="$candidate"
      return
    fi
  done
  fail "no python3 (3.8 or newer) on PATH; the runner image has one, or actions/setup-python did not run."
}

# expected_version: set EXPECTED to the version this run must be shipping, from the
# runner's own state, or fail. Sets a global, as find_python does.
EXPECTED=""
expected_version() {
  local event="${GITHUB_EVENT_NAME:-}" ref_type="${GITHUB_REF_TYPE:-}" ref_name="${GITHUB_REF_NAME:-}"
  case "$event" in
    push)
      if [ "$ref_type" != "tag" ]; then
        fail "cannot tell the version to expect: a push to $ref_name is not a tag push."
      fi
      EXPECTED="${ref_name#v}"
      [ -n "$EXPECTED" ] || fail "the tag name is empty, so there is no version to expect."
      ;;
    pull_request)
      # No tag on a pull request: the version in Cargo.toml is the one that would ship.
      EXPECTED=$(sed -n -E 's/^version[[:space:]]*=[[:space:]]*"([^"]*)".*/\1/p' Cargo.toml | head -n 1)
      [ -n "$EXPECTED" ] || fail "cannot read the package version from Cargo.toml."
      ;;
    *)
      fail "cannot tell the version to expect: event ${event:-none} is not a tag push or a pull request."
      ;;
  esac
}

smoke_main() {
  local target="$1" dir="$2" plan="$3"
  local count archive exe stem bin got rc png_out

  find_python
  expected_version

  # The archive is the manifest's one executable-zip for this target, never a glob.
  count=$(jq --arg t "$target" \
    '[.artifacts | to_entries[] | select(.value.kind == "executable-zip" and .value.target_triples == [$t])] | length' \
    "$plan" 2> /dev/null) || fail "cannot read the manifest $plan (is jq on PATH, and is it dist's manifest?)."
  if [ "$count" = "0" ]; then
    fail "no executable-zip for $target in the manifest (found 0)."
  elif [ "$count" != "1" ]; then
    fail "$count executable-zips for $target in the manifest, expected 1."
  fi
  archive=$(jq -r --arg t "$target" \
    '.artifacts | to_entries[] | select(.value.kind == "executable-zip" and .value.target_triples == [$t]) | .key' "$plan")
  exe=$(jq -r --arg t "$target" \
    '.artifacts | to_entries[] | select(.value.kind == "executable-zip" and .value.target_triples == [$t])
     | .value.assets[]? | select(.kind == "executable") | .path' "$plan" | head -n 1)
  [ -n "$exe" ] || fail "the manifest lists no executable for $archive."
  [ -f "$dir/$archive" ] || fail "archive $archive not found in $dir."

  # Unpack with Python: Git Bash's tar may not read a zip.
  rm -rf "$WORK"
  mkdir -p "$WORK/unpacked"
  "$PY" -I -c '
import sys, tarfile, zipfile
archive, dest = sys.argv[1], sys.argv[2]
if archive.endswith(".zip"):
    with zipfile.ZipFile(archive) as z:
        z.extractall(dest)
else:
    with tarfile.open(archive) as t:
        if hasattr(tarfile, "data_filter"):
            t.extractall(dest, filter="data")
        else:
            t.extractall(dest)
' "$dir/$archive" "$WORK/unpacked" || fail "cannot unpack $archive."

  stem="${archive%.tar.xz}"
  stem="${stem%.zip}"
  if [ -f "$WORK/unpacked/$stem/$exe" ]; then
    bin="$WORK/unpacked/$stem/$exe"
  elif [ -f "$WORK/unpacked/$exe" ]; then
    bin="$WORK/unpacked/$exe"
  else
    fail "$exe not found in $archive (looked for $stem/$exe and $exe)."
  fi
  chmod +x "$bin"

  got=$("$bin" --version 2>&1) || fail "--version exited non-zero: $got"
  if [ "$got" != "crustyimg $EXPECTED" ]; then
    fail "--version printed '$got', expected 'crustyimg $EXPECTED'."
  fi
  echo "version ok: $got"

  [ -f "$FIXTURE" ] || fail "fixture $FIXTURE is missing; run from the repo root."
  "$bin" convert --format png -o "$WORK/out.png" "$FIXTURE" > "$WORK/convert.log" 2>&1 && rc=0 || rc=$?
  [ "$rc" -eq 0 ] || fail "convert exited $rc: $(tr '\n' ' ' < "$WORK/convert.log")"

  png_out=$("$PY" -I scripts/png-check.py "$WORK/out.png" 128 128) && rc=0 || rc=$?
  [ "$rc" -eq 0 ] || fail "$png_out"
  echo "$png_out"

  echo "SMOKE OK: $target, $archive, crustyimg $EXPECTED"
}

self_test() {
  local self rows=0 failed=0 T REPO_DIR IN
  local E_TARGET E_EVENT E_REFTYPE E_REFNAME E_PATH ARCH_NAME
  self="$(cd "$(dirname "$0")" && pwd)/$(basename "$0")"
  local png_check="${self%/*}/png-check.py"
  T=$(mktemp -d)
  # shellcheck disable=SC2064  # expand $T now, while it is set
  trap "rm -rf '$T'" EXIT
  REPO_DIR="$T/repo"
  IN="$T/in"

  # A PNG made by png-check.py's own writer, not by any crustyimg binary.
  python3 -I -c '
import importlib.util, sys
spec = importlib.util.spec_from_file_location("pc", sys.argv[1])
mod = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mod)
open(sys.argv[2], "wb").write(mod.make_png(128, 128))
open(sys.argv[3], "wb").write(mod.make_png(64, 64))
' "$png_check" "$T/good.png" "$T/small.png"
  printf 'this is not a png\n' > "$T/text.png"

  # new_row <target>: a fresh repo folder, an empty artifact folder, a tag push of v0.8.2.
  new_row() {
    rm -rf "$REPO_DIR" "$IN"
    mkdir -p "$REPO_DIR/scripts" "$REPO_DIR/tests/fixtures/avif" "$IN"
    cp "$png_check" "$REPO_DIR/scripts/png-check.py"
    printf 'stand-in fixture\n' > "$REPO_DIR/$FIXTURE"
    printf '[package]\nname = "crustyimg"\nversion = "1.2.3"\n' > "$REPO_DIR/Cargo.toml"
    E_TARGET="$1"
    E_EVENT=push
    E_REFTYPE=tag
    E_REFNAME=v0.8.2
    E_PATH=""
  }

  # mk_bin <file> <version> <convert mode: ok|text|small|fail>: a /bin/sh stand-in for crustyimg.
  mk_bin() {
    local src
    case "$3" in
      ok) src="$T/good.png" ;;
      small) src="$T/small.png" ;;
      *) src="$T/text.png" ;;
    esac
    # The stand-in's own $1 and $5 must stay literal, so these lines use single quotes.
    # shellcheck disable=SC2016
    {
      echo '#!/bin/sh'
      echo 'case "$1" in'
      echo "  --version) echo 'crustyimg $2' ;;"
      if [ "$3" = fail ]; then
        echo '  convert) echo "convert: cannot decode" >&2; exit 1 ;;'
      else
        # crustyimg convert --format png -o OUT FILE: OUT is the fifth argument.
        echo "  convert) cp '$src' \"\$5\" ;;"
      fi
      echo 'esac'
    } > "$1"
    chmod +x "$1"
  }

  # pack <tar|zip> <out> <folder in the archive or ""> <name in the archive> <source file>
  pack() {
    python3 -I -c '
import sys, tarfile, zipfile
kind, out, prefix, name, src = sys.argv[1:6]
inner = (prefix + "/" if prefix else "") + name
if kind == "zip":
    with zipfile.ZipFile(out, "w") as z:
        z.write(src, inner)
else:
    with tarfile.open(out, "w:xz") as t:
        t.add(src, inner)
' "$@"
  }

  # make_archive <target> <version> <mode> [name in the archive]: the target's archive in $IN.
  make_archive() {
    local target="$1" bin="$T/crustyimg-stand-in" exe=crustyimg inner="${4:-}"
    mk_bin "$bin" "$2" "$3"
    case "$target" in
      *windows*)
        exe=crustyimg.exe
        ARCH_NAME="crustyimg-$target.zip"
        pack zip "$IN/$ARCH_NAME" "" "${inner:-$exe}" "$bin"
        ;;
      *)
        ARCH_NAME="crustyimg-$target.tar.xz"
        pack tar "$IN/$ARCH_NAME" "crustyimg-$target" "${inner:-$exe}" "$bin"
        ;;
    esac
  }

  # mk_plan <name|kind|targets (comma list)|exe path>...: a dist-manifest.json.
  mk_plan() {
    jq -n '{artifacts: ([$ARGS.positional[] | split("|")
      | {key: .[0], value: {kind: .[1], target_triples: (.[2] | split(",")),
          assets: (if .[3] == "" then null
                   else [{kind: "executable", name: "crustyimg", path: .[3]}] end)}}]
      | from_entries)}' --args "$@" > "$IN/plan.json"
  }

  # row <id> <want exit> <expectation>...   (`+text` is present, `-text` is absent)
  row() {
    local id="$1" want="$2" out code bad=0 e
    shift 2
    out=$(
      cd "$REPO_DIR" && PATH="${E_PATH:-$PATH}" \
        GITHUB_EVENT_NAME="$E_EVENT" GITHUB_REF_TYPE="$E_REFTYPE" GITHUB_REF_NAME="$E_REFNAME" \
        "$BASH" "$self" "$E_TARGET" ../in ../in/plan.json 2>&1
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

  local MAC=aarch64-apple-darwin LINUX=x86_64-unknown-linux-gnu WIN=x86_64-pc-windows-msvc
  local INTEL=x86_64-apple-darwin

  new_row "$MAC"; make_archive "$MAC" 0.8.2 ok
  mk_plan "$ARCH_NAME|executable-zip|$MAC|crustyimg"
  row S1-tarball-ok 0 "+version ok: crustyimg 0.8.2" "+decode ok: 128x128" \
    "+SMOKE OK: $MAC, crustyimg-$MAC.tar.xz, crustyimg 0.8.2"

  new_row "$WIN"; make_archive "$WIN" 0.8.2 ok
  mk_plan "$ARCH_NAME|executable-zip|$WIN|crustyimg.exe"
  row S2-zip-ok 0 "+version ok: crustyimg 0.8.2" "+SMOKE OK: $WIN, crustyimg-$WIN.zip, crustyimg 0.8.2"

  new_row "$MAC"; E_REFNAME=v0.9.0-rc.1; make_archive "$MAC" 0.8.2 ok
  mk_plan "$ARCH_NAME|executable-zip|$MAC|crustyimg"
  row S3-wrong-version 1 "+SMOKE FAIL: --version printed 'crustyimg 0.8.2', expected 'crustyimg 0.9.0-rc.1'" \
    "-SMOKE OK"

  new_row "$LINUX"; E_EVENT=pull_request; E_REFTYPE=branch; E_REFNAME=293/merge
  make_archive "$LINUX" 1.2.4 ok
  mk_plan "$ARCH_NAME|executable-zip|$LINUX|crustyimg"
  row S4-pr-uses-cargo-toml 1 "+--version printed 'crustyimg 1.2.4', expected 'crustyimg 1.2.3'" "-SMOKE OK"

  new_row "$LINUX"; E_EVENT=pull_request; E_REFTYPE=branch; E_REFNAME=293/merge
  make_archive "$LINUX" 1.2.3 ok
  mk_plan "$ARCH_NAME|executable-zip|$LINUX|crustyimg"
  row S5-pr-ok 0 "+version ok: crustyimg 1.2.3" "+SMOKE OK: $LINUX, crustyimg-$LINUX.tar.xz, crustyimg 1.2.3"

  new_row "$MAC"; make_archive "$MAC" 0.8.2 text
  mk_plan "$ARCH_NAME|executable-zip|$MAC|crustyimg"
  row S6-output-not-png 1 "+SMOKE FAIL: png-check: smoke-work/out.png: not a PNG" "-SMOKE OK"

  new_row "$MAC"; make_archive "$MAC" 0.8.2 small
  mk_plan "$ARCH_NAME|executable-zip|$MAC|crustyimg"
  row S7-output-wrong-size 1 "+size is 64x64, expected 128x128" "-SMOKE OK"

  new_row "$MAC"; make_archive "$MAC" 0.8.2 fail
  mk_plan "$ARCH_NAME|executable-zip|$MAC|crustyimg"
  row S8-convert-fails 1 "+SMOKE FAIL: convert exited 1" "-SMOKE OK"

  # The linux archive is wrong (it prints another version); a good aarch64 archive sits beside it.
  new_row "$LINUX"; make_archive "$MAC" 0.8.2 ok; make_archive "$LINUX" 9.9.9 ok
  mk_plan "crustyimg-$MAC.tar.xz|executable-zip|$MAC|crustyimg" "$ARCH_NAME|executable-zip|$LINUX|crustyimg"
  row S9-sibling-not-used 1 "+--version printed 'crustyimg 9.9.9', expected 'crustyimg 0.8.2'" "-SMOKE OK"

  new_row "$INTEL"; make_archive "$LINUX" 0.8.2 ok
  mk_plan "$ARCH_NAME|executable-zip|$LINUX|crustyimg"
  row S10a-target-not-in-plan 1 "+no executable-zip for $INTEL in the manifest (found 0)" "-SMOKE OK"

  new_row "$MAC"; make_archive "$MAC" 0.8.2 ok
  mk_plan "$ARCH_NAME|executable-zip|$MAC|crustyimg" "other-$ARCH_NAME|executable-zip|$MAC|crustyimg"
  row S10b-two-archives 1 "+2 executable-zips for $MAC in the manifest, expected 1" "-SMOKE OK"

  # The target's archive is in the manifest but not in the folder; a sibling's is.
  new_row "$LINUX"; make_archive "$MAC" 0.8.2 ok
  mk_plan "crustyimg-$MAC.tar.xz|executable-zip|$MAC|crustyimg" "crustyimg-$LINUX.tar.xz|executable-zip|$LINUX|crustyimg"
  row S10c-archive-absent 1 "+archive crustyimg-$LINUX.tar.xz not found in ../in." "-SMOKE OK"

  # An installer lists this target too, but is not an archive.
  new_row "$MAC"; make_archive "$MAC" 0.8.2 ok
  mk_plan "crustyimg-installer.sh|installer|$MAC,$LINUX|" "$ARCH_NAME|executable-zip|$MAC|crustyimg"
  row S10d-installer-ignored 0 "+SMOKE OK: $MAC"

  # dist plan also lists a checksum for the archive, with the same target: still one archive.
  new_row "$MAC"; make_archive "$MAC" 0.8.2 ok
  mk_plan "$ARCH_NAME.sha256|checksum|$MAC|" "$ARCH_NAME|executable-zip|$MAC|crustyimg"
  row S16-checksum-ignored 0 "+SMOKE OK: $MAC, $ARCH_NAME, crustyimg 0.8.2"

  # A PATH of symlinks to every tool the script uses except one.
  local TOOLS="$T/tools-no-python" TOOLS_NOJQ="$T/tools-no-jq" tool
  mkdir -p "$TOOLS" "$TOOLS_NOJQ"
  for tool in jq sed head tr rm mkdir cp chmod cat; do
    ln -s "$(command -v "$tool")" "$TOOLS/$tool"
    ln -s "$(command -v "$tool")" "$TOOLS_NOJQ/$tool"
  done
  rm "$TOOLS_NOJQ/jq"
  ln -s "$(command -v python3)" "$TOOLS_NOJQ/python3"

  new_row "$MAC"; make_archive "$MAC" 0.8.2 ok
  mk_plan "$ARCH_NAME|executable-zip|$MAC|crustyimg"
  E_PATH="$TOOLS"
  row S11-no-python 1 "+SMOKE FAIL: no python3 (3.8 or newer) on PATH" "-SMOKE OK"

  new_row "$MAC"; make_archive "$MAC" 0.8.2 ok
  mk_plan "$ARCH_NAME|executable-zip|$MAC|crustyimg"
  make_archive "$MAC" 0.8.2 ok x-no-binary-here
  row S12-binary-missing 1 "+crustyimg not found in $ARCH_NAME" "-SMOKE OK"

  new_row "$MAC"; E_REFTYPE=branch; E_REFNAME=main; make_archive "$MAC" 0.8.2 ok
  mk_plan "$ARCH_NAME|executable-zip|$MAC|crustyimg"
  row S13a-branch-push 1 "+SMOKE FAIL: cannot tell the version to expect: a push to main is not a tag push" "-SMOKE OK"

  new_row "$MAC"; E_EVENT=workflow_dispatch; E_REFTYPE=branch; E_REFNAME=main; make_archive "$MAC" 0.8.2 ok
  mk_plan "$ARCH_NAME|executable-zip|$MAC|crustyimg"
  row S13b-dispatch 1 "+SMOKE FAIL: cannot tell the version to expect: event workflow_dispatch" "-SMOKE OK"

  new_row "$MAC"; make_archive "$MAC" 0.8.2 ok
  mk_plan "$ARCH_NAME|executable-zip|$MAC|crustyimg"
  rm "$REPO_DIR/$FIXTURE"
  row S14-fixture-missing 1 "+SMOKE FAIL: fixture $FIXTURE is missing" "-SMOKE OK"

  new_row "$MAC"; make_archive "$MAC" 0.8.2 ok
  mk_plan "$ARCH_NAME|executable-zip|$MAC|crustyimg"
  E_PATH="$TOOLS_NOJQ"
  row S15-no-jq 1 "+SMOKE FAIL: cannot read the manifest" "-SMOKE OK"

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
if [ "$#" -ne 3 ]; then
  echo "$USAGE" >&2
  exit 2
fi
smoke_main "$@"
exit $?
