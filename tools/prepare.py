"""Stage verified local inputs for Hearken. Hearken builds the player and ZIP."""

import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import sys

from add_ident import MASTER, digest, recording
from voicepack import PACKAGE, check, metadata

ROOT = Path(__file__).resolve().parents[1]
OPEN = ('coastline.ogg', 'jet.ogg', 'pier.ogg', 'surf.ogg', 'wake.ogg', 'wash.ogg')
EXCHANGES = ('opening', 'brakes', 'gate', 'tasman', 'north', 'south', 'montreal', 'honolulu')
PARCEL_UPDATES = ('UPDATE_FERRY', 'UPDATE_ROOF', 'UPDATE_MODEL', 'UPDATE_CARD')


def source(name):
    value = os.environ.get(name)
    if not value:
        raise ValueError(f'Set {name} to the verified local input.')
    return Path(value).resolve(strict=True)


def copy(source_path, destination):
    destination.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(source_path, destination)


def performances(destination, *, release=False):
    masters = source('CHRISTMAS_RIDE_CAST_MASTERS')
    pickups = source('CHRISTMAS_RIDE_STORY_PICKUPS')
    pins = json.loads((ROOT / 'examples/story-pickup-checksums.json').read_text(encoding='utf-8'))
    catalog = json.loads((ROOT / 'src/voices/story-cast.json').read_text(encoding='utf-8'))
    story_files = {cue['file'] for cue in catalog}
    expansion = {name for name in story_files if name.startswith('adventures-')}
    story_files -= expansion
    for key in ('story', ''):
        folder = masters / key
        files = sorted(folder.glob('*.wav'))
        if key and {path.stem for path in files} != story_files:
            raise ValueError('Story masters differ from the full in-game catalogue.')
        if not key and len(files) != 65:
            raise ValueError('Expected 65 assembled performances.')
        for file in files:
            if key and file.stem in pins:
                file = pickups / file.name
                if digest(file) != pins.pop(file.stem):
                    raise ValueError(f'Incorrect approved pickup: {file.name}')
            copy(file, destination / 'performances' / key / file.name)
    if pins:
        raise ValueError('Some approved pickups are missing from the story catalogue.')
    station = destination / MASTER
    station.parent.mkdir(parents=True, exist_ok=True)
    station.write_bytes(recording(source('CHRISTMAS_RIDE_STATION_MASTER')))
    if expansion and (release or 'CHRISTMAS_RIDE_EXPANSION_CAST' in os.environ):
        approved = json.loads((ROOT / 'examples/expansion-voice-checksums.json').read_text(encoding='utf-8'))
        overlay = source('CHRISTMAS_RIDE_EXPANSION_CAST')
        if set(approved) != expansion:
            raise ValueError('Expansion recordings differ from the story catalogue.')
        for key in sorted(expansion):
            if not re.fullmatch(r'adventures-[0-9a-f]{18}', key):
                raise ValueError(f'Invalid expansion recording name: {key}')
            file = overlay / f'{key}.wav'
            if digest(file) != approved[key]:
                raise ValueError(f'Expansion recording differs from the staged candidate: {key}')
            copy(file, destination / 'performances/story' / file.name)
        return len(expansion)
    return 0


def exchanges(destination, *, required):
    if not required and 'CHRISTMAS_RIDE_EXCHANGE_MASTERS' not in os.environ:
        return
    masters = source('CHRISTMAS_RIDE_EXCHANGE_MASTERS')
    approved = json.loads((masters / 'mastered.json').read_text(encoding='utf-8'))
    if set(approved) != set(EXCHANGES):
        raise ValueError('Expected exactly the eight Santa exchanges.')
    pins = json.loads((ROOT / 'examples/santa-exchange-checksums.json').read_text(encoding='utf-8')) if required else None
    for name in EXCHANGES:
        file = masters / f'{name}.wav'
        actual = digest(file)
        if actual != approved[name]['wave_sha256']:
            raise ValueError(f'Santa recording hash differs for {name}.')
        if pins and pins[name] != {'take': approved[name]['id'], 'sha256': actual}:
            raise ValueError(f'Santa recording is not the selected master: {name}.')
        copy(file, destination / 'performances' / 'exchanges' / file.name)


