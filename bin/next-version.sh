#!/bin/bash

# Print the next X.M.Z version from the v* git tags and the current month.
# Usage: bin/next-version.sh [--major] [--month <1-12>]

set -euo pipefail

fail() {
    echo "Error: $1" >&2
    exit 1
}

MAJOR=false
MONTH=$(TZ=Asia/Ho_Chi_Minh date +%m)

while [ $# -gt 0 ]; do
    case "$1" in
        --major) MAJOR=true ;;
        --month)
            [ $# -ge 2 ] || fail "--month needs a value"
            MONTH="$2"
            shift
            ;;
        *) fail "unknown argument $1" ;;
    esac
    shift
done

# SemVer forbids leading zeros, and bash would read 08 and 09 as octal.
MONTH="${MONTH#0}"
[[ "$MONTH" =~ ^([1-9]|1[0-2])$ ]] || fail "month must be 1 to 12"

TAG_PATTERN='^v(0|[1-9][0-9]*)\.([1-9]|1[0-2])\.([0-9]|[1-9][0-9])$'
TAGS=$(git tag -l 'v*' --sort=v:refname)

while IFS= read -r tag; do
    [ -z "$tag" ] && continue
    [[ "$tag" =~ $TAG_PATTERN ]] || fail "tag $tag does not match vX.M.Z"
done <<< "$TAGS"

if [ -z "$TAGS" ]; then
    echo "0.$MONTH.0"
    exit 0
fi

HIGHEST=$(tail -n 1 <<< "$TAGS")
IFS=. read -r X M Z <<< "${HIGHEST#v}"

if [ "$MAJOR" = true ]; then
    echo "$((X + 1)).$MONTH.0"
elif [ "$MONTH" -eq "$M" ]; then
    [ "$Z" -lt 99 ] || fail "Z would pass 99"
    echo "$X.$M.$((Z + 1))"
elif [ "$MONTH" -gt "$M" ]; then
    echo "$X.$MONTH.0"
else
    fail "$X.$MONTH.0 is not higher than $HIGHEST; use --major"
fi
