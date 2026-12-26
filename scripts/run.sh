#!/bin/bash
set -euo pipefail

# Run agnix with provided inputs
# Environment variables:
#   INPUT_PATH    - Path to validate
#   INPUT_STRICT  - Treat warnings as errors
#   INPUT_TARGET  - Target tool
#   INPUT_CONFIG  - Config file path
#   INPUT_FORMAT  - Output format
#   INPUT_VERBOSE - Verbose output
#
# Dependencies: jq (for JSON parsing)

# Escape text for GitHub workflow commands, so a linted file cannot inject one.
# Uses bash parameter substitution for portability (sed is line-oriented)

# The text after the last :: needs %, CR and LF encoded.
escape_message() {
    local value="${1-}"
    # Encode % first to avoid double-encoding
    value=${value//'%'/%25}
    # Replace actual CR and LF characters
    value=${value//$'\r'/%0D}
    value=${value//$'\n'/%0A}
    printf '%s' "$value"
}

# A property such as file= also needs : and , encoded.
escape_property() {
    local value
    value=$(escape_message "${1-}")
    value=${value//:/%3A}
    value=${value//,/%2C}
    printf '%s' "$value"
}

BIN_DIR="${GITHUB_WORKSPACE:-$(pwd)}/.agnix-bin"

# Find agnix binary (handles both Unix and Windows)
AGNIX_BASE="${BIN_DIR}/agnix"
if [ -f "${AGNIX_BASE}" ]; then
    AGNIX="${AGNIX_BASE}"
elif [ -f "${AGNIX_BASE}.exe" ]; then
    AGNIX="${AGNIX_BASE}.exe"
else
    echo "Error: agnix binary not found in ${BIN_DIR} (expected 'agnix' or 'agnix.exe')." >&2
    exit 1
fi

# Build command arguments
ARGS=()

# Path (positional argument)
PATH_ARG="${INPUT_PATH:-.}"
ARGS+=("${PATH_ARG}")

# Strict mode
if [ "${INPUT_STRICT:-false}" = "true" ]; then
    ARGS+=("--strict")
fi

# Target tool
if [ -n "${INPUT_TARGET:-}" ] && [ "${INPUT_TARGET}" != "generic" ]; then
    ARGS+=("--target" "${INPUT_TARGET}")
fi

# Config file
if [ -n "${INPUT_CONFIG:-}" ]; then
    ARGS+=("--config" "${INPUT_CONFIG}")
fi

# Verbose
if [ "${INPUT_VERBOSE:-false}" = "true" ]; then
    ARGS+=("--verbose")
fi

# Output format - always use JSON internally for parsing
ORIGINAL_FORMAT="${INPUT_FORMAT:-text}"
ARGS+=("--format" "json")

# Quoted, because an input with a line break could start a workflow command
echo "Running: agnix$(printf ' %q' "${ARGS[@]}")"

# Run agnix. The report goes to stdout and messages go to stderr, so keep them
# apart.
STDERR_FILE=$(mktemp)
trap 'rm -f "${STDERR_FILE}"' EXIT
set +e
OUTPUT=$("${AGNIX}" "${ARGS[@]}" 2> "${STDERR_FILE}")
EXIT_CODE=$?
set -e
MESSAGES=$(cat "${STDERR_FILE}")

# A rejected input, a missing path or a broken config ends agnix before it
# prints a report. The messages then hold the reason.
if [ -z "${OUTPUT}" ]; then
    echo "::error::$(escape_message "agnix exited ${EXIT_CODE} without a report${MESSAGES:+: ${MESSAGES}}")"
elif [ -n "${MESSAGES}" ]; then
    echo "::warning::$(escape_message "${MESSAGES}")"
fi

# Parse JSON output for errors and warnings
ERRORS=0
WARNINGS=0

if echo "${OUTPUT}" | jq -e '.summary' > /dev/null 2>&1; then
    ERRORS=$(echo "${OUTPUT}" | jq -r '.summary.errors // 0')
    WARNINGS=$(echo "${OUTPUT}" | jq -r '.summary.warnings // 0')
fi

# Set outputs
{
    echo "errors=${ERRORS}"
    echo "warnings=${WARNINGS}"
    if [ ${EXIT_CODE} -eq 0 ]; then
        echo "result=success"
    else
        echo "result=failure"
    fi
} >> "${GITHUB_OUTPUT:-/dev/stdout}"

# Generate GitHub annotations from diagnostics
# The delimiter is a control character: paths can contain colons (C:/path), and
# read joins repeated tabs, which drops an empty field.
# Escape all fields to prevent workflow command injection
if echo "${OUTPUT}" | jq -e '.diagnostics' > /dev/null 2>&1; then
    echo "${OUTPUT}" | jq -r '.diagnostics[] | [.level, .file, .line, .column, "\(.message) [\(.rule)]"] | map(tostring | split("\n") | join(" ")) | join("\u001f")' | while IFS=$'\x1f' read -r level file line col msg; do
        case "${level}" in
            error|warning) command="${level}" ;;
            info) command="notice" ;;
            *) continue ;;
        esac
        # A project-level finding can come without a file
        location=""
        if [ -n "${file}" ]; then
            location=" file=$(escape_property "${file}"),line=$(escape_property "${line}"),col=$(escape_property "${col}")"
        fi
        echo "::${command}${location}::$(escape_message "${msg}")"
    done

    # Problems in the config itself, such as an unknown tool name
    echo "${OUTPUT}" | jq -r '.config_warnings[]? | "Config warning: [\(.field)] \(.message)" + (if .suggestion then " (\(.suggestion))" else "" end) | split("\n") | join(" ")' | while IFS= read -r msg; do
        echo "::warning::$(escape_message "${msg}")"
    done
fi

# Handle SARIF output
if [ "${ORIGINAL_FORMAT}" = "sarif" ] && [ -n "${OUTPUT}" ]; then
    SARIF_FILE="${GITHUB_WORKSPACE:-$(pwd)}/agnix-results.sarif"

    # Build SARIF command arguments
    SARIF_ARGS=("${PATH_ARG}")
    if [ "${INPUT_STRICT:-false}" = "true" ]; then
        SARIF_ARGS+=("--strict")
    fi
    if [ -n "${INPUT_TARGET:-}" ] && [ "${INPUT_TARGET}" != "generic" ]; then
        SARIF_ARGS+=("--target" "${INPUT_TARGET}")
    fi
    if [ -n "${INPUT_CONFIG:-}" ]; then
        SARIF_ARGS+=("--config" "${INPUT_CONFIG}")
    fi
    if [ "${INPUT_VERBOSE:-false}" = "true" ]; then
        SARIF_ARGS+=("--verbose")
    fi
    SARIF_ARGS+=("--format" "sarif")

    # Re-run with SARIF format
    "${AGNIX}" "${SARIF_ARGS[@]}" > "${SARIF_FILE}" 2>/dev/null || true

    echo "sarif_file=${SARIF_FILE}" >> "${GITHUB_OUTPUT:-/dev/stdout}"
    echo "SARIF output written to ${SARIF_FILE}"
fi

# Print summary
if [ -n "${OUTPUT}" ]; then
    echo ""
    echo "agnix validation complete"
    echo "  Errors: ${ERRORS}"
    echo "  Warnings: ${WARNINGS}"
fi

# Exit based on FAIL_ON_ERROR setting
# Default: true (action fails if agnix finds errors)
# Set to false to always succeed and check 'result' output
if [ "${FAIL_ON_ERROR:-true}" = "false" ]; then
    exit 0
else
    exit ${EXIT_CODE}
fi
