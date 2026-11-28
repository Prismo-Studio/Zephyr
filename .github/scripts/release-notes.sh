#!/usr/bin/env bash
# Prints the release notes for a version from its CHANGELOG.md section.
set -euo pipefail

version="$1"
repo="${GITHUB_REPOSITORY:-Prismo-Studio/Zephyr}"

section=$(awk -v header="## [$version]" '
  index($0, header) == 1 { found = 1; next }
  found && /^## \[/ { exit }
  found { print }
' CHANGELOG.md)

if [ -z "$(printf '%s' "$section" | tr -d '[:space:]')" ]; then
  echo "CHANGELOG.md has no section for $version" >&2
  exit 1
fi

previous=$(git tag --list 'v*' --sort=-v:refname | grep -vx "v$version" | head -n 1 || true)

echo "# Zephyr $version"
echo
printf '%s\n' "$section" |
  sed 's/^### /## /' |
  awk '
    /^  [^ ]/ && buffer != "" { sub(/^  /, ""); buffer = buffer " " $0; next }
    { if (started) print buffer; buffer = $0; started = 1 }
    END { if (started) print buffer }
  ' |
  awk 'NF { seen = 1 } seen'

if [ -n "$previous" ]; then
  printf '\n---\n\n**Full diff**: [%s...v%s](https://github.com/%s/compare/%s...v%s)\n' \
    "$previous" "$version" "$repo" "$previous" "$version"
fi
