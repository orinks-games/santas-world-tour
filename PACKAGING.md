# Build Santa’s World Tour with Hearken

The Windows 1.0.0 player was built with Hearken from the maintained 1.0.0 game tree before this publication snapshot. The public snapshot retains the game and the Prepare hook. It omits internal documentation, records and most rendered audio. The ZIP’s BUILD.txt therefore identifies its original build checkout.

## Windows source play

1. Use Rust 1.95 or the toolchain selected by rust-toolchain.toml, Python 3.10 or later, CMake, an x64 Visual Studio Developer PowerShell with the desktop C++ workload, and the Windows SDK. Install the Hearken CLI. Cargo resolves dependencies pinned in Cargo.lock. The [pinned Hearken engine guide](https://github.com/orinks-games/hearken/tree/a654495c12a99784ec1b9f013c68be9cdaef77a5) covers its own prerequisites.
2. Restore the authorized rendered OGG and WAV inputs at the repo-relative locations in [the source audio manifest](docs/source-audio-inputs.sha256). It lists SHA-256 checksums for the original inputs. It does not include the master recordings listed below. The six credited open field recordings are supplied in sounds/. The in-tree synthesis tools provide recipes for many of the effects and score elements, while the official release uses exact validated inputs.
3. Set the native library paths for SDL2 and ONNX Runtime CPU 1.22.0. The existing Windows setup uses `ORT_LIB_LOCATION` and `ORT_PREFER_DYNAMIC_LINK=1`. Then run `hearken play --source` from the checkout. For a disposable profile, set `CHRISTMAS_RIDE_DATA_DIR` to a new directory first.

The stock source build can use the ordinary reader without the optional performed cast. The official local Kokoro runtime is available to approved builders as described below. A public source ZIP alone lacks the complete audio inputs for a source build.

## Official Windows player packaging

Use a clean disposable export made with `git archive`. Restore the approved source audio into that export. Set `CHRISTMAS_RIDE_BUILD_SNAPSHOT` to the export’s absolute path and `CHRISTMAS_RIDE_SOURCE_REVISION` to the 40-character commit SHA. Supply the approved production inputs through the shell environment.

| Variable | Input |
| --- | --- |
| `CHRISTMAS_RIDE_CAST_MASTERS` | Main cast WAV folder with its story subfolder |
| `CHRISTMAS_RIDE_STORY_PICKUPS` | Approved replacement story takes |
| `CHRISTMAS_RIDE_STATION_MASTER` | Original Channel 3000 station WAV |
| `CHRISTMAS_RIDE_EXCHANGE_MASTERS` | Santa’s exchange takes and checksum manifest |
| `CHRISTMAS_RIDE_LAST_CALL_MASTER` | Approved Santa Last Call WAV |
| `CHRISTMAS_RIDE_EXPANSION_CAST` | Approved expansion takes |
| `CHRISTMAS_RIDE_PARCEL_UPDATES` | Approved Parcel Desk takes |
| `CHRISTMAS_RIDE_REGIONAL_CAST` | Regional replacement takes with checksums.json |
| `CHRISTMAS_RIDE_VOICE_DIR` | Parent folder of the approved kokoro-en-q8 voice pack |
| `CHRISTMAS_RIDE_SDL2_DLL` | x64 SDL2 runtime DLL |
| `ORT_LIB_LOCATION` | ONNX Runtime root including its lib folder and notices |

Run `hearken release` from the export. It stages the validated audio and creates the Windows ZIP in dist/. The official release packs 809 clips using Hearken’s encryption. Six licensed field recordings remain loose under open-audio with the credits. The executable also contains some built-in synthesized Pip cues and effects. The voice model, voice data, dependencies and notices ship as runtime files. Launch media under docs/ is outside the player.

The current Prepare hook packages Windows only. macOS and Linux require platform-specific staging and an actual native build and launch check before distribution.
