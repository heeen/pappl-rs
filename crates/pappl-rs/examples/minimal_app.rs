//! Smallest possible PAPPL printer application using `pappl-rs`.
//!
//! Builds a system with a single device scheme and prints to stderr; doesn't
//! actually register any printer drivers. Useful as a smoke test of the
//! public API surface, not as a real printer application.
//!
//! Run with:
//!
//! ```sh
//! cargo run --example minimal_app -p pappl-rs
//! ```
//!
//! Requires `libpappl-dev` ≥ 1.0 + `libcups2-dev` installed.

use std::ffi::CStr;

use pappl_rs::device::DeviceScheme;
use pappl_rs::{
    DriverDataBuilder, LogLevel, PrinterReason, SystemBuilder, SystemOptions,
};
use pappl_rs::flags::DeviceType;

/// A no-op device scheme that pretends to enumerate a single fake device.
struct FakeScheme;

impl DeviceScheme for FakeScheme {
    const NAME: &'static CStr = c"fake";
    const DEVICE_TYPE: DeviceType = DeviceType::CUSTOM_LOCAL;
    type Payload = ();

    fn list(emit: &mut dyn FnMut(&str, &str, &str) -> bool) {
        let _ = emit("Fake Printer", "fake://demo", "MFG:Demo;MDL:Fake;");
    }

    fn open(_uri: &str) -> Option<Self::Payload> {
        Some(())
    }

    fn read(_: &Self::Payload, _: &mut [u8]) -> isize {
        0
    }

    fn write(_: &Self::Payload, buf: &[u8]) -> isize {
        // Pretend we wrote the bytes.
        buf.len() as isize
    }

    fn status(_: &Self::Payload) -> PrinterReason {
        PrinterReason::empty()
    }
}

fn main() {
    let system = SystemBuilder::new(c"pappl-rs-minimal")
        .port(0)
        .options(SystemOptions::WEB_INTERFACE | SystemOptions::MULTI_QUEUE)
        .log_level(LogLevel::Info)
        .log_file(c"-")
        .default_listeners()
        .scheme::<FakeScheme>()
        .build()
        .expect("papplSystemCreate failed — is libpappl installed?");

    eprintln!(
        "built a PAPPL system at {:p}; in a real app you would now call \
         papplSystemRun(system.as_raw())",
        system.as_raw()
    );

    // Demonstrate the DriverDataBuilder surface without actually
    // registering anything — pappl_pr_driver_data_s is zero-initialised
    // and discarded.
    unsafe {
        let mut data: pappl_rs::sys::pappl_pr_driver_data_s = std::mem::zeroed();
        DriverDataBuilder::new()
            .make_and_model(b"Demo Printer")
            .format(c"image/pwg-raster")
            .resolution(203)
            .monochrome()
            .label_printer()
            .darkness(50, 16)
            .build(&mut data);
        eprintln!("driver data built: {}x{} dpi", data.x_resolution[0], data.y_resolution[0]);
    }

    // Don't actually run the system — this example is just a build smoke
    // test. To make it interactive, replace this with:
    //     unsafe { pappl_rs::sys::papplSystemRun(system.as_raw()); }
    let _ = system;
}
