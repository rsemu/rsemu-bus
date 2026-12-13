//! The `bus` family's registration (`docs/split/design.md` §1.2, row 5): the
//! bus components that are device classes of their own — the SPI controller
//! and the APB bridge.
//!
//! [`crate::bus`] is the family's module, but its root only declares the
//! bus modules, each under its own feature; the registration lives here,
//! always compiled, with one `#[cfg]` arm per component.

#![cfg_attr(not(feature = "std"), no_std)]
#![cfg_attr(docsrs, feature(doc_cfg))]

extern crate alloc;

/// Package version of this crate, for recording the build alongside a snapshot.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

// Path-preserving imports (rsemu docs/split/design.md §1.1). The code here
// moved out of the rsemu monolith and still names `crate::core::…`,
// `crate::dev::…` and so on; these resolve those paths to the crates that
// hold them now. Transitional: the paths can be rewritten to the direct form
// at leisure.
#[allow(unused_imports)]
use crate as bus;
#[allow(unused_imports)]
use crate as family;
#[allow(unused_imports)]
use rsemu_core as core;
#[allow(unused_imports)]
use rsemu_core::host;
#[allow(unused_imports)]
use rsemu_core::machine;
#[allow(unused_imports)]
pub(crate) mod dev {
    #[cfg(feature = "dev-apb-bridge")]
    pub(crate) use crate::apb_bridge;
    pub(crate) use rsemu_core::dev::*;
    pub(crate) use rsemu_core::dt::fdt;
}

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
/// [`Catalog`](crate::machine::Catalog), under the family key `bus`: its
/// classes, bindings, schemas and snapshot migrations (`docs/split/design.md`
/// §2.1). A second call is a no-op.
///
/// # Errors
///
/// If another family already claimed one of the classes or migration steps.
// Every component is optional, and a build with none still compiles this
// module.
#[allow(unused_variables)]
pub fn register(c: &mut crate::machine::Catalog) -> crate::core::Result<()> {
    c.versioned_family("bus", crate::VERSION, |c| {
        #[cfg(feature = "dev-apb-bridge")]
        c.add_classes(
            crate::dev::apb_bridge::register,
            crate::dev::apb_bridge::bind,
            [crate::dev::apb_bridge::schema()],
        )?;
        #[cfg(feature = "bus-spi")]
        c.add_classes(
            crate::bus::spi::controller::register,
            crate::bus::spi::controller::bind,
            [crate::bus::spi::controller::schema()],
        )?;
        Ok(())
    })
}
