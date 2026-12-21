"""Package an already-built, default-feature Windows or Linux x64 player.

Run from the checkout after the locked release build. Collect an explicit
allowlist only. Saves, logs, developer utilities and private recordings stay out. The optional Windows smoke check runs from PowerShell.
"""
import argparse
import json
from hashlib import sha256
import os
from pathlib import Path
import shutil
import struct
import subprocess
import tarfile
import tempfile
import zipfile
import wave

from voicepack import PACKAGE, check, metadata
from add_ident import MASTER, PIN as STATION_PIN, recording


def digest(path):
    return sha256(path.read_bytes()).hexdigest()


def copy(src, dst):
    dst.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(src, dst)
    dst.chmod(0o644)


# A few published crates leave their license text at the workspace root.
# Keep those texts with the packager, pinned to the revisions in SOURCES.
UPSTREAM = {
    "aotuv_lancer_vorbis_sys-0.1.6": "vorbis",
    "ogg_next_sys-0.1.5": "vorbis",
    "vorbis_rs-0.5.6": "vorbis",
    "prism-sys-0.1.6": "prismer",
    "prismer-0.1.6": "prismer",
    "kira-0.12.5": "kira",
    "rustfst-1.3.1": "rustfst",
    "dasp_sample-0.11.0": "dasp",
    "defmt-parser-1.0.0": "defmt",
    "block2-0.6.2": "objc2",
    "dispatch2-0.3.1": "objc2",
    "objc2-0.6.4": "objc2",
    "objc2-audio-toolbox-0.3.2": "objc2",
    "objc2-core-audio-0.3.2": "objc2",
    "objc2-core-audio-types-0.3.2": "objc2",
    "objc2-core-foundation-0.3.2": "objc2",
    "objc2-encode-4.1.0": "objc2",
    "objc2-foundation-0.3.2": "objc2",
}


def collect_notices(root, packages):
    notices = root / "notices"
    sources = Path(__file__).parent / "notices"
    copy(sources / "SOURCES.txt", notices / "crate-sources.txt")
    crates = {p["name"]: Path(p["manifest_path"]).parent for p in packages}
    index = []
    for dep in packages:
        name = dep["name"]
        if name == "santas-world-tour":
            continue
        ident = name + "-" + dep["version"]
        where = Path(dep["manifest_path"]).parent
        index.append("  ".join([ident, dep.get("license") or "see source",
                                dep.get("repository") or "https://crates.io/crates/" + name]))
        for item in where.iterdir():
            if item.is_file() and item.name.lower().startswith(("copying", "license", "licence", "notice")):
                copy(item, notices / "rust" / ident / item.name)
        folder = notices / "rust" / ident
        if ident in UPSTREAM:
            copy(sources / (UPSTREAM[ident] + ".txt"), folder / "LICENSE.txt")
        if name in ("aotuv_lancer_vorbis_sys", "ogg_next_sys"):
            copy(where / "ogg_vendor/COPYING", folder / "COPYING-ogg.txt")
        if name == "aotuv_lancer_vorbis_sys":
            copy(where / "vorbis_vendor/COPYING", folder / "COPYING-vorbis.txt")
        if name == "winapi-x86_64-pc-windows-gnu":
            copy(crates["winapi"] / "LICENSE-MIT", folder / "LICENSE-MIT")
        if name == "sdl2-sys":
            copy(crates["sdl2"] / "LICENSE", folder / "LICENSE-MIT")
        if name in ("hearken", "local-tts-core"):
            for path in where.parents[1].glob("LICENSE*"):
                copy(path, notices / name / path.name)
        if name == "hearken-app":
            copy(where / "assets/fonts/OFL.txt", notices / "Overpass-OFL.txt")
        if name == "sdl2-sys":
            copy(where / "SDL/LICENSE.txt", notices / "SDL2.txt")
        if name == "prism-sys":
            for file in ["LICENSE", "NOTICE"]:
                copy(where / "prism" / file, notices / "prism" / file)
            for file in (where / "prism/LICENSES").rglob("*"):
                if file.is_file():
                    copy(file, notices / file.relative_to(where))
        if not folder.exists() and not (name == "local-tts-core" or name == "hearken"
                                        or name.startswith("hearken-")):
            raise ValueError(f"Review missing notice for {ident} before packaging")
    for workspace in ("hearken", "local-tts-core"):
        if not any((notices / workspace).glob("LICENSE*")):
            raise ValueError(f"Missing {workspace} workspace license")
    (notices / "dependencies.txt").write_text("\n".join(sorted(index)) + "\n", encoding="utf-8")


