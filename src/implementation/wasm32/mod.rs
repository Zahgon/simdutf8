#[cfg(target_feature = "simd128")]
pub(crate) mod simd128;

#[inline]
#[cfg(target_feature = "simd128")]
pub(crate) unsafe fn validate_utf8_basic(input: &[u8]) -> Result<(), crate::basic::Utf8Error> { panic!("STUB: not implemented") }

#[inline(never)]
#[cfg(target_feature = "simd128")]
unsafe fn validate_utf8_basic_simd128(input: &[u8]) -> Result<(), crate::basic::Utf8Error> { panic!("STUB: not implemented") }

#[cfg(not(target_feature = "simd128"))]
pub(crate) use super::validate_utf8_basic_fallback as validate_utf8_basic;

#[inline]
#[cfg(target_feature = "simd128")]
pub(crate) unsafe fn validate_utf8_compat(input: &[u8]) -> Result<(), crate::compat::Utf8Error> { panic!("STUB: not implemented") }

#[inline(never)]
#[cfg(target_feature = "simd128")]
unsafe fn validate_utf8_compat_simd128(input: &[u8]) -> Result<(), crate::compat::Utf8Error> { panic!("STUB: not implemented") }

#[cfg(not(target_feature = "simd128"))]
pub(crate) use super::validate_utf8_compat_fallback as validate_utf8_compat;
