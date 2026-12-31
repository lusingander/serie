#!/usr/bin/env bash
# Build a reproducible history with a wide graph at the top and merges below.
set -euo pipefail

export GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=/dev/null
mkdir "$1"
cd "$1"
git init -q -b main
git config user.name "Serie Demo"
git config user.email demo@example.com

revision=0
advance_date() {
    revision=$((revision + 1))
    export GIT_AUTHOR_DATE="$((1735689600 + revision * 86400)) +0000"
    export GIT_COMMITTER_DATE="$GIT_AUTHOR_DATE"
}

commit_file() {
    advance_date
    echo "$revision" >> "$1.txt"
    git add "$1.txt"
    git commit -q -m "Update $1 (revision $revision)"
}

commit_file index
for topic in parser cache history search export; do
    git switch -q -c "$topic"
    commit_file "$topic"
    commit_file "$topic"
    git switch -q main
    commit_file index
    commit_file changelog
    advance_date
    git merge -q --no-ff "$topic" -m "Merge $topic"
    commit_file notes
    commit_file index
done

# After 22 single-line scrolls, this commit should be selected.
commit_file release
for topic in docs themes filters preview; do
    git branch "$topic"
    commit_file index
done
for _ in {1..3}; do
    for topic in docs themes filters preview main; do
        git switch -q "$topic"
        commit_file "$topic"
    done
done
commit_file index
commit_file notes
commit_file changelog