def windows(root, build, args):
    exe = "santas-world-tour.exe"
    data = (build / exe).read_bytes()
    pe = struct.unpack_from("<I", data, 60)[0]
    if (data[:2] != b"MZ" or data[pe:pe+6] != b"PE\0\0\x64\x86"
            or struct.unpack_from("<H", data, pe+24+68)[0] != 2):
        raise ValueError("Expected an x64 Windows GUI executable")
    copy(build / exe, root / exe)
    search = [build, *args.dll_dir]
    if args.ort:
        search.append(args.ort / "lib")
    # Native MSVC statically links Prism. The documented GNU cross-build
    # uses the upstream binary release through its official C ABI.
    for dll in ("SDL2.dll", "prism.dll", "onnxruntime.dll", "onnxruntime_providers_shared.dll"):
        if dll.lower().encode() + b"\0" not in data.lower() and not (
                dll.endswith("providers_shared.dll") and b"onnxruntime.dll\0" in data.lower()):
            continue
        src = next((p / dll for p in search if (p / dll).is_file()), None)
        if not src:
            raise ValueError(f"Missing {dll}. Supply its folder with --dll-dir")
        copy(src, root / dll)
    if any(name in data.lower() for name in [b"libstdc++-6.dll\0", b"libgcc_s_seh-1.dll\0",
                                              b"libwinpthread-1.dll\0"]):
        raise ValueError("Link the MinGW runtimes statically before packaging")
    if args.mingw_notices:
        for f in args.mingw_notices.iterdir():
            if f.is_file():
                copy(f, root / "notices/MinGW" / f.name)
    return ("Extract the whole directory, then open santas-world-tour.exe.\n"
            "Keep the DLLs and voices folder next to the executable.\n"
            "Requires 64-bit Windows 10 or 11 and the current Microsoft Visual C++\n"
            "x64 runtime. Download it from https://aka.ms/vs/17/release/vc_redist.x64.exe\n")


def linux(root, build, args):
    exe = "santas-world-tour"
    binary = build / exe
    if binary.read_bytes()[:5] != b"\x7fELF\x02":
        raise ValueError("Expected a 64-bit Linux binary")
    copy(binary, root / exe)
    (root / exe).chmod(0o755)
    if args.ort:
        for lib in ("libonnxruntime.so.1", "libonnxruntime_providers_shared.so"):
            src = args.ort / "lib" / lib
            if src.is_file():
                copy(src, root / "lib" / lib)
    launch = root / "play"
    launch.write_text("""#!/bin/sh
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
cd "$here"
export LD_LIBRARY_PATH="$here/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
exec "$here/santas-world-tour" "$@"
""", encoding="utf-8")
    launch.chmod(0o755)
    result = subprocess.run(["ldd", str(root / exe)], check=True, capture_output=True, text=True,
                            env=dict(os.environ, LD_LIBRARY_PATH=str(root / "lib")))
    if "not found" in result.stdout:
        raise ValueError(result.stdout)
    return ("Extract the whole directory. Run ./play from a terminal or open play.\n"
            "Built on Debian 13 x86-64. Requires system ALSA, graphics and C++ runtime\n"
            "libraries. Install and run your screen reader or Speech Dispatcher for speech.\n")


