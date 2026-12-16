"""Build Windows user archives. No tagging, replacement or upload."""
import argparse
import datetime
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import zipfile

sys.dont_write_bytecode = True
from product_notices import APP, ROOT, TARGET, notices
from verify_source_archive import inspect_archive, verify_expected_commit

VERSION = "0.4.0"
LEGAL = ("LICENSE", "NOTICE", "MODIFICATIONS.md", "PROJECT_OWNER_LICENSE_APPROVAL.md")
META = "RELEASE-METADATA"
PRODUCTS = {"classic": "aihack.exe", "desktop": "aihack-desktop.exe"}
OWNER = "AIHACK-OWNER-2026-07-20-NGPL-01"
NOTICE = "AIHACK-MODIFICATIONS-2026-12-17-01"


def require(ok, why):
    if not ok:
        raise ValueError(why)


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT).decode("utf-8")


def digest(data):
    return hashlib.sha256(data).hexdigest()


def sums(files):
    return "".join(f"{digest(files[k])}  {k}\n" for k in sorted(files)).encode()


def snapshot():
    names = git("ls-files", "--cached", "--others", "--exclude-standard", "-z")
    files = {}
    for name in names.split("\0"):
        if not name or name.startswith("legacy_nethack_port_reference/"):
            continue
        p = ROOT / name
        require(p.resolve() == p and p.is_file(), f"Unsafe or missing source path: {name}")
        require(not re.search(r"(^|/)(\.env(?:\.|$)|node_modules/|target/|runtime/|\.git/)|\.(pem|key|pfx|exe|dll)$|(?:quick|alternate)-save\.json$", name, re.I), name)
        files[name] = p.read_bytes()
    return files


def check_versions():
    for f in (APP / "package.json", APP / "package-lock.json", APP / "src-tauri/tauri.conf.json"):
        require(json.loads(f.read_bytes())["version"] == VERSION, f"Version drift: {f}")
    lock = json.loads((APP / "package-lock.json").read_bytes())
    require(lock["packages"][""]["version"] == VERSION, "npm root version")
    for manifest in (ROOT / "Cargo.toml", APP / "src-tauri/Cargo.toml"):
        info = json.loads(subprocess.check_output(
            ["cargo", "metadata", "--locked", "--no-deps", "--format-version", "1",
             "--manifest-path", str(manifest)], cwd=ROOT))
        require(all(p["version"] == VERSION and p["license"] == "NGPL"
                    for p in info["packages"]), "Rust version or license drift")


def identity(preview):
    if preview:
        return "WORKTREE-" + digest(sums(snapshot())), NOTICE.removeprefix("AIHACK-MODIFICATIONS-")[:-3]
    require(not git("status", "--porcelain", "--untracked-files=all"),
            "Release requires a clean checkout. Use --preview for local testing.")
    commit = git("rev-parse", "HEAD").strip()
    require(os.environ.get("GITHUB_SHA", commit) == commit, "CI checkout differs from GITHUB_SHA")
    return commit, git("show", "-s", "--format=%cs", commit).strip()


def validate_records(files, commit, day):
    expected = dict(product="AIHack", version=VERSION, commit=commit, candidate_date=day,
                    source_license="NGPL", modification_notice=NOTICE, owner_approval=OWNER)
    lines = files[META].decode().splitlines()
    require(sorted(lines) == sorted(f"{k}={v}" for k, v in expected.items()), "Metadata mismatch")
    changes = files["MODIFICATIONS.md"].decode()
    approval = files["PROJECT_OWNER_LICENSE_APPROVAL.md"].decode()
    for body, key, value in ((changes, "Notice ID", NOTICE), (approval, "Approval ID", OWNER)):
        require([s for s in body.splitlines() if s.startswith(key + ":")] == [f"{key}: `{value}`"], key)
    require(all(s == NOTICE for s in re.findall(r"AIHACK-MODIFICATIONS-[\d-]+", approval)), "Stale reference")
    periods = re.findall(r"^Covered change period: `([\d-]+)\.\.([\d-]+)`\r?$", changes, re.M)
    require(len(periods) == 1, "Change period")
    start, end = map(datetime.date.fromisoformat, periods[0])
    require(start <= datetime.date.fromisoformat(day) <= end, "Candidate outside modification period")
    require(digest(files["LICENSE"]) == "93a3ae2cb8dee482daddfaebe53bcffe5b114b603def19b4dca21621cbc5a747", "LICENSE drift")


