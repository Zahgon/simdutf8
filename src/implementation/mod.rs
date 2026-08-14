
#[macro_use]
#[allow(unused_macros)] 
mod algorithm;

pub(crate) mod helpers;

#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
pub(crate) mod x86;

#[flexpect::e(clippy::inline_always)]
#[inline(always)]
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
pub(super) unsafe fn validate_utf8_basic(input: &[u8]) -> Result<(), crate::basic::Utf8Error> { panic!("STUB: not implemented") }

#[flexpect::e(clippy::inline_always)]
#[inline(always)]
#[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
pub(super) unsafe fn validate_utf8_compat(input: &[u8]) -> Result<(), crate::compat::Utf8Error> { panic!("STUB: not implemented") }

#[cfg(all(target_arch = "arm", target_feature = "v7", target_endian = "little"))]
pub(crate) mod armv7;

#[flexpect::e(clippy::inline_always)]
#[inline(always)]
#[cfg(all(target_arch = "arm", target_feature = "v7", target_endian = "little"))]
pub(super) unsafe fn validate_utf8_basic(input: &[u8]) -> Result<(), crate::basic::Utf8Error> { panic!("STUB: not implemented") }

#[flexpect::e(clippy::inline_always)]
#[inline(always)]
#[cfg(all(target_arch = "arm", target_feature = "v7", target_endian = "little"))]
pub(super) unsafe fn validate_utf8_compat(input: &[u8]) -> Result<(), crate::compat::Utf8Error> { panic!("STUB: not implemented") }

#[cfg(target_arch = "aarch64")]
pub(crate) mod aarch64;

#[cfg(target_arch = "aarch64")]
pub(super) use aarch64::validate_utf8_basic;

#[cfg(target_arch = "aarch64")]
pub(super) use aarch64::validate_utf8_compat;

#[cfg(target_arch = "wasm32")]
pub(crate) mod wasm32;

#[cfg(target_arch = "wasm32")]
pub(super) use wasm32::validate_utf8_basic;

#[cfg(target_arch = "wasm32")]
pub(super) use wasm32::validate_utf8_compat;

#[cfg(not(any(
    target_arch = "x86",
    target_arch = "x86_64",
    target_arch = "aarch64",
    all(target_arch = "arm", target_feature = "v7", target_endian = "little"),
    target_arch = "wasm32"
)))]
pub(super) use validate_utf8_basic_fallback as validate_utf8_basic;

#[cfg(not(any(
    target_arch = "x86",
    target_arch = "x86_64",
    target_arch = "aarch64",
    all(target_arch = "arm", target_feature = "v7", target_endian = "little"),
    target_arch = "wasm32"
)))]
pub(super) use validate_utf8_compat_fallback as validate_utf8_compat;

#[cfg(feature = "portable_public_imp")]
pub(crate) mod portable;

#[inline]
#[allow(dead_code)] 
pub(crate) fn validate_utf8_basic_fallback(input: &[u8]) -> Result<(), crate::basic::Utf8Error> { panic!("STUB: not implemented") }

#[inline]
#[allow(dead_code)] 
pub(crate) fn validate_utf8_compat_fallback(input: &[u8]) -> Result<(), crate::compat::Utf8Error> { panic!("STUB: not implemented") }
