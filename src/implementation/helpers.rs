use core::hint::unreachable_unchecked;

type Utf8ErrorCompat = crate::compat::Utf8Error;

#[inline]
#[flexpect::e(clippy::cast_possible_truncation)]
pub(crate) unsafe fn validate_utf8_at_offset(
    input: &[u8],
    offset: usize,
) -> Result<(), Utf8ErrorCompat> { panic!("STUB: not implemented") }

#[inline]
unsafe fn unwrap_err_unchecked<O, E>(r: Result<O, E>) -> E { panic!("STUB: not implemented") }

#[cold]
#[allow(dead_code)] 
pub(crate) fn get_compat_error(input: &[u8], failing_block_pos: usize) -> Utf8ErrorCompat { panic!("STUB: not implemented") }

#[allow(dead_code)] 
#[inline(always)] 
pub(crate) unsafe fn memcpy_unaligned_nonoverlapping_inline_opt_lt_64(
    mut src: *const u8,
    mut dest: *mut u8,
    mut len: usize,
) { panic!("STUB: not implemented") }

pub(crate) const SIMD_CHUNK_SIZE: usize = 64;

#[repr(C, align(32))]
#[allow(dead_code)] 
pub(crate) struct Utf8CheckAlgorithm<T> {
    pub(crate) prev: T,
    pub(crate) incomplete: T,
    pub(crate) error: T,
}

#[repr(C, align(16))]
#[allow(dead_code)] 
pub(crate) struct TempSimdChunkA16(pub(crate) [u8; SIMD_CHUNK_SIZE]);

#[allow(dead_code)] 
impl TempSimdChunkA16 {
    #[flexpect::e(clippy::inline_always)]
    #[inline(always)] 
    pub(crate) const fn new() -> Self {
        Self([0; SIMD_CHUNK_SIZE])
    }
}

#[repr(C, align(32))]
#[allow(dead_code)] 
pub(crate) struct TempSimdChunkA32(pub(crate) [u8; SIMD_CHUNK_SIZE]);

#[repr(C, align(64))]
#[allow(dead_code)] 
pub(crate) struct TempSimdChunkA64(pub(crate) [u8; SIMD_CHUNK_SIZE]);

#[allow(dead_code)] 
impl TempSimdChunkA32 {
    #[flexpect::e(clippy::inline_always)]
    #[inline(always)] 
    pub(crate) const fn new() -> Self {
        Self([0; SIMD_CHUNK_SIZE])
    }
}

#[allow(dead_code)] 
impl TempSimdChunkA64 {
    #[flexpect::e(clippy::inline_always)]
    #[inline(always)] 
    pub(crate) const fn new() -> Self {
        Self([0; SIMD_CHUNK_SIZE])
    }
}

#[derive(Clone, Copy)]
#[allow(dead_code)] 
pub(crate) struct SimdU8Value<T>(pub(crate) T)
where
    T: Copy;
