# pi32v2-rust

Rust 1.100.1 with a proof-of-concept port to **pi32v2**, the CPU core of JieLi's AC79 chips (the AC791N in the
M-VAVE FM-1 and SMK-37 Pro). Unofficial; not affiliated with the Rust project, JieLi or M-VAVE.

This branch is the release tag `1.100.1` with the pi32v2 port on top:

- `compiler/rustc_llvm`: pi32v2 among the LLVM targets rustc initializes;
- `compiler/rustc_target/src/callconv/pi32v2.rs`: the C calling convention, as clang lowers it for the target
  (aggregates by reference to a copy, results through a hidden pointer, scalars directly with integers widened to
  32 bits);
- a built-in target, **`pi32v2-unknown-none`** (tier 3, `no_std`; `src/doc/rustc/src/platform-support/pi32v2-unknown-none.md`),
  and `pi32v2` as a `target_arch` of its own: no JSON target specification or `-Zjson-target-spec` is needed;
- **`asm!`** (`#![feature(asm_experimental_arch)]`): the register class `reg` (`r0`-`r15`; `r7`, the frame base, can't
  be named),
  the clobber-only `sreg` (`rets`), `clobber_abi("C")` (`r0`-`r3` and `rets`), and the flags in `psr` clobbered
  unless `preserves_flags`;
- an interrupt ABI, **`extern "pi32v2-interrupt" fn()`** (`#![feature(abi_pi32v2_interrupt)]`): the backend's
  `"interrupt"` attribute, as clang's `__attribute__((interrupt))`;
- C-variadic `va_arg` as clang lowers it (word slots, no alignment above a word; `tests/assembly-llvm/c-variadic/pi32v2.rs`
  compares it with clang's code), for defining one with `#![feature(c_variadic_experimental_arch)]`;
- compare-and-swap and the other read-modify-write atomics, up to 32 bits: calls to the `__sync_*` functions of the
  pi32v2 LLVM toolchain's runtime library (`libclang_rt.builtins.a`), which a program that uses them links;
- `sqrt` of an `f32` (`core::f32::math::sqrt`, and the C symbol `sqrtf`) with the CPU's CORDIC instruction, `copex`,
  exact as before; the CPU has no square root instruction;
- empty struct arguments passed as clang passes them (by reference to a copy), not left out; a C-ABI function
  returning a zero-sized struct, which clang returns through a hidden pointer and rustc can't yet, is a compile
  error (naked functions excepted). `i128` goes in words, as LLVM's runtime calls take it, not as clang's
  `_BitInt(128)`.

The code generator is LLVM's PI32V2 target from [jvitkauskas/pi32v2-llvm](https://github.com/jvitkauskas/pi32v2-llvm)
(LLVM 23.1.8, release `pi32v2-23.1.8-4`, the latest): rustc is built against that LLVM (`bootstrap.pi32v2.toml`), not
against its own `src/llvm-project`, which this build does not need. Releases before `pi32v2-23.1.7-1` miscompile some
64-bit code (a register pair spilled and reloaded, the flags of a pair shifted by a constant). From release
`pi32v2-23.1.6-1` on, a panic with `-Cpanic=immediate-abort` is a trap instruction rather than a call to `abort()`, C's `__int128`
(`clang -fforce-enable-int128`) is laid out and passed as Rust's `i128`, and `-C target-cpu=ac791n` makes the
assembler warn about the instructions that chip runs differently, in `asm!` too. With cross-language LTO
(`-Clinker-plugin-lto`), the linker's LLVM generates the code, so `ld.lld` must be from the same release or a later one.

```sh
cp bootstrap.pi32v2.toml bootstrap.toml     # set llvm-config in it
./x.py build --stage 1 library              # build/host/stage1/bin/rustc
```

`no_std` code is built with any recent cargo:

```sh
RUSTC_BOOTSTRAP=1 RUSTC=build/host/stage1/bin/rustc cargo build --release --target pi32v2-unknown-none -Zbuild-std=core
```

A tag `pi32v2-<Rust version>-<n>` (`pi32v2-1.100.1-2`) makes GitHub Actions build a package for Linux (x64, arm64),
Windows (x64) and macOS (arm64, x64) and publish them as a release: rustc and rustdoc, the computer's own standard
library, `core` and `alloc` built for pi32v2, and the libraries' sources for `-Zbuild-std`
(`.github/workflows/pi32v2-release.yml`, which names the pi32v2 LLVM toolchain release it builds on, and
`.github/pi32v2/package.py`, which also builds the package on your own computer).

Tested on an FM-1 and an SMK-37 (from RAM, through [m-apps](https://github.com/jvitkauskas/m-apps)): a Rust TIMER5
handler, `extern "pi32v2-interrupt"`, at 10 kHz over a computation that came out the same with and without it; `icfg`
and `csync` through `asm!`; a bounds-check failure ending in the CPU exception; compare-and-swap, swap, fetch-add,
min/max and `AtomicBool` operations through the toolchain's `__sync_*` functions; `u128` passed between Rust and
C's `__int128` in both directions; and `sqrt` of an `f32` for every significand. Tests:
`tests/assembly-llvm/asm/pi32v2-types.rs`, `tests/codegen-llvm/asm/pi32v2-clobbers.rs`,
`tests/codegen-llvm/pi32v2-interrupt.rs`, `tests/assembly-llvm/pi32v2-interrupt-trap.rs`, `tests/ui/asm/pi32v2/`,
`tests/ui/feature-gates/feature-gate-abi-pi32v2-interrupt.rs`.

8- and 16-bit atomics need that release for two toolchain fixes
([pi32v2-isa#3](https://github.com/jvitkauskas/pi32v2-isa/pull/3) in the runtime,
[pi32v2-llvm#2](https://github.com/jvitkauskas/pi32v2-llvm/pull/2) in the compiler).

Not there yet: 64-bit atomics, `i64` operands in `asm!`, returning zero-sized structs through the C ABI, crate metadata in an object file (an `rlib`'s
raw metadata members make `ld.lld` warn), and `std`.

Licence: Rust's, MIT OR Apache-2.0 ([COPYRIGHT](COPYRIGHT), [LICENSE-MIT](LICENSE-MIT),
[LICENSE-APACHE](LICENSE-APACHE)).