def archive(path, files):
    with zipfile.ZipFile(path, "x", compression=zipfile.ZIP_DEFLATED) as z:
        for name, data in sorted(files.items()):
            entry = zipfile.ZipInfo(name)
            entry.create_system = 3
            entry.external_attr = (0o100755 if name.endswith(".sh") else 0o100644) << 16
            z.writestr(entry, data, compress_type=zipfile.ZIP_DEFLATED)


def read_archive(path):
    entries = inspect_archive(path, "zip")
    return {name: data for name, kind, data in entries.values() if kind == "file"}


GUIDE = "docs/distribution/PRODUCT_README.md.in"


def product_readme(template, key, source_name):
    desktop = key == "desktop"
    values = {
        "product": "Desktop" if desktop else "Classic",
        "exe": PRODUCTS[key],
        "source": source_name,
        "folder": (r"`%LOCALAPPDATA%\org.aihack.desktop\saves`" if desktop
                   else "`runtime/tui` (실행 작업 폴더 기준 / relative to the working directory)"),
        "launch": ("Desktop은 Microsoft Edge WebView2 Runtime이 필요하다. 시작할 수 없으면 저장 경로와 "
                   "권한을 확인하고 WebView2를 설치하거나 복구한다. 오프라인 PC는 다른 PC에서 "
                   "[Microsoft 설치 페이지](https://developer.microsoft.com/microsoft-edge/webview2/)의 "
                   "Evergreen Standalone Installer (x64)를 받아 옮기거나 Classic을 사용한다." if desktop
                   else "Classic은 터미널에서 실행한다. 별도 WebView2 설치는 필요 없다."),
    }
    text = template.decode("utf-8")
    for field, value in values.items():
        text = text.replace("{{" + field + "}}", value)
    require("{{" not in text and all(v in text for v in values.values()), "Incomplete product guide")
    return text.encode("utf-8")


def check_guide_links(files):
    # 제품 안내의 로컬 링크는 ZIP 최상위 일반 파일만 가리킨다.
    text = files["README.md"].decode("utf-8")
    links = re.findall(r"\]\(([^)]*)\)", text)
    require(links and not re.search(r"(?m)^\s*\[[^\]]+\]:", text), "Use inline guide links")
    for link in links:
        if link.startswith("https://"):
            continue
        require(link in files and "/" not in link and "\\" not in link, f"Broken product link: {link}")


def source_zip(path, preview, commit, day):
    if preview:
        files = snapshot()
        require(commit == "WORKTREE-" + digest(sums(files)), "Source changed before packaging")
        files[META] = files[META].replace(b"$Format:%H$", commit.encode()).replace(b"$Format:%cs$", day.encode())
        archive(path, files)
        require(read_archive(path) == files, "Preview source mismatch")
    else:
        git("archive", "--format=zip", f"--output={path}", commit)
        verify_expected_commit(path, "zip", ROOT, commit)
    files = read_archive(path)
    validate_records(files, commit, day)
    for required in ("Cargo.lock", "build.bat", "build.sh", "scripts/package_products.py",
                     "apps/aihack-desktop/package-lock.json", "apps/aihack-desktop/src-tauri/Cargo.lock",
                     "apps/aihack-desktop/src/main.tsx", "crates/aihack-runtime/src/save.rs"):
        require(required in files, f"Missing {required}")
    return {k: files[k] for k in (*LEGAL, META, GUIDE)}