def package(args):
    build = args.build.resolve()
    is_win = (build / "santas-world-tour.exe").is_file()
    packages = metadata(args.target)
    name = "santas-world-tour-" + ("windows" if is_win else "linux") + "-x64"
    dist = args.output
    dist.mkdir(parents=True, exist_ok=True)
    try:
        revision = subprocess.check_output(
            ["git", "rev-parse", "--verify", "HEAD"], text=True, stderr=subprocess.DEVNULL
        ).strip()
        if subprocess.run(["git", "diff", "--quiet", "HEAD", "--"]).returncode:
            revision += " with local edits"
    except (FileNotFoundError, subprocess.CalledProcessError):
        revision = "not supplied"
    audio_stage = build / "AUDIO-STAGE.txt"
    packed = audio_stage.is_file()
    edition_id = ""
    edition = "Private playtest."
    if packed:
        if not is_win or args.performances or args.station_ident:
            raise ValueError("Packed editions already contain their verified cast and ident")
        details = dict(line.split(": ", 1) for line in audio_stage.read_text(encoding="utf-8").splitlines())
        edition_id = details["Edition"]
        editions = {
            "noncommercial": "Noncommercial Windows edition. Seasonal weather by default. Live weather is optional.",
            "seasonal": "Seasonal edition. Offline weather only.",
            "private-live": "Private noncommercial edition. Seasonal weather by default. Live weather is optional.",
        }
        if edition_id not in editions:
            raise ValueError("Unknown audio stage edition")
        edition = editions[edition_id]
        pack = build.parent / "sounds.pak"
        if digest(pack) != details["Pack SHA256"] or details["Station SHA256"] != STATION_PIN:
            raise ValueError("Pack or station digest differs from the verified audio stage")
    final = dist / (name + (f"-{edition_id}" if packed else "") + (".zip" if is_win else ".tar.gz"))
    with tempfile.TemporaryDirectory(dir=dist) as temp:
        root = Path(temp).resolve() / name
        root.mkdir()
        instructions = (windows if is_win else linux)(root, build, args)
        if packed:
            copy(pack, root / "sounds.pak")
            open_audio = sorted((build.parent / "open-audio").glob("*.ogg"))
            if {clip.stem for clip in open_audio} != {"coastline", "jet", "pier", "surf", "wake", "wash"}:
                raise ValueError("The open field recording inventory differs from the audio stage")
            for clip in open_audio:
                copy(clip, root / "open-audio" / clip.name)
            copy(audio_stage, root / "AUDIO-STAGE.txt")
        collect_notices(root, packages)
        for doc in ["help.md", "CREDITS.md"]:
            copy(Path(doc), root / (Path(doc).stem + ".txt"))
        for doc in ["PLAYER.md", "SOLUTIONS.md"]:
            copy(Path(doc), root / doc)
        if is_win:
            copy(Path("tools/Smoke-Test.ps1"), root / "Smoke-Test.ps1")
        (root / "BUILD.txt").write_text(
            f"{name}\nSource checkout {revision}\n{edition}\n",
            encoding="utf-8",
        )
        (root / "Start here.txt").write_text(instructions + "\n" + edition + """
The game saves automatically. If saving is unavailable, Pause and Status give the last safe point.
Choose New game to tour the world, or Auckland to Sydney for a short trip.
Enter confirms. At major choices, move with Left or Right, or press R to review the highlighted answer first.
Space takes off or lands. R repeats, S gives status and J opens your journal.
F1 reads the controls. F2 cuts speech. Escape pauses.
Pip navigates. Grandma handles the press. V replays a call. R reads the text.
At Chapter complete press Space for the full tour from Sydney.
Open Santa's workshop from the title, or press J then Space on a trip.
Read PLAYER.md for the spoiler-free guide. SOLUTIONS.md gives answers.
See help.txt, CREDITS.txt and BUILD.txt for more details.
The Settings menu includes speech, display and sound controls.
""" + ("Keep sounds.pak and open-audio next to the executable.\n" if packed else "")
    + ("To enable live weather, open Settings and choose Journey. See PLAYER.md for weather privacy details.\n"
       if edition_id != "seasonal" else ""),
            encoding="utf-8")
        if args.ort:
            for f in ["LICENSE", "ThirdPartyNotices.txt"]:
                copy(args.ort / f, root / "notices/onnxruntime" / f)
        for path in check(args.voices / PACKAGE, packages):
            copy(args.voices / PACKAGE / path, root / "voices" / PACKAGE / path)
        if args.performances:
            script = json.loads(Path("desk/script.json").read_text(encoding="utf-8"))
            grandma_names = {f"grandma-{take['name']}.wav" for take in script if take["voice"] == "Mora"}
            santa = sorted(args.performances.glob("santa-*.wav"))
            grandma = sorted(args.performances.glob("grandma-*.wav"))
            southern = [args.performances / f"radio-southerngarden{suffix}.wav"
                        for suffix in ("", "-bells", "-bench")]
            maia = [args.performances / name for name in ("letter-auckland.wav", "radio-garden.wav")]
            if not all(path.is_file() for path in southern + maia):
                raise ValueError("Maia's letter, radio calls and both narrated southern replies must accompany the cast")
            if (len(santa) != 18 or not (args.performances / "santa-home.wav").is_file()
                    or {path.name for path in grandma} != grandma_names):
                raise ValueError("Expected all 18 Santa performances, including the home reading, and all Mora desk takes")
            files = santa + grandma + southern + maia
            for path in files:
                with wave.open(str(path), "rb") as performance:
                    rate = performance.getframerate()
                    if not (performance.getnchannels() == 1 and performance.getsampwidth() == 2
                            and 16000 <= rate <= 48000
                            and 0 < performance.getnframes() <= (24 if path in santa + southern else 20) * rate):
                        raise ValueError(f"Invalid game performance: {path.name}")
                copy(path, root / "performances" / path.name)
            catalogue = json.loads(Path("src/voices/story-cast.json").read_text(encoding="utf-8"))
            for name in sorted({entry["file"] for entry in catalogue}):
                if not name or any(char not in "abcdefghijklmnopqrstuvwxyz0123456789-" for char in name):
                    raise ValueError("Invalid story clip name")
                relative = Path("story") / f"{name}.wav"
                path = args.performances / relative
                with wave.open(str(path), "rb") as performance:
                    if not (performance.getnchannels() == 1 and performance.getsampwidth() == 2
                            and performance.getframerate() == 24000
                            and 0 < performance.getnframes() <= 24 * 24000):
                        raise ValueError(f"Invalid story clip: {name}")
                copy(path, root / "performances" / relative)
        if args.station_ident:
            station = root / MASTER
            station.parent.mkdir(mode=0o755)
            station.parent.chmod(0o755)
            station.write_bytes(recording(args.station_ident))
            station.chmod(0o644)
        inventory = sorted(p for p in root.rglob("*") if p.is_file())
        (root / "SHA256SUMS").write_text("".join(
            f"{digest(p)}  {p.relative_to(root).as_posix()}\n" for p in inventory), encoding="utf-8")
        archive = Path(temp) / final.name
        if is_win:
            with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED, compresslevel=5) as dst:
                for item in sorted(root.rglob("*")):
                    if item.is_file():
                        dst.write(item, item.relative_to(root.parent))
            with zipfile.ZipFile(archive) as dst:
                if dst.testzip() is not None:
                    raise ValueError("Bad archive CRC")
        else:
            with tarfile.open(archive, "w:gz", compresslevel=5) as dst:
                dst.add(root, arcname=name)
        archive.replace(final)
    print(final, digest(final), flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--build", type=Path, default=Path("target/release"))
    parser.add_argument("--output", type=Path, default=Path("dist"), help="archive directory")
    parser.add_argument("--target", help="Cargo target triple when cross compiling")
    parser.add_argument("--voices", type=Path, required=True, help="verified voices directory")
    parser.add_argument("--ort", type=Path, required=True, help="ONNX Runtime root with lib and notices")
    parser.add_argument("--dll-dir", type=Path, action="append", default=[])
    parser.add_argument("--performances", type=Path, help="Optional offline Santa cast")
    parser.add_argument("--station-ident", type=Path, help="Owner's original holiday ident WAV")
    parser.add_argument("--mingw-notices", type=Path)
    package(parser.parse_args())
