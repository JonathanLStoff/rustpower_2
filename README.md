# RustPower 2

Clean-room Rust implementation for the Horizon engine inspired by classic **RedPower 2** (originally by Eloraam). Written from scratch in Rust with newly created original assets — contains no code, textures, models, sounds, icons, or language files from the original Java mod or Minecraft.

## Features
- **Core & Microblocks**: 1/8th fractional slabs, panels, covers, hollow covers, strips, corners, and Alloy Furnace metallurgy.
- **Logic & Wiring**: Red Alloy Wire (255-step loss-free up to 256 blocks), 16-color Insulated Wire, 16-channel Bundled Cable, and 20 integrated Logic Gates.
- **Pneumatic Tubes & Machines**: Shortest-path destination routing, Restrictor Tubes, Transposer, Filter, Sorting Machine, Block Breaker, and Deployer.
- **Frames & Blutricity**: Contiguous rigid Frame Motor translation and 100V DC Blutricity power grid.
- **Control (6502)**: Emulated 6502 microprocessor with 64 KB RAM, 80x25 Monitor, Disk Drive, and 16-bit Bundled Cable I/O Expander.

## Files & Multiplayer
- Server + client mod (`side = "both"`); all machines, wiring, and automation run where the host installs the mod.
- No runtime file I/O (only unit tests touch temp files), no network access, no subprocesses, and no `unsafe` code.

## Screenshots

![01_overview](screenshots/01_overview.jpg)
![02_machines_and_ores](screenshots/02_machines_and_ores.jpg)
![03_frames_and_covers](screenshots/03_frames_and_covers.jpg)

## Installing

Install `rustpower_2` from the **Horizon Launcher** Mods browser or download the latest `.hmod` release from [`JonathanLStoff/rekkit` releases](https://github.com/JonathanLStoff/rekkit/releases/tag/rustpower_2) and place it in `horizon-native-mods/`.

## Building from Source

This repository is mounted as a submodule at `mods/rustpower_2` inside [`JonathanLStoff/rekkit`](https://github.com/JonathanLStoff/rekkit) (which provides the shared `rekkit_core`, `rekkit_hooks`, and `horizon` workspace crates):

```bash
git clone --recurse-submodules https://github.com/JonathanLStoff/rekkit.git
cd rekkit
make hooks-cargo MOD=rustpower_2 ARGS="test"
python scripts/package_hooks.py rustpower_2
```

## Contributors

- **Jonathan Stoff** ([@JonathanLStoff](https://github.com/JonathanLStoff))

Built as part of [`JonathanLStoff/rekkit`](https://github.com/JonathanLStoff/rekkit). See [CONTRIBUTORS.md](CONTRIBUTORS.md) for full credits.

## License

Distributed under `MIT`. See [LICENSE](LICENSE).
