#!/usr/bin/env bash
# Checks the model of the game in docs/model and writes the tree of its paths.
#
#   scripts/model.sh          both
#   scripts/model.sh paths    only the paths, which takes some seconds
#
# Needs Java 11 or later. The checker of TLA+ is downloaded once.
set -euo pipefail
cd "$(dirname "$0")/.."

model=$PWD/docs/model
tools=$PWD/target/tla
jar=$tools/tla2tools-1.7.4.jar
sum=936a262061c914694dfd669a543be24573c45d5aa0ff20a8b96b23d01e050e88

mkdir -p "$tools"
if [[ ! -f $jar ]]; then
  curl --fail --silent --show-error --location --output "$jar.part" \
    https://github.com/tlaplus/tlaplus/releases/download/v1.7.4/tla2tools.jar
  shasum -a 256 -c <<<"$sum  $jar.part" >/dev/null
  mv "$jar.part" "$jar"
fi

# check <module> <workers>: the checker stops with an error when a property fails.
check() {
  java -XX:+UseParallelGC -cp "$jar" tlc2.TLC -workers "$2" -deadlock \
    -metadir "$tools/states" -config "$model/$1.cfg" "$model/$1.tla"
}

if [[ ${1:-} != paths ]]; then
  check Duatbound auto | grep -vE '^(Parsing|Semantic|Starting|Running|  )'
fi

# With one worker, the steps come in the same order every time, and the shortest
# way to a state comes first. The tree goes on only there.
check Paths 1 >"$tools/steps.txt" || { grep -v STEP "$tools/steps.txt"; exit 1; }
{
  echo "# The paths through the game, written by scripts/model.sh. README.md explains them."
  awk -F ' @ ' '
    /^"STEP/ {
      sub(/"$/, "", $5)
      name[++count] = $3; to[count] = $4; text[count] = $5
      steps[$2] = steps[$2] " " count
      if (count == 1) root = $2
      if ($4 != root && !($4 in way)) way[$4] = count
    }
    function show(state, indent,   list, i, last) {
      last = split(steps[state], list, " ")
      for (i = 1; i <= last; i++) {
        print indent name[list[i]] ": " text[list[i]]
        if (way[to[list[i]]] == list[i]) show(to[list[i]], indent " ")
      }
    }
    END { show(root, "") }
  ' "$tools/steps.txt"
} >"$model/paths.txt"
echo "$(grep -c : "$model/paths.txt") steps in ${model#"$PWD/"}/paths.txt"
