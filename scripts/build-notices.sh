#!/usr/bin/env bash
# Writes licenses/rust-crates.txt: the licence notices of every Rust library the app is
# built from, collected by `cargo about` (settings: about.toml, layout: about.hbs). The file
# is committed and ships inside the installers.
#
# Run it after every change to Cargo.lock, then commit the result:
#
#   scripts/build-notices.sh
#
# Needs cargo-about:  cargo install cargo-about --locked --features cli
#
# `scripts/build-notices.sh --check` only says whether the file was made from the current
# Cargo.lock. It compares a checksum and does not need cargo-about. CI runs it, so a
# dependency change cannot be merged with stale notices.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT="$ROOT/licenses/rust-crates.txt"
MARK="Cargo.lock SHA-256:"

sha256() {
  if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1" | cut -d' ' -f1
  else shasum -a 256 "$1" | cut -d' ' -f1
  fi
}
LOCK_SUM="$(sha256 "$ROOT/Cargo.lock")"

if [ "${1:-}" = "--check" ]; then
  if grep -q -x "$MARK $LOCK_SUM" "$OUT"; then
    echo "licenses/rust-crates.txt matches Cargo.lock."
    exit 0
  fi
  echo "licenses/rust-crates.txt was not made from the current Cargo.lock." >&2
  echo "Run scripts/build-notices.sh and commit the result." >&2
  exit 1
fi

cd "$ROOT"
# --fail: stop when a library's licence cannot be worked out, instead of leaving it out.
cargo about generate --workspace --locked --fail -o "$OUT.tmp" about.hbs
sed "s/@CARGO_LOCK_SHA256@/$LOCK_SUM/" "$OUT.tmp" > "$OUT"
rm "$OUT.tmp"
echo "Wrote licenses/rust-crates.txt ($(grep -c '^  - ' "$OUT") library entries)."
