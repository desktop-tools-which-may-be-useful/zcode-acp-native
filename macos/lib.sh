#!/bin/sh
# Shared helpers for the macOS installer.

zcode_release_base() {
  version=${1:-0.2.2}
  printf '%s' "https://github.com/desktop-tools-which-may-be-useful/zcode-acp-native/releases/download/v${version}"
}

zcode_asset_name() {
  case "$(uname -m)" in
    x86_64 | amd64) printf '%s' 'zcode-acp-native-x86_64-macos.tar.gz' ;;
    arm64 | aarch64) printf '%s' 'zcode-acp-native-aarch64-macos.tar.gz' ;;
    *) echo "unsupported architecture: $(uname -m)" >&2; return 1 ;;
  esac
}

zcode_download() {
  url=$1
  dest=$2
  curl -fsSL "$url" -o "$dest"
}
