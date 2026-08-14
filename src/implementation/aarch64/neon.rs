
use core::arch::aarch64::{
    uint8x16_t, vandq_u8, vdupq_n_u8, veorq_u8, vextq_u8, vld1q_u8, vmaxvq_u8, vmovq_n_u8,
    vorrq_u8, vqsubq_u8, vqtbl1q_u8, vshrq_n_u8,
};

use crate::implementation::helpers::Utf8CheckAlgorithm;

type SimdU8Value = crate::implementation::helpers::SimdU8Value<uint8x16_t>;

impl SimdU8Value {
    #[inline]
    #[flexpect::e(clippy::too_many_arguments)]
    unsafe fn from_32_cut_off_leading(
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
    #[flexpect::e(clippy::too_many_arguments)]
    unsafe fn repeat_16(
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
    unsafe fn lookup_16(self, tbl: Self) -> Self { panic!("STUB: not implemented") }

    #[inline]
    unsafe fn splat(val: u8) -> Self { panic!("STUB: not implemented") }

    #[inline]
    unsafe fn splat0() -> Self { panic!("STUB: not implemented") }

    #[inline]
    unsafe fn or(self, b: Self) -> Self { panic!("STUB: not implemented") }

    #[inline]
    unsafe fn and(self, b: Self) -> Self { panic!("STUB: not implemented") }

    #[inline]
    unsafe fn xor(self, b: Self) -> Self { panic!("STUB: not implemented") }

    #[inline]
    unsafe fn saturating_sub(self, b: Self) -> Self { panic!("STUB: not implemented") }

    #[inline]
    unsafe fn shr4(self) -> Self { panic!("STUB: not implemented") }

    #[inline]
    unsafe fn prev1(self, prev: Self) -> Self { panic!("STUB: not implemented") }

    #[inline]
    unsafe fn prev2(self, prev: Self) -> Self { panic!("STUB: not implemented") }

    #[inline]
    unsafe fn prev3(self, prev: Self) -> Self { panic!("STUB: not implemented") }

    #[inline]
    unsafe fn any_bit_set(self) -> bool { panic!("STUB: not implemented") }

    #[inline]
    unsafe fn is_ascii(self) -> bool { panic!("STUB: not implemented") }
}

impl From<uint8x16_t> for SimdU8Value {
    #[inline]
    fn from(val: uint8x16_t) -> Self { panic!("STUB: not implemented") }
}

#[inline]
#[cfg(feature = "aarch64_neon_prefetch")]
unsafe fn simd_prefetch(ptr: *const u8) { panic!("STUB: not implemented") }

#[inline]
#[cfg(not(feature = "aarch64_neon_prefetch"))]
unsafe fn simd_prefetch(_ptr: *const u8) { panic!("STUB: not implemented") }

#[cfg(feature = "aarch64_neon_prefetch")]
const PREFETCH: bool = true;
#[cfg(not(feature = "aarch64_neon_prefetch"))]
const PREFETCH: bool = false;

use crate::implementation::helpers::TempSimdChunkA16 as TempSimdChunk;
simd_input_128_bit!();
algorithm_simd!();
algorithm_simd_default_special_case_fns!();
