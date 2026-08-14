
use core::fmt::Display;
use core::fmt::Formatter;

use core::str::{from_utf8_unchecked, from_utf8_unchecked_mut};

use crate::implementation::validate_utf8_compat;

#[derive(Copy, Eq, PartialEq, Clone, Debug)]
pub struct Utf8Error {
    pub(crate) valid_up_to: usize,
    pub(crate) error_len: Option<u8>,
}

impl Utf8Error {
    
    #[inline]
    #[must_use]
    pub fn valid_up_to(&self) -> usize { panic!("STUB: not implemented") }

    #[inline]
    #[must_use]
    pub fn error_len(&self) -> Option<usize> { panic!("STUB: not implemented") }
}

impl Display for Utf8Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result { panic!("STUB: not implemented") }
}

#[cfg(feature = "std")]
impl std::error::Error for Utf8Error {}

#[inline]
pub fn from_utf8(input: &[u8]) -> Result<&str, Utf8Error> { panic!("STUB: not implemented") }

#[inline]
pub fn from_utf8_mut(input: &mut [u8]) -> Result<&mut str, Utf8Error> { panic!("STUB: not implemented") }

#[cfg(feature = "public_imp")]
pub mod imp {
    
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    pub mod x86 {
        
        #[cfg(avx512_stable)]
        pub mod avx512 {
            pub use crate::implementation::x86::avx512::validate_utf8_compat as validate_utf8;
        }
        
        pub mod avx2 {
            pub use crate::implementation::x86::avx2::validate_utf8_compat as validate_utf8;
        }
        
        pub mod sse42 {
            pub use crate::implementation::x86::sse42::validate_utf8_compat as validate_utf8;
        }
    }

    #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
    pub mod aarch64 {
        
        pub mod neon {
            pub use crate::implementation::aarch64::neon::validate_utf8_compat as validate_utf8;
        }
    }

    #[cfg(all(
        target_arch = "arm",
        target_feature = "v7",
        target_endian = "little",
        feature = "armv7_neon",
    ))]
    pub mod armv7 {
        
        pub mod neon {
            pub use crate::implementation::armv7::neon::validate_utf8_compat as validate_utf8;
        }
    }

    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    pub mod wasm32 {
        
        pub mod simd128 {
            pub use crate::implementation::wasm32::simd128::validate_utf8_compat as validate_utf8;
        }
    }

    #[cfg(feature = "portable_public_imp")]
    pub mod portable {
        
        pub mod simd128 {
            pub use crate::implementation::portable::simd128::validate_utf8_compat as validate_utf8;
        }

        pub mod simd256 {
            pub use crate::implementation::portable::simd256::validate_utf8_compat as validate_utf8;
        }
    }
}
