#!/bin/bash
# check-release-docs.sh - Release documentation consistency check
#
# Verifies that the version and release date are consistent across the
# version files, changelogs, READMEs and the AI quick reference.
# Runs in CI (.github/workflows/release-docs-check.yml) and can be run locally.
#
# Usage: ./scripts/check-release-docs.sh [TAG]
#   TAG  optional release tag (e.g. v2.10.0). In CI, GITHUB_REF_NAME is used
#        when the workflow runs for a tag push.
#
# What it checks:
#   1. Cargo.toml, tauri.conf.json and package.json have the same version
#   2. CHANGELOG_en.md / CHANGELOG_ja.md newest entry is that version,
#      both have the same date, and the date is not in the future (JST)
#   3. README.md / README_en.md / README_ja.md version badge, release link
#      and "Ver.X.Y.Z" announcement match the version
#   4. .ai-context/core/QUICK_REFERENCE.md version matches and its
#      "Last Updated" date is not older than the release date
#   5. (tag only) the tag is v<version> and the tagged commit date is within
#      MAX_TAG_DATE_DIFF_DAYS days of the changelog date

set -u

cd "$(dirname "$0")/.." || exit 1

MAX_TAG_DATE_DIFF_DAYS=7
ERRORS=0

if [ -t 1 ]; then
    RED='\033[0;31m'; GREEN='\033[0;32m'; YELLOW='\033[1;33m'; NC='\033[0m'
else
    RED=''; GREEN=''; YELLOW=''; NC=''
fi

ok()   { echo -e "${GREEN}  OK${NC}   $1"; }
fail() {
    echo -e "${RED}  FAIL${NC} $1"
    # GitHub Actions annotation
    if [ -n "${GITHUB_ACTIONS:-}" ]; then echo "::error::$1"; fi
    ERRORS=$((ERRORS + 1))
}
section() { echo -e "\n${YELLOW}[$1]${NC}"; }

# Convert YYYY-MM-DD to days since epoch (empty on invalid date)
to_days() {
    local s
    s=$(date -u -d "$1" +%s 2>/dev/null) || return 0
    echo $((s / 86400))
}

# ---------------------------------------------------------------------------
section "1/5 Version files"

CARGO_VERSION=$(grep -m1 -E '^version[[:space:]]*=' Cargo.toml | sed -E 's/.*"([^"]+)".*/\1/')
TAURI_VERSION=$(grep -m1 -E '"version"[[:space:]]*:' tauri.conf.json | sed -E 's/.*:[[:space:]]*"([^"]+)".*/\1/')
NPM_VERSION=$(grep -m1 -E '"version"[[:space:]]*:' package.json | sed -E 's/.*:[[:space:]]*"([^"]+)".*/\1/')
VERSION="$CARGO_VERSION"

if [ -z "$VERSION" ]; then
    fail "Could not read version from Cargo.toml"
    exit 1
fi
ok "Cargo.toml version: $VERSION"

[ "$TAURI_VERSION" = "$VERSION" ] \
    && ok "tauri.conf.json version: $TAURI_VERSION" \
    || fail "tauri.conf.json version is '$TAURI_VERSION', expected '$VERSION' (from Cargo.toml)"
[ "$NPM_VERSION" = "$VERSION" ] \
    && ok "package.json version: $NPM_VERSION" \
    || fail "package.json version is '$NPM_VERSION', expected '$VERSION' (from Cargo.toml)"

# ---------------------------------------------------------------------------
section "2/5 Changelogs"

RELEASE_DATE=""
TODAY_JST=$(TZ=Asia/Tokyo date +%Y-%m-%d)
for f in CHANGELOG_en.md CHANGELOG_ja.md; do
    if [ ! -f "$f" ]; then fail "$f is missing"; continue; fi
    # First entry heading: ## [vX.Y.Z] - YYYY-MM-DD
    heading=$(grep -m1 -E '^## \[v?[0-9]+\.[0-9]+\.[0-9]+\]' "$f")
    entry_version=$(echo "$heading" | sed -nE 's/^## \[v?([0-9]+\.[0-9]+\.[0-9]+)\].*/\1/p')
    entry_date=$(echo "$heading" | sed -nE 's/^## \[v?[0-9]+\.[0-9]+\.[0-9]+\] - ([0-9]{4}-[0-9]{2}-[0-9]{2})[[:space:]]*$/\1/p')

    if [ "$entry_version" != "$VERSION" ]; then
        fail "$f newest entry is 'v$entry_version', expected 'v$VERSION'. Add a '## [v$VERSION] - YYYY-MM-DD' section at the top."
        continue
    fi
    ok "$f newest entry: v$entry_version"

    if [ -z "$entry_date" ] || [ -z "$(to_days "$entry_date")" ]; then
        fail "$f entry v$VERSION has no valid date (expected '## [v$VERSION] - YYYY-MM-DD')"
        continue
    fi
    if [[ "$entry_date" > "$TODAY_JST" ]]; then
        fail "$f entry v$VERSION date $entry_date is in the future (today is $TODAY_JST JST)"
    fi
    if [ -z "$RELEASE_DATE" ]; then
        RELEASE_DATE="$entry_date"
        ok "$f release date: $entry_date"
    elif [ "$entry_date" != "$RELEASE_DATE" ]; then
        fail "$f release date $entry_date differs from CHANGELOG_en.md ($RELEASE_DATE)"
    else
        ok "$f release date: $entry_date"
    fi
