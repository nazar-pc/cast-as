//! Tests for all conversions on the target platform

#[cfg(feature = "const-trait")]
mod const_trait;

use crate::{CastFrom, CastInto};
use core::marker::PhantomData;
use core::num::{NonZero, NonZeroIsize, NonZeroU32, NonZeroU64, NonZeroUsize};

/// Finds out whether [`CastFrom`] is implemented.
///
/// An inherent constant takes precedence over a constant of a trait, but only exists if
/// [`CastFrom`] is implemented, otherwise the constant of [`NotImplemented`] is used.
struct Probe<T, U>(PhantomData<(T, U)>);

impl<T, U> Probe<T, U>
where
    U: CastFrom<T>,
{
    const IS_IMPLEMENTED: bool = true;
}

trait NotImplemented {
    const IS_IMPLEMENTED: bool = false;
}

impl<T, U> NotImplemented for Probe<T, U> {}

/// Checks that a conversion is implemented if and only if it is lossless on the target platform.
///
/// The check happens at compile time, so it is sufficient to compile tests for a platform to know
/// that conversions are correct there.
macro_rules! check_conversions {
    ($($source:ident => $($target:ident),+;)+) => {
        $($(
            const _: () = {
                let is_lossless = match ($source::MIN == 0, $target::MIN == 0) {
                    (true, true) | (false, false) => $source::BITS <= $target::BITS,
                    (true, false) => $source::BITS < $target::BITS,
                    (false, true) => false,
                };

                assert!(
                    Probe::<$source, $target>::IS_IMPLEMENTED == is_lossless,
                    concat!(stringify!($source), " => ", stringify!($target)),
                );
                assert!(
                    Probe::<NonZero<$source>, NonZero<$target>>::IS_IMPLEMENTED == is_lossless,
                    concat!("NonZero ", stringify!($source), " => ", stringify!($target)),
                );
            };
        )+)+
    };
}

check_conversions! {
    u8 => usize, isize;
    u16 => usize, isize;
    u32 => usize, isize;
    u64 => usize, isize;
    u128 => usize, isize;
    i8 => usize, isize;
    i16 => usize, isize;
    i32 => usize, isize;
    i64 => usize, isize;
    i128 => usize, isize;
    usize => u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, i128, isize;
    isize => u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, i128, isize;
}

#[test]
fn cast_from() {
    assert_eq!(
        usize::cast_from(u32::MAX),
        usize::try_from(u32::MAX).unwrap()
    );
    assert_eq!(
        isize::cast_from(i32::MIN),
        isize::try_from(i32::MIN).unwrap()
    );
    assert_eq!(
        u64::cast_from(usize::MAX),
        u64::try_from(usize::MAX).unwrap()
    );
    assert_eq!(
        i64::cast_from(isize::MIN),
        i64::try_from(isize::MIN).unwrap()
    );
}

#[test]
fn cast_from_non_zero() {
    assert_eq!(NonZeroUsize::cast_from(NonZeroU32::MIN), NonZeroUsize::MIN);
    assert_eq!(
        NonZeroUsize::cast_from(NonZeroU32::MAX),
        NonZeroUsize::try_from(NonZeroU32::MAX).unwrap()
    );
    assert_eq!(
        NonZeroU64::cast_from(NonZeroUsize::MAX),
        NonZeroU64::try_from(NonZeroUsize::MAX).unwrap()
    );
    assert_eq!(
        NonZeroIsize::cast_from(NonZero::new(-1_i32).unwrap()),
        NonZeroIsize::new(-1).unwrap()
    );
}

#[test]
fn cast_into() {
    fn get<Offset>(bytes: &[u8], offset: Offset) -> Option<&u8>
    where
        Offset: CastInto<usize>,
    {
        bytes.get(offset.cast_into())
    }

    let bytes = [1, 2, 3];

    assert_eq!(get(&bytes, 1_u8), Some(&2));
    assert_eq!(get(&bytes, 2_u32), Some(&3));
    assert_eq!(get(&bytes, 3_usize), None);
}

#[test]
fn custom_type() {
    struct Offset(u32);

    impl CastFrom<Offset> for usize {
        fn cast_from(value: Offset) -> Self {
            Self::cast_from(value.0)
        }
    }

    let offset: usize = Offset(5).cast_into();
    assert_eq!(offset, 5);
}
