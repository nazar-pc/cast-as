# 0.1.0

Initial release.

Features:

* `CastFrom` and `CastInto` traits for conversions between `usize`/`isize` and other integers that are lossless on the
  target platform, including corresponding `NonZero` types
* `const-trait` feature that makes `CastFrom` and `CastInto` `const trait`s on nightly Rust
