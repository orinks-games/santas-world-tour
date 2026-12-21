"""Small local packaging tests. The fixture never leaves a temporary directory."""
from hashlib import sha256
import io
from pathlib import Path
import tarfile
import tempfile
import unittest
from unittest.mock import patch
import wave
import zipfile

import add_ident as ident


class Station(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)
        self.dest = self.root / "ready"
        self.file = self.root / "fixture.wav"
        with wave.open(str(self.file), "wb") as w:
            w.setparams((2, 2, 44100, 0, "NONE", ""))
            w.writeframes(bytes(ident.SIZE - 44))
        self.pin = ident.digest(self.file)
        self.windows = self.root / (ident.WINDOWS + ".zip")
        self.linux = self.root / (ident.LINUX + ".tar.gz")
        contents = b"Original player data"
        checksum = sha256(contents).hexdigest()
        with zipfile.ZipFile(self.windows, "w") as out:
            out.writestr(ident.WINDOWS + "/game.exe", contents)
            out.writestr(ident.WINDOWS + "/SHA256SUMS", checksum + "  game.exe\r\n")
        with tarfile.open(self.linux, "w:gz") as out:
            for name, data in [("play", contents), ("SHA256SUMS", (checksum + "  play\n").encode())]:
                leaf = tarfile.TarInfo(ident.LINUX + "/" + name)
                leaf.size = len(data)
                leaf.mode = 0o755 if name == "play" else 0o644
                out.addfile(leaf, io.BytesIO(data))
        self.checks = self.root / "SHA256SUMS"
        self.checks.write_bytes("".join(f"{ident.digest(p)}  {p.name}\n"
                                        for p in [self.windows, self.linux]).encode())

    def test_reject_substitute_and_changed_input(self):
        with self.assertRaisesRegex(ValueError, "ident SHA-256"):
            ident.assemble(self.root, self.dest, self.file)
        self.assertFalse(self.dest.exists())
        with patch.object(ident, "PIN", self.pin):
            self.linux.write_bytes(b"changed")
            with self.assertRaisesRegex(ValueError, "Reassemble"):
                ident.assemble(self.root, self.dest, self.file)
            self.assertFalse(self.dest.exists())

    def test_file_modes_and_both_checksum_layers(self):
        with patch.object(ident, "PIN", self.pin):
            ident.assemble(self.root, self.dest, self.file)
            with self.assertRaises(FileExistsError):
                ident.assemble(self.root, self.dest, self.file)
        for root in (self.root, self.dest):
            checks = ident.hashes((root / "SHA256SUMS").read_bytes())
            self.assertEqual(set(checks), {self.windows.name, self.linux.name})
            for name, digest in checks.items():
                self.assertEqual(ident.digest(root / name), digest)
        with zipfile.ZipFile(self.dest / self.windows.name) as z:
            prefix = ident.WINDOWS + "/"
            self.assertIsNone(z.testzip())
            self.assertEqual(z.read(prefix + ident.MASTER), self.file.read_bytes())
            self.assertEqual(ident.hashes(z.read(prefix + "SHA256SUMS"))[ident.MASTER], self.pin)
            self.assertEqual(z.getinfo(prefix + ident.MASTER).external_attr >> 16, 0o100644)
        with tarfile.open(self.dest / self.linux.name) as t:
            prefix = ident.LINUX + "/"
            self.assertEqual(t.getmember(prefix + "play").mode, 0o755)
            self.assertEqual(t.getmember(prefix + "station").mode, 0o755)
            self.assertEqual(t.getmember(prefix + ident.MASTER).mode, 0o644)
            self.assertEqual(t.extractfile(prefix + ident.MASTER).read(), self.file.read_bytes())
            rows = ident.hashes(t.extractfile(prefix + "SHA256SUMS").read())
            self.assertEqual(rows[ident.MASTER], self.pin)


if __name__ == "__main__":
    unittest.main()
