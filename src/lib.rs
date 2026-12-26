#![no_std]
#![cfg_attr(feature = "const-trait", feature(const_trait_impl))]

//! Infallible conversions between `usize`/`isize` and other integers that are lossless on the
//! target platform.
//!
//! The standard library only implements [`From`] for conversions that are lossless regardless of
//! the size of a pointer, so converting `u32` to `usize` or `usize` to `u64` requires either
//! [`TryFrom`] with an error that never happens or `as` that silently truncates if types change
//! later. [`CastFrom`] and [`CastInto`] are implemented for all conversions that are lossless on
//! the target platform instead:
//!
//! ```
//! use cast_as::{CastFrom, CastInto};
//!
//! let bytes = [1, 2, 3];
//! let offset = 1_u32;
//!
//! assert_eq!(bytes.get(usize::cast_from(offset)..), Some(&[2, 3][..]));
//!
//! let len: u64 = bytes.len().cast_into();
//! assert_eq!(len, 3);
//! ```
//!
//! # Available conversions
//!
//! | From    | 16-bit | 32-bit | 64-bit |
//! |---------|--------|--------|--------|
//! | `u8`    | `usize`, `isize` | `usize`, `isize` | `usize`, `isize` |
//! | `u16`   | `usize` | `usize`, `isize` | `usize`, `isize` |
//! | `u32`   | | `usize` | `usize`, `isize` |
//! | `u64`   | | | `usize` |
//! | `i8`    | `isize` | `isize` | `isize` |
//! | `i16`   | `isize` | `isize` | `isize` |
//! | `i32`   | | `isize` | `isize` |
//! | `i64`   | | | `isize` |
//! | `usize` | `usize`, `u16`, `u32`, `u64`, `u128`, `i32`, `i64`, `i128` | `usize`, `u32`, `u64`, `u128`, `i64`, `i128` | `usize`, `u64`, `u128`, `i128` |
//! | `isize` | `isize`, `i16`, `i32`, `i64`, `i128` | `isize`, `i32`, `i64`, `i128` | `isize`, `i64`, `i128` |
//!
//! The same conversions are available between corresponding [`NonZero`] types, like `NonZeroU32` to
//! `NonZeroUsize`.
//!
//! Conversions that are not lossless on the target platform do not compile. The error points at the
//! conversion and explains what is wrong with it, for example, when converting `u64` to `usize` on
//! a 32-bit platform:
//!
//! ```text
//! error[E0277]: conversion from `u64` to `usize` is not known to be lossless on this platform
//!  --> src/lib.rs:5:15
//!   |
//! 5 |     bytes.get(usize::cast_from(offset))
//!   |               ^^^^^ may lose information on this platform
//!   |
//!   = help: the trait `CastFrom<u64>` is not implemented for `usize`
//!   = note: use `usize::try_from()` for conversions that may fail
//! ```
//!
//! This also means that code using conversions that are not available on all platforms has to be
//! compiled for each kind of platform it supports to know that it works there. Conversions that
//! are only lossless with smaller pointers, like `usize` to `u32`, are meant for code that is
//! already specific to such platforms (with `#[cfg(target_pointer_width = "32")]`).
//!
//! # Differences from similar crates
//!
//! * There are no features to select supported pointer sizes, the target platform alone decides
//!   which conversions are available. Cargo enables features for the whole dependency tree at once,
//!   so a conversion requested by one crate would also become available in crates that are not
//!   supposed to use it.
//! * Conversions that are not lossless do not compile, with a helpful error, instead of panicking
//!   or returning a `Result` on some platforms.
//! * There are just two generic traits that work like [`From`] and [`Into`], rather than a trait or
//!   a method for each type, so they can be used in trait bounds and implemented for custom types.
//! * Conversions work in `const fn` with the `const-trait` feature.
//!
//! # `const fn` support
//!
//! Trait methods can't be called in `const fn` on stable Rust. With the `const-trait` feature,
//! which requires nightly Rust, all traits become `const trait`s, so their methods can be called in
//! `const fn`. Crates calling them in `const fn` need to enable `const_trait_impl` feature
//! themselves.

