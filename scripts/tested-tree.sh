#!/bin/sh
set -eu
untested=packaging/open-hpl.spec
stamps=$(git rev-parse --git-common-dir)/ohpl-tested
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

tested_tree() {
    GIT_INDEX_FILE=$work/index git update-index --force-remove "$untested"
    GIT_INDEX_FILE=$work/index git write-tree
}

case ${1:-} in
worktree)
    cp -p "$(git rev-parse --git-path index)" "$work/index"
    GIT_INDEX_FILE=$work/index git add -A
    tested_tree
    ;;
stamp)
    mkdir -p "$stamps"
    touch "$stamps/$2"
    ;;
check)
    shift
    for commit; do
        GIT_INDEX_FILE=$work/index git read-tree "$commit"
        tree=$(tested_tree)
        [ -e "$stamps/$tree" ] || exit 1
    done
    ;;
*)
    echo "usage: $0 worktree | stamp <tree> | check <commit>..." >&2
    exit 2
    ;;
esac
