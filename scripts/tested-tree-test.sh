#!/bin/sh
set -eu
unset $(git rev-parse --local-env-vars)
src=$(cd "$(dirname "$0")/.." && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
fail() { echo "tested-tree-test: $*" >&2; exit 1; }

repo=$work/repo
mkdir -p "$repo/scripts" "$repo/.githooks" "$repo/packaging" "$work/bin"
cp "$src/scripts/tested-tree.sh" "$repo/scripts/"
cp "$src/.githooks/pre-push" "$repo/.githooks/"
cat > "$work/bin/just" <<'JUST'
#!/bin/sh
echo "$1" >> "$JUST_LOG"
[ "$1" != "${JUST_FAILS:-}" ]
JUST
chmod +x "$work/bin/just"
cd "$repo"
git init -q
git config user.name t
git config user.email t@t
git config core.hooksPath /dev/null
echo a > file
echo 1 > packaging/open-hpl.spec
git add .
git commit -q -m a
tested=$(git rev-parse HEAD)

! scripts/tested-tree.sh check HEAD || fail "unstamped HEAD passes check"
scripts/tested-tree.sh stamp "$(scripts/tested-tree.sh worktree)"
scripts/tested-tree.sh check HEAD || fail "stamped HEAD fails check"
! scripts/tested-tree.sh check missing 2>/dev/null || fail "unknown commit passes check"

echo 2 > packaging/open-hpl.spec
git commit -q -am release
released=$(git rev-parse HEAD)
scripts/tested-tree.sh check "$released" || fail "spec-only commit fails check"

echo b > file
dirty=$(scripts/tested-tree.sh worktree)
echo new > packaging/new
[ "$(scripts/tested-tree.sh worktree)" != "$dirty" ] || fail "untracked file keeps the worktree tree"
rm packaging/new
[ "$(git write-tree)" = "$(git rev-parse HEAD^{tree})" ] || fail "worktree hash touched the index"
git commit -q -am b
untested=$(git rev-parse HEAD)
! scripts/tested-tree.sh check "$tested" "$untested" || fail "check passes with one unstamped commit"

zero=0000000000000000000000000000000000000000
export PATH="$work/bin:$PATH" JUST_LOG="$work/just.log"
push() {
    : > "$JUST_LOG"
    status=0
    printf '%s\n' "$@" | .githooks/pre-push origin url || status=$?
    calls=$(tr '\n' ' ' < "$JUST_LOG")
}

push "refs/heads/a $tested refs/heads/a $zero"
[ "$status" = 0 ] && [ "$calls" = "script-check " ] || fail "tested push ran: $calls ($status)"

push "refs/heads/a $released refs/heads/a $tested"
[ "$status" = 0 ] && [ "$calls" = "script-check " ] || fail "release push ran: $calls ($status)"

push "refs/heads/a $tested refs/heads/a $zero" "refs/heads/b $untested refs/heads/b $zero"
[ "$status" = 0 ] && [ "$calls" = "test script-check " ] || fail "untested push ran: $calls ($status)"

JUST_FAILS=test push "refs/heads/b $untested refs/heads/b $zero"
[ "$status" != 0 ] && [ "$calls" = "test " ] || fail "failing test push ran: $calls ($status)"

JUST_FAILS=script-check push "refs/heads/a $tested refs/heads/a $zero"
[ "$status" != 0 ] && [ "$calls" = "script-check " ] || fail "failing script-check push ran: $calls ($status)"

push "(delete) $zero refs/heads/a $tested"
[ "$status" = 0 ] && [ "$calls" = "script-check " ] || fail "delete push ran: $calls ($status)"

echo "tested-tree-test: ok"
