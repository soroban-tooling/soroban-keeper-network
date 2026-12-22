#!/usr/bin/env bash
# ─────────────────────────────────────────────────────────────────────────────
# Soroban Keeper Network — build and test every example
#
# Usage: scripts/test-examples.sh [node|rust|all]   (default: all)
#
#   node  Runs `npm test` (and `npm run lint` when defined) in each Node example
#         under examples/. keeper-bot and keeper-bot-v2 are skipped: they have
#         their own required CI jobs (`bot`, `bot-v2`).
#   rust  Runs `cargo test` for every example crate and builds each cdylib
#         example contract for wasm32-unknown-unknown. Crates are discovered
#         from `cargo metadata`, so a new example needs no edit here, but it
#         must be a root workspace member (scripts/check-example-tests.js
#         enforces that).
#
# Every example is attempted even if an earlier one fails; the script exits
# non-zero at the end if any did. Used by the `examples` CI job and by
# `make examples-test`.
# ─────────────────────────────────────────────────────────────────────────────
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
MODE="${1:-all}"
FAILED=()

# Examples that already have a dedicated required job.
SKIP_NODE=" keeper-bot keeper-bot-v2 "

run() {
  local label="$1"
  shift
  echo "::group::$label"
  if "$@"; then
    echo "::endgroup::"
    echo "ok    $label"
  else
    echo "::endgroup::"
    echo "::error::$label failed"
    FAILED+=("$label")
  fi
}

node_examples() {
  local dir name
  for dir in "$ROOT"/examples/*/ "$ROOT"/examples/verifiers/*/; do
    [ -f "$dir/package.json" ] || continue
    name="${dir#"$ROOT"/}"
    name="${name%/}"
    case "$SKIP_NODE" in *" ${name#examples/} "*) continue ;; esac

    if [ -f "$dir/package-lock.json" ]; then
      run "$name: npm ci" bash -c "cd '$dir' && npm ci --no-audit --no-fund" || continue
    fi
    run "$name: npm test" bash -c "cd '$dir' && npm test"
    if grep -q '"lint"' "$dir/package.json"; then
      run "$name: npm run lint" bash -c "cd '$dir' && npm run lint"
    fi
  done
}

rust_examples() {
  cd "$ROOT" || exit 1
  local crates
  # Example crates: any workspace package that lives under an examples/ folder.
  crates="$(cargo metadata --locked --no-deps --format-version 1 |
    python3 -c '
import json, sys
meta = json.load(sys.stdin)
for p in meta["packages"]:
    path = p["manifest_path"].replace("\\", "/")
    if "/examples/" in path:
        cdylib = "cdylib" in [t for tgt in p["targets"] for t in tgt["crate_types"]]
        # rust-sdk/examples/* are host-side clients of the registry (they link
        # its native code), so only the standalone contracts under examples/
        # are built for wasm.
        wasm = cdylib and "/rust-sdk/examples/" not in path
        print(p["name"], "wasm" if wasm else "host")
')" || { echo "::error::cargo metadata failed"; FAILED+=("cargo metadata"); return; }

  local name kind pkgs=()
  while read -r name kind; do
    [ -n "$name" ] && pkgs+=("-p" "$name")
  done <<<"$crates"

  if [ "${#pkgs[@]}" -eq 0 ]; then
    echo "::error::no example crates found"
    FAILED+=("discover example crates")
    return
  fi

  run "rust examples: cargo test" cargo test --locked "${pkgs[@]}"

  while read -r name kind; do
    [ "$kind" = "wasm" ] || continue
    run "rust examples: wasm build $name" \
      cargo build --locked --release --target wasm32-unknown-unknown -p "$name"
  done <<<"$crates"
}

case "$MODE" in
  node) node_examples ;;
  rust) rust_examples ;;
  all)
    node_examples
    rust_examples
    ;;
  *)
    echo "usage: $0 [node|rust|all]" >&2
    exit 2
    ;;
esac

if [ "${#FAILED[@]}" -gt 0 ]; then
  echo
  echo "Failed (${#FAILED[@]}):"
  printf '  - %s\n' "${FAILED[@]}"
  exit 1
fi
echo
echo "All example checks passed."