#[cfg(test)]
mod tests;

use core::num::NonZero;

/// Implements [`CastFrom`] for each source and target type and corresponding [`NonZero`] types,
/// optionally as `const` implementations
macro_rules! impl_cast_from {
    ($const:tt $($source:ident => $($target:ident),+;)+) => {
        $($(
            impl_cast_from!(@single $const $source => $target);
        )+)+
    };
    (@single [$($const:ident)?] $source:ident => $target:ident) => {
        $($const)? impl CastFrom<$source> for $target {
            #[inline(always)]
            #[allow(
                clippy::cast_possible_truncation,
                clippy::cast_possible_wrap,
                reason = "Only implemented where it is lossless, lints also consider other platforms"
            )]
            fn cast_from(value: $source) -> Self {
                value as Self
            }
        }

        $($const)? impl CastFrom<NonZero<$source>> for NonZero<$target> {
            #[inline(always)]
            fn cast_from(value: NonZero<$source>) -> Self {
                Self::new($target::cast_from(value.get()))
                    .expect("Lossless conversion of a non-zero value is never zero; qed")
            }
        }
    };
}

/// Defines conversion traits, optionally as `const trait`s.
///
/// This is a macro because `const trait` syntax is rejected by stable Rust even in code that is
/// disabled with `#[cfg]`, but not in unexpanded macro invocations.
macro_rules! define_traits {
    ($($const:ident)?) => {
        /// Like [`From`], but for conversions that are lossless on the target platform, see
        /// crate-level documentation for the list of them.
        ///
        /// Can be implemented for custom types too, which provides [`CastInto`] automatically.
        #[diagnostic::on_unimplemented(
            message = "conversion from `{T}` to `{Self}` is not known to be lossless on this platform",
            label = "may lose information on this platform",
            note = "use `{Self}::try_from()` for conversions that may fail"
        )]
        pub $($const)? trait CastFrom<T>: Sized {
            /// Converts to this type from the input type
            fn cast_from(value: T) -> Self;
        }

        /// Like [`Into`], but for conversions that are lossless on the target platform.
        ///
        /// Implemented automatically for everything that implements [`CastFrom`], which should be
        /// preferred for custom types. Primarily useful in trait bounds.
        pub $($const)? trait CastInto<T>: Sized {
            /// Converts this type into the output type
            fn cast_into(self) -> T;
        }

        $($const)? impl<T, U> CastInto<U> for T
        where
            U: $([$const])? CastFrom<T>,
        {
            #[inline(always)]
            fn cast_into(self) -> U {
                U::cast_from(self)
            }
        }

        #[cfg(target_pointer_width = "16")]
        impl_cast_from! {
            [$($const)?]
            u8 => usize, isize;
            u16 => usize;
            i8 => isize;
            i16 => isize;
            usize => usize, u16, u32, u64, u128, i32, i64, i128;
            isize => isize, i16, i32, i64, i128;
        }

        #[cfg(target_pointer_width = "32")]
        impl_cast_from! {
            [$($const)?]
            u8 => usize, isize;
            u16 => usize, isize;
            u32 => usize;
            i8 => isize;
            i16 => isize;
            i32 => isize;
            usize => usize, u32, u64, u128, i64, i128;
            isize => isize, i32, i64, i128;
        }

        #[cfg(target_pointer_width = "64")]
        impl_cast_from! {
            [$($const)?]
            u8 => usize, isize;
            u16 => usize, isize;
            u32 => usize, isize;
            u64 => usize;
            i8 => isize;
            i16 => isize;
            i32 => isize;
            i64 => isize;
            usize => usize, u64, u128, i128;
            isize => isize, i64, i128;
        }
    };
}

#[cfg(feature = "const-trait")]
define_traits!(const);
#[cfg(not(feature = "const-trait"))]
define_traits!();
