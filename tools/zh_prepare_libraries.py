#!/usr/bin/env python3
"""Download every client library artifact of the pinned version, natives included.

`tools/android_prepare.py` follows the official launcher's per-OS rules, which leave out
plain jars the exporters still load (lwjgl-freetype on Linux, for one). This fills the
launcher's `libraries/` folder first so `horizon-prepare` finds every jar it asks for.
"""
import json
import urllib.request
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import lab

ROOT = Path(__file__).resolve().parents[1]
MANIFEST = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json"


def main():
    version = json.loads((ROOT / "research-lock.json").read_text())["minecraft"]["version"]
    directory = ROOT / ".local/android/minecraft"
    versions = directory / "versions" / version
    versions.mkdir(parents=True, exist_ok=True)
    with urllib.request.urlopen(MANIFEST, timeout=120) as response:
        catalog = json.load(response)
    entry = next((v for v in catalog["versions"] if v["id"] == version), None)
    if entry is None:
        raise SystemExit(f"Mojang does not list Minecraft {version}")
    manifest_path = versions / f"{version}.json"
    lab.download(entry["url"], manifest_path, entry["sha1"])
    manifest = json.loads(manifest_path.read_text())
    files = []
    for library in manifest["libraries"]:
        downloads = library.get("downloads", {})
        if "artifact" in downloads:
            artifact = downloads["artifact"]
            files.append((artifact["url"], directory / "libraries" / artifact["path"], artifact["sha1"]))
        for artifact in downloads.get("classifiers", {}).values():
            path = artifact.get("path")
            if path:
                files.append((artifact["url"], directory / "libraries" / path, artifact["sha1"]))
    print(f"All client libraries of {version}: {len(files)} jars", flush=True)
    with ThreadPoolExecutor(max_workers=8) as pool:
        for _ in pool.map(lambda item: lab.download(*item), files):
            pass
    print("client libraries ready", flush=True)


if __name__ == "__main__":
    main()
