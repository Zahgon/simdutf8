#[cfg(all(
    avx512_stable,
    any(
    feature = "public_imp",
    
    feature = "std",
    all(
        target_feature = "avx512f",
        target_feature = "avx512bw",
        target_feature = "avx512vbmi",
        target_feature = "avx512vbmi2"
    )
)))]
pub(crate) mod avx512;

#[cfg(any(
    feature = "public_imp",
    
    all(
        feature = "std",
        not(all(
            avx512_stable,
            target_feature = "avx512f",
            target_feature = "avx512bw",
            target_feature = "avx512vbmi",
            target_feature = "avx512vbmi2"
        ))
    ),
    
    all(
        not(feature = "std"),
        not(all(
            avx512_stable,
            target_feature = "avx512f",
            target_feature = "avx512bw",
            target_feature = "avx512vbmi",
            target_feature = "avx512vbmi2"
        )),
        target_feature = "avx2"
    )
))]
pub(crate) mod avx2;

#[cfg(any(
    feature = "public_imp",
    
    all(
        feature = "std",
            not(any(all(
                avx512_stable,
                target_feature = "avx512f",
                target_feature = "avx512bw",
                target_feature = "avx512vbmi",
                target_feature = "avx512vbmi2"
            ),all(not(avx512_stable), target_feature = "avx2"))),
    ),
    
    all(
        not(feature = "std"),
        not(all(
            avx512_stable,
            target_feature = "avx512f",
            target_feature = "avx512bw",
            target_feature = "avx512vbmi",
            target_feature = "avx512vbmi2"
        )),
        not(target_feature = "avx2"),
        target_feature = "sse4.2"
    )
))]
pub(crate) mod sse42;

#[cfg(all(
    feature = "std",
    not(all(
        avx512_stable,
        target_feature = "avx512f",
        target_feature = "avx512bw",
        target_feature = "avx512vbmi",
        target_feature = "avx512vbmi2"
    )),
    not(all(not(avx512_stable), target_feature = "avx2"))
))]
#[inline]
pub(crate) unsafe fn validate_utf8_basic(
    input: &[u8],
) -> core::result::Result<(), crate::basic::Utf8Error> { panic!("STUB: not implemented") }

#[cfg(all(
    avx512_stable,
    target_feature = "avx512f",
    target_feature = "avx512bw",
    target_feature = "avx512vbmi",
    target_feature = "avx512vbmi2"
))]
#[inline]
pub(crate) unsafe fn validate_utf8_basic(
    input: &[u8],
) -> core::result::Result<(), crate::basic::Utf8Error> { panic!("STUB: not implemented") }

#[cfg(all(
    avx512_stable,
    target_feature = "avx512f",
    target_feature = "avx512bw",
    target_feature = "avx512vbmi",
    target_feature = "avx512vbmi2"
))]
#[inline(never)]
unsafe fn validate_utf8_basic_avx512(
    input: &[u8],
) -> core::result::Result<(), crate::basic::Utf8Error> { panic!("STUB: not implemented") }

#[cfg(any(
    all(
        not(feature = "std"),
        not(all(
            avx512_stable,
            target_feature = "avx512f",
            target_feature = "avx512bw",
            target_feature = "avx512vbmi",
            target_feature = "avx512vbmi2"
        )),
        target_feature = "avx2"
    ),
    all(target_feature = "avx2", feature = "std", not(avx512_stable))
))]
#[inline]
pub(crate) unsafe fn validate_utf8_basic(
    input: &[u8],
) -> core::result::Result<(), crate::basic::Utf8Error> { panic!("STUB: not implemented") }

#[cfg(any(
    all(
        not(feature = "std"),
        not(all(
            avx512_stable,
            target_feature = "avx512f",
            target_feature = "avx512bw",
            target_feature = "avx512vbmi",
            target_feature = "avx512vbmi2"
        )),
        target_feature = "avx2"
    ),
    all(target_feature = "avx2", feature = "std", not(avx512_stable))
))]
#[inline(never)]
unsafe fn validate_utf8_basic_avx2(
    input: &[u8],
) -> core::result::Result<(), crate::basic::Utf8Error> { panic!("STUB: not implemented") }

#[cfg(all(
    not(feature = "std"),
    not(all(
        avx512_stable,
        target_feature = "avx512f",
        target_feature = "avx512bw",
        target_feature = "avx512vbmi",
        target_feature = "avx512vbmi2"
    )),
    not(target_feature = "avx2"),
    target_feature = "sse4.2"
))]
#[inline]
pub(crate) unsafe fn validate_utf8_basic(
    input: &[u8],
) -> core::result::Result<(), crate::basic::Utf8Error> { panic!("STUB: not implemented") }

