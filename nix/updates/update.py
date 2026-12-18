#!/usr/bin/env python3
"""Update nix/sources.nix for ZCode desktop and server release assets."""

from __future__ import annotations

import json
import os
import re
import subprocess
import sys
from pathlib import Path

CDN_BASE = os.environ.get(
    "ZCODE_CDN_BASE", "https://cdn-zcode.z.ai/zcode/electron/releases"
)
INSTALL_PAGE = "https://zcode.z.ai/cn/docs/install"
DESKTOP_ARCHES = {
    "x86_64-linux": "x64",
    "aarch64-linux": "arm64",
}
SERVER_ARCHES = {
    "x86_64-linux": ("linux", "x64"),
    "aarch64-linux": ("linux", "arm64"),
    "x86_64-darwin": ("darwin", "x64"),
    "aarch64-darwin": ("darwin", "arm64"),
}
SOURCES_ENV = "ZCODE_UPDATE_SOURCES"
DRY_RUN = os.environ.get("ZCODE_UPDATE_DRY_RUN") == "1"


def run(cmd: list[str]) -> str:
    return subprocess.run(cmd, check=True, text=True, capture_output=True).stdout


def detect_version() -> str:
    forced = os.environ.get("ZCODE_UPDATE_FORCE_VERSION")
    if forced:
        return forced
    page = run(["curl", "-fsSL", INSTALL_PAGE])
    match = re.search(
        r"/releases/([0-9.]+)/linux-x64/ZCode-[0-9.]+-linux-x64\.AppImage", page
    )
    if not match:
        raise SystemExit("failed to detect ZCode version from install page")
    return match.group(1)


def prefetch(url: str) -> str:
    if DRY_RUN:
        return "sha256-AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA="
    try:
        out = run(["nix", "store", "prefetch-file", "--json", url])
        return json.loads(out)["hash"]
    except (subprocess.CalledProcessError, json.JSONDecodeError, KeyError):
        return run(["nix-prefetch-url", "--type", "sha256", url]).strip()


def section(content: str, group: str, system: str) -> tuple[int, int]:
    group_match = re.search(rf"^\s*{group} = \{{", content, re.M)
    if not group_match:
        raise SystemExit(f"sources.nix has no {group} section")
    arch_match = re.search(rf"^    {re.escape(system)} = \{{", content[group_match.end():], re.M)
    if not arch_match:
        raise SystemExit(f"sources.nix has no {group}.{system} section")
    start = group_match.end() + arch_match.start()
    brace = content.find("{", start)
    end = content.find("};", brace)
    if brace < 0 or end < 0:
        raise SystemExit(f"malformed {group}.{system} section")
    return brace, end + 2


def rewrite_fields(content: str, group: str, system: str, fields: dict[str, str]) -> str:
    start, end = section(content, group, system)
    block = content[start:end]
    for key, value in fields.items():
        pattern = rf'(\b{re.escape(key)}\s*=\s*")[^"]+("\s*;)'
        block, count = re.subn(pattern, rf"\g<1>{value}\g<2>", block, count=1)
        if count != 1:
            raise SystemExit(f"failed to rewrite {group}.{system}.{key}")
    return content[:start] + block + content[end:]


def main() -> int:
    sources = Path(
        os.environ.get(SOURCES_ENV, Path(__file__).resolve().parents[1] / "sources.nix")
    )
    content = sources.read_text()
    version = detect_version()
    print(f"ZCode version: {version}")

    if DRY_RUN:
        print("dry run: no files written")
        return 0

    for system, plat in DESKTOP_ARCHES.items():
        desktop_name = f"ZCode-{version}-linux-{plat}.AppImage"
        desktop_hash = prefetch(f"{CDN_BASE}/{version}/linux-{plat}/{desktop_name}")
        content = rewrite_fields(
            content,
            "desktop",
            system,
            {"name": desktop_name, "sha256": desktop_hash},
        )

    for system, (os_name, plat) in SERVER_ARCHES.items():
        server_name = f"zcode-server-{os_name}-{plat}.tar.gz"
        server_hash = prefetch(f"{CDN_BASE}/{version}/{server_name}")
        content = rewrite_fields(
            content,
            "server",
            system,
            {"name": server_name, "sha256": server_hash},
        )

    content, count = re.subn(
        r'(\bversion\s*=\s*")[^"]+("\s*;)', rf"\g<1>{version}\g<2>", content, count=1
    )
    if count != 1:
        raise SystemExit("failed to rewrite version")

    tmp = sources.with_suffix(".nix.tmp")
    tmp.write_text(content)
    tmp.replace(sources)
    print(f"updated {sources}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
