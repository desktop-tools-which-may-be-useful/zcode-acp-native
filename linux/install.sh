#!/bin/sh
set -eu

SCRIPT_DIR=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
# shellcheck source=./lib.sh
. "$SCRIPT_DIR/lib.sh"

VERSION=${ZCODE_ACP_VERSION:-0.1.0}
PREFIX=${HOME}/.local
UNINSTALL=0

usage() {
  cat <<'EOF'
usage: install.sh [--prefix <dir>] [--uninstall]

  --prefix <dir>  install prefix (default: ~/.local)
  --uninstall     remove the installed zcode-acp-native binary
EOF
}

while [ $# -gt 0 ]; do
  case "$1" in
  --prefix)
    [ $# -ge 2 ] || { echo "install.sh: --prefix needs a value" >&2; exit 2; }
    PREFIX=$2
    shift 2
    ;;
  --prefix=*)
    PREFIX=${1#*=}
    shift
    ;;
  --uninstall)
    UNINSTALL=1
    shift
    ;;
  -h | --help)
    usage
    exit 0
    ;;
  -*)
    echo "install.sh: unknown option: $1" >&2
    usage >&2
    exit 2
    ;;
  *)
    PREFIX=$1
    shift
    ;;
  esac
done

BIN_DIR="$PREFIX/bin"
BIN="$BIN_DIR/zcode-acp-native"

if [ "$UNINSTALL" -eq 1 ]; then
  if [ -e "$BIN" ]; then
    rm -f "$BIN"
    echo "Removed $BIN"
  else
    echo "Not installed at $BIN"
  fi
  echo "Data under ~/.zcode and ~/.zcode-acp is left untouched."
  exit 0
fi

TMP_DIR=$(mktemp -d)
trap 'rm -rf "$TMP_DIR"' EXIT

BASE=$(zcode_release_base "$VERSION")
ASSET=$(zcode_asset_name)
ARCHIVE="$TMP_DIR/$ASSET"
SUMS="$TMP_DIR/SHA256SUMS"

echo "Downloading $ASSET ($VERSION)"
zcode_download "$BASE/$ASSET" "$ARCHIVE"
zcode_download "$BASE/SHA256SUMS" "$SUMS"

EXPECTED=$(awk -v name="$ASSET" '$2 == name { print $1; exit }' "$SUMS")
[ -n "$EXPECTED" ] || { echo "missing sha256 for $ASSET" >&2; exit 1; }
if command -v sha256sum >/dev/null 2>&1; then
  ACTUAL=$(sha256sum "$ARCHIVE" | awk '{print $1}')
elif command -v shasum >/dev/null 2>&1; then
  ACTUAL=$(shasum -a 256 "$ARCHIVE" | awk '{print $1}')
else
  echo "sha256sum or shasum is required" >&2
  exit 1
fi
[ "$ACTUAL" = "$EXPECTED" ] || { echo "sha256 mismatch: expected $EXPECTED, got $ACTUAL" >&2; exit 1; }

mkdir -p "$BIN_DIR"
tar -xzf "$ARCHIVE" -C "$TMP_DIR"
install -m 0755 "$TMP_DIR/zcode-acp-native" "$BIN"

echo "Installed zcode-acp-native to $BIN_DIR"
echo "Add $BIN_DIR to PATH if needed."