#[cfg(all(
    not(feature = "std"),
    not(all(
        avx512_stable,
        target_feature = "avx512f",
        target_feature = "avx512bw",
        target_feature = "avx512vbmi",
        target_feature = "avx512vbmi2"
    )),
    not(target_feature = "avx2"),
    target_feature = "sse4.2"
))]
#[inline(never)]
unsafe fn validate_utf8_basic_sse42(
    input: &[u8],
) -> core::result::Result<(), crate::basic::Utf8Error> { panic!("STUB: not implemented") }

#[cfg(all(
    not(feature = "std"),
    not(all(
        avx512_stable,
        target_feature = "avx512f",
        target_feature = "avx512bw",
        target_feature = "avx512vbmi",
        target_feature = "avx512vbmi2"
    )),
    not(target_feature = "avx2"),
    not(target_feature = "sse4.2")
))]
pub(crate) use super::validate_utf8_basic_fallback as validate_utf8_basic;

#[cfg(all(
    feature = "std",
    not(all(
        avx512_stable,
        target_feature = "avx512f",
        target_feature = "avx512bw",
        target_feature = "avx512vbmi",
        target_feature = "avx512vbmi2"
    )),
    not(all(not(avx512_stable), target_feature = "avx2"))
))]
#[inline]
pub(crate) unsafe fn validate_utf8_compat(
    input: &[u8],
) -> core::result::Result<(), crate::compat::Utf8Error> { panic!("STUB: not implemented") }

#[cfg(all(
    avx512_stable,
    target_feature = "avx512f",
    target_feature = "avx512bw",
    target_feature = "avx512vbmi",
    target_feature = "avx512vbmi2"
))]
#[inline]
pub(crate) unsafe fn validate_utf8_compat(
    input: &[u8],
) -> core::result::Result<(), crate::compat::Utf8Error> { panic!("STUB: not implemented") }

#[cfg(all(
    avx512_stable,
    target_feature = "avx512f",
    target_feature = "avx512bw",
    target_feature = "avx512vbmi",
    target_feature = "avx512vbmi2"
))]
#[inline(never)]
unsafe fn validate_utf8_compat_avx512(
    input: &[u8],
) -> core::result::Result<(), crate::compat::Utf8Error> { panic!("STUB: not implemented") }

#[cfg(any(
    all(
        not(feature = "std"),
        not(all(
            avx512_stable,
            target_feature = "avx512f",
            target_feature = "avx512bw",
            target_feature = "avx512vbmi",
            target_feature = "avx512vbmi2"
        )),
        target_feature = "avx2"
    ),
    all(target_feature = "avx2", feature = "std", not(avx512_stable))
))]
#[inline]
pub(crate) unsafe fn validate_utf8_compat(
    input: &[u8],
) -> core::result::Result<(), crate::compat::Utf8Error> { panic!("STUB: not implemented") }

#[cfg(any(
    all(
        not(feature = "std"),
        not(all(
            avx512_stable,
            target_feature = "avx512f",
            target_feature = "avx512bw",
            target_feature = "avx512vbmi",
            target_feature = "avx512vbmi2"
        )),
        target_feature = "avx2"
    ),
    all(target_feature = "avx2", feature = "std", not(avx512_stable))
))]
#[inline(never)]
unsafe fn validate_utf8_compat_avx2(
    input: &[u8],
) -> core::result::Result<(), crate::compat::Utf8Error> { panic!("STUB: not implemented") }

#[cfg(all(
    not(feature = "std"),
    not(all(
        avx512_stable,
        target_feature = "avx512f",
        target_feature = "avx512bw",
        target_feature = "avx512vbmi",
        target_feature = "avx512vbmi2"
    )),
    not(target_feature = "avx2"),
    target_feature = "sse4.2"
))]
#[inline]
pub(crate) unsafe fn validate_utf8_compat(
    input: &[u8],
) -> core::result::Result<(), crate::compat::Utf8Error> { panic!("STUB: not implemented") }

#[cfg(all(
    not(feature = "std"),
    not(all(
        avx512_stable,
        target_feature = "avx512f",
        target_feature = "avx512bw",
        target_feature = "avx512vbmi",
        target_feature = "avx512vbmi2"
    )),
    not(target_feature = "avx2"),
    target_feature = "sse4.2"
))]
#[inline(never)]
pub(crate) unsafe fn validate_utf8_compat_sse42(
    input: &[u8],
) -> core::result::Result<(), crate::compat::Utf8Error> { panic!("STUB: not implemented") }

#[cfg(all(
    not(feature = "std"),
    not(all(
        avx512_stable,
        target_feature = "avx512f",
        target_feature = "avx512bw",
        target_feature = "avx512vbmi",
        target_feature = "avx512vbmi2"
    )),
    not(target_feature = "avx2"),
    not(target_feature = "sse4.2")
))]
pub(crate) use super::validate_utf8_compat_fallback as validate_utf8_compat;
