
use core::arch::wasm32::{
    u8x16, u8x16_all_true, u8x16_lt, u8x16_shr, u8x16_shuffle, u8x16_splat, u8x16_sub_sat,
    u8x16_swizzle, v128, v128_and, v128_any_true, v128_or, v128_xor,
};

use crate::implementation::helpers::Utf8CheckAlgorithm;

type SimdU8Value = crate::implementation::helpers::SimdU8Value<v128>;

#[repr(C, align(16))]
struct AlignV128Array([u8; 16]);

impl SimdU8Value {
    #[inline]
    #[flexpect::e(clippy::too_many_arguments)]
    #[flexpect::e(clippy::cast_ptr_alignment)]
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
    #[flexpect::e(clippy::cast_ptr_alignment)]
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

impl From<v128> for SimdU8Value {
    #[inline]
    fn from(v: v128) -> Self { panic!("STUB: not implemented") }
}

#[inline]
const fn simd_prefetch(_ptr: *const u8) {
    
}

const PREFETCH: bool = false;
use crate::implementation::helpers::TempSimdChunkA16 as TempSimdChunk;
simd_input_128_bit!(#[target_feature(enable = "simd128")]);
algorithm_simd!(#[target_feature(enable = "simd128")]);
algorithm_simd_default_special_case_fns!(#[target_feature(enable = "simd128")]);
