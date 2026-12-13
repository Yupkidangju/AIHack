"""Preflight the intended day or verify a clean Git candidate and exported source."""
import argparse
import datetime
from pathlib import Path
import re
import subprocess
import sys
import tempfile

sys.dont_write_bytecode = True
from package_products import (LEGAL, META, NOTICE, ROOT, check_versions, identity,
                              require, validate_records, verify_expected_commit)
from verify_source_archive import ArchiveValidationError, inspect_archive


def check_day(day, commit):
    require(datetime.date.fromisoformat(day).isoformat() == day, "Use YYYY-MM-DD")
    files = {k: (ROOT/k).read_bytes() for k in (*LEGAL, META)}
    lines = files[META].decode().splitlines()
    for key in ("commit=$Format:%H$", "candidate_date=$Format:%cs$"):
        require(lines.count(key) == 1, "Expected repository placeholders")
    files[META] = files[META].replace(b"$Format:%H$", commit.encode()).replace(b"$Format:%cs$", day.encode())
    validate_records(files, commit, day)
    period = re.search(r"Covered change period: .([0-9.-]+)", files["MODIFICATIONS.md"].decode())[1]
    end = period.split("..")[1]
    require(NOTICE.startswith(f"AIHACK-MODIFICATIONS-{end}-"), "Notice date drift")
    for name in ("build.bat", "build.sh", "scripts/r8_checkpoint.sh", "scripts/verify_release_bundle.ps1",
                 "scripts/verify_release_bundle.sh", "tests/release_bundle.rs",
                 "tests/release_bundle_windows.rs", "tests/license_compliance.rs"):
        text = (ROOT/name).read_text(encoding="utf-8-sig")
        require(NOTICE in text, f"Notice ID drift: {name}")
        if name.startswith("tests/") or name == "scripts/r8_checkpoint.sh":
            require(period in text, f"Change period drift: {name}")


def bash_program():
    if sys.platform != "win32":
        return "bash"
    # System32의 WSL 실행기 대신 설치된 Git Bash를 찾는다.
    git_dir = Path(subprocess.check_output(["git", "--exec-path"], text=True).strip())
    for parent in git_dir.parents:
        candidate = parent / "bin/bash.exe"
        if candidate.is_file():
            return str(candidate)
    raise ValueError("Git Bash missing")


def check_source(path, sha, day):
    fmt = "zip" if path.suffix == ".zip" else "tar.gz"
    verify_expected_commit(path, fmt, ROOT, sha)
    entries = inspect_archive(path, fmt)
    with tempfile.TemporaryDirectory() as directory:
        for name, kind, content in entries.values():
            if kind == "file":
                target = Path(directory) / name
                target.parent.mkdir(parents=True, exist_ok=True)
                with target.open("xb") as out:
                    out.write(content)
        subprocess.run([bash_program(), "scripts/r8_checkpoint.sh", "--export", sha, day],
                       cwd=directory, check=True)


def main():
    parser = argparse.ArgumentParser()
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--date", help="Check notice coverage only, without freezing a candidate")
    group.add_argument("--commit", help="Independently supplied 40-hex commit")
    parser.add_argument("--archive", type=Path)
    args = parser.parse_args()
    if args.date:
        require(not args.archive, "Archive verification requires --commit")
        check_day(args.date, "DATE-CHECK-ONLY")
        print("Notice period covers", args.date, "(no release identity)")
        return
    sha, day = identity(False)
    require(sha == args.commit and re.fullmatch("[0-9a-f]{40}", sha), "Wrong checkout")
    check_day(day, sha)
    check_versions()
    if args.archive:
        check_source(args.archive.resolve(), sha, day)
    require(identity(False) == (sha, day), "Checkout changed during verification")
    print("Candidate", sha, day)


if __name__ == "__main__":
    try:
        main()
    except (ArchiveValidationError, ValueError, OSError, subprocess.CalledProcessError) as exc:
        sys.exit(f"Candidate HOLD: {exc}")
