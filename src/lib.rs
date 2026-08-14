#![warn(unused_extern_crates)]
#![warn(
    clippy::all,
    clippy::unwrap_used,
    clippy::unnecessary_unwrap,
    clippy::pedantic,
    clippy::nursery
)]
#![allow(clippy::redundant_pub_crate)] 
#![allow(clippy::missing_const_for_fn)] 
#![deny(missing_docs)]
#![cfg_attr(not(feature = "std"), no_std)]
#![cfg_attr(docsrs, feature(doc_cfg))]
#![cfg_attr(
    all(target_arch = "aarch64", feature = "aarch64_neon_prefetch"),
    feature(stdarch_aarch64_prefetch)
)]
#![cfg_attr(feature = "portable_public_imp", feature(portable_simd))]
#![cfg_attr(
    all(
        target_arch = "arm",
        target_feature = "v7",
        target_endian = "little",
        not(target_feature = "neon"),
        feature = "armv7_neon",
        feature = "std"
    ),
    feature(stdarch_arm_feature_detection)
)]
#![cfg_attr(
    all(
        target_arch = "arm",
        target_feature = "v7",
        target_endian = "little",
        feature = "armv7_neon",
        any(feature = "std", feature = "public_imp", target_feature = "neon")
    ),
    feature(stdarch_arm_neon_intrinsics)
)]
#![cfg_attr(
    all(
        target_arch = "arm",
        target_feature = "v7",
        target_endian = "little",
        feature = "armv7_neon",
        any(feature = "std", feature = "public_imp", target_feature = "neon")
    ),
    feature(arm_target_feature)
)]

pub mod basic;
pub mod compat;
mod implementation;
