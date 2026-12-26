#!/usr/bin/env bash
# Unit tests for scripts/download.sh, the GitHub Action's install step.
#
# Run:
#   bash scripts/download.test.sh
#
# Runs the step the way action.yml does: the working directory is the workflow
# author's repository and the script sits in the action's own checkout. cargo,
# curl and uname are stubs, so nothing is built or downloaded.

set -uo pipefail

script_dir=$(cd "$(dirname "$0")" && pwd)
temp=$(mktemp -d)
trap 'rm -rf "$temp"' EXIT

action="$temp/action"
stubs="$temp/stubs"
assets="$temp/assets"
mkdir -p "$action/scripts" "$action/crates/agnix-cli" "$stubs" "$assets"
cp "$script_dir/download.sh" "$action/scripts/"
printf '[workspace]\nmembers = ["crates/agnix-cli"]\n' > "$action/Cargo.toml"
printf '[package]\nname = "agnix-cli"\n' > "$action/crates/agnix-cli/Cargo.toml"

# cargo finds the workspace from --manifest-path or the working directory. It
# builds into --target-dir, CARGO_TARGET_DIR or the workspace's target/. A
# relative one of the first two starts at the working directory.
cat > "$stubs/cargo" <<'STUB'
#!/usr/bin/env bash
root="$PWD"
target="${CARGO_TARGET_DIR:-}"
while [ $# -gt 0 ]; do
    case "$1" in
        --manifest-path) root=$(cd "$(dirname "$2")" && pwd); shift ;;
        --manifest-path=*) root=$(cd "$(dirname "${1#*=}")" && pwd) ;;
        --target-dir) target="$2"; shift ;;
        --target-dir=*) target="${1#*=}" ;;
    esac
    shift
done
if [ ! -f "$root/Cargo.toml" ]; then
    echo "error: could not find \`Cargo.toml\` in \`$root\` or any parent directory" >&2
    exit 101
elif [ ! -f "$root/crates/agnix-cli/Cargo.toml" ]; then
    echo "error: package ID specification \`agnix-cli\` did not match any packages" >&2
    exit 101
fi
target="${target:-$root/target}"
mkdir -p "$target/release"
printf '#!/bin/sh\necho agnix 0.0.0\n' > "$target/release/agnix"
STUB

cat > "$stubs/uname" <<'STUB'
#!/bin/sh
[ "$1" = "-m" ] && echo "$STUB_ARCH" || echo "$STUB_OS"
STUB

# Serves the files in $STUB_ASSETS, 404 for anything else.
cat > "$stubs/curl" <<'STUB'
#!/usr/bin/env bash
while [ $# -gt 0 ]; do
    case "$1" in
        -o) out="$2"; shift ;;
        -w) shift ;;
        https://*) url="$1" ;;
    esac
    shift
done
if [ -f "$STUB_ASSETS/${url##*/}" ]; then
    cp "$STUB_ASSETS/${url##*/}" "$out"
    printf 200
else
    printf 404
fi
STUB
chmod +x "$stubs"/*

# publish <target>: a release archive with its checksum, as release.yml makes.
publish() {
    local archive="agnix-$1.tar.gz"
    printf '#!/bin/sh\necho agnix 0.0.0\n' > "$temp/agnix"
    chmod +x "$temp/agnix"
    tar -czf "$assets/$archive" -C "$temp" agnix
    if command -v sha256sum >/dev/null 2>&1; then
        (cd "$assets" && sha256sum "$archive" > "$archive.sha256")
    else
        (cd "$assets" && shasum -a 256 "$archive" > "$archive.sha256")
    fi
}

pass=0
fail=0

# run_step <working directory> [VAR=value ...]
# Sets $output to everything the step printed and $status to its exit code.
run_step() {
    local workspace="$1"
    shift
    rm -rf "$workspace/.agnix-bin"
    output=$(cd "$workspace" && env -u CARGO_TARGET_DIR PATH="$stubs:$PATH" GITHUB_WORKSPACE="$workspace" \
        GITHUB_PATH=/dev/null ACTION_PATH="$action" STUB_ASSETS="$assets" \
        AGNIX_VERSION=v0.0.0 "$@" bash "$action/scripts/download.sh" 2>&1)
    status=$?
}

# result <name> <0 if it passed>
result() {
    if [[ $2 -eq 0 ]]; then
        echo "  ok   - $1"
        pass=$((pass + 1))
    else
        echo "  FAIL - $1 (exit $status)"
        printf '%s\n' "$output" | sed 's/^/           /'
        fail=$((fail + 1))
    fi
}

# assert_installs <name> <working directory> [VAR=value ...]
assert_installs() {
    run_step "${@:2}"
    [[ $status -eq 0 && -x "$2/.agnix-bin/agnix" ]]
    result "$1" $?
}

# assert_refuses <name> <text of the message> <working directory> [VAR=value ...]
assert_refuses() {
    run_step "${@:3}"
    [[ $status -ne 0 && "$output" == *"$2"* ]]
    result "$1" $?
}

echo "download.sh:"

mkdir "$temp/plain" "$temp/rust"
printf '[package]\nname = "app"\n' > "$temp/rust/Cargo.toml"

assert_installs "build from source in the agnix repository" "$action" BUILD_FROM_SOURCE=true
rm -rf "$action/target"
assert_installs "build from source in a repository without Rust" "$temp/plain" BUILD_FROM_SOURCE=true
assert_installs "build from source in another Rust repository" "$temp/rust" BUILD_FROM_SOURCE=true
rm -rf "$action/target"
assert_installs "build from source with an absolute CARGO_TARGET_DIR" "$temp/plain" \
    BUILD_FROM_SOURCE=true CARGO_TARGET_DIR="$temp/cache"
assert_installs "build from source with a relative CARGO_TARGET_DIR" "$temp/plain" \
    BUILD_FROM_SOURCE=true CARGO_TARGET_DIR=build

# The Linux archives release.yml publishes.
publish x86_64-unknown-linux-gnu
publish aarch64-unknown-linux-gnu
assert_installs "download on Linux x86_64" "$temp/plain" STUB_OS=Linux STUB_ARCH=x86_64
assert_installs "download on Linux arm64" "$temp/plain" STUB_OS=Linux STUB_ARCH=aarch64

# release.yml builds only the language server for Intel macOS.
assert_refuses "Intel macOS is told to build from source" "Set the input build-from-source: 'true'" \
    "$temp/plain" STUB_OS=Darwin STUB_ARCH=x86_64

echo
echo "passed: $pass  failed: $fail"
[[ "$fail" -eq 0 ]]
