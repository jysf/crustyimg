#!/bin/sh
# Fail when a committed recipe golden changed since <base> but OUTPUT_EPOCH
# (src/build/cache.rs) did not go up.
#
# The goldens in tests/fixtures/recipe_corpus/*.output pin what the recipes
# produce. A change to one means output bytes moved, and every build cache must
# stop serving the old ones: raising OUTPUT_EPOCH is how. A test that reads one
# tree cannot see this (a golden and the recorded digest can be edited together),
# so this compares against the base.
#
# An added golden is a new recipe and moves no existing output, so it needs no
# raise. A modified, deleted or renamed golden does.
#
# Usage: scripts/check-output-epoch.sh <base-revision>
set -eu

base=${1:-}
if [ -z "$base" ]; then
  echo "usage: $0 <base-revision>" >&2
  exit 2
fi

# Assigned first and checked after, so a failed diff is an error rather than
# "nothing changed".
if ! changed=$(git diff --name-only --diff-filter=a "$base" HEAD -- 'tests/fixtures/recipe_corpus/*.output'); then
  echo "error: could not diff against $base" >&2
  exit 1
fi

if [ -z "$changed" ]; then
  echo "no existing recipe golden changed since $base"
  exit 0
fi

# The epoch declared at a revision; empty when the line is absent.
epoch_at() {
  git show "$1:src/build/cache.rs" 2>/dev/null |
    sed -n 's/^pub const OUTPUT_EPOCH: u32 = \([0-9][0-9]*\);$/\1/p'
}

head_epoch=$(epoch_at HEAD)
case $head_epoch in
  '' | *[!0-9]*)
    echo "error: cannot read OUTPUT_EPOCH from src/build/cache.rs at HEAD (got '$head_epoch')" >&2
    exit 1
    ;;
esac

# A base without the line predates the epoch.
base_epoch=$(epoch_at "$base")
base_epoch=${base_epoch:-0}

if [ "$head_epoch" -gt "$base_epoch" ]; then
  echo "OUTPUT_EPOCH $base_epoch -> $head_epoch: ok"
  exit 0
fi

echo "error: recipe goldens changed, so OUTPUT_EPOCH in src/build/cache.rs must be above the base's: it is $head_epoch here and $base_epoch at the base." >&2
echo "       If the base raised it since this branch was cut, merge the base first. Then set it to $((base_epoch + 1))." >&2
echo "$changed" | sed 's/^/  changed: /' >&2
exit 1
