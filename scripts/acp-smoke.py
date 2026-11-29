#!/usr/bin/env python3
"""Minimal ACP smoke test for a zcode-acp-native server root.

Spawns the bridge, runs initialize -> session/new -> session/prompt, and prints
whether credentials and model routing work. It never prints credential values.
"""
import json
import os
import queue
import shlex
import subprocess
import sys
import tempfile
import threading
import time

BRIDGE = os.environ.get("ZCODE_ACP_NATIVE", "zcode-acp-native")
CMD = os.environ.get("ZCODE_ACP_CMD")


def main() -> int:
    if len(sys.argv) < 2:
        print("usage: acp-smoke.py <server-root> [workspace]", file=sys.stderr)
        return 2
    root = os.path.abspath(sys.argv[1])
    # Accept either a data root (<root>/.zcode) or a server root directly.
    if os.path.isfile(os.path.join(root, "server", "credentials", "credentials.json")):
        root = os.path.join(root, "server")
    if not CMD and "/zcode-cli/" in root.replace(os.sep, "/"):
        print(
            "error: a direct launch against a multi-instance root writes a host-path "
            "install.json and breaks later sandboxed launches.\n"
            "       Use ZCODE_ACP_CMD='multi-instance zcode-acp-native <N> --acp'.",
            file=sys.stderr,
        )
        return 2
    if len(sys.argv) > 2:
        workspace = os.path.abspath(sys.argv[2])
    else:
        workspace = os.path.join(os.path.expanduser("~"), ".cache", "zcode-acp-smoke")
        os.makedirs(workspace, exist_ok=True)

    log = open(os.path.join(tempfile.gettempdir(), "zcode-acp-smoke.log"), "wb")
    argv = shlex.split(CMD) if CMD else [BRIDGE, "--server-root", root]
    proc = subprocess.Popen(
        argv,
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=log,
        text=True,
        bufsize=1,
    )
    lines: "queue.Queue[str]" = queue.Queue()

    def reader():
        assert proc.stdout is not None
        for line in proc.stdout:
            lines.put(line)
        lines.put("")

    threading.Thread(target=reader, daemon=True).start()

    def send(msg):
        assert proc.stdin is not None
        proc.stdin.write(json.dumps(msg) + "\n")
        proc.stdin.flush()

    def wait_for(req_id, timeout):
        deadline = time.time() + timeout
        while time.time() < deadline:
            remaining = max(0.05, deadline - time.time())
            try:
                line = lines.get(timeout=remaining)
            except queue.Empty:
                break
            if line == "":
                raise RuntimeError("bridge closed stdout")
            try:
                msg = json.loads(line)
            except json.JSONDecodeError:
                continue
            if msg.get("id") == req_id:
                return msg
        raise TimeoutError(f"no response for id={req_id} in {timeout}s")

    try:
        send({"jsonrpc": "2.0", "id": 1, "method": "initialize",
              "params": {"protocolVersion": 1, "clientCapabilities": {}}})
        init = wait_for(1, 30)
        if "error" in init:
            print("initialize: ERROR", init["error"])
            return 1
        print("initialize: ok", init.get("result", {}).get("agentInfo", {}))

        send({"jsonrpc": "2.0", "id": 2, "method": "session/new",
              "params": {"cwd": workspace, "mcpServers": []}})
        new = wait_for(2, 90)
        if "error" in new:
            print("session/new: ERROR", new["error"])
            return 1
        result = new.get("result", {})
        session_id = result.get("sessionId")
        print("session/new: ok sessionId=", (session_id or "")[:20])
        options = result.get("configOptions") or result.get("config") or []
        titles = []
        for opt in options if isinstance(options, list) else []:
            if isinstance(opt, dict):
                titles.append(opt.get("id") or opt.get("name"))
        print("session/new: config options =", titles)
        for opt in options if isinstance(options, list) else []:
            if isinstance(opt, dict) and opt.get("id") == "model":
                current = opt.get("currentValue")
                values = []
                for choice in opt.get("options") or []:
                    if isinstance(choice, dict):
                        values.append(choice.get("value") or choice.get("id"))
                print("session/new: model current =", current)
                print("session/new: model choices =", values[:12])
        models = result.get("models")
        if isinstance(models, dict):
            print("session/new: model current =", models.get("currentModelId"))
            print("session/new: model count =", len(models.get("availableModels") or []))

        send({"jsonrpc": "2.0", "id": 3, "method": "session/prompt",
              "params": {"sessionId": session_id,
                         "prompt": [{"type": "text", "text": "Reply with exactly: ok"}]}})
        prompt = wait_for(3, 120)
        if "error" in prompt:
            print("session/prompt: ERROR", prompt["error"])
            return 1
        print("session/prompt: ok", json.dumps(prompt.get("result"))[:200])
        return 0
    finally:
        try:
            proc.terminate()
            proc.wait(timeout=5)
        except Exception:
            proc.kill()
        log.close()


if __name__ == "__main__":
    sys.exit(main())
