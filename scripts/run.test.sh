#!/usr/bin/env bash
# Unit tests for scripts/run.sh, the GitHub Action's run step.
#
# Run:
#   bash scripts/run.test.sh
#
# Puts a stub in place of the downloaded binary. The stub prints what the real
# CLI prints for each case, so the log and the annotations a workflow user sees
# are checked without a build. Needs jq, like run.sh itself.

set -uo pipefail

script_dir=$(cd "$(dirname "$0")" && pwd)
workspace=$(mktemp -d)
trap 'rm -rf "$workspace"' EXIT
mkdir "$workspace/.agnix-bin"

pass=0
fail=0

# run_action <stdout> <stderr> <exit code> [fail-on-error]
# Sets $log to everything the step printed.
run_action() {
    printf '%s' "$1" > "$workspace/stdout"
    printf '%s' "$2" > "$workspace/stderr"
    cat > "$workspace/.agnix-bin/agnix" <<STUB
#!/bin/sh
cat "$workspace/stderr" >&2
cat "$workspace/stdout"
exit $3
STUB
    chmod +x "$workspace/.agnix-bin/agnix"
    log=$(GITHUB_WORKSPACE="$workspace" GITHUB_OUTPUT="$workspace/output" \
        FAIL_ON_ERROR="${4:-true}" bash "$script_dir/run.sh" 2>&1)
}

# assert_log <name> <text the log must contain>
assert_log() {
    if [[ "$log" == *"$2"* ]]; then
        echo "  ok   - $1"
        pass=$((pass + 1))
    else
        echo "  FAIL - $1"
        echo "         expected: $2"
        echo "         log:"
        printf '%s\n' "$log" | sed 's/^/           /'
        fail=$((fail + 1))
    fi
}

# refute_log <name> <text the log must not contain>
refute_log() {
    if [[ "$log" != *"$2"* ]]; then
        echo "  ok   - $1"
        pass=$((pass + 1))
    else
        echo "  FAIL - $1"
        echo "         must not contain: $2"
        fail=$((fail + 1))
    fi
}

# report <level> <file> <message>
report() {
    jq -n --arg level "$1" --arg file "$2" --arg message "$3" '{
        files_checked: 1,
        diagnostics: [{level: $level, rule: "XX-001", file: $file, line: 3, column: 1, message: $message}],
        summary: {errors: (if $level == "error" then 1 else 0 end), warnings: 0, info: 0}
    }'
}

echo "run.sh:"

run_action "$(report error CLAUDE.md "Broken link")" "" 1
assert_log "a finding in a file becomes an annotation" \
    "::error file=CLAUDE.md,line=3,col=1::Broken link [XX-001]"

# Only %, CR and LF need escaping in the text. GitHub shows an escaped colon or
# comma there as %3A or %2C. A property needs both escaped.
run_action "$(report warning "a:b,c.md" "Use one of: a, b (100%)")" "" 0
assert_log "a message keeps its colons and commas" \
    "::warning file=a%3Ab%2Cc.md,line=3,col=1::Use one of: a, b (100%25) [XX-001]"
run_action "$(report error CLAUDE.md $'Bad name\n::warning::forged')" "" 1
assert_log "a message with a line break stays one annotation" \
    "::error file=CLAUDE.md,line=3,col=1::Bad name ::warning::forged [XX-001]"

# A workflow may pass changed file names as the path. A runner reads a command
# from any line that starts with ::, so an input must not start a line.
export INPUT_PATH=$'docs\n::warning::forged'
run_action "$(report error CLAUDE.md "Broken link")" "" 1
refute_log "a path with a line break cannot forge a command" $'\n::warning::forged'
unset INPUT_PATH

# Project-level findings such as VER-001 name no file when the repository has
# no config. The empty field must not shift the ones after it.
run_action "$(report info "" "No versions pinned")" "" 0
assert_log "a finding without a file keeps its message" \
    "::notice::No versions pinned [XX-001]"

# A broken config or a missing path ends the run before any report exists. The
# reason is only on stderr, and with fail-on-error off the job stays green.
reason="Error: Failed to parse config '.agnix.toml'"
run_action "" "$reason" 1
assert_log "a run without a report shows the reason" "$reason"
run_action "" "$reason" 1 false
assert_log "a run without a report shows the reason with fail-on-error off" "$reason"

refute_log "a run without a report prints no counts" "Errors: 0"

# A binary that is killed prints nothing at all.
run_action "" "" 137
assert_log "a run that ends without a word shows its exit code" "agnix exited 137"

# Text on stderr beside a report must not spoil the report.
run_action "$(report error CLAUDE.md "Broken link")" "Warning: unknown tool" 1
assert_log "a report beside a message on stderr is still read" "Errors: 1"
assert_log "a message on stderr beside a report is shown" "::warning::Warning: unknown tool"

# Config warnings are part of the report.
with_config_warning=$(report error CLAUDE.md "Broken link" | jq \
    '. + {config_warnings: [{field: "tools", message: "Unknown tool: claude", suggestion: "Use claude-code"}]}')
run_action "$with_config_warning" "" 1
assert_log "a config warning in the report becomes an annotation" \
    "::warning::Config warning: [tools] Unknown tool: claude (Use claude-code)"
assert_log "a report with a config warning is still counted" "Errors: 1"

# An empty SARIF file fails the upload step with an unrelated error.
export INPUT_FORMAT=sarif
run_action "" "$reason" 1
refute_log "a run without a report names no SARIF file" "agnix-results.sarif"
run_action "$(report error CLAUDE.md "Broken link")" "" 1
assert_log "a run with a report names the SARIF file" "agnix-results.sarif"

echo
echo "passed: $pass  failed: $fail"
[[ "$fail" -eq 0 ]]
