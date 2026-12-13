"""Verify substituted records using an independently supplied identity and date."""
import re
import sys

sys.dont_write_bytecode = True
from package_products import LEGAL, META, ROOT, require, validate_records


def verify_export(files, mode, expected, day):
    patterns = {"--export": r"[0-9a-f]{40}", "--preview": r"WORKTREE-[0-9a-f]{64}"}
    require(mode in patterns and re.fullmatch(patterns[mode], expected), "Wrong export identity")
    require(re.fullmatch(r"[0-9]{4}-[0-9]{2}-[0-9]{2}", day), "Wrong date format")
    validate_records(files, expected, day)


if __name__ == "__main__":
    try:
        require(len(sys.argv) == 4, "Expected --export SHA DATE or --preview WORKTREE-ID DATE")
        records = {key: (ROOT / key).read_bytes() for key in (*LEGAL, META)}
        verify_export(records, *sys.argv[1:])
        print("Source records match supplied identity and date", *sys.argv[1:])
    except (OSError, ValueError) as exc:
        sys.exit(f"Source record mismatch: {exc}")
