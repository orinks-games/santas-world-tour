"""Prepare or check the optional Q8 voice folder with the pinned local-tts hashes.

Use after cargo build. No scripts from the model archives are executed.
"""
import argparse
from hashlib import sha256
import json
from pathlib import Path
import subprocess
import tarfile
import tempfile
from urllib.request import urlopen

PACKAGE = "kokoro-en-q8"
MIRRORS = [
    ("kokoro-js", "1.2.1", "1f0d0383ef0349af0bd9440d81dc12abbea3a5392eb645283eda876f537f5860"),
    ("kokoro-q8-shards", "1.0.0", "94b79d3f877a5f6d1f0b8b081fd2b7d2f4f33cefb1210400d2cf67431f8d57b8"),
]


def metadata(target=None):
    if not target:
        info = subprocess.check_output(["rustc", "-vV"], text=True)
        target = next(s[6:] for s in info.splitlines() if s.startswith("host: "))
    data = subprocess.check_output(["cargo", "metadata", "--offline", "--locked",
                                    "--format-version", "1", "--filter-platform", target])
    return json.loads(data)["packages"]


def manifest(deps):
    project = next(p for p in deps if p["name"] == "local-tts-core")
    assets = Path(project["manifest_path"]).parents[2] / "assets"

    def read(name):
        return json.loads((assets / name).read_text(encoding="utf-8"))

    base = read("english-assets.json")
    keep = ("cmudict.dict", "tokenizer.json", "CMUDICT-LICENSE.txt", "APACHE-LICENSE.txt")
    files = {name: base[name] for name in keep}
    files.update({k + ".bin": v for k, v in read("kokoro-voices.json")["voices"].items()})
    files["model.onnx"] = read("kokoro-variants.json")["q8"]
    return files


def verify(path, expected):
    if not path.is_file() or sha256(path.read_bytes()).hexdigest() != expected:
        raise ValueError(f"Missing or incorrect file: {path.name}")


def check(folder, deps):
    files = manifest(deps)
    for name, record in files.items():
        verify(folder / name, record["sha256"])
    print(f"Verified {len(files)} pinned Kokoro files, including licences")
    return list(files)


def download(url, output, digest):
    print("Fetching", output.name, flush=True)
    with urlopen(url, timeout=90) as source:
        output.write_bytes(source.read(130_000_001))
    verify(output, digest)


def prepare(folder, deps, cache):
    files = manifest(deps)
    folder.parent.mkdir(parents=True, exist_ok=True)
    if folder.exists():
        check(folder, deps)
        return
    with tempfile.TemporaryDirectory(dir=folder.parent) as work:
        root = Path(work)
        output = root / PACKAGE
        output.mkdir()
        for pkg, ver, digest in MIRRORS:
            tgz = (cache or root) / (pkg + ".tgz")
            if not tgz.exists():
                url = f"https://registry.npmjs.org/{pkg}/-/{pkg}-{ver}.tgz"
                download(url, tgz, digest)
            verify(tgz, digest)
            with tarfile.open(tgz, "r:gz") as archive:
                if pkg == "kokoro-js":
                    for name in files:
                        if name.endswith(".bin"):
                            member = archive.extractfile("package/voices/" + name)
                            (output / name).write_bytes(member.read())
                else:
                    with (output / "model.onnx").open("wb") as model:
                        for i in range(6):
                            part = archive.extractfile(f"package/kokoro-q8.part{i}.bin")
                            model.write(part.read())
        for name, entry in files.items():
            if (output / name).exists():
                continue
            url = entry["url"]
            if name == "tokenizer.json":
                url = ("https://raw.githubusercontent.com/doyouknowmarc/Kokoro-82M-v1.0-ONNX/"
                       "ec545604b6057fd235f068b6a73bf816e7021e9f/tokenizer.json")
            if cache and (cache / name).exists():
                (output / name).write_bytes((cache / name).read_bytes())
            else:
                download(url, output / name, entry["sha256"])
        check(output, deps)
        output.rename(folder)


if __name__ == "__main__":
    args = argparse.ArgumentParser(description=__doc__)
    args.add_argument("voices", type=Path, help="parent folder such as target/release/voices")
    args.add_argument("--check", action="store_true", help="offline verification only")
    args.add_argument("--cache", type=Path, help="optional directory of pre-downloaded files")
    opts = args.parse_args()
    destination = opts.voices / PACKAGE
    if opts.check:
        check(destination, metadata())
    else:
        prepare(destination, metadata(), opts.cache)
