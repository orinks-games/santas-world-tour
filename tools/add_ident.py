"""Add the owner's holiday ident to both verified playtest archives.

Run with Python 3.10+ in the folder containing the reassembled players and
their outer SHA256SUMS. No extraction, downloads, audio conversion or build.
Inputs are read-only. The output must be a new directory.
"""
import argparse
from hashlib import sha256
import io
from pathlib import Path
import tarfile
import tempfile
import zipfile

MASTER = "station/holiday_day_ident_breakfast_bells.wav"
PIN = "9d83908aa1711ffb35390211e9357d599cd173b51c9640a4d7e2235c55b2800e"
SIZE = 1_554_684
WINDOWS = "santas-world-tour-windows-x64"
LINUX = "santas-world-tour-linux-x64"


def recording(path):
    if path.stat().st_size != SIZE:
        raise ValueError("Expected the 1,554,684-byte holiday ident WAV")
    data = path.read_bytes()
    if sha256(data).hexdigest() != PIN:
        raise ValueError("Holiday ident SHA-256 mismatch. Use the unedited stereo master.")
    return data


def digest(path):
    value = sha256()
    with path.open("rb") as src:
        for chunk in iter(lambda: src.read(1024 * 1024), b""):
            value.update(chunk)
    return value.hexdigest()


def hashes(data):
    result = {}
    for row in data.decode("utf-8-sig").splitlines():
        checksum, name = row.split("  ", 1)
        if name in result or len(checksum) != 64:
            raise ValueError(f"Bad checksum row for {name}")
        result[name] = checksum.lower()
    return result


def manifest(data, actual):
    if hashes(data) != actual:
        raise ValueError("Player files do not match internal SHA256SUMS")
    actual[MASTER] = PIN
    return "".join(f"{actual[f]}  {f}\n" for f in sorted(actual)).encode()


def member(root, name, data, actual):
    key = name.removeprefix(root + "/")
    if (name == key or not key or key.startswith("station/") or key in actual
            or ".." in key.split("/") or "\\" in key or key.startswith("/")):
        raise ValueError(f"Unexpected archive entry {name}")
    actual[key] = sha256(data).hexdigest()


def windows(source, dest, audio):
    actual = {}
    with zipfile.ZipFile(source) as src, zipfile.ZipFile(
            dest, "x", zipfile.ZIP_DEFLATED, compresslevel=5) as out:
        checks = WINDOWS + "/SHA256SUMS"
        if src.namelist().count(checks) != 1:
            raise ValueError("Missing or repeated Windows manifest")
        for item in src.infolist():
            if item.filename != checks:
                data = src.read(item)
                member(WINDOWS, item.filename, data, actual)
                out.writestr(item, data)
        for key, mode, data in [
            ("station/", 0o40755, b""),
            (MASTER, 0o100644, audio),
            ("SHA256SUMS", 0o100644, manifest(src.read(checks), actual)),
        ]:
            item = zipfile.ZipInfo(WINDOWS + "/" + key)
            item.create_system = 3
            item.external_attr = mode << 16
            if key.endswith("/"):
                item.external_attr |= 0x10
            out.writestr(item, data, compress_type=zipfile.ZIP_DEFLATED)


def linux(source, dest, audio):
    actual = {}
    checks = None
    with tarfile.open(source, "r:gz") as src, tarfile.open(
            dest, "x:gz", compresslevel=5) as out:
        for item in src:
            if item.isdir():
                out.addfile(item)
                continue
            if not item.isfile():
                raise ValueError("Unexpected Linux link or special file")
            data = src.extractfile(item).read()
            if item.name == LINUX + "/SHA256SUMS":
                if checks is not None:
                    raise ValueError("Repeated Linux manifest")
                checks = data
            else:
                member(LINUX, item.name, data, actual)
                out.addfile(item, io.BytesIO(data))
        if checks is None:
            raise ValueError("Missing Linux manifest")
        folder = tarfile.TarInfo(LINUX + "/station")
        folder.type, folder.mode = tarfile.DIRTYPE, 0o755
        out.addfile(folder)
        for name, data in [(MASTER, audio), ("SHA256SUMS", manifest(checks, actual))]:
            info = tarfile.TarInfo(LINUX + "/" + name)
            info.mode, info.size = 0o644, len(data)
            out.addfile(info, io.BytesIO(data))


def assemble(source, output, ident):
    audio = recording(ident)
    if output.exists():
        raise FileExistsError("Choose a new output folder so the original players stay intact")
    keys = hashes((source / "SHA256SUMS").read_bytes())
    jobs = [(WINDOWS + ".zip", windows), (LINUX + ".tar.gz", linux)]
    for name, _ in jobs:
        if keys.get(name) != digest(source / name):
            raise ValueError("Reassemble and check " + name + " before adding the ident")
    output.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=output.parent) as temp:
        prepared = Path(temp) / "players"
        prepared.mkdir()
        rows = []
        for name, rebuild in jobs:
            dest = prepared / name
            rebuild(source / name, dest, audio)
            rows.append(f"{digest(dest)}  {name}\n")
        (prepared / "SHA256SUMS").write_bytes("".join(rows).encode("ascii"))
        prepared.rename(output)
    print("Included " + MASTER + " in both players. New SHA256SUMS in", output)
    print("".join(rows), end="")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("ident", type=Path, help="Original holiday_day_ident_breakfast_bells.wav")
    parser.add_argument("--source", type=Path, default=Path("."), help="Players and SHA256SUMS")
    parser.add_argument("--output", type=Path, required=True, help="New folder for both updated players")
    args = parser.parse_args()
    try:
        assemble(args.source, args.output, args.ident)
    except (ValueError, OSError, zipfile.BadZipFile, tarfile.TarError) as error:
        parser.error(str(error))
