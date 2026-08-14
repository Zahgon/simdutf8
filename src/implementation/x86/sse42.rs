
#[cfg(target_arch = "x86")]
use core::arch::x86::{
    __m128i, _mm_alignr_epi8, _mm_and_si128, _mm_loadu_si128, _mm_movemask_epi8, _mm_or_si128,
    _mm_prefetch, _mm_set1_epi8, _mm_setr_epi8, _mm_setzero_si128, _mm_shuffle_epi8,
    _mm_srli_epi16, _mm_subs_epu8, _mm_testz_si128, _mm_xor_si128, _MM_HINT_T0,
};
#[cfg(target_arch = "x86_64")]
use core::arch::x86_64::{
    __m128i, _mm_alignr_epi8, _mm_and_si128, _mm_loadu_si128, _mm_movemask_epi8, _mm_or_si128,
    _mm_prefetch, _mm_set1_epi8, _mm_setr_epi8, _mm_setzero_si128, _mm_shuffle_epi8,
    _mm_srli_epi16, _mm_subs_epu8, _mm_testz_si128, _mm_xor_si128, _MM_HINT_T0,
};

use crate::implementation::helpers::Utf8CheckAlgorithm;

type SimdU8Value = crate::implementation::helpers::SimdU8Value<__m128i>;

impl SimdU8Value {
    #[flexpect::e(clippy::too_many_arguments)]
    #[flexpect::e(clippy::cast_possible_wrap)]
    #[target_feature(enable = "sse4.2")]
    #[inline]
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

    #[flexpect::e(clippy::too_many_arguments)]
    #[flexpect::e(clippy::cast_possible_wrap)]
    #[target_feature(enable = "sse4.2")]
    #[inline]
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

    #[flexpect::e(clippy::cast_ptr_alignment)]
    #[target_feature(enable = "sse4.2")]
    #[inline]
    unsafe fn load_from(ptr: *const u8) -> Self { panic!("STUB: not implemented") }

    #[target_feature(enable = "sse4.2")]
    #[inline]
    unsafe fn lookup_16(self, tbl: Self) -> Self { panic!("STUB: not implemented") }

    #[flexpect::e(clippy::cast_possible_wrap)]
    #[target_feature(enable = "sse4.2")]
    #[inline]
    unsafe fn splat(val: u8) -> Self { panic!("STUB: not implemented") }

    #[target_feature(enable = "sse4.2")]
    #[inline]
    unsafe fn splat0() -> Self { panic!("STUB: not implemented") }

    #[target_feature(enable = "sse4.2")]
    #[inline]
    unsafe fn or(self, b: Self) -> Self { panic!("STUB: not implemented") }

    #[target_feature(enable = "sse4.2")]
    #[inline]
    unsafe fn and(self, b: Self) -> Self { panic!("STUB: not implemented") }

    #[target_feature(enable = "sse4.2")]
    #[inline]
    unsafe fn xor(self, b: Self) -> Self { panic!("STUB: not implemented") }

    #[target_feature(enable = "sse4.2")]
    #[inline]
    unsafe fn saturating_sub(self, b: Self) -> Self { panic!("STUB: not implemented") }

    #[target_feature(enable = "sse4.2")]
    #[inline]
    unsafe fn shr4(self) -> Self { panic!("STUB: not implemented") }

    #[target_feature(enable = "sse4.2")]
    #[inline]
    unsafe fn prev1(self, prev: Self) -> Self { panic!("STUB: not implemented") }

    #[target_feature(enable = "sse4.2")]
    #[inline]
    unsafe fn prev2(self, prev: Self) -> Self { panic!("STUB: not implemented") }

    #[target_feature(enable = "sse4.2")]
    #[inline]
    unsafe fn prev3(self, prev: Self) -> Self { panic!("STUB: not implemented") }

    #[target_feature(enable = "sse4.2")]
    #[inline]
    unsafe fn any_bit_set(self) -> bool { panic!("STUB: not implemented") }

    #[target_feature(enable = "sse4.2")]
    #[inline]
    unsafe fn is_ascii(self) -> bool { panic!("STUB: not implemented") }
}

impl From<__m128i> for SimdU8Value {
    #[inline]
    fn from(val: __m128i) -> Self { panic!("STUB: not implemented") }
}

#[target_feature(enable = "sse4.2")]
#[inline]
unsafe fn simd_prefetch(ptr: *const u8) { panic!("STUB: not implemented") }

const PREFETCH: bool = false;
use crate::implementation::helpers::TempSimdChunkA16 as TempSimdChunk;
simd_input_128_bit!(#[target_feature(enable = "sse4.2")]);
algorithm_simd!(#[target_feature(enable = "sse4.2")]);
algorithm_simd_default_special_case_fns!(#[target_feature(enable = "sse4.2")]);
