#!/bin/sh
# sh mac/fetch.sh [branch] : sends the current commit to GitHub's Mac, waits, and unpacks what it saw in art/out/macsaw
cd "$(dirname "$0")/.."
export GIT_TERMINAL_PROMPT=0
old=$(git ls-remote origin refs/heads/mac-results | cut -f1)
git push -q origin main "main:${1:-mac-test}" || exit 1
for i in $(seq 140); do
  sleep 10
  new=$(git ls-remote origin refs/heads/mac-results 2>/dev/null | cut -f1)
  [ -n "$new" ] && [ "$new" != "$old" ] && break
done
[ "$new" = "$old" ] && echo "nothing came back" && exit 1
git fetch -q origin +mac-results
rm -rf art/out/macsaw; mkdir -p art/out/macsaw
git archive FETCH_HEAD | tar -x -C art/out/macsaw
cd art/out/macsaw
tail -4 build.txt; grep "test result" tests.txt; cat shots.txt; grep -v "^ \|^}" check.txt; cat live1.txt live2.txt update.txt
