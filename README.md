# rsemu-bus

[![CI](https://github.com/rsemu/rsemu-bus/actions/workflows/ci.yml/badge.svg)](https://github.com/rsemu/rsemu-bus/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/rsemu-bus.svg)](https://crates.io/crates/rsemu-bus)
[![docs.rs](https://img.shields.io/docsrs/rsemu-bus)](https://docs.rs/rsemu-bus)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

Bus models (I2C, SPI, UART, PCI, USB, DSI, i8080, SWI, APB bridge) for the rsemu emulator.

Part of [rsemu](https://github.com/rsemu/rsemu), a multiplatform emulator in
pure Rust built bottom-up on a generic framework. rsemu is split into one
crate per family (CPU cores, device families, buses, host frontends), each in
its own repository under [github.com/rsemu](https://github.com/rsemu), so a
program can depend on exactly the parts it runs. `rsemu` itself is the CLI and
browser frontend over all of them.

## Using it

Add these dependencies to `Cargo.toml`.

```toml
[dependencies]
rsemu-core = "0.2"
rsemu-bus = { version = "0.2", features = ["bus-spi"] }
```

Put this in `src/main.rs` and run `cargo run` to check the registered classes.

```rust
use rsemu_core::machine::Catalog;

fn main() -> rsemu_core::Result<()> {
    let mut catalog = Catalog::new();
    rsemu_bus::register(&mut catalog)?;
    assert!(catalog.registry().get("spi.controller").is_some());
    Ok(())
}
```

Component features include `bus-dsi`, `bus-i2c`, `bus-i8080`, `bus-pci`,
`bus-spi`, `bus-swi`, `bus-uart`, `bus-usb`, `dev-apb-bridge`.
The only default feature is `std`. See [Cargo.toml](Cargo.toml) for the full
feature list. For a `no_std` build with `alloc`, set `default-features = false`
on both dependencies and keep the component features you need.

This crate depends on `rsemu-core`.

## Developing

Clone [rsemu-dev](https://github.com/rsemu/rsemu-dev) and run these commands
from its root.

```sh
./clone-all.sh
cd crates/rsemu-bus
cargo test --all-features
```

The script checks out the crates side by side and writes
`crates/.cargo/config.toml`. Run Cargo inside the crate directory to use
the local dependencies. Each checkout has its own Git history.

See [the project guidelines](https://github.com/rsemu/rsemu/blob/master/CLAUDE.md)
for design rules, source provenance and commit conventions.

## License

MIT. See [LICENSE](LICENSE).
