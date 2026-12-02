#!/usr/bin/env bash
# Pre-publish content check for a public repository.
# 1) Secrets: runs gitleaks when it is installed.
# 2) Private words: every line of a local denylist (not committed) must not appear
#    in tracked files. Default path: .public-denylist, or set PUBLIC_DENYLIST.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
status=0

if command -v gitleaks >/dev/null 2>&1; then
  gitleaks detect --no-banner --redact || status=1
else
  echo "note: gitleaks not installed, skipping secret scan" >&2
fi

denylist="${PUBLIC_DENYLIST:-.public-denylist}"
if [[ -f "$denylist" ]]; then
  while IFS= read -r word; do
    [[ -z "$word" || "$word" == \#* ]] && continue
    if git grep -n -I -F -i -- "$word" -- ':!.public-denylist' >/dev/null; then
      echo "denylisted text found (word hidden). Run: git grep -n -F -i -- '<word>'" >&2
      status=1
    fi
  done < "$denylist"
else
  echo "note: no denylist at $denylist" >&2
fi

exit $status
