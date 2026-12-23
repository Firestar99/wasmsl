#!/usr/bin/env bash
set -euo pipefail

git fetch $1 $2
josh-filter ":prefix=$3" FETCH_HEAD
git merge --allow-unrelated FILTERED_HEAD -m "import $3"
