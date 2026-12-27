# Development guide

[README](../README.md) · **Development guide** · [Design decisions](design-decisions.md)

For people who want to change the game. Start with the [design decisions](design-decisions.md) for how it is put together.

## Run it

You need [Rust](https://rustup.rs) 1.99 or newer.

```
cargo run --release -p siltir
```

Without `--release` it builds faster and runs slower. On Linux, install the
[packages Bevy needs](https://github.com/bevyengine/bevy/blob/latest/docs/linux_dependencies.md) first.

## Check it

```
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Look at it without playing

`siltir-look` plays scenes in a world that is never saved, opens no window and writes a picture of each scene:

```
cargo run --release -p siltir-look -- plan.json
```

```json
{
  "seed": 2026,
  "scenes": [
    { "file": "field.png", "hour": 9, "field": true, "tilt": -18, "from_behind": true },
    { "file": "menu.png", "paused": true, "language": "gl", "light": true }
  ]
}
```

Every setting of a scene is listed in `crates/tools/look/src/plan.rs`. The log also says how many frames a second each
scene reached.

## Logs

`RUST_LOG` chooses what is written, for example `RUST_LOG=siltir=debug`.

## Where worlds are kept

In the usual data folder of each system, under `Siltir`: `%APPDATA%\Siltir\data` on Windows. `worlds/home` is the world
and `settings.json` the settings. Copy the folder to back it up.

## Rules that are easy to break

- The code that grows the land from a seed must keep giving the same land, or saved worlds break. Add new things with a
  new `seed.stream(…)` number and leave the old ones alone.
- The save format has a number. Old formats must keep opening; `crates/model/save/tests/it/golden/` holds one of each.
- Every text goes in `siltir-language`, in all languages at once.
