#!/bin/sh
set -eu

examples=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
repo=$(dirname -- "$examples")
workspace=$(mktemp -d)
trap 'rm -rf -- "$workspace"' EXIT

mkdir "$workspace/regex" "$workspace/examples"
cp "$repo"/*.hirsel "$repo/hirsel.hdata" "$workspace/regex/"
cp "$examples/log_parser.hirsel" "$examples/hirsel.hdata" "$workspace/examples/"
printf '%s\n' 'pkg_v1.Workspace(members: ["regex", "examples"])' > "$workspace/hirsel.hdata"

cd "$workspace"
hirsel lock . >/dev/null
command=${1:-run}
case "$command" in
    check) hirsel check examples --frozen ;;
    run) hirsel run examples --locked --grant Stdout ;;
    *) printf 'usage: %s [check|run]\n' "$0" >&2; exit 2 ;;
esac
