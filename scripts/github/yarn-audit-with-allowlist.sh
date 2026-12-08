#!/usr/bin/env bash
set -euo pipefail

# realistically it should be very rare i add to this list, the following are loose
# guidelines for posterity i will aim to follow:
# - items with no patches and no known workarounds that cannot easily be mitigated
#   within a timely manner without serious effort
# - items that are not part of released code, e.g. dev dependencies and tooling
ALLOWED_ADVISORIES="$*"

if [ -n "$ALLOWED_ADVISORIES" ]; then
  echo "running audit with allowed advisories: $ALLOWED_ADVISORIES"
fi

IGNORE_ARGS=()
for id in $ALLOWED_ADVISORIES; do
  IGNORE_ARGS+=(--ignore "$id")
done

set +e
yarn npm audit --all --recursive --environment production ${IGNORE_ARGS[@]+"${IGNORE_ARGS[@]}"}
AUDIT_STATUS=$?
set -e

if [ "$AUDIT_STATUS" -eq 0 ]; then
    echo "✅ audit passed"
    exit 0
fi

# at one point i had this workflow create an issue, but i think that kind of
# blast messaging is probably not the best for tentative CVEs lol
echo "🚨 audit failed with non-allowed advisories"
exit 1
