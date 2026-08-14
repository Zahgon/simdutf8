#[cfg(all(
    feature = "armv7_neon",
    any(feature = "std", feature = "public_imp", target_feature = "neon")
))]
pub(crate) mod neon;

#[cfg(all(feature = "armv7_neon", feature = "std", not(target_feature = "neon")))]
#[inline]
pub(crate) unsafe fn validate_utf8_basic(
    input: &[u8],
) -> core::result::Result<(), crate::basic::Utf8Error> { panic!("STUB: not implemented") }

#[cfg(all(feature = "armv7_neon", target_feature = "neon"))]
#[inline]
pub(crate) unsafe fn validate_utf8_basic(
    input: &[u8],
) -> core::result::Result<(), crate::basic::Utf8Error> { panic!("STUB: not implemented") }

#[cfg(all(feature = "armv7_neon", target_feature = "neon"))]
#[inline(never)]
unsafe fn validate_utf8_basic_neon(
    input: &[u8],
) -> core::result::Result<(), crate::basic::Utf8Error> { panic!("STUB: not implemented") }

#[cfg(any(
    not(feature = "armv7_neon"),
    all(not(feature = "std"), not(target_feature = "neon"))
))]
pub(crate) use super::validate_utf8_basic_fallback as validate_utf8_basic;

#[cfg(all(feature = "armv7_neon", feature = "std", not(target_feature = "neon")))]
#[inline]
pub(crate) unsafe fn validate_utf8_compat(
    input: &[u8],
) -> core::result::Result<(), crate::compat::Utf8Error> { panic!("STUB: not implemented") }

#[cfg(all(feature = "armv7_neon", target_feature = "neon"))]
#[inline]
pub(crate) unsafe fn validate_utf8_compat(
    input: &[u8],
) -> core::result::Result<(), crate::compat::Utf8Error> { panic!("STUB: not implemented") }

#[cfg(all(feature = "armv7_neon", target_feature = "neon"))]
#[inline(never)]
unsafe fn validate_utf8_compat_neon(
    input: &[u8],
) -> core::result::Result<(), crate::compat::Utf8Error> { panic!("STUB: not implemented") }

#[cfg(any(
    not(feature = "armv7_neon"),
    all(not(feature = "std"), not(target_feature = "neon"))
))]
pub(crate) use super::validate_utf8_compat_fallback as validate_utf8_compat;
