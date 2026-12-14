// SIMD, through the GamePKG compatibility layer only.
// Guest source must NOT use std::arch intrinsics, CPUID, runtime
// dispatch tables, target_arch tokens or architecture-specific
// intrinsics. The host selects SSE2 and AVX2 on x86, NEON on AArch64
// and a fixed scalar fallback elsewhere, at compile time inside the
// GamePKG layer. See vendor/GamePKG/docs/PORT_SERVICES.md.
// These wrappers call the GamePKG simd helpers. The local shim
// implements them in scalar Rust. The host implementation is the
// accelerated one. Reductions use a fixed lane order.

use crate::gamepkg;

pub fn add_f32x4(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    gamepkg::simd_f32x4_add(a, b)
}

pub fn mul_f32x4(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    gamepkg::simd_f32x4_mul(a, b)
}

pub fn dot_f32x4(a: [f32; 4], b: [f32; 4]) -> f32 {
    gamepkg::simd_f32x4_dot(a, b)
}

pub fn sum_f32x4(v: [f32; 4]) -> f32 {
    gamepkg::simd_f32x4_sum(v)
}

pub fn add_u32x4(a: [u32; 4], b: [u32; 4]) -> [u32; 4] {
    gamepkg::simd_u32x4_add(a, b)
}

// Scalar fallback, used only where a GamePKG simd helper does not
// exist for an operation. It is plain Rust, no intrinsics, and it is
// the same on every architecture.
pub fn scalar_add_f32x4(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}
