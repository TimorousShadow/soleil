<div align="center">

# Soleil

**A faster fork of [Lune](https://github.com/lune-org/lune), the standalone Luau runtime.**

Same scripts, same `@lune/*` libraries, tuned for speed.

[![Version](https://img.shields.io/badge/version-0.1.0-0969da)](CHANGELOG.md)
[![Based on Lune](https://img.shields.io/badge/based_on-Lune_0.11.2-6e40c9)](https://github.com/lune-org/lune)
[![Luau](https://img.shields.io/badge/Luau-0.748-2ea44f)](https://luau.org)
[![License: MPL-2.0](https://img.shields.io/badge/license-MPL--2.0-bc4c00)](LICENSE.txt)

</div>

---

## Benchmarks

Median of 5 runs per case, whole process wall time, Lune 0.11.2 and Soleil built from the same commit with the same toolchain. AMD Ryzen 5 7500F, Windows 11, Rust 1.100.

| Case | Lune 0.11.2 | Soleil | Speedup | What it measures |
|---|---|---|---|---|
| `wait` | 3072 ms | 324 ms | 9.49x | 200 calls to `task.wait()` |
| `serde` | 2512 ms | 839 ms | 3.00x | JSON encode and decode, zstd, blake3 |
| `startup` | 22 ms | 14 ms | 1.60x | Running a one-line script |
| `tasks` | 256 ms | 167 ms | 1.54x | 200k `task.spawn` and `task.defer`, 2k waits |
| `strings` | 467 ms | 401 ms | 1.17x | `string.format`, `gsub`, `gmatch`, `concat` |
| `fib` | 91 ms | 83 ms | 1.10x | Recursive calls |
| `tables` | 2734 ms | 2528 ms | 1.08x | Table creation, `table.sort`, hashing |
| `fs` | 1124 ms | 1091 ms | 1.03x | 2000 small file writes and reads |
| `nbody` | 718 ms | 704 ms | 1.02x | Floating point physics |

Pure Luau computation is already compiled to native code by Lune, so `fib`, `nbody` and `tables` gain little. The large wins come from the runtime around the VM. Run them yourself with:

```sh
cargo build --release
python bench/run.py lune=path/to/lune soleil=target/release/soleil --runs 5
```

## What changed

| Change | Effect |
|---|---|
| Release profile `opt-level = 3`, fat LTO, one codegen unit | Lune builds for size (`opt-level = "z"`), which also compiles the Luau VM for size |
| [mimalloc](https://github.com/microsoft/mimalloc) as the global allocator | Luau allocates through Rust, so every table and string is faster to create and collect |
| Windows timer resolution raised to 1 ms | `task.wait()` slept a full 15.6 ms system tick instead of the intended 1 ms minimum |
| Standard libraries created on first `require` | Scripts no longer pay for building `@lune/roblox`, `@lune/net` and the rest when they never use them |
| The executable no longer reads itself on startup | Lune read its whole binary (about 15 MB) on every run to check for a standalone script in its last 8 bytes |
| Luau compiler at optimization level 2 with type info, JIT inliner on | Inlining and typed native code for scripts with annotations |
| JSON decoded straight into Luau tables | No intermediate `serde_json::Value` tree; inputs with `null` keep the original path so arrays with holes behave the same |
| `serde.compress` defaults to each format's own level | Lune defaulted to the best (slowest) level, zstd 22 and brotli 11. Pass a level to get the old behavior |
| Dependencies updated to their latest compatible versions | |

## Compatibility

Soleil runs Lune scripts unchanged.

- `@lune/fs`, `@lune/net` and the other libraries work as before, and are also available as `@soleil/fs` and so on.
- Scripts are found in `soleil/` and `.soleil/` first, then in `lune/` and `.lune/`.
- `soleil setup` writes type definitions to `~/.soleil/.typedefs` and adds both the `soleil` and `lune` aliases to `.luaurc`.
- `_VERSION` reads `Soleil 0.1.0+748`.

Three things differ on purpose:

- `serde.compress` without a level uses the format's default level instead of the best one. Output stays valid for every decompressor, but can be somewhat larger.
- A Luau stack trace can skip a small local function that the level 2 compiler inlined.
- The binary is bigger, 20.4 MB instead of 14.9 MB on Windows, because it is optimized for speed rather than size.

## Tuning

| Variable | Default | Meaning |
|---|---|---|
| `SOLEIL_LUAU_OPTIMIZATION` | `2` | Luau compiler optimization level, 0 to 2 |
| `SOLEIL_LUAU_TYPE_INFO` | `1` | Type information for native code, 0 or 1 |
| `SOLEIL_JIT_INLINER` | `1` | Runtime bytecode inliner of the JIT, 0 or 1 |
| `SOLEIL_LUAU_JIT` | on | Set to `0`, `false` or `off` to run without native code generation. `LUNE_LUAU_JIT` is still read |
| `SOLEIL_GC_GOAL` | Luau default | Garbage collector goal in percent, 100 to 1000. Higher uses more memory and collects less often |

## Building

Requires Rust 1.88 or newer and a C++ compiler (MSVC on Windows).

```sh
cargo build --release
```

The binary is `target/release/soleil`. `cargo test -p soleil` runs the Luau test suite; the Roblox file tests need the `tests/roblox/rbx-test-files` submodule.

## Contributing

Issues and pull requests are welcome, especially ones with benchmark numbers. Read the [contributing guide](CONTRIBUTING.md) and the [code of conduct](CODE_OF_CONDUCT.md) first, and report security problems privately as described in [SECURITY.md](SECURITY.md). Bugs that also happen in Lune belong in the [Lune repository](https://github.com/lune-org/lune/issues).

## Credits and license

Soleil is a fork of [Lune](https://github.com/lune-org/lune) by Filip Tibell and its contributors, who wrote nearly all of this code. Their history is kept in this repository.

Soleil is an independent fork. It is not affiliated with or endorsed by the Lune project.

Licensed under the [Mozilla Public License 2.0](LICENSE.txt), like Lune. Changes for Soleil by TimorousShadow.
