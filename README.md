# pappl-rs + pappl-sys

Rust bindings for [PAPPL](https://www.msweet.org/pappl/), Michael Sweet's
Printer Application Programming Library.

This repo holds two crates:

- [`pappl-sys`](crates/pappl-sys/) — raw bindgen FFI. Unsafe.
- [`pappl-rs`](crates/pappl-rs/) — safe wrapper: typed handles, builders,
  `DeviceScheme` trait, `PrinterReason` / `JobReason` bitflags.

## Status — released as-is

The author moved off PAPPL in [their own
project](https://github.com/heeen/supvan-cups) but the bindings are useful
to other PAPPL users. **Maintenance is best-effort; PRs are welcome but
the maintainer is not chasing PAPPL ABI changes themselves.** If you want
to take over active stewardship, open an issue.

## Build requirements

Linux with:

```sh
sudo apt install libpappl-dev libcups2-dev libclang-dev pkg-config
```

`libpappl-dev` ≥ 1.0 required. The 1.4-only API (`papplSystemCreatePrinters`)
is feature-detected at build time; on 1.0–1.3 it degrades to
`Err(Error::Unsupported)` and your app should fall back to mainloop-driven
auto-add.

## Build / test / docs

```sh
cargo build --workspace
cargo test --workspace
cargo doc --no-deps --workspace --open
```

`cargo clippy --workspace --all-targets -- -D warnings` is part of CI.

## Versioning

Both crates ship together at the same version. `pappl-rs N.M` depends on
`pappl-sys N.M`. CHANGELOG is at the repo root.

## Contributing

PRs welcome. Keep the maintenance-light posture in mind: if a PR adds a
new wrapper, it should also add a test or update the example so the new
surface gets exercised. Style:

- One concept per commit; commit messages explain the *why*.
- No restatement comments; doc comments explain *non-obvious behaviour*,
  not what the code already says.
- `cargo clippy --workspace --all-targets -- -D warnings` must stay green
  with no new `#[allow(...)]` unless justified inline.

## License

[MIT](LICENSE-MIT).
