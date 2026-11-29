#!/bin/sh
# Install one Linux x86_64 release; never touch board data.
# Parse the whole script before doing any work, including when streamed to sh.
{
set -u
LC_ALL=C
export LC_ALL

usage() {
    cat <<'EOF'
Usage: sh scripts/install.sh [options]

Install the latest stable release of kb for Linux x86_64 from GitHub Releases.

Options:
  --bin-dir DIR    Install into DIR (default: $HOME/.local/bin).
  --help          Show this help.

Online source: https://github.com/SI70185430/kanban-tui/releases
A matching single-entry SHA-256 checksum is required before installation.
Only kb is installed. No sudo, PATH edits, or .kanban-tui data changes.
Remove the installed kb file to uninstall; board data is kept.
EOF
}

die() {
    printf 'install.sh: %s\n' "$*" >&2
    exit 1
}

bin_dir=
while [ "$#" -gt 0 ]; do
    case "$1" in
        --help)
            usage
            exit 0
            ;;
        --bin-dir)
            [ "$#" -ge 2 ] || die "--bin-dir requires an argument"
            case "$2" in
                ''|--*) die "--bin-dir requires a non-empty argument" ;;
            esac
            bin_dir=$2
            shift 2
            ;;
        *) die "unknown argument: $1 (see --help)" ;;
    esac
done

for dependency in curl uname mkdir mktemp chmod sha256sum wc tr ln rm; do
    command -v "$dependency" >/dev/null 2>&1 || die "required command not found: $dependency"
done
system=$(uname -s) || die "could not determine the operating system"
architecture=$(uname -m) || die "could not determine the architecture"
[ "$system" = Linux ] || die "only Linux is supported (found $system)"
[ "$architecture" = x86_64 ] || die "only x86_64 is supported (found $architecture)"

releases_url=https://github.com/SI70185430/kanban-tui/releases
latest_error="Could not determine the latest GitHub release:"
latest=$(curl --disable --location --silent --show-error \
    --proto '=https' --proto-redir '=https' --output /dev/null \
    --write-out '%{http_code} %{url_effective}' --url "$releases_url/latest") ||
    die "$latest_error request failed; see the curl error above"
case "$latest" in
    "200 $releases_url/tag/v"*) version=${latest#"200 $releases_url/tag/v"} ;;
    404\ *) die "$latest_error latest-release request returned HTTP 404; check the releases page" ;;
    "200 $releases_url"|"200 $releases_url/")
        die "$latest_error the request reached the releases page instead of a release tag" ;;
    *) die "$latest_error unexpected response from the latest-release URL (HTTP ${latest%% *})" ;;
esac
case "$version" in
    *[!0-9.]* ) die "version must be a numeric semantic triplet, such as 1.0.0" ;;
esac
major=${version%%.*}
rest=${version#*.}
minor=${rest%%.*}
patch=${rest#*.}
[ "$rest" != "$version" ] && [ "$patch" != "$rest" ] ||
    die "version must contain exactly three numeric components"
for component in "$major" "$minor" "$patch"; do
    case "$component" in
        ''|*[!0-9]*|0[0-9]*) die "version components must be integers without leading zeros" ;;
    esac
done

if [ -z "$bin_dir" ]; then
    [ -n "${HOME:-}" ] || die "HOME is unset; provide --bin-dir"
    bin_dir=$HOME/.local/bin
fi
case "$bin_dir" in
    /*) ;;
    *) bin_dir=$(pwd -P)/$bin_dir || die "could not determine the working directory" ;;
esac

asset=kanban-tui-v$version-linux-x86_64
destination=$bin_dir/kb
if [ -e "$destination" ] || [ -L "$destination" ]; then
    die "destination already exists: $destination"
fi

umask 077
stage=
cleanup() {
    if [ -n "$stage" ]; then
        rm -rf -- "$stage"
    fi
}
trap cleanup 0
trap 'exit 129' HUP
trap 'exit 130' INT
trap 'exit 143' TERM
mkdir -p -- "$bin_dir" || die "could not create installation directory: $bin_dir"
stage=$(mktemp -d -- "$bin_dir/.kb-install.XXXXXXXXXX") ||
    die "could not create temporary staging directory inside: $bin_dir"
staged_binary=$stage/$asset
checksum_file=$stage/$asset.sha256

release_url=$releases_url/download/v$version
curl --disable --fail --location --silent --show-error \
    --proto '=https' --proto-redir '=https' \
    --output "$staged_binary" --url "$release_url/$asset" ||
    die "could not download binary for version $version"
curl --disable --fail --location --silent --show-error \
    --proto '=https' --proto-redir '=https' \
    --output "$checksum_file" --url "$release_url/$asset.sha256" ||
    die "could not download checksum for version $version"

expected_hash=
IFS= read -r expected_hash < "$checksum_file" ||
    die "checksum must contain one newline-terminated SHA-256 hash"
case "$expected_hash" in
    *[!0-9a-fA-F]*) die "checksum must contain a SHA-256 hexadecimal hash" ;;
esac
[ "${#expected_hash}" -eq 64 ] || die "checksum hash must contain 64 hexadecimal digits"
# The byte count also rejects extra lines and embedded NUL bytes discarded by sh.
checksum_bytes=$(wc -c < "$checksum_file") || die "could not measure checksum file"
[ "$checksum_bytes" -eq 65 ] ||
    die "checksum must contain exactly one SHA-256 hash and a newline"
expected_hash=$(printf '%s' "$expected_hash" | tr 'A-F' 'a-f') ||
    die "could not normalize checksum hash"
actual_output=$(sha256sum < "$staged_binary") || die "could not hash binary asset"
actual_hash=${actual_output%% *}
[ "$actual_hash" = "$expected_hash" ] || die "SHA-256 checksum mismatch for $asset"
chmod 0755 -- "$staged_binary" || die "could not make staged binary executable"

# Hard-linking on the same filesystem is atomic and cannot replace an existing name.
ln -T -- "$staged_binary" "$destination" ||
    die "could not install without replacing an existing destination: $destination"
printf 'Installed kb %s to %s\n' "$version" "$destination"
resolved=$(command -v kb) || resolved=
if [ -z "$resolved" ] || [ ! "$resolved" -ef "$destination" ]; then
    printf 'PATH: run %s directly\n' "$destination"
fi
}
