#!/bin/sh
# Shared helpers for the distro-agnostic Linux installer.

zcode_release_base() {
  version=${1:-0.2.2}
  printf '%s' "https://github.com/desktop-tools-which-may-be-useful/zcode-acp-native/releases/download/v${version}"
}

zcode_asset_name() {
  case "$(uname -m)" in
    x86_64 | amd64) printf '%s' 'zcode-acp-native-x86_64-linux.tar.gz' ;;
    aarch64 | arm64) printf '%s' 'zcode-acp-native-aarch64-linux.tar.gz' ;;
    *) echo "unsupported architecture: $(uname -m)" >&2; return 1 ;;
  esac
}

zcode_download() {
  url=$1
  dest=$2
  if command -v curl >/dev/null 2>&1; then
    curl -fsSL "$url" -o "$dest"
  elif command -v wget >/dev/null 2>&1; then
    wget -q "$url" -O "$dest"
  else
    echo "curl or wget is required" >&2
    return 1
  fi
}
