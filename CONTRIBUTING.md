# Contributing to Soleil

Soleil is a performance fork of [Lune](https://github.com/lune-org/lune). Its goal is to run Lune scripts unchanged, only faster, so most contributions fall into two groups: making something measurably faster, or fixing something Soleil changed.

## Before you open an issue

- If the problem also happens with [Lune](https://github.com/lune-org/lune/releases), report it to [Lune](https://github.com/lune-org/lune/issues) first. Soleil picks up upstream fixes when it syncs.
- If it only happens with Soleil, or Soleil is slower than Lune at something, [open an issue here](https://github.com/TimorousShadow/soleil/issues/new/choose).
- Report security problems privately, as described in [SECURITY.md](SECURITY.md).

## Setting up

You need Rust 1.88 or newer and a C++ compiler (MSVC on Windows, Clang or GCC elsewhere).

```sh
git clone https://github.com/TimorousShadow/soleil.git
cd soleil
git submodule update --init
cargo build --release
```

The submodule holds the Roblox place and model files used by the `roblox` tests. Everything else runs without it.

| Task | Command |
|---|---|
| Run the Luau test suite | `cargo test -p soleil` |
| Lint | `cargo clippy --workspace --all-targets` |
| Format Rust | `cargo fmt --all` |
| Format Luau | `stylua .lune crates scripts tests bench` |
| Benchmark against Lune | `python bench/run.py lune=path/to/lune soleil=target/release/soleil --runs 5` |

## Performance changes

A change that claims to be faster needs numbers.

1. Build the current `main` and your branch with `cargo build --release`, and keep both binaries.
2. Run `bench/run.py` with both, at least 5 runs, on an otherwise idle machine. If no case covers your change, add one to `bench/cases`.
3. Put the table in the pull request, with your CPU and operating system.

Changes that are within noise (a few percent) are usually not worth the extra code.

## Compatibility rules

- Existing Lune scripts must keep working: `@lune/*` requires, `lune/` and `.lune/` folders, and the documented behavior of every standard library.
- When a change alters behavior on purpose, say so in the README's Compatibility section and in `CHANGELOG.md`.
- Keep changes to upstream files small and local, so that merging new Lune releases stays easy.

## Pull requests

- Keep each pull request to one change, and describe it in `CHANGELOG.md`.
- `cargo test -p soleil`, `cargo clippy` and `cargo fmt --all --check` must pass.
- By contributing you agree that your work is licensed under the [Mozilla Public License 2.0](LICENSE.txt), like the rest of the project.
