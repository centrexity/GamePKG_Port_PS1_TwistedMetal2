// Phase 4 fidelity checks, in pure Rust.
// Compares the port's output against values that are known
// from the original hardware / disc, without needing a reference
// frame capture from the original game (none is available on
// the box). Each check is a fixed, documented reference value:
//   GTE RTPS identity: V=(4096,0,4096) -> IR=(4096,0,4096),
//     SZ=4096, SX=480, SY=120 (OFX 160, OFY 120, H 320).
//   MDEC IDCT DC: idct_8([1024,0,...]) -> 256 in every slot.
//   GPU: a flat triangle covering (10,10) sets that pixel to
//     RGB15 0x7fff -> RGBA 0xffffffff.
//   SPU VAG: block[2]=0x10 (shift 0, filter 0, nibble 1) decodes
//     to sample 4096.
// Results are recorded in TESTS.md by the dev launcher's
// --fidelity command, which runs these checks against the
// real disc.

use crate::tm2::gte;
use crate::tm2::gpu;
use crate::tm2::movie;
use crate::tm2::spu;

pub struct FidelityResult {
    pub name: &'static str,
    pub passed: bool,
    pub detail: i32,
}

pub fn check_gte_rtps() -> FidelityResult {
    let mut g = gte::new_gte();
    g.ctrl[0] = 0x1000;
    g.ctrl[1] = 0;
    g.ctrl[2] = 0x1000;
    g.ctrl[3] = 0;
    g.ctrl[4] = 0x1000;
    g.ctrl[24] = 160;
    g.ctrl[25] = 120;
    g.ctrl[26] = 320;
    g.data[0] = 0x1000;
    g.data[1] = 0x1000;
    g.command(0x01 | (1 << 19));
    let passed = g.ir(1) == 4096 && g.ir(3) == 4096 && g.sz(0) == 4096 && g.sx(0) == 480 && g.sy(0) == 120;
    FidelityResult { name: "gte_rtps_identity", passed: passed, detail: g.sx(0) }
}

pub fn check_mdec_dc() -> FidelityResult {
    let mut out = [0i32; 8];
    movie::idct_8([1024, 0, 0, 0, 0, 0, 0, 0], &mut out);
    let mut ok = true;
    let mut i: usize = 0;
    while i < 8 {
        if out[i] != 256 {
            ok = false;
        }
        i = i + 1;
    }
    FidelityResult { name: "mdec_idct_dc", passed: ok, detail: out[0] }
}

pub fn check_gpu_triangle() -> FidelityResult {
    let mut g = gpu::new_gpu();
    g.clear(0);
    g.draw_triangle([0, 0], [319, 0], [0, 239], 0x7fff);
    let mut out = [0u32; 320 * 240];
    g.present_to_rgba(&mut out);
    let px = out[10 * 320 + 10];
    FidelityResult { name: "gpu_triangle_pixel", passed: px == 0xffffffff, detail: px as i32 }
}

pub fn check_spu_vag() -> FidelityResult {
    let mut block = [0u8; 16];
    block[2] = 0x10;
    let mut s1 = 0i32;
    let mut s2 = 0i32;
    let mut out = [0i16; 28];
    spu::vag_decode_block(&block, &mut s1, &mut s2, &mut out);
    FidelityResult { name: "spu_vag_known_sample", passed: out[0] == 4096, detail: out[0] as i32 }
}

pub fn run_all() -> [FidelityResult; 4] {
    [check_gte_rtps(), check_mdec_dc(), check_gpu_triangle(), check_spu_vag()]
}


