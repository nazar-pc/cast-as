# cast-as

[![Crates.io](https://img.shields.io/crates/v/cast-as.svg)](https://crates.io/crates/cast-as)
[![Docs](https://docs.rs/cast-as/badge.svg)](https://docs.rs/cast-as)

Infallible conversions between `usize`/`isize` and other integers that are lossless on the target platform.

The standard library only implements `From` for conversions that are lossless regardless of the size of a pointer, so
converting `u32` to `usize` or `usize` to `u64` requires either `TryFrom` with an error that never happens or `as` that
silently truncates if types change later. `CastFrom` and `CastInto` are implemented for all conversions that are
lossless on the target platform instead:

```rust
use cast_as::{CastFrom, CastInto};

let bytes = [1, 2, 3];
let offset = 1_u32;

assert_eq!(bytes.get(usize::cast_from(offset)..), Some(&[2, 3][..]));

let len: u64 = bytes.len().cast_into();
assert_eq!(len, 3);
```

The following conversions are available depending on the size of a pointer:

| From    | 16-bit | 32-bit | 64-bit |
|---------|--------|--------|--------|
| `u8`    | `usize`, `isize` | `usize`, `isize` | `usize`, `isize` |
| `u16`   | `usize` | `usize`, `isize` | `usize`, `isize` |
| `u32`   | | `usize` | `usize`, `isize` |
| `u64`   | | | `usize` |
| `i8`    | `isize` | `isize` | `isize` |
| `i16`   | `isize` | `isize` | `isize` |
| `i32`   | | `isize` | `isize` |
| `i64`   | | | `isize` |
| `usize` | `usize`, `u16`, `u32`, `u64`, `u128`, `i32`, `i64`, `i128` | `usize`, `u32`, `u64`, `u128`, `i64`, `i128` | `usize`, `u64`, `u128`, `i128` |
| `isize` | `isize`, `i16`, `i32`, `i64`, `i128` | `isize`, `i32`, `i64`, `i128` | `isize`, `i64`, `i128` |

The same conversions are available between corresponding `NonZero` types, like `NonZeroU32` to `NonZeroUsize`.

Conversions that are not lossless on the target platform do not compile. The error points at the conversion and explains
what is wrong with it, for example, when converting `u64` to `usize` on a 32-bit platform:

```text
error[E0277]: conversion from `u64` to `usize` is not known to be lossless on this platform
 --> src/lib.rs:5:15
  |
5 |     bytes.get(usize::cast_from(offset))
  |               ^^^^^ may lose information on this platform
  |
  = help: the trait `CastFrom<u64>` is not implemented for `usize`
  = note: use `usize::try_from()` for conversions that may fail
```

With `const-trait` feature, which requires nightly Rust, both traits become `const trait`s, so their methods can be
called in `const fn`.

Differences from similar crates:

* There are no features to select supported pointer sizes, the target platform alone decides which conversions are
  available. Cargo enables features for the whole dependency tree at once, so a conversion requested by one crate would
  also become available in crates that are not supposed to use it.
* Conversions that are not lossless do not compile, with a helpful error, instead of panicking or returning a `Result` on
  some platforms.
* There are just two generic traits that work like `From` and `Into`, rather than a trait or a method for each type, so
  they can be used in trait bounds and implemented for custom types.
* Conversions work in `const fn` with `const-trait` feature.

The crate is `no_std` and works on stable Rust 1.89 or newer.
