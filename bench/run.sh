#!/bin/sh
# Runs bench/regex_bench.hirsel against the regex package in PACKAGE (default: this
# checkout) with the hirsel executable HIRSEL. It assembles a scratch workspace under
# ${TMPDIR:-/tmp}, because a Path dependency must name a workspace member. For a 1.x
# PACKAGE it rewrites the two calls 2.0.0 changed. See bench/README.md.
set -eu
HIRSEL=$1
BENCH=$(cd "$(dirname "$0")" && pwd)
PACKAGE=$(cd "${2:-$BENCH/..}" && pwd)
WS=$(mktemp -d "${TMPDIR:-/tmp}/regex-bench.XXXXXX")
trap 'rm -rf "$WS"' EXIT
mkdir "$WS/regex" "$WS/bench"
(cd "$PACKAGE" && git ls-files -z | xargs -0 cp --parents -t "$WS/regex")
cp "$BENCH/regex_bench.hirsel" "$BENCH/hirsel.hdata" "$WS/bench/"
sed -i 's#path: "\.\."#path: "../regex"#' "$WS/bench/hirsel.hdata"
MAJOR=$(sed -n 's/.*version: "\([0-9]*\)\..*/\1/p' "$PACKAGE/hirsel.hdata" | head -n 1)
if [ "$MAJOR" = 1 ]; then
    sed -i 's/hirsel.ai\/regex", major: 2/hirsel.ai\/regex", major: 1/' "$WS/bench/hirsel.hdata"
    sed -i 's/regex\.cache(re)/regex.cache(re, 262144)/' "$WS/bench/regex_bench.hirsel"
fi
echo 'pkg_v1.Workspace(members: ["regex", "bench"])' > "$WS/hirsel.hdata"
cd "$WS/bench"
"$HIRSEL" lock . >/dev/null
"$HIRSEL" run . --release --grant Clock --grant Stdout
