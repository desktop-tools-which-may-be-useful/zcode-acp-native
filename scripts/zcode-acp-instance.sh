#!/usr/bin/env bash
# Provision an ACP account from an existing file-backed server root.
#
# The copy is fully explicit: no state-directory or instance-name inference.
#
#   zcode-acp-instance.sh \
#     --from ~/.zcode/server \
#     --to   ~/.local/state/multi-instance/zcode-cli/2/.zcode \
#     --provider bigmodel
#
# `--from` is a *server root*: a directory with credentials/credentials.json and
# credentials/credential-secret (enc:v2:env:). Desktop roots are OS-keyring
# encrypted (enc:v2:os:) and cannot be used headlessly; the vendor server
# prepares the file-backed pair under ~/.zcode/server.
#
# `--to` is the ACP data root (the `.zcode` directory). The script writes:
#   <to>/server/credentials/{credentials.json,credential-secret}
#   <to>/v2/setting.json
#
# `--provider` selects the provider family. It is required because a credential
# file can contain several accounts and the token file itself does not say which
# one to use.
#
# Usage:
#   zcode-acp-instance.sh --from <server-root> --to <data-root> --provider <id> [options]
#
# Options:
#   --from <dir>           Source server root (contains credentials/)
#   --to <dir>             Destination data root (the `.zcode` directory)
#   --provider <id>        Provider family (e.g. bigmodel, zai)
#   --provider-kind <k>    Selection kind (default: individual-coding-plan)
#   --provider-config <f>  Optional provider_config.json to copy
#   --force                Replace an existing destination root
#   --dry-run              Print the plan without writing
set -euo pipefail

from_dir=""
to_dir=""
provider=""
provider_kind="individual-coding-plan"
provider_config=""
force=0
dry_run=0

die() { printf 'error: %s\n' "$*" >&2; exit 1; }
note() { printf '%s\n' "$*" >&2; }

while [ $# -gt 0 ]; do
  case "$1" in
    --from) from_dir="${2:?--from needs a value}"; shift 2 ;;
    --to) to_dir="${2:?--to needs a value}"; shift 2 ;;
    --provider) provider="${2:?--provider needs a value}"; shift 2 ;;
    --provider-kind) provider_kind="${2:?--provider-kind needs a value}"; shift 2 ;;
    --provider-config) provider_config="${2:?--provider-config needs a value}"; shift 2 ;;
    --force) force=1; shift ;;
    --dry-run) dry_run=1; shift ;;
    -h|--help) sed -n '2,34p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
    -*) die "unknown option: $1" ;;
    *) die "unexpected argument: $1 (use --from/--to)" ;;
  esac
done

[ -n "$from_dir" ] || die "missing --from <server-root>"
[ -n "$to_dir" ] || die "missing --to <data-root>"
[ -n "$provider" ] || die "missing --provider <id> (e.g. bigmodel, zai)"

have_creds() {
  [ -f "$1/credentials/credentials.json" ] && [ -f "$1/credentials/credential-secret" ]
}

# Accept a server root, or a data root that contains one.
if have_creds "$from_dir"; then
  src_server="$from_dir"
elif have_creds "$from_dir/server"; then
  src_server="$from_dir/server"
else
  die "--from must contain credentials/credentials.json and credential-secret: $from_dir
       Desktop credential stores are OS-keyring encrypted; use the server root instead."
fi

dest_root="$to_dir"
# If someone passed the server root, write to its parent data root.
if [ "$(basename "$dest_root")" = "server" ] && [ ! -e "$dest_root/server" ]; then
  dest_root="$(dirname "$dest_root")"
fi
dest_server="$dest_root/server"

if [ -n "$provider_config" ] && [ ! -f "$provider_config" ]; then
  die "--provider-config not found: $provider_config"
fi

note "from (server):   $src_server"
note "to (data root):  $dest_root"
note "provider:        $provider ($provider_kind)"
note "provider cfg:    ${provider_config:-<builtin table>}"

if [ "$dry_run" -eq 1 ]; then
  note "dry-run: no changes written"
  exit 0
fi

if [ -e "$dest_root" ] && [ "$force" -ne 1 ]; then
  die "destination already exists: $dest_root (use --force to replace)"
fi

tmp="$(mktemp -d "${TMPDIR:-/tmp}/zcode-acp-instance.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT

mkdir -p "$tmp/server/credentials" "$tmp/v2"

cp -p "$src_server/credentials/credentials.json" "$tmp/server/credentials/credentials.json"
cp -p "$src_server/credentials/credential-secret" "$tmp/server/credentials/credential-secret"
chmod 600 "$tmp/server/credentials/credentials.json" "$tmp/server/credentials/credential-secret"

python3 - "$provider" "$provider_kind" "$tmp/v2/setting.json" <<'PY'
import json, os, sys
provider, provider_kind, out_path = sys.argv[1:4]
setting = {
    "providerFamilyConnectionSelections": {provider: {"kind": provider_kind}},
    "providerFamilyDomain": provider,
}
json.dump(setting, open(out_path, "w"), ensure_ascii=False, indent=2)
os.chmod(out_path, 0o644)
PY

if [ -n "$provider_config" ]; then
  cp -p "$provider_config" "$tmp/v2/provider_config.json"
  chmod 600 "$tmp/v2/provider_config.json"
fi

mkdir -p "$(dirname "$dest_root")"
if [ -e "$dest_root" ]; then
  rm -rf "$dest_root"
fi
mv "$tmp" "$dest_root"
trap - EXIT

chmod 700 "$dest_root" "$dest_root/server" "$dest_root/server/credentials" "$dest_root/v2" 2>/dev/null || true

printf '\nprovisioned %s\n' "$dest_root"
printf 'reauth if the copied credentials are stale:\n'
printf '  zcode-acp-native login --provider %s --server-root %s\n' "$provider" "$dest_server"
