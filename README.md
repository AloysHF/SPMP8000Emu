# SPMP8000 Emulator — A SPMP8000 game emulator written in Rust

<p align="center">
  <img src="res/logo-banner.png" alt="SPMP8000 Emulator" width="600">
</p>

<p align="center">
  <a href="https://aloyshf.github.io/SPMP8000Emu/"><img src="https://img.shields.io/badge/Website-SPMP8000Emu-E8553A?logo=githubpages&logoColor=white" alt="Website"></a>
  <a href="https://github.com/AloysHF/SPMP8000Emu/actions/workflows/ci.yml"><img src="https://github.com/AloysHF/SPMP8000Emu/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://git.libretro.com/libretro/spmp8000emu/-/pipelines"><img src="https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fgit.libretro.com%2Fapi%2Fv4%2Fprojects%2Flibretro%252Fspmp8000emu%2Fpipelines%3Fref%3Dmaster%26per_page%3D1&query=%24%5B0%5D.status&label=Pipeline%20Status&logo=gitlab&cacheSeconds=300" alt="Gitlab Pipeline Status" ></a>
  <a href="https://github.com/AloysHF/SPMP8000Emu/releases/latest"><img src="https://img.shields.io/github/v/release/AloysHF/SPMP8000Emu" alt="Release"></a>
  <a href="https://github.com/AloysHF/SPMP8000Emu/releases"><img src="https://img.shields.io/github/downloads/AloysHF/SPMP8000Emu/total" alt="Downloads"></a>
  <a href="https://sonarcloud.io/dashboard?id=AloysHF_SPMP8000Emu"><img src="https://sonarcloud.io/api/project_badges/measure?project=AloysHF_SPMP8000Emu&metric=alert_status" alt="Quality Gate Status"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-BSD%203--Clause-blue.svg" alt="License: BSD 3-Clause"></a>
  <a href="https://discord.gg/E4SQjXUkZy"><img src="https://img.shields.io/badge/Discord-Join%20Us-5865F2?logo=discord&logoColor=white" alt="Discord"></a>
  <a href="https://qm.qq.com/q/LAO7DKAWUC"><img src="https://img.shields.io/badge/QQ%E7%BE%A4-Join%20Us-12B7F5?logo=tencent-qq&logoColor=white" alt="QQ Group"></a>
</p>

SPMP8000 is a Sunplus multimedia SoC commonly found in portable gaming devices
(circa 2005–2011). Games use `.bin` files in the NGame1.0 format with an
ARM-based CPU and HLE system API. SPMP8000Emu runs them on the desktop, in
RetroArch, and in the browser.

## Features

- **NGame1.0 format support** — file loading, header parsing, DES decryption, and LZ77/RLE decompression
- **ARM CPU emulation** — ARM-mode instruction set (data processing, load/store, block transfer, branch, multiply, SVC)
- **HLE system API** — emuIf, NativeGE, and eCos interfaces with instruction-driven timing
- **Graphics rendering** — presentation-synchronized RGB565 and indexed-palette surfaces, sprite color-key transparency, 8 transformation modes, and 320×240 display
- **Audio emulation** — WAV decoding and sample-based MIDI synthesis using the original SPMP8000 tone bank, mixed to 22050 Hz stereo
- **Input** — keyboard with configurable mappings and physical gamepad support via gilrs
- **Save states and true reset** — versioned, checksummed snapshots of the full runtime, plus a reset that rebuilds CPU, memory, HLE, graphics, audio, and input state
- **Live core options** — adjust volume, O/X layout, and diagnostics without resetting the game
- **Memory and cheats** — inspect RAM/VRAM, write-protect validated addresses, follow stored pointers, or set ARM registers; see [game cheat codes](docs/Game-Cheats.md)
- **Headless mode and screenshots** — run without a window for testing/batch processing, with automated PNG capture
- **Three frontends** — standalone `spmp8000-emu` binary, libretro core, and a WebAssembly [EmulatorJS core](https://aloyshf.github.io/SPMP8000Emu/play.html)
- **Cross-platform** — Windows, macOS, Linux, Android, iOS, webOS, and modern browsers

## Quick Start

Requires [Rust](https://www.rust-lang.org/tools/install) (stable). Game files are not included; supply legally obtained `.bin` files separately.

```bash
cargo build -p spmp8000emu --release
target/release/spmp8000-emu path/to/game.bin
```

- **Desktop**: [Standalone Emulator](docs/Standalone-Emulator.md) — installation, keyboard and gamepad controls, headless mode, screenshots, and all CLI options
- **RetroArch**: [RetroArch Core](docs/RetroArch-Core.md) — installation, supported platforms, RetroPad mapping, and features
- **Browser**: [EmulatorJS Core](docs/EmulatorJS-Core.md) — online player, core bundle layout, and build instructions

## Documentation

- [Architecture](docs/Architecture.md) — crate structure
- [Game File Formats](docs/Game-File-Formats.md) — NGame1.0 `.bin` format
- [Game Compatibility](docs/Game-Compatibility.md) — 45-game results with screenshots
- [Known SPMP8XXX Devices](docs/Known-Devices.md) — compatible handheld hardware
- [Standalone Emulator](docs/Standalone-Emulator.md), [RetroArch Core](docs/RetroArch-Core.md), [Game Cheats](docs/Game-Cheats.md)
- Libretro cores: [Android](docs/Android-Libretro-Core.md), [iOS](docs/iOS-Libretro-Core.md), [PS Vita](docs/PSV-Libretro-Core.md), [Switch](docs/Switch-Libretro-Core.md), [EmulatorJS](docs/EmulatorJS-Core.md)
- [Contributing](docs/CONTRIBUTING.md) and [Release Process](docs/Release-Process.md)

## License

This project is licensed under the [BSD 3-Clause License](LICENSE).
