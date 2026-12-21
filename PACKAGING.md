# Build Santa's World Tour with Hearken

The 1.0.0 players are built with Hearken from a clean snapshot of the 1.0.0 game tree. The public repository retains the game source and the Prepare hook. It omits internal documentation, records, and rendered private audio. Each archive's `BUILD.txt` identifies its build platform and source checkout.

## Source play

1. Use Rust 1.98 (selected by `rust-toolchain.toml`), Python 3.10 or later, CMake 3.24 or later, and the Hearken CLI (`hearken-cli` from the [pinned Hearken revision](https://github.com/orinks-games/hearken/tree/a654495c12a99784ec1b9f013c68be9cdaef77a5)). Run `hearken doctor` to verify platform prerequisites:
   - Windows: x64 Visual Studio Developer PowerShell with the desktop C++ workload, ATL, and the Windows SDK, plus SDL2 and ONNX Runtime CPU 1.22.0 (`ORT_LIB_LOCATION` and `ORT_PREFER_DYNAMIC_LINK=1`).
   - Linux: GCC 13 or newer, `pkg-config`, ALSA, Speech Dispatcher, and X11 or Wayland development headers. SDL2 and ONNX Runtime link statically by default.
   - macOS: Xcode Command Line Tools. SDL2 and ONNX Runtime link statically by default.
2. Restore the authorized rendered OGG and WAV inputs at the repo-relative locations listed in [the source audio manifest](docs/source-audio-inputs.sha256). The six credited open field recordings are supplied in `sounds/`.
3. Run `hearken play --source` from the checkout. For a disposable profile, set `CHRISTMAS_RIDE_DATA_DIR` to a new directory first.

The stock source build can use the ordinary reader without the optional performed cast. A public source archive alone lacks the complete private audio inputs for a release build.

## Private asset restoration

Never commit private audio assets or release keys to any public or private Git repository, and never upload raw private audio inputs as release assets. Keep private audio transfers in an external directory outside all repository checkouts.

To prepare a disposable release build tree:

1. Export the verified commit to an empty, disposable directory outside the checkout using `git archive`:

   ```sh
   git archive --format=tar HEAD | tar -x -C /path/to/export
   ```

2. Restore the 258 rendered source audio files into `/path/to/export` at the repo-relative paths listed in `docs/source-audio-inputs.sha256`, and verify every SHA-256 digest against that manifest.
3. Extract the private release audio inputs to a separate directory outside the export and point the environment variables below at them.
4. Provide the verified `kokoro-en-q8` voice pack parent folder in `CHRISTMAS_RIDE_VOICE_DIR`.
5. Set `CHRISTMAS_RIDE_BUILD_SNAPSHOT` to the export's absolute path and `CHRISTMAS_RIDE_SOURCE_REVISION` to the 40-character commit SHA.

| Variable | Input |
| --- | --- |
| `CHRISTMAS_RIDE_CAST_MASTERS` | Main cast WAV folder with its `story` subfolder |
| `CHRISTMAS_RIDE_STORY_PICKUPS` | Approved replacement story takes |
| `CHRISTMAS_RIDE_STATION_MASTER` | Original Channel 3000 station WAV |
| `CHRISTMAS_RIDE_EXCHANGE_MASTERS` | Santa's exchange takes and checksum manifest |
| `CHRISTMAS_RIDE_LAST_CALL_MASTER` | Approved Santa Last Call WAV |
| `CHRISTMAS_RIDE_EXPANSION_CAST` | Approved expansion takes |
| `CHRISTMAS_RIDE_PARCEL_UPDATES` | Approved Parcel Desk takes |
| `CHRISTMAS_RIDE_REGIONAL_CAST` | Regional replacement takes with `checksums.json` |
| `CHRISTMAS_RIDE_VOICE_DIR` | Parent folder of the approved `kokoro-en-q8` voice pack |
| `CHRISTMAS_RIDE_SDL2_DLL` | x64 SDL2 runtime DLL (Windows only) |
| `ORT_LIB_LOCATION` | ONNX Runtime root with `lib` and notices (Windows only; leave unset on Linux and macOS static builds) |
| `CHRISTMAS_RIDE_ORT_NOTICES` | Folder with ONNX Runtime `LICENSE` and `ThirdPartyNotices.txt` (Linux and macOS) |

## Official player packaging

Run `hearken release` natively on the target operating system from the disposable export directory. `tools/prepare.py` handles `HEARKEN_TARGET` values `windows`, `linux`, and `macos`:

- **Windows x64**: stages `SDL2.dll`, `onnxruntime.dll`, `onnxruntime_providers_shared.dll`, and ONNX Runtime notices, producing `dist/santas-world-tour-<version>-windows-x64.zip`.
- **Linux x64 / arm64**: relies on statically linked SDL2 and ONNX Runtime, producing `dist/santas-world-tour-<version>-linux-<arch>.tar.gz`.
- **macOS arm64 / x64**: relies on statically linked SDL2 and ONNX Runtime and packages `Santa's World Tour.app` inside `dist/santas-world-tour-<version>-macos-<arch>.zip`. For Developer ID signing and notarization, set `MACOS_SIGN_IDENTITY` (and optionally `MACOS_SIGN_KEYCHAIN`) plus `MACOS_NOTARY_KEY_PATH`, `MACOS_NOTARY_KEY_ID`, and `MACOS_NOTARY_ISSUER_ID` before running `hearken release`.

In all targets, `tools/prepare.py` validates every checksum-pinned input, keeps the six credited field recordings loose under `open-audio/`, and stages 809 approved clips for Hearken's encrypted `sounds.pak`. Launch media under `docs/` stays outside the shipped player. Delete the disposable export directory after archiving and verifying the package.

## Release key separation and retention

Hearken uses two distinct keys. Never collapse them into one secret or reuse one in place of the other:

- **`HEARKEN_PACK_KEY`**: an ephemeral 256-bit key generated fresh by `hearken release` for each platform build. It encrypts `sounds.pak` and is baked into that build's executable. Do not commit it or share it across releases.
- **`HEARKEN_SEAL_KEY`**: a long-lived per-game save-sealing key used only when `seal = true` is configured in `[package.metadata.hearken]` (supplied via `HEARKEN_SEAL_SECRET` or the local Hearken seal-key file, verified against `seal-id`). Santa's World Tour 1.0.0 uses ordinary unsealed saves (`seal` is unset), so `hearken release` keeps `HEARKEN_SEAL_KEY` empty and saves remain compatible across builds and platforms. If a future version enables sealed saves, retain the seal key in the organization secret store and never overwrite or rotate it without migrating saves.
