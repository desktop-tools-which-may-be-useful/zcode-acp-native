#!/bin/sh
# Two faces of one agent:
#   --acp        stdio ACP bridge (WebMux chat, and Martty's agent child)
#   --resume ID  Martty terminal UI attached to an existing ACP session
#   no args      fresh Martty terminal UI
set -eu

# Nix wraps this script with absolute store paths. A release tarball keeps the
# same three files side by side, so fall back to siblings when unset.
self_dir=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
: "${ZCODE_ACP_NATIVE:=$self_dir/zcode-acp-native}"
: "${ZCODE_ACP_MARTTY:=$self_dir/martty}"
export ZCODE_ACP_NATIVE ZCODE_ACP_MARTTY
[ -x "$ZCODE_ACP_NATIVE" ] || { echo "zcode-acp-tui: missing $ZCODE_ACP_NATIVE" >&2; exit 127; }
[ -x "$ZCODE_ACP_MARTTY" ] || { echo "zcode-acp-tui: missing $ZCODE_ACP_MARTTY" >&2; exit 127; }

# Accept the same global flags as zcode-acp-native. The Martty path cannot see
# them otherwise, so fold them into the environment. A command-line value wins
# over the environment.
server_root=${ZCODE_ACP_SERVER_ROOT:-}
zcode_server=${ZCODE_SERVER_BIN:-}
while [ $# -gt 0 ]; do
	case "$1" in
	--server-root)
		[ $# -ge 2 ] || { echo "zcode-acp-tui: --server-root needs a value" >&2; exit 2; }
		server_root=$2
		shift 2
		;;
	--server-root=*)
		server_root=${1#*=}
		shift
		;;
	--zcode-server)
		[ $# -ge 2 ] || { echo "zcode-acp-tui: --zcode-server needs a value" >&2; exit 2; }
		zcode_server=$2
		shift 2
		;;
	--zcode-server=*)
		zcode_server=${1#*=}
		shift
		;;
	*) break ;;
	esac
done
if [ -n "$server_root" ]; then export ZCODE_ACP_SERVER_ROOT="$server_root"; fi
if [ -n "$zcode_server" ]; then export ZCODE_SERVER_BIN="$zcode_server"; fi

session_root="${HOME:?}/.zcode/martty/sessions"

run_native() {
	resume="${ZCODE_ACP_TUI_RESUME_SESSION:-}"
	if [ -z "$resume" ]; then
		"$ZCODE_ACP_NATIVE" "$@"
		return
	fi
	# Martty keeps its own durable session id. When WebMux asks us to resume,
	# it starts Martty without --session-id and we bind the ACP session by
	# rewriting its first session/new (or session/resume) to the WebMux id.
	while IFS= read -r line; do
		case "$line" in
		*'"session/new"'* | *'"session/resume"'*)
			line=$(printf '%s\n' "$line" | sed -E \
				-e 's/"method"[[:space:]]*:[[:space:]]*"session\/(new|resume)"/"method":"session\/resume"/')
			if printf '%s\n' "$line" | grep -q '"sessionId"'; then
				line=$(printf '%s\n' "$line" | sed -E \
					-e "s/\"sessionId\"[[:space:]]*:[[:space:]]*\"[^\"]*\"/\"sessionId\":\"$resume\"/g")
			else
				line=$(printf '%s\n' "$line" | sed -E \
					-e "s/\"params\"[[:space:]]*:[[:space:]]*\{/\"params\":{\"sessionId\":\"$resume\",/")
			fi
			;;
		esac
		printf '%s\n' "$line"
	done | "$ZCODE_ACP_NATIVE" "$@"
}

case "${1:-}" in
login)
	shift
	exec "$ZCODE_ACP_NATIVE" login "$@"
	;;
--acp)
	shift
	run_native "$@"
	;;
--resume)
	if [ "$#" -lt 2 ]; then
		echo "usage: zcode-acp-tui --resume <session-id> [-- <tui args>]" >&2
		exit 2
	fi
	session_id=$2
	shift 2
	mkdir -p "$session_root"
	export ZCODE_ACP_TUI_RESUME_SESSION="$session_id"
	exec "$ZCODE_ACP_MARTTY" \
		--agent zcode-acp-tui \
		--agent-arg --acp \
		--session-root "$session_root" \
		"$@"
	;;
*)
	mkdir -p "$session_root"
	exec "$ZCODE_ACP_MARTTY" \
		--agent zcode-acp-tui \
		--agent-arg --acp \
		--session-root "$session_root" \
		"$@"
	;;
esac
