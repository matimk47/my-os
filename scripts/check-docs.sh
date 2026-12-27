#!/usr/bin/env bash
# Checks tracked/unignored files for broken doc paths and obvious private data.
set -euo pipefail
cd "$(dirname "$0")/.."
fail=0
mapfile -t files < <(git ls-files --cached --others --exclude-standard)

for f in "${files[@]}"; do
  [[ $f == *.md ]] || continue
  # Relative markdown links must resolve from the file's directory.
  while IFS= read -r t; do
    t=${t%%#*}
    [[ -z $t || $t == *://* ]] && continue
    [[ -e $(dirname "$f")/$t ]] || { echo "$f: broken link: $t"; fail=1; }
  done < <(grep -oP '\]\(\K[^)]+' "$f" || true)
  # Backticked .md paths are repo-root relative. baseline.md is produced in Phase 1.
  while IFS= read -r t; do
    [[ $t == docs/baseline.md || -e $t ]] || { echo "$f: missing file: $t"; fail=1; }
  done < <(grep -oP '`\K[A-Za-z0-9_./-]+\.md(?=`)' "$f" || true)
done

private='[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+\.[A-Za-z]{2,}|\b([0-9A-Fa-f]{2}:){5}[0-9A-Fa-f]{2}\b|/home/[a-z]|\b[0-9a-f]{8}-([0-9a-f]{4}-){3}[0-9a-f]{12}\b|gh[pousr]_[A-Za-z0-9]{20}|BEGIN [A-Z ]*PRIVATE KEY'
if grep -nIE "$private" -- "${files[@]}" | grep -v '^scripts/check-docs.sh:'; then
  echo "possible private data above"; fail=1
fi

[[ $fail == 0 ]] && echo "docs ok"
exit "$fail"
