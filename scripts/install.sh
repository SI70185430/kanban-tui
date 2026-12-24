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

Build and install the latest stable release of kb from source on Linux x86_64.

Options:
  --bin-dir DIR    Install into DIR (default: $HOME/.local/bin).
  --help          Show this help.

Online source: https://github.com/SI70185430/kanban-tui/releases
Requires Rust (cargo and rustc), a C compiler, ar, tar and gzip.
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

for dependency in curl uname mkdir mktemp chmod tar gzip ln rm; do
    command -v "$dependency" >/dev/null 2>&1 || die "required command not found: $dependency"
done
system=$(uname -s) || die "could not determine the operating system"
architecture=$(uname -m) || die "could not determine the architecture"
[ "$system" = Linux ] || die "only Linux is supported (found $system)"
[ "$architecture" = x86_64 ] || die "only x86_64 is supported (found $architecture)"

if ! cargo --version >/dev/null 2>&1 || ! rustc --version >/dev/null 2>&1; then
    die "install stable Rust (cargo and rustc) from https://rustup.rs/ and check PATH"
fi
for dependency in cc ar; do
    command -v "$dependency" >/dev/null 2>&1 ||
        die "install C build tools including cc and ar (e.g. build-essential on Ubuntu)"
done

repo_url=https://github.com/SI70185430/kanban-tui
releases_url=$repo_url/releases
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
curl --disable --fail --location --silent --show-error \
    --proto '=https' --proto-redir '=https' \
    --output "$stage/source.tar.gz" --url "$repo_url/archive/refs/tags/v$version.tar.gz" ||
    die "could not download source for version $version"

source_dir=$stage/source
mkdir -- "$source_dir" &&
    tar -xzf "$stage/source.tar.gz" -C "$source_dir" --strip-components=1 --no-same-owner ||
    die "could not extract source for version $version"

[ -f "$source_dir/Cargo.toml" ] && [ -f "$source_dir/Cargo.lock" ] ||
    die "missing Cargo.toml or Cargo.lock in release source"

target=x86_64-unknown-linux-gnu
printf 'Building kb %s from source...\n' "$version" >&2
(
    CDPATH= cd -- "$source_dir" || exit 1
    # Keep build output local even when Cargo uses a shared target directory.
    export TMPDIR="$stage" CARGO_BUILD_BUILD_DIR="$stage/build"
    cargo build --release --locked --bin kb --target "$target" --target-dir "$stage/target"
) || die "could not build kb $version; check the build errors above"

staged_binary=$stage/target/$target/release/kb
built_version=$("$staged_binary" --version) || die "could not run the built kb"
[ "$built_version" = "kb $version" ] || die "built version does not match release v$version"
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
