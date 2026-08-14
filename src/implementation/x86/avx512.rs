
#[cfg(target_arch = "x86")]
use core::arch::x86::{
    __m512i, _mm512_alignr_epi8, _mm512_loadu_si512, _mm512_maskz_loadu_epi8, _mm512_movepi8_mask,
    _mm512_or_si512, _mm512_permutex2var_epi64, _mm512_permutexvar_epi8, _mm512_set1_epi8,
    _mm512_set_epi64, _mm512_set_epi8, _mm512_setzero_si512, _mm512_srli_epi16, _mm512_subs_epu8,
    _mm512_ternarylogic_epi32, _mm512_test_epi8_mask, _mm_prefetch, _MM_HINT_T0,
};

#[cfg(target_arch = "x86_64")]
use core::arch::x86_64::{
    __m512i, _mm512_alignr_epi8, _mm512_loadu_si512, _mm512_maskz_loadu_epi8, _mm512_movepi8_mask,
    _mm512_or_si512, _mm512_permutex2var_epi64, _mm512_permutexvar_epi8, _mm512_set1_epi8,
    _mm512_set_epi64, _mm512_set_epi8, _mm512_setzero_si512, _mm512_srli_epi16, _mm512_subs_epu8,
    _mm512_ternarylogic_epi32, _mm512_test_epi8_mask, _mm_prefetch, _MM_HINT_T0,
};

use crate::implementation::helpers::Utf8CheckAlgorithm;

type SimdU8Value = crate::implementation::helpers::SimdU8Value<__m512i>;

impl SimdU8Value {
    #[flexpect::e(clippy::cast_possible_wrap)]
    #[flexpect::e(clippy::too_many_arguments)]
    #[target_feature(enable = "avx512f,avx512bw,avx512vbmi")]
    #[inline]
    unsafe fn from_32_cut_off_leading(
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
    #[target_feature(enable = "avx512f,avx512bw,avx512vbmi")]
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
    #[target_feature(enable = "avx512f,avx512bw,avx512vbmi")]
    #[inline]
    unsafe fn load_from(ptr: *const u8) -> Self { panic!("STUB: not implemented") }

    #[target_feature(enable = "avx512f,avx512bw,avx512vbmi")]
    #[inline]
    unsafe fn load_from_partial(ptr: *const u8, len: usize) -> Self { panic!("STUB: not implemented") }

    #[target_feature(enable = "avx512f,avx512bw,avx512vbmi")]
    #[inline]
    unsafe fn lookup_16(self, tbl: Self) -> Self { panic!("STUB: not implemented") }

    #[flexpect::e(clippy::cast_possible_wrap)]
    #[target_feature(enable = "avx512f,avx512bw,avx512vbmi")]
    #[inline]
    unsafe fn splat(val: u8) -> Self { panic!("STUB: not implemented") }

    #[target_feature(enable = "avx512f,avx512bw,avx512vbmi")]
    #[inline]
    unsafe fn splat0() -> Self { panic!("STUB: not implemented") }

    #[target_feature(enable = "avx512f,avx512bw,avx512vbmi")]
    #[inline]
    unsafe fn or(self, b: Self) -> Self { panic!("STUB: not implemented") }

    #[target_feature(enable = "avx512f,avx512bw,avx512vbmi")]
    #[inline]
    unsafe fn saturating_sub(self, b: Self) -> Self { panic!("STUB: not implemented") }

    #[target_feature(enable = "avx512f,avx512bw,avx512vbmi")]
    #[inline]
    unsafe fn and3(self, b: Self, c: Self) -> Self { panic!("STUB: not implemented") }

    #[target_feature(enable = "avx512f,avx512bw,avx512vbmi")]
    #[inline]
    unsafe fn or_and(self, b: Self, c: Self) -> Self { panic!("STUB: not implemented") }

    #[target_feature(enable = "avx512f,avx512bw,avx512vbmi")]
    #[inline]
    unsafe fn xor_or(self, b: Self, c: Self) -> Self { panic!("STUB: not implemented") }

    #[target_feature(enable = "avx512f,avx512bw,avx512vbmi")]
    #[inline]
    unsafe fn shr4_dirty(self) -> Self { panic!("STUB: not implemented") }

    #[target_feature(enable = "avx512f,avx512bw,avx512vbmi")]
    #[inline]
    unsafe fn prev1(self, prev: Self) -> Self { panic!("STUB: not implemented") }
    
    #[target_feature(enable = "avx512f,avx512bw,avx512vbmi")]
    #[inline]
    unsafe fn prev2(self, prev: Self) -> Self { panic!("STUB: not implemented") }

    #[target_feature(enable = "avx512f,avx512bw,avx512vbmi")]
    #[inline]
    unsafe fn prev3(self, prev: Self) -> Self { panic!("STUB: not implemented") }

    #[target_feature(enable = "avx512f,avx512bw,avx512vbmi")]
    #[inline]
    unsafe fn any_bit_set(self) -> bool { panic!("STUB: not implemented") }

    #[target_feature(enable = "avx512f,avx512bw,avx512vbmi")]
    #[inline]
    unsafe fn is_ascii(self) -> bool { panic!("STUB: not implemented") }
}

impl From<__m512i> for SimdU8Value {
    #[inline]
    fn from(val: __m512i) -> Self { panic!("STUB: not implemented") }
}

impl Utf8CheckAlgorithm<SimdU8Value> {
    #[target_feature(enable = "avx512f,avx512bw,avx512vbmi")]
    #[inline]
    unsafe fn check_special_cases(input: SimdU8Value, prev1: SimdU8Value) -> SimdU8Value { panic!("STUB: not implemented") }

    #[target_feature(enable = "avx512f,avx512bw,avx512vbmi")]
    #[inline]
    unsafe fn check_multibyte_lengths(
        input: SimdU8Value,
        prev: SimdU8Value,
        special_cases: SimdU8Value,
        error: SimdU8Value,
    ) -> SimdU8Value { panic!("STUB: not implemented") }
}

#[target_feature(enable = "avx512f,avx512bw,avx512vbmi")]
#[inline]
unsafe fn simd_prefetch(ptr: *const u8) { panic!("STUB: not implemented") }

const PREFETCH: bool = true;
#[cfg(feature = "public_imp")]
use crate::implementation::helpers::TempSimdChunkA64 as TempSimdChunk;
simd_input_512_bit!(#[target_feature(enable = "avx512f,avx512bw,avx512vbmi")]);
algorithm_simd!(#[target_feature(enable = "avx512f,avx512bw,avx512vbmi")]);
