"""Negative controls for the Windows package generator (no release or Git writes)."""
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

sys.dont_write_bytecode = True
import package_products as pkg
import product_notices as sdk
from verify_export import verify_export
from check_candidate import check_day


class Products(unittest.TestCase):
    def test_release_refuses_uncommitted_input(self):
        with patch.object(pkg, "git", return_value=" M Cargo.toml"):
            with self.assertRaisesRegex(ValueError, "clean checkout"):
                pkg.identity(False)

    def test_ci_rejects_a_different_commit(self):
        with patch.object(pkg, "git", side_effect=["", "a"*40]), \
                patch.object(pkg.os, "environ", {"GITHUB_SHA": "b"*40}):
            with self.assertRaisesRegex(ValueError, "GITHUB_SHA"):
                pkg.identity(False)

    def test_preview_source_and_authority_records(self):
        pkg.check_versions()
        commit, day = pkg.identity(True)
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp)/"source.zip"
            records = pkg.source_zip(path, True, commit, day)
            self.assertTrue(commit.startswith("WORKTREE-"))
            self.assertIn("apps/aihack-desktop/src-tauri/Cargo.lock", pkg.read_archive(path))
            for key in (pkg.META, "MODIFICATIONS.md", "PROJECT_OWNER_LICENSE_APPROVAL.md", "LICENSE"):
                with self.subTest(key=key), self.assertRaises(ValueError):
                    pkg.validate_records({**records, key: records[key]*2}, commit, day)
            with self.assertRaises(ValueError):
                pkg.validate_records(records, "a"*40, day)

    def test_candidate_notice_cutoff(self):
        end = pkg.datetime.date.fromisoformat(pkg.NOTICE.removeprefix("AIHACK-MODIFICATIONS-")[:-3])
        check_day(end.isoformat(), "DATE-CHECK-ONLY")
        with self.assertRaisesRegex(ValueError, "outside modification period"):
            check_day((end + pkg.datetime.timedelta(days=1)).isoformat(), "DATE-CHECK-ONLY")

    def test_user_guides_and_local_links(self):
        template = (pkg.ROOT/pkg.GUIDE).read_bytes()
        for key, exe in pkg.PRODUCTS.items():
            name = "aihack-0.4.0-source.zip"
            guide = pkg.product_readme(template, key, name)
            files = dict.fromkeys([*pkg.LEGAL, pkg.META, "SHA256SUMS", "THIRD-PARTY-NOTICES.txt"], b"x")
            files["README.md"] = guide
            pkg.check_guide_links(files)
            for text in [exe, name, "quick-save.json", "--save-dir", "WebView2"]:
                self.assertIn(text, guide.decode())
            for broken in ["BUILD_GUIDE.md", "../NOTICE", "notice", "/LICENSE"]:
                with self.subTest(product=key, broken=broken), self.assertRaises(ValueError):
                    pkg.check_guide_links({**files, "README.md": guide + f"[bad]({broken})".encode()})

    def test_substituted_sources_require_independent_expected_values(self):
        day, sha, preview = "2026-12-17", "a"*40, "WORKTREE-" + "b"*64
        files = {k: (pkg.ROOT/k).read_bytes() for k in (*pkg.LEGAL, pkg.META)}
        template = files[pkg.META]
        for mode, identity in [("--export", sha), ("--preview", preview)]:
            records = template.replace(b"$Format:%H$", identity.encode()).replace(b"$Format:%cs$", day.encode())
            files[pkg.META] = records
            verify_export(files, mode, identity, day)
            other = "--preview" if mode == "--export" else "--export"
            for args in [(other, identity, day), (mode, identity[:-1], day),
                         (mode, identity, "2026-12-12"), (mode, identity, "20261213")]:
                with self.assertRaises(ValueError):
                    verify_export(files, *args)
            for changed in [template, records + b"commit=duplicate\n",
                            records.replace(identity.encode(), b"c"*len(identity))]:
                with self.assertRaises(ValueError):
                    verify_export({**files, pkg.META: changed}, mode, identity, day)
            for invalid in ["2026-02-30", "9999-12-31"]:
                with self.assertRaises(ValueError):
                    verify_export({**files, pkg.META: records.replace(day.encode(), invalid.encode())},
                                  mode, identity, invalid)

    def test_sdk_change_requires_an_updated_review(self):
        originals = {name: (sdk.SDK/name).read_bytes() for name in sdk.SDK_INPUTS}
        with self.assertRaisesRegex(ValueError, "loader"):
            sdk.check_sdk(b"substituted", originals)
        with patch.object(sdk, "LOADER_SHA", pkg.digest(b"fixture")):
            sdk.check_sdk(b"fixture", originals)
            for name in originals:
                with self.assertRaisesRegex(ValueError, name):
                    sdk.check_sdk(b"fixture", {**originals, name: b"other"})

    def test_rehashing_cannot_hide_payload_changes(self):
        with tempfile.TemporaryDirectory() as tmp:
            directory = Path(tmp)
            path = directory/"product.zip"
            checksums = directory/"SHA256SUMS"
            files = {"aihack.exe": b"fixture", "NOTICE": b"required"}
            expected = {path.name: files}
            pkg.archive(path, files)
            checksums.write_bytes(pkg.sums({path.name: path.read_bytes()}))
            pkg.verify_bundle(directory, expected)
            checksums.write_bytes(b"")
            with self.assertRaisesRegex(ValueError, "Checksum"):
                pkg.verify_bundle(directory, expected)
            for altered in ({"aihack.exe": b"fixture"}, {**files, "helper.dll": b"test"},
                            {**files, "aihack.exe": b"changed"}):
                path.unlink()
                pkg.archive(path, altered)
                checksums.write_bytes(pkg.sums({path.name: path.read_bytes()}))
                with self.assertRaisesRegex(ValueError, "Product mismatch"):
                    pkg.verify_bundle(directory, expected)


if __name__ == "__main__":
    unittest.main(verbosity=2)
