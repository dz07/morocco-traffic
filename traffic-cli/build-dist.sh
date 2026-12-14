#!/bin/sh
# Builds the traffic binary for every platform the skill's launcher knows.
# Needs the five rustup targets below and cargo-zigbuild (pip install ziglang cargo-zigbuild).
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
out="$root/plugins/morocco-traffic/skills/traffic/scripts/dist"
mkdir -p "$out"
for t in x86_64-unknown-linux-musl aarch64-unknown-linux-musl x86_64-apple-darwin aarch64-apple-darwin x86_64-pc-windows-gnu; do
  cargo zigbuild --release --manifest-path "$root/traffic-cli/Cargo.toml" --target "$t"
  ext=
  case $t in *windows*) ext=.exe ;; esac
  cp "$root/traffic-cli/target/$t/release/traffic$ext" "$out/traffic-$t$ext"
done
ls -l "$out"
