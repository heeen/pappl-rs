# pappl-rs

Safe, idiomatic Rust bindings for [PAPPL](https://www.msweet.org/pappl/),
Michael Sweet's Printer Application Programming Library.

Wraps the raw [`pappl-sys`](https://crates.io/crates/pappl-sys) FFI in typed
handles, builders, and a `DeviceScheme` trait so applications don't have to
write `unsafe extern "C" fn` callbacks or hand-translate `pappl_*_t` integer
flags.

## Status

**Released as-is.** The original authors moved off PAPPL in their own project;
this crate is published in case it's useful to others. PRs welcome on a
best-effort basis; the maintainers are not chasing PAPPL ABI changes
themselves.

## Quick start

```sh
sudo apt install libpappl-dev libcups2-dev libclang-dev pkg-config
cargo add pappl-rs
```

```rust,no_run
use pappl_rs::{LogLevel, PrinterReason, System, SystemBuilder, SystemOptions};

fn main() {
    let system = SystemBuilder::new(c"my-printer-app")
        .port(8631)
        .options(SystemOptions::MULTI_QUEUE | SystemOptions::WEB_INTERFACE)
        .log_level(LogLevel::Info)
        .default_listeners()
        .build()
        .expect("papplSystemCreate failed");

    // Register a device scheme (see DeviceScheme trait + examples/).
    // Register printer drivers via .printer_drivers(...).
    // Then hand the System pointer to papplSystemRun.
    let _ = system;
}
```

## What's wrapped

| PAPPL surface | Wrapper |
|---|---|
| `pappl_system_t` | [`System`] handle, [`SystemBuilder`] for constructing |
| `pappl_printer_t` | [`Printer`] handle |
| `pappl_job_t` | [`Job`] handle with typed `set_data`/`take_data` |
| `pappl_device_t` | [`DeviceHandle`] |
| `pappl_pr_driver_data_t` | [`DriverDataBuilder`] |
| `pappl_preason_t`, `pappl_jreason_t`, `pappl_soptions_t`, `pappl_devtype_t` | typed [`bitflags`] |
| `pappl_loglevel_t` | [`LogLevel`] enum |
| `papplDeviceAddScheme(...)` | [`DeviceScheme`] trait + generic thunks |
| `papplSystemCreatePrinters` (PAPPL ≥ 1.4) | [`System::auto_add_printers`], degrades to `Err(Error::Unsupported)` on older PAPPL |

Not yet wrapped: raster-callback signatures (your driver still writes
`unsafe extern "C" fn` for those; the `pappl-sys` types are in scope),
direct CUPS-via-PAPPL helpers, the web-UI configuration API. Use
`pappl_rs::sys::*` for the unwrapped bits.

## Threading model

PAPPL invokes all registered callbacks (device, raster, driver, status,
save) from its single mainloop thread. The traits in this crate take
`&self` accordingly. If you need to share mutable state across callbacks,
use `RefCell` / `Mutex` inside your trait impl — this crate adds no
locking of its own.

## Examples

See [`examples/minimal_app.rs`](examples/minimal_app.rs) for the smallest
end-to-end printer application.

## License

MIT — see [`LICENSE-MIT`](../../LICENSE-MIT) at the repo root.
