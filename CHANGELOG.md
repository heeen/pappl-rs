# Changelog

## 0.1.0 — 2026-05-25

Initial release.

### `pappl-sys`

- bindgen-generated FFI bindings against `libpappl` ≥ 1.0 + `libcups`.
- `pappl_1_4` build cfg + `try_system_create_printers` wrapper for the
  PAPPL 1.4 `papplSystemCreatePrinters` API, with a graceful no-op
  fallback on older PAPPL.
- `links = "pappl"` to prevent duplicate-symbol conflicts.

### `pappl-rs`

- Typed handles: `System`, `Printer`, `Job`, `DeviceHandle`.
- `SystemBuilder` chainable construction (`papplSystemCreate` + all the
  post-creation setters wrapped).
- `DriverDataBuilder` builder for the ~85-field `pappl_pr_driver_data_t`,
  with `monochrome()`, `label_printer()`, `darkness()`, `speed()`,
  `media()`, `dither_bayer4()`, `raster_callbacks()` shorthands.
- `DeviceScheme` trait + generic thunks: implement one trait + a unit
  struct, get an `unsafe extern "C" fn` callback set installed via
  `System::register_scheme::<S>()`.
- Typed bitflags for `PrinterReason`, `JobReason`, `SystemOptions`,
  `DeviceType`. `LogLevel` as a `repr(i32)` enum with `TryFrom`.
- `Job::fail(reasons, msg)` canonical "job failed at device" surface that
  sets printer-state-reasons + job-state-reasons + job-state-message and
  logs at `Error`.
- `Error` enum with `Unsupported`, `Utf8`, `InteriorNul`, `Null`, `Other`
  variants; `pub type Result<T> = std::result::Result<T, Error>`.

### Known gaps

Not yet wrapped (use `pappl_rs::sys::*` directly):
- Raster callback signatures — your driver still writes `extern "C" fn`
  for `rstartjob_cb` / `rwriteline_cb` / etc.
- Direct CUPS-via-PAPPL helpers.
- Web-UI configuration API.

### MSRV

Rust 1.74.
