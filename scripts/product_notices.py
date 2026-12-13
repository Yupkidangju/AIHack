"""Collect local license texts from the locked Windows dependency graph."""
import hashlib
import json
import re
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
APP = ROOT / "apps/aihack-desktop"
TARGET = "x86_64-pc-windows-msvc"
FALLBACK = {
    ("alloc-stdlib", "0.3.0"): "alloc",
    ("selectors", "0.41.0"): "selectors",
    ("webview2-com", "0.39.1"): "webview",
    ("webview2-com-sys", "0.39.1"): "webview",
    ("webview2-com-macros", "0.8.1"): "webview",
}


SDK = ROOT / "docs/licenses/webview2-sdk"
SDK_INPUTS = {
    "LICENSE": "0af8f1b807512aae39c2ac1aa4d0cae65cabecb6fd554b8439a5162a0d6eca55",
    "NOTICE": "106423785c5b7eba0a8e61d1837f2132e9c828e20ad530f565d981c1df60dd90",
}
LOADER_SHA = "89c6b872783b8f6c3cedbff618adb42082d455c615453ae10cfc753f1e8f25d8"


def check_sdk(loader, records):
    if loader is None or hashlib.sha256(loader).hexdigest() != LOADER_SHA:
        raise ValueError("Review WebView2 x64 SDK loader")
    for name, expected in SDK_INPUTS.items():
        if hashlib.sha256(records[name]).hexdigest() != expected:
            raise ValueError(f"Review WebView2 SDK {name}")


def notices(desktop):
    manifest = APP / "src-tauri/Cargo.toml" if desktop else ROOT / "Cargo.toml"
    product = "aihack-desktop" if desktop else "aihack-tui"
    opts = ["--locked", "--manifest-path", str(manifest)]
    tree = subprocess.check_output(
        ["cargo", "tree", *opts, "--target", TARGET, "-p", product,
         "--prefix", "none", "-e", "normal,build", "--format", "{p}"], cwd=ROOT
    ).decode()
    packages = json.loads(subprocess.check_output(
        ["cargo", "metadata", *opts, "--filter-platform", TARGET, "--format-version", "1"],
        cwd=ROOT
    ))["packages"]
    active = set(re.findall(r"^([\w-]+) v(\S+)", tree, re.M))
    sections = []
    loader = None
    texts = {}

    def add(label, folder, license_id, url, fallback=None):
        paths = sorted(p for p in folder.iterdir() if p.is_file()
                       and p.name.lower().startswith(("license", "licence", "copying", "notice", "unlicense")))
        if not paths and fallback:
            paths = [ROOT / "docs/licenses" / (fallback + ".license")]
        if not paths:
            raise ValueError(f"No license supplied for {label}")
        refs = []
        for path in paths:
            text = path.read_text(encoding="utf-8-sig").strip()
            if not text:
                raise ValueError(f"Empty notice for {label}")
            refs.append(str(texts.setdefault(text, len(texts) + 1)))
        sections.append(f"{label} | {license_id} | {url} | texts {', '.join(refs)}")

    for p in sorted(packages, key=lambda row: (row["name"], row["version"])):
        key = (p["name"], p["version"])
        if key not in active:
            continue
        active.remove(key)
        if p["source"] is None:
            if not p["name"].startswith("aihack-") or p["version"] != "0.4.0":
                raise ValueError(key)
            continue
        name, version = key
        if desktop and name == "webview2-com-sys":
            loader = (Path(p["manifest_path"]).parent / "x64/WebView2LoaderStatic.lib").read_bytes()
        add(f"cargo {name} {version}", Path(p["manifest_path"]).parent,
            p["license"] or p["license_file"], f"https://crates.io/crates/{name}/{version}",
            FALLBACK.get(key))
    if active:
        raise ValueError(f"Metadata missing for {active}")
    if desktop:
        check_sdk(loader, {name: (SDK / name).read_bytes() for name in SDK_INPUTS})
        add("Microsoft.Web.WebView2 1.0.3800.47 (x64 static loader)", SDK,
            "Microsoft SDK LICENSE and NOTICE", "https://www.nuget.org/packages/Microsoft.Web.WebView2/1.0.3800.47")
        lock = json.loads((APP / "package-lock.json").read_bytes())["packages"]
        for key, p in sorted(lock.items()):
            if not key or p.get("dev"):
                continue
            folder = APP / key
            installed = json.loads((folder / "package.json").read_bytes())
            if installed["version"] != p["version"]:
                raise ValueError(key)
            add(f"npm {installed['name']} {p['version']}", folder, p["license"], p["resolved"])
    return ("\n".join([f"{product} 0.4.0 | Windows x64 | Rust normal/build and bundled UI dependencies",
                       *sections, *(f"\n--- Text {i} ---\n{t}" for t, i in texts.items())]) + "\n").encode()