done

# ---------------------------------------------------------------------------
section "3/5 READMEs"

for f in README.md README_en.md README_ja.md; do
    if [ ! -f "$f" ]; then fail "$f is missing"; continue; fi

    badge=$(grep -m1 -oE 'badge/Version-[0-9]+\.[0-9]+\.[0-9]+' "$f" | sed 's/badge\/Version-//')
    [ "$badge" = "$VERSION" ] \
        && ok "$f version badge: $badge" \
        || fail "$f version badge is '${badge:-missing}', expected '$VERSION' (img.shields.io/badge/Version-$VERSION)"

    tag_link=$(grep -m1 -oE 'releases/tag/v[^)"[:space:]]+' "$f" | sed 's/releases\/tag\/v//')
    [ "$tag_link" = "$VERSION" ] \
        && ok "$f release link: v$tag_link" \
        || fail "$f release link is 'v${tag_link:-missing}', expected 'releases/tag/v$VERSION'"

    announce=$(grep -m1 -oE 'Ver\.[0-9]+\.[0-9]+\.[0-9]+' "$f" | sed 's/Ver\.//')
    [ "$announce" = "$VERSION" ] \
        && ok "$f announcement: Ver.$announce" \
        || fail "$f first 'Ver.X.Y.Z' announcement is 'Ver.${announce:-missing}', expected 'Ver.$VERSION'"
done

# ---------------------------------------------------------------------------
section "4/5 QUICK_REFERENCE.md"

QR=.ai-context/core/QUICK_REFERENCE.md
if [ ! -f "$QR" ]; then
    fail "$QR is missing"
else
    qr_version=$(grep -m1 -E '^\*\*Version\*\*:' "$QR" | sed -nE 's/.*v([0-9]+\.[0-9]+\.[0-9]+).*/\1/p')
    [ "$qr_version" = "$VERSION" ] \
        && ok "$QR version: v$qr_version" \
        || fail "$QR '**Version**:' is 'v${qr_version:-missing}', expected 'v$VERSION'"

    qr_date=$(grep -m1 -E '^\*\*Last Updated\*\*:' "$QR" | grep -oE '[0-9]{4}-[0-9]{2}-[0-9]{2}' | head -1)
    if [ -z "$qr_date" ] || [ -z "$(to_days "$qr_date")" ]; then
        fail "$QR has no valid date on the '**Last Updated**: YYYY-MM-DD' line"
    elif [ -n "$RELEASE_DATE" ] && [[ "$qr_date" < "$RELEASE_DATE" ]]; then
        fail "$QR Last Updated ($qr_date) is older than the release date ($RELEASE_DATE)"
    else
        ok "$QR Last Updated: $qr_date"
    fi
fi

# ---------------------------------------------------------------------------
section "5/5 Release tag"

TAG="${1:-}"
if [ -z "$TAG" ] && [ "${GITHUB_REF_TYPE:-}" = "tag" ]; then
    TAG="${GITHUB_REF_NAME:-}"
fi

if [ -z "$TAG" ]; then
    echo "  SKIP (not a tag build; pass a tag like v$VERSION to check it)"
else
    [ "$TAG" = "v$VERSION" ] \
        && ok "Tag: $TAG" \
        || fail "Tag is '$TAG' but the version files say 'v$VERSION'"

    commit_date=$(TZ=Asia/Tokyo git log -1 --format=%cd --date=format-local:%Y-%m-%d "$TAG" 2>/dev/null)
    if [ -z "$commit_date" ]; then
        fail "Could not read the commit date of $TAG (is the tag fetched?)"
    elif [ -n "$RELEASE_DATE" ]; then
        diff=$(( $(to_days "$commit_date") - $(to_days "$RELEASE_DATE") ))
        diff=${diff#-}
        if [ "$diff" -gt "$MAX_TAG_DATE_DIFF_DAYS" ]; then
            fail "Tagged commit date ($commit_date JST) is $diff days away from the changelog date ($RELEASE_DATE). Check the commit date and the changelog date."
        else
            ok "Tagged commit date: $commit_date JST (changelog: $RELEASE_DATE)"
        fi
    fi
fi

# ---------------------------------------------------------------------------
echo ""
if [ "$ERRORS" -gt 0 ]; then
    echo -e "${RED}$ERRORS check(s) failed. Fix the files above before releasing.${NC}"
    exit 1
fi
echo -e "${GREEN}All release documentation checks passed for v$VERSION.${NC}"