def parcel_updates(destination, *, required):
    if not required and 'CHRISTMAS_RIDE_PARCEL_UPDATES' not in os.environ:
        return 0
    masters = source('CHRISTMAS_RIDE_PARCEL_UPDATES')
    pins = json.loads((ROOT / 'examples/parcel-update-checksums.json').read_text(encoding='utf-8'))
    if set(pins) != set(PARCEL_UPDATES):
        raise ValueError('Expected the four approved Parcel Desk updates.')
    for key in PARCEL_UPDATES:
        file = masters / f'grandma-{key}.wav'
        if digest(file) != pins[key]:
            raise ValueError(f'Incorrect Parcel Desk update master: {key}.')
        copy(file, destination / 'performances' / file.name)
    return len(PARCEL_UPDATES)


def last_call(destination, *, required):
    if not required and 'CHRISTMAS_RIDE_LAST_CALL_MASTER' not in os.environ:
        return
    file = source('CHRISTMAS_RIDE_LAST_CALL_MASTER')
    pin = json.loads((ROOT / 'examples/last-call-checksum.json').read_text(encoding='utf-8'))
    if digest(file) != pin['sha256']:
        raise ValueError('Incorrect approved Santa interruption.')
    copy(file, destination / 'performances' / 'santa-desk-square.wav')


def regional_cast(destination, *, required):
    if not required and 'CHRISTMAS_RIDE_REGIONAL_CAST' not in os.environ:
        return
    overlay = source('CHRISTMAS_RIDE_REGIONAL_CAST')
    manifest = json.loads((overlay / 'checksums.json').read_text(encoding='utf-8'))
    if not manifest:
        raise ValueError('The regional voice overlay is empty.')
    if required:
        approved = json.loads((ROOT / 'examples/regional-voice-checksums.json').read_text(encoding='utf-8'))
        if manifest != approved:
            raise ValueError('Regional voices differ from the approved edition.')
    verified = []
    voice_path = (r'(?:story/[0-9a-f]{18}|(?:letter|radio)-[a-z0-9-]+'
                  r'|santa-honolulu-promise|santa-istanbul-try)\.wav')
    for name, hashes in manifest.items():
        if not re.fullmatch(voice_path, name):
            raise ValueError(f'Invalid regional voice name: {name}')
        current = destination / 'performances' / name
        if digest(current) != hashes['original_sha256'] or digest(overlay / name) != hashes['sha256']:
            raise ValueError(f'Regional voice or original master differs: {name}')
        verified.append((overlay / name, current))
    for recording_path, current in verified:
        copy(recording_path, current)


def runtime(target, packages):
    voice_input = source('CHRISTMAS_RIDE_VOICE_DIR') / PACKAGE
    for file in check(voice_input, packages):
        copy(voice_input / file, target / 'voices' / PACKAGE / file)


def windows_runtime(bin_folder):
    copy(source('CHRISTMAS_RIDE_SDL2_DLL'), bin_folder / 'SDL2.dll')
    ort = source('ORT_LIB_LOCATION')
    for name in ('onnxruntime.dll', 'onnxruntime_providers_shared.dll'):
        copy(ort / 'lib' / name, bin_folder / name)


def arch_label(target_os):
    machine = platform.machine().lower()
    if target_os == 'windows':
        return 'Windows x64'
    if target_os == 'macos':
        return 'macOS arm64' if machine in ('arm64', 'aarch64') else 'macOS x64'
    if target_os == 'linux':
        return 'Linux arm64' if machine in ('aarch64', 'arm64') else 'Linux x64'
    raise ValueError(f'Unsupported Hearken target: {target_os}')


def start_instructions(target_os):
    if target_os == 'windows':
        return 'Extract the whole ZIP and open santas-world-tour.exe. Keep the included files together.'
    if target_os == 'macos':
        return "Extract the whole ZIP and open Santa's World Tour.app."
    if target_os == 'linux':
        return 'Extract the whole archive and run ./santas-world-tour. Keep the included files together.'
    raise ValueError(f'Unsupported Hearken target: {target_os}')


def ort_notices(target_os):
    if target_os == 'windows':
        ort = source('ORT_LIB_LOCATION')
    else:
        if os.environ.get('ORT_LIB_LOCATION'):
            raise ValueError(
                'Unset ORT_LIB_LOCATION on Linux and macOS static builds; '
                'set CHRISTMAS_RIDE_ORT_NOTICES for ONNX Runtime notices.'
            )
        ort = source('CHRISTMAS_RIDE_ORT_NOTICES')
    for name in ('LICENSE', 'ThirdPartyNotices.txt'):
        copy(ort / name, ROOT / 'notices' / 'onnxruntime' / name)


