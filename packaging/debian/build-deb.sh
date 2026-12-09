#!/usr/bin/env bash
# Build a reproducible .deb for Hostmetrics.
#
# Usage:
#   packaging/debian/build-deb.sh [--binary PATH] [--target TRIPLE]
#                                 [--version VERSION] [--output-dir DIR]
#
# The caller builds the release binary first. The package is deterministic
# for a given binary and SOURCE_DATE_EPOCH: file ownership, modes and
# timestamps are normalized, and the resulting archive is reproducible.

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
BINARY=""
TARGET="x86_64-unknown-linux-musl"
VERSION=""
OUTPUT_DIR="$ROOT/target/deb"

while [ "$#" -gt 0 ]; do
    case "$1" in
        --binary) BINARY="$2"; shift 2 ;;
        --target) TARGET="$2"; shift 2 ;;
        --version) VERSION="$2"; shift 2 ;;
        --output-dir) OUTPUT_DIR="$2"; shift 2 ;;
        -h|--help) sed -n '2,12p' "$0"; exit 0 ;;
        *) echo "unknown argument: $1" >&2; exit 2 ;;
    esac
done

if [ -z "$VERSION" ]; then
    VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' "$ROOT/Cargo.toml" | head -n 1)"
fi
if [ -z "$BINARY" ]; then
    BINARY="$ROOT/target/$TARGET/release/hostmetrics"
fi
if [ ! -x "$BINARY" ]; then
    echo "release binary not found or not executable: $BINARY" >&2
    echo "build it with: cargo build --release --locked -p hostmetrics-daemon --target $TARGET" >&2
    exit 1
fi

case "$TARGET" in
    x86_64-unknown-linux-gnu|x86_64-unknown-linux-musl) ARCH=amd64 ;;
    aarch64-unknown-linux-gnu|aarch64-unknown-linux-musl) ARCH=arm64 ;;
    *) echo "unsupported target: $TARGET" >&2; exit 1 ;;
esac

DEB_VERSION="${VERSION}-1"
PACKAGE="hostmetrics_${DEB_VERSION}_${ARCH}"
SOURCE_DATE_EPOCH="${SOURCE_DATE_EPOCH:-$(git -C "$ROOT" log -1 --format=%ct 2>/dev/null || echo 0)}"
export SOURCE_DATE_EPOCH

STAGE="$(mktemp -d "${TMPDIR:-/tmp}/hostmetrics-deb.XXXXXX")"
trap 'rm -rf "$STAGE"' EXIT
PKGROOT="$STAGE/root"
DEBIAN="$PKGROOT/DEBIAN"

install -d -m 0755 \
    "$PKGROOT/usr/bin" \
    "$PKGROOT/usr/lib/systemd/system" \
    "$PKGROOT/usr/lib/sysusers.d" \
    "$PKGROOT/usr/lib/tmpfiles.d" \
    "$PKGROOT/usr/share/doc/hostmetrics" \
    "$PKGROOT/etc/hostmetrics" \
    "$DEBIAN"

install -m 0755 "$BINARY" "$PKGROOT/usr/bin/hostmetrics"
install -m 0644 "$ROOT/packaging/systemd/hostmetrics.service" "$PKGROOT/usr/lib/systemd/system/hostmetrics.service"
install -m 0644 "$ROOT/packaging/sysusers.d/hostmetrics.conf" "$PKGROOT/usr/lib/sysusers.d/hostmetrics.conf"
install -m 0644 "$ROOT/packaging/tmpfiles.d/hostmetrics.conf" "$PKGROOT/usr/lib/tmpfiles.d/hostmetrics.conf"
install -m 0640 "$ROOT/packaging/config/hostmetrics.toml" "$PKGROOT/etc/hostmetrics/config.toml"

install -m 0644 "$ROOT/README.md" "$PKGROOT/usr/share/doc/hostmetrics/README.md"
install -m 0644 "$ROOT/CHANGELOG.md" "$PKGROOT/usr/share/doc/hostmetrics/CHANGELOG.md"
install -m 0644 "$ROOT/LICENSE-MIT" "$PKGROOT/usr/share/doc/hostmetrics/LICENSE-MIT"
install -m 0644 "$ROOT/LICENSE-APACHE" "$PKGROOT/usr/share/doc/hostmetrics/LICENSE-APACHE"
install -m 0644 "$ROOT/packaging/debian/copyright" "$PKGROOT/usr/share/doc/hostmetrics/copyright"

# Debian changelog, gzip -n keeps the timestamp out of the stream.
{
    echo "hostmetrics ($DEB_VERSION) unstable; urgency=medium"
    echo
    echo "  * Release $VERSION."
    echo
    echo " -- Hostmetrics maintainers <maintainers@hostmetrics.invalid>  $(date -u -d "@$SOURCE_DATE_EPOCH" -R 2>/dev/null || date -u -R)"
} | gzip -9n > "$PKGROOT/usr/share/doc/hostmetrics/changelog.Debian.gz"
chmod 0644 "$PKGROOT/usr/share/doc/hostmetrics/changelog.Debian.gz"

sed -e "s/@VERSION@/$DEB_VERSION/" -e "s/@ARCH@/$ARCH/" \
    "$ROOT/packaging/debian/control.in" > "$DEBIAN/control"

echo "/etc/hostmetrics/config.toml" > "$DEBIAN/conffiles"
install -m 0755 "$ROOT/packaging/debian/postinst" "$DEBIAN/postinst"
install -m 0755 "$ROOT/packaging/debian/prerm" "$DEBIAN/prerm"
install -m 0755 "$ROOT/packaging/debian/postrm" "$DEBIAN/postrm"

# Generate md5sums before normalizing timestamps: the file is created after the
# payload, and if SOURCE_DATE_EPOCH is in the future (clock skew), leaving it
# untouched would make dpkg-deb embed different mtimes on each build.
(
    cd "$PKGROOT"
    find . -type f ! -path './DEBIAN/*' -printf '%P\0' \
        | LC_ALL=C sort -z \
        | xargs -0 md5sum > DEBIAN/md5sums
)
chmod 0644 "$DEBIAN/md5sums"

# Normalize metadata so two builds of the same binary are byte-identical.
find "$PKGROOT" -exec touch -h -d "@$SOURCE_DATE_EPOCH" {} +

mkdir -p "$OUTPUT_DIR"
OUTPUT="$OUTPUT_DIR/${PACKAGE}.deb"
TZ=UTC dpkg-deb --root-owner-group --build "$PKGROOT" "$OUTPUT" >/dev/null

echo "$OUTPUT"
