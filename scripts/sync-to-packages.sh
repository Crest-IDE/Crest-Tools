#!/usr/bin/env bash
set -euo pipefail

TOOLS_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
PACKAGES_ROOT="${1:-$(cd "${TOOLS_ROOT}/../Crest-Packages" 2>/dev/null && pwd || true)}"

if [ -z "$PACKAGES_ROOT" ] || [ ! -d "$PACKAGES_ROOT/srcpkgs" ]; then
    echo "Error: Crest-Packages repo not found. Pass path as first argument." >&2
    exit 1
fi

update_template_version() {
    local tpl="$1"
    local new_ver="$2"
    local old_ver old_rev new_rev

    old_ver=$(grep -E '^version=' "$tpl" | head -n1 | cut -d'=' -f2)
    old_rev=$(grep -E '^revision=' "$tpl" | head -n1 | cut -d'=' -f2)
    old_rev="${old_rev:-1}"

    if [ "$new_ver" != "$old_ver" ]; then
        sed -i "s/^version=.*/version=${new_ver}/" "$tpl"
        sed -i "s/^revision=.*/revision=1/" "$tpl"
    else
        new_rev=$((old_rev + 1))
        sed -i "s/^revision=.*/revision=${new_rev}/" "$tpl"
    fi
}

# 1. Sync chsh
CHSH_SRC="${TOOLS_ROOT}/packages/chsh/bin/chsh"
CHSH_DEST="${PACKAGES_ROOT}/srcpkgs/chsh/files/chsh"
CHSH_TPL="${PACKAGES_ROOT}/srcpkgs/chsh/template"
CHSH_VER=$(grep -m1 '^VERSION=' "$CHSH_SRC" | sed -E 's/.*"([^"]+)".*/\1/')

if [ ! -f "$CHSH_DEST" ] || ! cmp -s "$CHSH_SRC" "$CHSH_DEST"; then
    cp "$CHSH_SRC" "$CHSH_DEST"
    chmod 755 "$CHSH_DEST"
    update_template_version "$CHSH_TPL" "$CHSH_VER"
    echo "[SYNCED] chsh ($CHSH_VER)"
else
    echo "[SKIPPED] chsh unchanged"
fi

# 2. Sync cpm if release binary exists
CPM_MUSL="${TOOLS_ROOT}/packages/cpm/target/aarch64-unknown-linux-musl/release/cpm"
CPM_REL="${TOOLS_ROOT}/packages/cpm/target/release/cpm"
CPM_BIN=""
if [ -f "$CPM_MUSL" ]; then
    CPM_BIN="$CPM_MUSL"
elif [ -f "$CPM_REL" ]; then
    CPM_BIN="$CPM_REL"
fi

if [ -n "$CPM_BIN" ]; then
    CPM_DEST="${PACKAGES_ROOT}/srcpkgs/cpm/files/cpm"
    CPM_TPL="${PACKAGES_ROOT}/srcpkgs/cpm/template"
    CPM_VER=$(grep -m1 '^version' "${TOOLS_ROOT}/packages/cpm/Cargo.toml" | sed -E 's/.*"([^"]+)".*/\1/')

    if [ ! -f "$CPM_DEST" ] || ! cmp -s "$CPM_BIN" "$CPM_DEST"; then
        cp "$CPM_BIN" "$CPM_DEST"
        chmod 755 "$CPM_DEST"
        update_template_version "$CPM_TPL" "$CPM_VER"
        echo "[SYNCED] cpm ($CPM_VER)"
    else
        echo "[SKIPPED] cpm unchanged"
    fi
else
    echo "[WARN] No compiled cpm binary found, skipping cpm."
fi
