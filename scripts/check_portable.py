"""Run the EXEs extracted from the verified user ZIPs in empty directories."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

sys.dont_write_bytecode = True
from package_products import (APP, GUIDE, LEGAL, META, ROOT, PRODUCTS, check_guide_links,
                              check_pe, digest, product_readme, read_archive, require,
                              sums, validate_records)


def exercise(directory, engine, work):
    node = shutil.which("node")
    require(node, "Install the test runner before restricting PATH")
    driver = engine / "debug/examples/p9_classic.exe"
    subprocess.run(["cargo", "build", "--locked", "-p", "aihack-tui", "--profile", "test",
                    "--example", "p9_classic", "--target-dir", engine,
                    "--config", "profile.test.package.aihack-core.opt-level=1",
                    "--config", "profile.test.package.aihack-runtime.opt-level=1"], check=True, cwd=ROOT)
    env = dict(os.environ, PATH=str(Path(os.environ["SystemRoot"]) / "System32"),
               AIHACK_PROFILE="release", CARGO_TARGET_DIR=str(work / "desktop"),
               AIHACK_TEST_BATCH=work.name, PYTHONUTF8="1")
    for key in ["NODE_PATH", "WEBVIEW2_BROWSER_EXECUTABLE_FOLDER", "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS"]:
        env.pop(key, None)
    payload = {p.name: p.read_bytes() for p in directory.glob("*.zip")}
    require(len(payload) == 3 and sums(payload) == (directory/"SHA256SUMS").read_bytes(), "Outer digest")
    source = next(directory.glob("*-source.zip"))
    src = read_archive(source)
    meta = dict(line.split("=", 1) for line in src["RELEASE-METADATA"].decode().splitlines())
    validate_records(src, meta["commit"], meta["candidate_date"])
    bins = {}
    for key, name in PRODUCTS.items():
        path = directory / source.name.replace("-source.zip", f"-{key}-windows-x64.zip")
        files = read_archive(path)
        check_guide_links(files)
        require(files.pop("SHA256SUMS") == sums(files), key + " digest")
        require(files.pop("README.md") == product_readme(src[GUIDE], key, source.name), "Wrong guide")
        for record in (*LEGAL, META):
            require(files.pop(record) == src[record], record)
        require(files.pop("THIRD-PARTY-NOTICES.txt") and set(files) == {name}, "Payload mismatch")
        print(key, digest(files[name]), check_pe(files[name]), flush=True)
        exe = work / key / "release" / name
        exe.parent.mkdir(parents=True)
        exe.write_bytes(files[name])
        bins[key] = exe
    saves = work / "saves"
    saves.mkdir()
    (saves/"p9-sandbox").touch()

    def run(*args):
        subprocess.run(args, check=True, cwd=work, env=env, timeout=240)

    run(driver, bins["classic"], saves, "new", "waS", "first")
    saved = saves/"quick-save.json"
    require(json.loads(saved.read_bytes())["turn"] == 1, "Classic start")
    run(node, APP/"tests/portable.mjs", saves)
    run(driver, bins["classic"], saves, "load", ".S", "last")
    require(json.loads(saved.read_bytes())["turn"] == 3, "Classic reload")
    run(sys.executable, "-B", ROOT/"scripts/check_webview_failure.py", bins["desktop"], work)
    for exe in bins.values():
        require(list(exe.parent.iterdir()) == [exe], "Unexpected sidecar")
    print("Standalone Windows smoke passed", work.name)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("directory", type=Path)
    parser.add_argument("--engine", type=Path, default=ROOT/"target")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="aihack-portable-") as tmp:
        exercise(args.directory.resolve(), args.engine.resolve(), Path(tmp))
