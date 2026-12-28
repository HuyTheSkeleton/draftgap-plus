import unittest
from unittest.mock import patch

from package import msi_version, validate


class PackageTests(unittest.TestCase):
    def test_order(self):
        versions = [
            "1.0.0-dev.1",
            "1.0.0-dev.98",
            "1.0.0",
            "1.0.1-dev.1",
            "1.0.1",
            "1.0.654",
            "1.1.0-dev.1",
            "1.255.654",
            "2.0.0-dev.1",
            "255.255.654",
        ]
        mapped = [tuple(map(int, msi_version(v).split("."))) for v in versions]
        self.assertEqual(mapped, sorted(set(mapped)))
        self.assertEqual(mapped[0], (1, 0, 1))
        self.assertEqual(mapped[-1], (255, 255, 65499))

    def test_unsupported(self):
        for version in [
            "0.1.0",
            "256.0.0",
            "1.256.0",
            "1.0.655",
            "1.0.0-dev.0",
            "1.0.0-dev.99",
            "1.0.0-rc.1",
            "1.0.0+meta",
            "1.01.0",
            "1.0.0.1",
        ]:
            with self.subTest(version=version), self.assertRaises(ValueError):
                msi_version(version)

    def test_tag_and_lock(self):
        def metadata(version, locked):
            return patch(
                "pathlib.Path.read_text",
                side_effect=[
                    f'[package]\nname="app"\nversion="{version}"',
                    f'[[package]]\nname="app"\nversion="{locked}"',
                ],
            )

        with metadata("1.0.0", "1.0.0"):
            self.assertEqual(validate("native-v1.0.0"), "1.0.0")
        for tag in ["v1.0.0", "native-v1.0.1", "native-v1.0.0-rc.1"]:
            with metadata("1.0.0", "1.0.0"), self.assertRaises(ValueError):
                validate(tag)
        with metadata("1.0.0", "1.0.1"), self.assertRaises(ValueError):
            validate("native-v1.0.0")
        with metadata("1.0.0-dev.1", "1.0.0-dev.1"), self.assertRaises(ValueError):
            validate("native-v1.0.0-dev.1")
