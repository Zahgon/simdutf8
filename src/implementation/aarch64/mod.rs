#[cfg(target_feature = "neon")]
pub(crate) mod neon;

#[inline]
#[cfg(target_feature = "neon")]
pub(crate) unsafe fn validate_utf8_basic(input: &[u8]) -> Result<(), crate::basic::Utf8Error> { panic!("STUB: not implemented") }

#[inline(never)]
#[cfg(target_feature = "neon")]
unsafe fn validate_utf8_basic_neon(input: &[u8]) -> Result<(), crate::basic::Utf8Error> { panic!("STUB: not implemented") }

#[cfg(not(target_feature = "neon"))]
pub(crate) use super::validate_utf8_basic_fallback as validate_utf8_basic;

#[inline]
#[cfg(target_feature = "neon")]
pub(crate) unsafe fn validate_utf8_compat(input: &[u8]) -> Result<(), crate::compat::Utf8Error> { panic!("STUB: not implemented") }

#[inline(never)]
#[cfg(target_feature = "neon")]
unsafe fn validate_utf8_compat_neon(input: &[u8]) -> Result<(), crate::compat::Utf8Error> { panic!("STUB: not implemented") }

#[cfg(not(target_feature = "neon"))]
pub(crate) use super::validate_utf8_compat_fallback as validate_utf8_compat;
