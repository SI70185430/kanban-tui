#!/bin/sh
# Build local release assets only; never tag, upload, or publish.
set -eu

if [ "$#" -ne 1 ]; then
    printf 'Usage: sh scripts/package-release.sh OUTPUT_DIRECTORY\n' >&2
    exit 2
fi
output=$1
case "$output" in
    /*) ;;
    *) output=$PWD/$output ;;
esac
CDPATH= cd -- "$(dirname -- "$0")/.."
[ "$(uname -s)" = Linux ] && [ "$(uname -m)" = x86_64 ] || {
    printf 'Release packaging requires Linux x86_64.\n' >&2
    exit 1
}

package_id=$(mise exec -- cargo pkgid --locked --package kanban_tui)
version=${package_id##*@}
case "$version" in
    ''|*[!0-9.]* ) printf 'Unexpected package version: %s\n' "$version" >&2; exit 1 ;;
esac
asset=kanban-tui-v$version-linux-x86_64
# Explicit target keeps the asset's platform independent of Cargo defaults.
mise exec -- cargo build --release --locked --target x86_64-unknown-linux-gnu --bin kb
binary=${CARGO_TARGET_DIR:-target}/x86_64-unknown-linux-gnu/release/kb
[ "$("$binary" --version)" = "kb $version" ] || {
    printf 'Built binary version does not match the package.\n' >&2
    exit 1
}
# mkdir must succeed: never reuse, overwrite, or clean someone else's directory.
mkdir -- "$output"
trap 'rm -rf -- "$output"' EXIT
trap 'exit 1' HUP INT TERM
cp -- "$binary" "$output/$asset"
chmod 755 "$output/$asset"
cp -- scripts/install.sh LICENSE "$output/"
checksum=$(sha256sum < "$output/$asset")
printf '%s\n' "${checksum%% *}" > "$output/$asset.sha256"
trap - EXIT HUP INT TERM
printf 'Local release assets: %s\n' "$output"
printf 'Not published. Check runtime compatibility and third-party license obligations before distribution.\n'