def release_metadata():
    try:
        return metadata()
    except subprocess.CalledProcessError:
        subprocess.check_call(['cargo', 'fetch', '--locked'], cwd=ROOT)
        return metadata()


def release(bin_folder, target_os):
    from package import collect_notices

    if source('CHRISTMAS_RIDE_BUILD_SNAPSHOT') != ROOT or (ROOT / '.git').exists():
        raise ValueError('Point Hearken at a disposable git archive, not a working checkout.')
    revision = os.environ.get('CHRISTMAS_RIDE_SOURCE_REVISION', '')
    if not re.fullmatch(r'[0-9a-f]{40}', revision):
        raise ValueError('Set CHRISTMAS_RIDE_SOURCE_REVISION to the archived commit hash.')
    sounds = ROOT / 'sounds'
    # Hearken packs this exact folder. Keep attribution-licensed field
    # recordings directly accessible under open-audio in the shipped ZIP.
    for name in OPEN:
        src = sounds / name
        dst = ROOT / 'open-audio' / name
        dst.parent.mkdir(exist_ok=True)
        if src.is_file():
            src.replace(dst)
        elif not dst.is_file():
            raise FileNotFoundError(name)
    expansion_clips = performances(sounds, release=True)
    exchanges(sounds, required=True)
    parcel_clips = parcel_updates(sounds, required=True)
    last_call(sounds, required=True)
    regional_cast(sounds, required=True)
    packed = [path for path in sounds.rglob('*') if path.is_file()]
    expected = 674 + expansion_clips + parcel_clips
    if len(packed) != expected or any(path.suffix not in ('.ogg', '.wav') for path in packed):
        raise ValueError(f'Expected {expected} approved clips in the Hearken staging directory.')
    packages = release_metadata()
    version = next(package["version"] for package in packages if package["name"] == "santas-world-tour")
    runtime(ROOT, packages)
    if target_os == 'windows':
        windows_runtime(bin_folder)
    collect_notices(ROOT, packages)
    ort_notices(target_os)
    (ROOT / 'BUILD.txt').write_text(
        f'Santa’s World Tour {version}\n{arch_label(target_os)}\n'
        f'Source checkout {revision}\n'
        f'{expected} packed clips and six open field recordings.\n', encoding='utf-8',
    )
    (ROOT / 'Start here.txt').write_text(
        'Santa’s World Tour\n'
        'One night. A whole world to visit. And a sleigh with two wheels.\n\n'
        f'{start_instructions(target_os)}\n'
        'Choose New game to begin or Continue to resume. Help reads a line at a time.\n'
        'See PLAYER.md for controls and REFERENCE.md for more detail.\n'
        'Weather defaults to seasonal. Live weather is optional under Settings, then Journey.\n',
        encoding='utf-8',
    )
    print(f'Prepared {expected} pack inputs and six open recordings for Hearken ({target_os}).')


def main():
    command, = sys.argv[1:]
    target = Path(os.environ.get('CARGO_TARGET_DIR', ROOT / 'target')).resolve() / 'release'
    if command == 'release':
        target_os = os.environ.get('HEARKEN_TARGET')
        if target_os not in ('windows', 'linux', 'macos'):
            raise ValueError(
                'This local production staging recipe supports windows, linux, and macos only.'
            )
        release(target, target_os)
    elif command == 'play' and os.environ.get('CHRISTMAS_RIDE_CAST_MASTERS'):
        performances(target)
        exchanges(target, required=False)
        parcel_updates(target, required=False)
        last_call(target, required=False)
        regional_cast(target, required=False)
        runtime(target, metadata())
        if os.environ.get('HEARKEN_TARGET') == 'windows':
            windows_runtime(target)
        print('Prepared the approved cast and offline runtime for source play.')


if __name__ == '__main__':
    os.chdir(ROOT)
    sys.dont_write_bytecode = True
    try:
        main()
    except (OSError, ValueError) as err:
        raise SystemExit(f"Santa's World Tour prepare: {err}") from None
