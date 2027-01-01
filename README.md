# RustPower 2

Based on [RedPower 2](http://www.eloraam.com/) by Eloraam. The original was read, decompiled, to learn how it behaves. The textures are new pictures.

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

Install `rustpower_2` from the **Horizon Launcher** Mods browser or download the latest `.hmod` release from [Releases](https://github.com/JonathanLStoff/rustpower_2/releases/latest) and place it in `horizon-native-mods/`.

## Contributors

- **Jonathan Stoff** ([@JonathanLStoff](https://github.com/JonathanLStoff))

See [CONTRIBUTORS.md](CONTRIBUTORS.md) for full credits.

## License

Distributed under `MIT`. See [LICENSE](LICENSE).
