//! Tests for `const-trait` feature, which makes methods callable in `const fn`

use crate::{CastFrom, CastInto};
use core::num::{NonZeroU32, NonZeroUsize};

#[test]
fn methods_in_const_fn() {
    const BYTES: [u8; usize::cast_from(u32::BITS)] = [0; 32];
    const LEN: u64 = BYTES.len().cast_into();

    const fn generic<T>(value: T) -> usize
    where
        T: [const] CastInto<usize>,
    {
        value.cast_into()
    }
    const OFFSET: usize = generic(5_u32);
    const NON_ZERO: NonZeroUsize = NonZeroUsize::cast_from(NonZeroU32::MIN);

    assert_eq!(LEN, 32);
    assert_eq!(OFFSET, 5);
    assert_eq!(NON_ZERO, NonZeroUsize::MIN);
}
