# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

`rsemu-bus` was split out of [`rsemu`](https://github.com/rsemu/rsemu) after
rsemu 0.0.29. For the history of this code before 0.1.0, see
[rsemu's changelog](https://github.com/rsemu/rsemu/blob/master/CHANGELOG.md).

## [Unreleased]
## [0.2.5](https://github.com/rsemu/rsemu-bus/compare/v0.2.4...v0.2.5) - 2026-12-30

### Other

- *(apb)* reuse the active clock view for timed peripheral accesses
## [0.2.4](https://github.com/rsemu/rsemu-bus/compare/v0.2.3...v0.2.4) - 2026-12-13

### Other

- *(apb)* advance the bridge clock directly between accesses
## [0.2.3](https://github.com/rsemu/rsemu-bus/compare/v0.2.2...v0.2.3) - 2026-12-13

### Other

- publish releases using crates.io trusted publishing
- use the core and family crates directly
- align contributor guidance with the split repositories
- show a runnable catalog example and the local checkout layout
## [0.2.2](https://github.com/rsemu/rsemu-bus/compare/v0.2.1...v0.2.2) - 2026-12-13

### Added

- *(machine)* register the family version with the catalog
- expose the crate version for snapshot metadata

### Other

- require rsemu-core 0.2.3 for versioned registration
## [0.2.1](https://github.com/rsemu/rsemu-bus/compare/v0.2.0...v0.2.1) - 2026-12-12

### Other

- point the usage snippet at the 0.2 series
## [0.2.0](https://github.com/rsemu/rsemu-bus/compare/v0.1.1...v0.2.0) - 2026-12-11

### Added

- *(dev-npm1300)* a Nordic nPM1300 power-management IC on I2C
- *(spi)* let a frame-level part say nothing but its master sees it

### Fixed

- *(dev-i2c-bridge)* catch the target up at every START, not only at a stretch
- *(dev-atecc)* stamp a UART host's tokens with when they were on the wire

### Other

- start the 0.2 series with rsemu-core 0.2
- ask for every rsemu crate at 0.2
- *(sched)* say a part only its master reaches is inside a quiet device
- *(dev-stm32-i2c-v2)* deliver an operation's edges whole on a wired link, and stay quiet between events
## [0.1.1](https://github.com/rsemu/rsemu-bus/compare/v0.1.0...v0.1.1) - 2026-12-09

### Other

- raise the MSRV to 1.95
## [0.1.0](https://github.com/rsemu/rsemu-bus/releases/tag/v0.1.0) - 2026-12-09

### Added

- First release as a crate of its own, split out of [rsemu](https://github.com/rsemu/rsemu) (`docs/split/design.md`, Phase B). The code's history is rsemu's: see its changelog.
