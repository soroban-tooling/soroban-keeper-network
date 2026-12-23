#!/usr/bin/env bash
# ─────────────────────────────────────────────────────────────────────────────
# Soroban Keeper Network — Build & Optimize
#
# Builds the KeeperRegistry and KeeperTreasury contracts for wasm32 in release
# mode and produces optimized .wasm artifacts ready for deployment. Prefers the
# `stellar contract optimize` subcommand and falls back to `soroban` or
# `wasm-opt` if the CLI isn't installed.
#
# Usage:
#   ./scripts/optimize.sh                  # build and optimize every contract
#   ./scripts/optimize.sh keeper-registry  # build the named Cargo package(s)
# ─────────────────────────────────────────────────────────────────────────────

set -euo pipefail

PACKAGES=("keeper-registry" "keeper-treasury")

optimize_wasm() {
  local package="$1"
  local lib_name="${package//-/_}"
  local wasm="target/wasm32-unknown-unknown/release/${lib_name}.wasm"
  local opt="${wasm%.wasm}.optimized.wasm"

  echo "▶ Building $package (release, wasm32-unknown-unknown)…"
  cargo build --release --locked --target wasm32-unknown-unknown --package "$package"

  if [ ! -f "$wasm" ]; then
    echo "✖ Expected artifact not found: $wasm" >&2
    exit 1
  fi

  echo "▶ Optimizing $package…"
  if command -v stellar >/dev/null 2>&1; then
    stellar contract optimize --wasm "$wasm"
  elif command -v soroban >/dev/null 2>&1; then
    soroban contract optimize --wasm "$wasm"
  elif command -v wasm-opt >/dev/null 2>&1; then
    wasm-opt -Oz --strip-debug \
      --enable-bulk-memory --enable-sign-ext --enable-mutable-globals \
      "$wasm" -o "$opt"
  else
    echo "✖ No optimizer found. Install the Stellar CLI or wasm-opt." >&2
    exit 1
  fi

  ls -lh "$wasm" "$opt" 2>/dev/null || ls -lh "$wasm"
}

for pkg in "${PACKAGES[@]}"; do
  optimize_wasm "$pkg"
done

for PACKAGE in "${PACKAGES[@]}"; do
  LIB=$(lib_name_for_package "$PACKAGE")
  WASM="target/wasm32-unknown-unknown/release/${LIB}.wasm"
  OPT="${WASM%.wasm}.optimized.wasm"

  echo "▶ Building $PACKAGE (release, wasm32-unknown-unknown)…"
  cargo build --release --locked --target wasm32-unknown-unknown --package "$PACKAGE"

  if [ ! -f "$WASM" ]; then
    echo "✖ Expected artifact not found: $WASM" >&2
    exit 1
  fi

  echo "▶ Optimizing $WASM…"
  if command -v stellar >/dev/null 2>&1; then
    stellar contract optimize --wasm "$WASM"
  elif command -v soroban >/dev/null 2>&1; then
    soroban contract optimize --wasm "$WASM"
  elif command -v wasm-opt >/dev/null 2>&1; then
    wasm-opt -Oz --strip-debug \
      --enable-bulk-memory --enable-sign-ext --enable-mutable-globals \
      "$WASM" -o "$OPT"
  else
    echo "✖ No optimizer found. Install the Stellar CLI or wasm-opt." >&2
    exit 1
  fi

  ls -lh "$WASM" "$OPT" 2>/dev/null || ls -lh "$WASM"
done

echo "✔ Done."
