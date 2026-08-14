
#![allow(clippy::too_many_arguments)]
#![allow(clippy::needless_pass_by_value, clippy::pedantic, clippy::all)]
use crate::implementation::helpers::Utf8CheckAlgorithm;
use core::simd::prelude::*;
use core::simd::{simd_swizzle, u8x16};

type SimdU8Value = crate::implementation::helpers::SimdU8Value<u8x16>;

impl SimdU8Value {
    #[inline]
    fn from_32_cut_off_leading(
        _v0: u8,
        _v1: u8,
        _v2: u8,
        _v3: u8,
        _v4: u8,
        _v5: u8,
        _v6: u8,
        _v7: u8,
        _v8: u8,
        _v9: u8,
        _v10: u8,
        _v11: u8,
        _v12: u8,
        _v13: u8,
        _v14: u8,
        _v15: u8,
        v16: u8,
        v17: u8,
        v18: u8,
        v19: u8,
        v20: u8,
        v21: u8,
        v22: u8,
        v23: u8,
        v24: u8,
        v25: u8,
        v26: u8,
        v27: u8,
        v28: u8,
        v29: u8,
        v30: u8,
        v31: u8,
    ) -> Self { panic!("STUB: not implemented") }

    #[inline]
    fn repeat_16(
        v0: u8,
        v1: u8,
        v2: u8,
        v3: u8,
        v4: u8,
        v5: u8,
        v6: u8,
        v7: u8,
        v8: u8,
        v9: u8,
        v10: u8,
        v11: u8,
        v12: u8,
        v13: u8,
        v14: u8,
        v15: u8,
    ) -> Self { panic!("STUB: not implemented") }

    #[inline]
    unsafe fn load_from(ptr: *const u8) -> Self { panic!("STUB: not implemented") }

    #[inline]
    fn lookup_16(self, tbl: Self) -> Self { panic!("STUB: not implemented") }

    #[inline]
    fn splat(val: u8) -> Self { panic!("STUB: not implemented") }

    #[inline]
    fn splat0() -> Self { panic!("STUB: not implemented") }

    #[inline]
    fn or(self, b: Self) -> Self { panic!("STUB: not implemented") }

    #[inline]
    fn and(self, b: Self) -> Self { panic!("STUB: not implemented") }

    #[inline]
    fn xor(self, b: Self) -> Self { panic!("STUB: not implemented") }

    #[inline]
    fn saturating_sub(self, b: Self) -> Self { panic!("STUB: not implemented") }

    #[inline]
    fn shr4(self) -> Self { panic!("STUB: not implemented") }

    #[inline]
    fn prev1(self, prev: Self) -> Self { panic!("STUB: not implemented") }

    #[inline]
    fn prev2(self, prev: Self) -> Self { panic!("STUB: not implemented") }

    #[inline]
    fn prev3(self, prev: Self) -> Self { panic!("STUB: not implemented") }

    #[inline]
    fn any_bit_set(self) -> bool { panic!("STUB: not implemented") }

    #[inline]
    fn is_ascii(self) -> bool { panic!("STUB: not implemented") }
}

impl From<u8x16> for SimdU8Value {
    #[inline]
    fn from(val: u8x16) -> Self { panic!("STUB: not implemented") }
}

#[inline]
unsafe fn simd_prefetch(_ptr: *const u8) { panic!("STUB: not implemented") }

#[cfg(all(
    any(target_arch = "aarch64", target_arch = "arm"),
    target_feature = "neon"
))]
const HAS_FAST_REDUCE_MAX: bool = true;

#[cfg(not(all(
    any(target_arch = "aarch64", target_arch = "arm"),
    target_feature = "neon"
)))]
const HAS_FAST_REDUCE_MAX: bool = false;

const PREFETCH: bool = false;
use crate::implementation::helpers::TempSimdChunkA16 as TempSimdChunk;
simd_input_128_bit!();
algorithm_simd!();
algorithm_simd_default_special_case_fns!();
