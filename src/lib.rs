//! The `bus` family's registration (`docs/split/design.md` §1.2, row 5): the
//! bus components that are device classes of their own — the SPI controller
//! and the APB bridge.
//!
//! Each bus module has a Cargo feature. [`register`] adds the enabled
//! device classes to a catalog.

#![cfg_attr(not(feature = "std"), no_std)]
#![cfg_attr(docsrs, feature(doc_cfg))]

extern crate alloc;

/// Package version of this crate, for recording the build alongside a snapshot.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(feature = "bus-dsi")]
#[cfg_attr(docsrs, doc(cfg(feature = "bus-dsi")))]
pub mod dsi;

#[cfg(feature = "bus-i2c")]
#[cfg_attr(docsrs, doc(cfg(feature = "bus-i2c")))]
pub mod i2c;

#[cfg(feature = "bus-i8080")]
#[cfg_attr(docsrs, doc(cfg(feature = "bus-i8080")))]
pub mod i8080;

#[cfg(feature = "bus-pci")]
#[cfg_attr(docsrs, doc(cfg(feature = "bus-pci")))]
pub mod pci;

#[cfg(feature = "bus-spi")]
#[cfg_attr(docsrs, doc(cfg(feature = "bus-spi")))]
pub mod spi;

#[cfg(feature = "bus-swi")]
#[cfg_attr(docsrs, doc(cfg(feature = "bus-swi")))]
pub mod swi;

#[cfg(feature = "bus-uart")]
#[cfg_attr(docsrs, doc(cfg(feature = "bus-uart")))]
pub mod uart;

#[cfg(feature = "bus-usb")]
#[cfg_attr(docsrs, doc(cfg(feature = "bus-usb")))]
pub mod usb;

#[cfg(feature = "dev-apb-bridge")]
#[cfg_attr(docsrs, doc(cfg(feature = "dev-apb-bridge")))]
pub mod apb_bridge;

/// Register the bus classes this build has with a
/// [`Catalog`](rsemu_core::machine::Catalog), under the family key `bus`: its
/// classes, bindings, schemas and snapshot migrations (`docs/split/design.md`
/// §2.1). A second call is a no-op.
///
/// # Errors
///
/// If another family already claimed one of the classes or migration steps.
// Every component is optional, and a build with none still compiles this
// module.
#[allow(unused_variables)]
pub fn register(c: &mut rsemu_core::machine::Catalog) -> rsemu_core::Result<()> {
    c.versioned_family("bus", crate::VERSION, |c| {
        #[cfg(feature = "dev-apb-bridge")]
        c.add_classes(
            crate::apb_bridge::register,
            crate::apb_bridge::bind,
            [crate::apb_bridge::schema()],
        )?;
        #[cfg(feature = "bus-spi")]
        c.add_classes(
            crate::spi::controller::register,
            crate::spi::controller::bind,
            [crate::spi::controller::schema()],
        )?;
        Ok(())
    })
}
