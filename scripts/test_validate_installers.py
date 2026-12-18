"""Unit and negative security tests for scripts/validate_installers.py (AN-080)."""

import json
import tempfile
import unittest
from pathlib import Path

import validate_installers as vi


class TestValidateInstallers(unittest.TestCase):
    def _populate_valid_dir(self, root: Path, version: str = "v0.1.0") -> None:
        for name in vi.expected_installer_names(version):
            (root / name).write_bytes(f"candidate-binary-{name}".encode("utf-8"))

    def test_strict_inventory_and_manifest_generation(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            self._populate_valid_dir(root, "v0.1.0-dev-abc1234")
            checksums = vi.validate_inventory(root, "v0.1.0-dev-abc1234")
            self.assertEqual(len(checksums), 5)
            vi.write_outputs(root, "v0.1.0-dev-abc1234", "abc1234", "deadbeef", checksums)
            vi.verify_checksums(root)

            manifest = json.loads((root / "INSTALLER_MANIFEST.json").read_text(encoding="utf-8"))
            self.assertEqual(manifest["version"], "0.1.0")
            self.assertEqual(manifest["git_commit"], "abc1234")
            self.assertEqual(manifest["source_portable_sha256sums_digest"], "deadbeef")
            self.assertEqual(len(manifest["artifacts"]), 5)

    def test_negative_missing_installer_rejected(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            self._populate_valid_dir(root)
            (root / "wasma_0.1.0_amd64.deb").unlink()
            with self.assertRaises(ValueError) as ctx:
                vi.validate_inventory(root, "v0.1.0")
            self.assertIn("Missing", str(ctx.exception))

    def test_negative_extra_unexpected_file_rejected(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            self._populate_valid_dir(root)
            (root / "rogue-installer.exe").write_bytes(b"evil")
            with self.assertRaises(ValueError) as ctx:
                vi.validate_inventory(root, "v0.1.0")
            self.assertIn("Extra", str(ctx.exception))

    def test_negative_tampered_installer_rejected(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            self._populate_valid_dir(root)
            checksums = vi.validate_inventory(root, "v0.1.0")
            vi.write_outputs(root, "v0.1.0", "abc1234", "deadbeef", checksums)
            (root / "Wasma-v0.1.0-x64.msi").write_bytes(b"corrupted-payload")
            with self.assertRaises(ValueError) as ctx:
                vi.verify_checksums(root)
            self.assertIn("tamper/corruption", str(ctx.exception))

    def test_negative_empty_artifact_rejected(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            self._populate_valid_dir(root)
            (root / "Wasma-v0.1.0-arm64.pkg").write_bytes(b"")
            with self.assertRaises(ValueError) as ctx:
                vi.validate_inventory(root, "v0.1.0")
            self.assertIn("empty", str(ctx.exception))


if __name__ == "__main__":
    unittest.main()
