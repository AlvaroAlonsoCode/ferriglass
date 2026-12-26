#!/usr/bin/env bash
# Move every egui crate to the latest release. Prints the new version, or nothing if
# there is nothing to do.
set -euo pipefail
cd "$(dirname "$0")/.."

crates=(egui egui-wgpu eframe egui_kittest)

published() {
  curl -fsSL --retry 3 -A "egui-release-check" "https://crates.io/api/v1/crates/$1"
}

current=$(sed -n 's/^egui = "\(.*\)"/\1/p' Cargo.toml)
info=$(published egui)
latest=$(jq -r .crate.max_stable_version <<<"$info")
newest=$(printf '%s\n%s\n' "$current" "$latest" | sort -V | tail -1)
if [[ "$current" == "$latest" || "$newest" == "$current" ]]; then
  echo "egui $current is up to date" >&2
  exit 0
fi

# egui's crates are published one by one, so wait until the whole set is there.
for crate in "${crates[@]}"; do
  if ! published "$crate" |
    jq -e --arg v "$latest" 'any(.versions[]; .num == $v and (.yanked | not))' >/dev/null; then
    echo "$crate $latest isn't published yet" >&2
    exit 0
  fi
done

for crate in "${crates[@]}"; do
  perl -pi -e "s/^(\Q$crate\E = (?:\{ version = )?\")[^\"]+/\${1}$latest/" Cargo.toml
done

rust=$(sed -n 's/^rust-version = "\(.*\)"/\1/p' Cargo.toml)
needed=$(jq -r --arg v "$latest" '.versions[] | select(.num == $v) | .rust_version // empty' <<<"$info")
highest=$(printf '%s\n%s\n' "$rust" "$needed" | sort -V | tail -1)
if [[ "$highest" != "$rust" ]]; then
  perl -pi -e "s/^rust-version = .*/rust-version = \"$highest\"/" Cargo.toml
fi

# The first call only applies the new requirements; the second also moves the crates that
# egui pulls in itself, such as epaint.
family=$(cargo metadata --format-version 1 |
  jq -r '.packages[] | select((.repository // "") | test("github.com/emilk/egui")) | .name')
# shellcheck disable=SC2086
cargo update --quiet $family

perl -0pi -e "s/## Unreleased\n/## Unreleased\n\n- Update egui from $current to $latest./" CHANGELOG.md
echo "$latest"
