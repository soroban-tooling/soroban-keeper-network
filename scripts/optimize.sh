#!/usr/bin/env bash
# ─────────────────────────────────────────────────────────────────────────────
# Soroban Keeper Network — Build & Optimize
#
# Builds production contract crates for wasm32 in release mode and produces
# optimized .wasm files ready for deployment. Prefers the `stellar contract
# optimize` subcommand and falls back to `wasm-opt` if the CLI isn't installed.
#
# Usage:
#   ./scripts/optimize.sh                  # build and optimize every contract
#   ./scripts/optimize.sh keeper-registry  # build the named Cargo package(s)
# ─────────────────────────────────────────────────────────────────────────────

set -euo pipefail

lib_name_for_package() {
  case "$1" in
    keeper-registry) echo "keeper_registry" ;;
    keeper-treasury) echo "keeper_treasury" ;;
    keeper-governance) echo "keeper_governance" ;;
    governance-token) echo "governance_token" ;;
    keeper-oracle-client) echo "oracle_client" ;;
    oracle-deviation-condition) echo "oracle_deviation_condition" ;;
    time-window-condition) echo "time_window_condition" ;;
    *)
      echo "✖ Unknown contract package: $1" >&2
      return 1
      ;;
  esac
}

DEFAULT_PACKAGES=(
  keeper-registry
  keeper-treasury
  keeper-governance
  governance-token
  keeper-oracle-client
  oracle-deviation-condition
  time-window-condition
)

if [ "$#" -gt 0 ]; then
  PACKAGES=("$@")
else
  PACKAGES=("${DEFAULT_PACKAGES[@]}")
fi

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
