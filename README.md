# Recopier

WASM clipboard manager that runs in the browser

## Getting started

This repo was originally started as follows:

    cargo generate --git https://github.com/leptos-rs/start-trunk

Some dependencies I installed:

```
cargo install leptosfmt
cargo install trunk
cargo install cargo-generate
rustup target install wasm32-unknown-unknown
```

I created `rust-analyzer.toml` in the repo:

```
[rustfmt]
overrideCommand = ["leptosfmt", "--stdin", "--rustfmt"]
```

I added to `~/.cargo/config.toml`:

```
[build]
rustflags = ["--cfg=web_sys_unstable_apis"]
```

## TODO

- Use Leptos stores so we don't need janky string clones
- Add more errors and make errors more consistent, logging more effectively
- Handle indeterminate state for checkboxes and radio buttons
- Add move-to-top ("touch") functionality that updates the date
- Add search field?
- Allow sorting alphabetically?
- Confirm actions like delete and export and so on with an overlay?
- Refactor declaration of use_locale_storage outside the List component
- Should we show Copy button for hidden items?
