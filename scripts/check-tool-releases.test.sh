#!/usr/bin/env bash
# Unit tests for the pure helpers in scripts/check-tool-releases.sh.
#
# Run:
#   bash scripts/check-tool-releases.test.sh
#
# Sources the script with CHECK_TOOL_RELEASES_LIB_ONLY=1 so only the helper
# functions load (the live release poll is skipped). Locks in the
# triage_has_relevant_changes contract: a daily release with no agnix-relevant
# bullets must be skipped, but anything with relevant bullets - or with no
# triage at all - must still open an issue. Regression guard for the
# "issue_body: unbound variable" crash that took the watcher down (the skip
# logic had been wedged inside the issue-body heredoc).

set -uo pipefail

script_dir=$(cd "$(dirname "$0")" && pwd)
CHECK_TOOL_RELEASES_LIB_ONLY=1 source "$script_dir/check-tool-releases.sh"

pass=0
fail=0

# assert_relevant <expected: open|skip> <name> <triage text>
assert_relevant() {
  local expected="$1" name="$2" triage="$3" actual
  if triage_has_relevant_changes "$triage"; then
    actual="open"
  else
    actual="skip"
  fi
  if [[ "$actual" == "$expected" ]]; then
    echo "  ok   - $name (expected $expected)"
    pass=$((pass + 1))
  else
    echo "  FAIL - $name (expected $expected, got $actual)"
    fail=$((fail + 1))
  fi
}

relevant_with_bullets=$(printf '%s\n' \
  '#### Agnix-relevant changes' \
  '- new MCP server field `transport` (matches: MCP server definition shape)' \
  '#### Irrelevant changes (not reviewed)' \
  '- perf improvements')

relevant_empty=$(printf '%s\n' \
  '#### Agnix-relevant changes' \
  '#### Irrelevant changes (not reviewed)' \
  '- perf improvements' \
  '- UI polish')

# Exact "nothing relevant" marker that scripts/glm-extract.js instructs GLM to emit.
relevant_says_none=$(printf '%s\n' \
  '#### Agnix-relevant changes' \
  '_None - this release is agnix-irrelevant._' \
  '#### Irrelevant changes (not reviewed)' \
  '5 items: model additions, UI polish, bug fixes')

relevant_is_last_section=$(printf '%s\n' \
  '#### Irrelevant changes (not reviewed)' \
  '- billing copy tweaks' \
  '#### Agnix-relevant changes' \
  '- hook event renamed (matches: Hook event names)')

assert_relevant open "bullets under relevant section"            "$relevant_with_bullets"
assert_relevant skip "relevant section empty"                    "$relevant_empty"
assert_relevant skip "relevant section says None"                "$relevant_says_none"
assert_relevant open "relevant section is last, has bullet"      "$relevant_is_last_section"
assert_relevant open "no triage ran (empty) - cannot rule out"   ""
assert_relevant open "triage without the relevant heading"       "free-form notes, no headings"

mixed_releases='[
  {"tag_name":"desktop-v0.0.4","draft":false,"prerelease":false},
  {"tag_name":"v4.0.11","draft":false,"prerelease":false},
  {"tag_name":"v4.0.12-beta.1","draft":false,"prerelease":true},
  {"tag_name":"v4.0.10","draft":false,"prerelease":false}
]'
selected=$(select_github_release_json "$mixed_releases" '^v[0-9]+\.[0-9]+\.[0-9]+$')
if [[ $(jq -r '.tag_name' <<<"$selected") == "v4.0.11" ]]; then
  echo "  ok   - GitHub release tag filter selects the core release train"
  pass=$((pass + 1))
else
  echo "  FAIL - GitHub release tag filter selected the wrong release"
  fail=$((fail + 1))
fi

# microsoft/vscode: the first tag of each VS Code release, X.Y.0 or the bare
# X.Y that 1.110 used. Recovery builds (X.Y.1 and up) share that release's
# notes page and must not open a second issue. The same repository holds the copilot/0.4x extension releases (tags
# v0.44.1 to v0.45.1), and a suffixed tag must not be read as stable either.
vscode_releases='[
  {"tag_name":"1.150.0-insider","draft":false,"prerelease":false},
  {"tag_name":"1.150.1","draft":false,"prerelease":false},
  {"tag_name":"1.150","draft":false,"prerelease":false},
  {"tag_name":"1.149.1","draft":false,"prerelease":false},
  {"tag_name":"v0.45.1","name":"copilot/0.45.1","draft":false,"prerelease":false},
  {"tag_name":"1.149.0","draft":false,"prerelease":false},
  {"tag_name":"1.148.0","draft":false,"prerelease":false}
]'
copilot_regex=$(jq -r '.tools.copilot.release_tag_regex' "$script_dir/../.github/tool-release-baselines.json")
selected=$(select_github_release_json "$vscode_releases" "$copilot_regex")
if [[ $(jq -r '.tag_name' <<<"$selected") == "1.150" ]]; then
  echo "  ok   - copilot tag filter selects the first tag of the newest VS Code release"
  pass=$((pass + 1))
else
  echo "  FAIL - copilot tag filter selected '$(jq -r '.tag_name' <<<"$selected")'"
  fail=$((fail + 1))
fi

# assert_stub <expected: stub|notes> <name> <release body>
assert_stub() {
  local expected="$1" name="$2" body="$3" actual
  if release_body_is_stub "$body"; then
    actual="stub"
  else
    actual="notes"
  fi
  if [[ "$actual" == "$expected" ]]; then
    echo "  ok   - $name (expected $expected)"
    pass=$((pass + 1))
  else
    echo "  FAIL - $name (expected $expected, got $actual)"
    fail=$((fail + 1))
  fi
}

assert_stub stub  "html_url marker body" \
  "_This source provides a version marker only. See [x](https://example.com) for the full release notes._"
assert_stub stub  "tags-fallback body" \
  "_No release notes available - this version was detected via the tags API only._"
assert_stub stub  "link-only body (VS Code release)" "https://code.visualstudio.com/updates/v1_149"
assert_stub stub  "link-only body with surrounding whitespace" $'\n  https://code.visualstudio.com/updates/v1_149\r\n'
assert_stub notes "link followed by notes" $'https://example.com/notes\n- hook event renamed'
assert_stub notes "two links" $'https://example.com/a\nhttps://example.com/b'
assert_stub notes "plain release notes" "- new MCP server field transport"
assert_stub notes "empty body" ""

echo ""
echo "Summary: pass=$pass fail=$fail"
[[ "$fail" -eq 0 ]]