def check_pe(data):
    require(data[:2] == b"MZ", "Not a Windows executable")
    offset = int.from_bytes(data[60:64], "little")
    require(data[offset:offset+6] == b"PE\x00\x00\x64\x86", "Expected Windows AMD64")
    # Read the PE32+ import directory from the image that goes into the ZIP.
    opt = offset + 24
    u16 = lambda at: int.from_bytes(data[at:at+2], "little")
    u32 = lambda at: int.from_bytes(data[at:at+4], "little")
    require(u16(opt) == 0x20B and u32(opt + 108) >= 2, "Missing PE32+ directory")
    table = opt + u16(offset + 20)

    def raw(rva):
        for i in range(u16(offset + 6)):
            section = table + 40 * i
            delta = rva - u32(section + 12)
            if 0 <= delta < u32(section + 16):
                return u32(section + 20) + delta
        raise ValueError("Invalid PE section")

    entry = raw(u32(opt + 120))
    imports = set()
    while u32(entry + 12):
        pos = raw(u32(entry + 12))
        end = data.index(b"\0", pos)
        imports.add(data[pos:end].decode("ascii").lower())
        entry += 20
    require(imports and all(re.fullmatch(r"(api-ms-win-[\w-]+|advapi32|bcrypt(primitives)?|combase|comctl32|dwmapi|gdi32|imm32|kernel32|msimg32|msvcrt|ntdll|ole32|oleaut32|shell32|shlwapi|user32|ws2_32|userenv|secur32|ucrtbase|crypt32|rpcrt4|version)\.dll", dll) for dll in imports),
            f"Review PE imports: {sorted(imports)}")
    return sorted(imports)


def verify_bundle(directory, expected):
    require({p.name for p in directory.iterdir()} == set(expected) | {"SHA256SUMS"}, "Unexpected output")
    actual = {}
    for name, members in expected.items():
        path = directory / name
        require(path.is_file() and not path.is_symlink(), name)
        actual[name] = path.read_bytes()
        if isinstance(members, bytes):
            require(actual[name] == members, "Source changed")
        else:
            require(read_archive(path) == members, f"Product mismatch: {name}")
    require((directory / "SHA256SUMS").read_bytes() == sums(actual), "Checksum mismatch")


def build(engine, desktop):
    env = dict(os.environ, CARGO_TARGET_DIR=str(engine))
    env["CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS"] = "-C target-feature=+crt-static"
    subprocess.run(["cargo", "build", "--release", "--locked", "--target", TARGET, "-p", "aihack-tui"],
                   cwd=ROOT, check=True, env=env)
    env = os.environ.copy()
    env["CARGO_TARGET_DIR"] = str(desktop)
    npm = shutil.which("npm.cmd")
    require(npm, "npm.cmd not found")
    for args in (["run", "typecheck"], ["run", "tauri", "build", "--", "--no-bundle", "--", "--locked"]):
        subprocess.run([npm, *args], cwd=APP, env=env, check=True)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--preview", action="store_true")
    parser.add_argument("--engine", type=Path, default=ROOT/"target")
    parser.add_argument("--desktop", type=Path, default=APP/"src-tauri/target")
    args = parser.parse_args()
    commit, day = identity(args.preview)
    require(sys.platform == "win32", "Build both products on Windows x64")
    check_versions()
    prefix = f"aihack-{VERSION}" + ("-preview" if args.preview else "")
    base = ROOT / "target/v04/P10"
    require(base.resolve() == base, "Unsafe staging root")
    base.mkdir(parents=True, exist_ok=True)
    dest = base / (prefix + "-" + commit[:16])
    require(not dest.exists(), f"Retain existing output: {dest}")
    engine, desktop = args.engine.resolve(), args.desktop.resolve()
    build(engine, desktop)
    with tempfile.TemporaryDirectory(dir=base) as tmp:
        stage = Path(tmp) / "verified"
        stage.mkdir()
        source = stage / (prefix + "-source.zip")
        common = source_zip(source, args.preview, commit, day)
        template = common.pop(GUIDE)
        expected = {source.name: source.read_bytes()}
        for key, exe in PRODUCTS.items():
            binary = ((desktop if key == "desktop" else engine / TARGET) / "release" / exe).read_bytes()
            print(key, check_pe(binary), flush=True)
            files = {**common, exe: binary, "THIRD-PARTY-NOTICES.txt": notices(key == "desktop")}
            files["README.md"] = product_readme(template, key, source.name)
            files["SHA256SUMS"] = sums(files)
            check_guide_links(files)
            name = f"{prefix}-{key}-windows-x64.zip"
            archive(stage / name, files)
            expected[name] = files
        (stage / "SHA256SUMS").write_bytes(sums({p.name: p.read_bytes() for p in stage.iterdir()}))
        verify_bundle(stage, expected)
        require(identity(args.preview) == (commit, day), "Checkout changed during build")
        stage.rename(dest)
    print(dest)


if __name__ == "__main__":
    main()
