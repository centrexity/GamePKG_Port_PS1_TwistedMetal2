// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800E6D5C {
        if v_pc >= 0x800E622C && v_pc <= 0x800E632C { f_800e622c(p); return; }
        if v_pc >= 0x800E6338 && v_pc <= 0x800E6434 { f_800e6338(p); return; }
        if v_pc >= 0x800E644C && v_pc <= 0x800E6520 { f_800e644c(p); return; }
        if v_pc >= 0x800E6538 && v_pc <= 0x800E66DC { f_800e6538(p); return; }
        if v_pc >= 0x800E6708 && v_pc <= 0x800E68EC { f_800e6708(p); return; }
        if v_pc >= 0x800E6904 && v_pc <= 0x800E6A98 { f_800e6904(p); return; }
        if v_pc >= 0x800E6AC0 && v_pc <= 0x800E6C08 { f_800e6ac0(p); return; }
        if v_pc >= 0x800E6C18 && v_pc <= 0x800E6D14 { f_800e6c18(p); return; }
    } else {
        if v_pc >= 0x800E6D5C && v_pc <= 0x800E6EB0 { f_800e6d5c(p); return; }
        if v_pc >= 0x800E6EB8 && v_pc <= 0x800E7000 { f_800e6eb8(p); return; }
        if v_pc >= 0x800E7020 && v_pc <= 0x800E711C { f_800e7020(p); return; }
        if v_pc >= 0x800E7120 && v_pc <= 0x800E723C { f_800e7120(p); return; }
        if v_pc >= 0x800E7244 && v_pc <= 0x800E7380 { f_800e7244(p); return; }
        if v_pc >= 0x800E73A0 && v_pc <= 0x800E74CC { f_800e73a0(p); return; }
        if v_pc >= 0x800E74D4 && v_pc <= 0x800E7680 { f_800e74d4(p); return; }
        if v_pc >= 0x800E7688 && v_pc <= 0x800E77CC { f_800e7688(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_800e622c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E622C => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[16] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E6244 } else { 0x800E6238 };
            }
            0x800E6238 => {
                p.cycles += 2;
                let b_taken = p.r[20] != p.r[1];
                p.pc = if b_taken { 0x800E6244 } else { 0x800E6240 };
            }
            0x800E6240 => {
                p.cycles += 1;
                p.on_break(0x800E6240);
                return;
            }
            0x800E6244 => {
                p.cycles += 8;
                p.r[16] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[16], p.r[2]);
                p.r[3] = p.lo;
                p.r[2] = if (p.r[17] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E62B8 } else { 0x800E6264 };
            }
            0x800E6264 => {
                p.cycles += 2;
                p.r[31] = 0x800E626C;
                p.pc = 0x8015531C;
                return;
            }
            0x800E626C => {
                p.cycles += 2;
                p.r[31] = 0x800E6274;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8015531C;
                return;
            }
            0x800E6274 => {
                p.cycles += 5;
                p.r[16] = p.r[16] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.op_div(p.r[20], p.r[16]);
                let b_taken = p.r[16] != 0u32;
                p.pc = if b_taken { 0x800E628C } else { 0x800E6288 };
            }
            0x800E6288 => {
                p.cycles += 1;
                p.on_break(0x800E6288);
                return;
            }
            0x800E628C => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[16] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E62A4 } else { 0x800E6298 };
            }
            0x800E6298 => {
                p.cycles += 2;
                let b_taken = p.r[20] != p.r[1];
                p.pc = if b_taken { 0x800E62A4 } else { 0x800E62A0 };
            }
            0x800E62A0 => {
                p.cycles += 1;
                p.on_break(0x800E62A0);
                return;
            }
            0x800E62A4 => {
                p.cycles += 5;
                p.r[16] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[16], p.r[2]);
                p.r[17] = p.lo;
                p.pc = 0x800E62B8;
            }
            0x800E62B8 => {
                p.cycles += 5;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[2] = if p.r[8] < 0x0000000E { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[8] << 2;
                p.pc = if b_taken { 0x800E6538 } else { 0x800E62CC };
                if b_taken { return; }
            }
            0x800E62CC => {
                p.cycles += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFEB40));
                                let j_tgt = p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x800E62E4 => {
                p.cycles += 7;
                p.r[2] = 0x55550000;
                p.r[2] = p.r[2] | 0x5556;
                p.op_mult(p.r[17], p.r[2]);
                p.r[2] = ((p.r[17] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[17] = p.r[8].wrapping_sub(p.r[2]);
                p.pc = 0x800E6538;
                return;
            }
            0x800E6300 => {
                p.cycles += 2;
                p.r[31] = 0x800E6308;
                p.pc = 0x8015531C;
                return;
            }
            0x800E6308 => {
                p.cycles += 2;
                p.r[31] = 0x800E6310;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8015531C;
                return;
            }
            0x800E6310 => {
                p.cycles += 6;
                p.r[16] = p.r[16] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.r[3] = 0u32 | 0x60;
                p.op_div(p.r[3], p.r[16]);
                let b_taken = p.r[16] != 0u32;
                p.pc = if b_taken { 0x800E632C } else { 0x800E6328 };
            }
            0x800E6328 => {
                p.cycles += 1;
                p.on_break(0x800E6328);
                return;
            }
            0x800E632C => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[16] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E6344 } else { 0x800E6338 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e6338(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E6338 => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x800E6344 } else { 0x800E6340 };
            }
            0x800E6340 => {
                p.cycles += 1;
                p.on_break(0x800E6340);
                return;
            }
            0x800E6344 => {
                p.cycles += 9;
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[3] = p.lo;
                p.r[2] = p.r[3] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[17] = ((p.r[3] as i32) >> 1) as u32;
                p.pc = 0x800E6538;
                return;
            }
            0x800E6368 => {
                p.cycles += 4;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[30].wrapping_add(0x00000027), p.r[2] as u8);
                p.r[17] = p.r[17] << 1;
                p.pc = 0x800E6538;
                return;
            }
            0x800E6378 => {
                p.cycles += 4;
                p.r[2] = p.r[17] >> 31;
                p.r[2] = p.r[17].wrapping_add(p.r[2]);
                p.r[31] = 0x800E6388;
                p.r[17] = ((p.r[2] as i32) >> 1) as u32;
                p.pc = 0x80155370;
                return;
            }
            0x800E6388 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E63F0 } else { 0x800E6394 };
            }
            0x800E6394 => {
                p.cycles += 2;
                p.r[31] = 0x800E639C;
                p.pc = 0x80138888;
                return;
            }
            0x800E639C => {
                p.cycles += 7;
                p.r[3] = p.r16(p.r[22].wrapping_add(0x00000070)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800E63BC } else { 0x800E63B8 };
            }
            0x800E63B8 => {
                p.cycles += 1;
                p.on_break(0x800E63B8);
                return;
            }
            0x800E63BC => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E63D4 } else { 0x800E63C8 };
            }
            0x800E63C8 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800E63D4 } else { 0x800E63D0 };
            }
            0x800E63D0 => {
                p.cycles += 1;
                p.on_break(0x800E63D0);
                return;
            }
            0x800E63D4 => {
                p.cycles += 7;
                p.r[3] = p.hi;
                p.r[2] = p.r16(p.r[22].wrapping_add(0x00000070)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[19].wrapping_add(0x00000000), p.r[2] as u16);
                p.pc = 0x800E6538;
                return;
            }
            0x800E63F0 => {
                p.cycles += 2;
                p.r[31] = 0x800E63F8;
                p.pc = 0x80138888;
                return;
            }
            0x800E63F8 => {
                p.cycles += 8;
                p.r[4] = p.r16(p.r[22].wrapping_add(0x00000070)) as u32;
                p.r[3] = p.r16(p.r[22].wrapping_add(0x00000070)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800E641C } else { 0x800E6418 };
            }
            0x800E6418 => {
                p.cycles += 1;
                p.on_break(0x800E6418);
                return;
            }
            0x800E641C => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E6434 } else { 0x800E6428 };
            }
            0x800E6428 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x800E6434 } else { 0x800E6430 };
            }
            0x800E6430 => {
                p.cycles += 1;
                p.on_break(0x800E6430);
                return;
            }
            0x800E6434 => {
                p.cycles += 6;
                p.r[3] = p.hi;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.w16(p.r[19].wrapping_add(0x00000000), p.r[4] as u16);
                p.pc = 0x800E6538;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e644c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E644C => {
                p.cycles += 2;
                p.r[31] = 0x800E6454;
                p.pc = 0x8015531C;
                return;
            }
            0x800E6454 => {
                p.cycles += 2;
                p.r[31] = 0x800E645C;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8015531C;
                return;
            }
            0x800E645C => {
                p.cycles += 4;
                p.r[16] = p.r[16] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.r[3] = 0u32 | 0x60;
                p.pc = 0x800E64F8;
            }
            0x800E646C => {
                p.cycles += 2;
                p.r[31] = 0x800E6474;
                p.pc = 0x8015531C;
                return;
            }
            0x800E6474 => {
                p.cycles += 2;
                p.r[31] = 0x800E647C;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8015531C;
                return;
            }
            0x800E647C => {
                p.cycles += 6;
                p.r[16] = p.r[16] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.r[3] = 0u32 | 0x120;
                p.op_div(p.r[3], p.r[16]);
                let b_taken = p.r[16] != 0u32;
                p.pc = if b_taken { 0x800E6498 } else { 0x800E6494 };
            }
            0x800E6494 => {
                p.cycles += 1;
                p.on_break(0x800E6494);
                return;
            }
            0x800E6498 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[16] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E64B0 } else { 0x800E64A4 };
            }
            0x800E64A4 => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x800E64B0 } else { 0x800E64AC };
            }
            0x800E64AC => {
                p.cycles += 1;
                p.on_break(0x800E64AC);
                return;
            }
            0x800E64B0 => {
                p.cycles += 11;
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[3] = p.lo;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[17] = ((p.r[2] as i32) >> 1) as u32;
                p.pc = 0x800E6538;
                return;
            }
            0x800E64DC => {
                p.cycles += 2;
                p.r[31] = 0x800E64E4;
                p.pc = 0x8015531C;
                return;
            }
            0x800E64E4 => {
                p.cycles += 2;
                p.r[31] = 0x800E64EC;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8015531C;
                return;
            }
            0x800E64EC => {
                p.cycles += 3;
                p.r[16] = p.r[16] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.r[3] = 0u32 | 0x120;
                p.pc = 0x800E64F8;
            }
            0x800E64F8 => {
                p.cycles += 3;
                p.op_div(p.r[3], p.r[16]);
                let b_taken = p.r[16] != 0u32;
                p.pc = if b_taken { 0x800E6508 } else { 0x800E6504 };
            }
            0x800E6504 => {
                p.cycles += 1;
                p.on_break(0x800E6504);
                return;
            }
            0x800E6508 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[16] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E6520 } else { 0x800E6514 };
            }
            0x800E6514 => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[1];
                p.pc = if b_taken { 0x800E6520 } else { 0x800E651C };
            }
            0x800E651C => {
                p.cycles += 1;
                p.on_break(0x800E651C);
                return;
            }
            0x800E6520 => {
                p.cycles += 6;
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[8] = p.lo;
                p.r[17] = p.r[8] << 1;
                p.pc = 0x800E6538;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e6538(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E6538 => {
                p.cycles += 20;
                p.w16(p.r[18].wrapping_add(0x0000002C), p.r[17] as u16);
                p.w16(p.r[18].wrapping_add(0x00000074), p.r[17] as u16);
                p.w16(p.r[18].wrapping_add(0x000000BC), p.r[17] as u16);
                p.w16(p.r[18].wrapping_add(0x00000104), p.r[17] as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000005C));
                                p.w16(p.r[18].wrapping_add(0x00000042), p.r[2] as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000000A4));
                                p.w16(p.r[18].wrapping_add(0x0000008A), p.r[2] as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000000EC));
                                p.w16(p.r[18].wrapping_add(0x000000D2), p.r[2] as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000134));
                                p.w16(p.r[18].wrapping_add(0x0000011A), p.r[2] as u16);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[2] = 0u32 | 0x7;
                let b_taken = p.r[8] == p.r[2];
                p.r[2] = 0u32 | 0x5;
                p.pc = if b_taken { 0x800E659C } else { 0x800E6588 };
            }
            0x800E6588 => {
                p.cycles += 2;
                let b_taken = p.r[8] == p.r[2];
                p.r[2] = p.r[8].wrapping_add(0xFFFFFFF4);
                p.pc = if b_taken { 0x800E659C } else { 0x800E6590 };
            }
            0x800E6590 => {
                p.cycles += 3;
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E6684 } else { 0x800E659C };
            }
            0x800E659C => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[16] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x800E65B4 } else { 0x800E65B0 };
            }
            0x800E65B0 => {
                p.cycles += 1;
                p.r[16] = 0u32 | 0x1;
                p.pc = 0x800E65B4;
            }
            0x800E65B4 => {
                p.cycles += 10;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x000000BA)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.w16(p.r[18].wrapping_add(0x000000BA), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000102)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.w16(p.r[18].wrapping_add(0x00000102), p.r[2] as u16);
                p.r[31] = 0x800E65DC;
                p.pc = 0x80138888;
                return;
            }
            0x800E65DC => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E6634 } else { 0x800E65E8 };
            }
            0x800E65E8 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x000000BA)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.w16(p.r[18].wrapping_add(0x000000BA), p.r[2] as u16);
                p.r[31] = 0x800E6600;
                p.pc = 0x80138888;
                return;
            }
            0x800E6600 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E6678 } else { 0x800E660C };
            }
            0x800E660C => {
                p.cycles += 10;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000072)) as u32;
                                p.r[2] = p.r[2].wrapping_sub(p.r[16]);
                p.w16(p.r[18].wrapping_add(0x00000072), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x000000BA)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.w16(p.r[18].wrapping_add(0x000000BA), p.r[2] as u16);
                p.pc = 0x800E6678;
            }
            0x800E6634 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000102)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.w16(p.r[18].wrapping_add(0x00000102), p.r[2] as u16);
                p.r[31] = 0x800E664C;
                p.pc = 0x80138888;
                return;
            }
            0x800E664C => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E6678 } else { 0x800E6658 };
            }
            0x800E6658 => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000002A)) as u32;
                                p.r[2] = p.r[2].wrapping_sub(p.r[16]);
                p.w16(p.r[18].wrapping_add(0x0000002A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000102)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.w16(p.r[18].wrapping_add(0x00000102), p.r[2] as u16);
                p.pc = 0x800E6678;
            }
            0x800E6678 => {
                p.cycles += 3;
                p.w32(p.r[21].wrapping_add(0x00000000), 0u32);
                p.r[3] = 0u32 | 0x1;
                p.pc = 0x800E6984;
                return;
            }
            0x800E6684 => {
                p.cycles += 2;
                p.r[31] = 0x800E668C;
                p.pc = 0x80138888;
                return;
            }
            0x800E668C => {
                p.cycles += 4;
                p.r[3] = p.r[2] & 0x7;
                p.r[2] = if p.r[3] < 0x00000007 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 2;
                p.pc = if b_taken { 0x800E66B4 } else { 0x800E669C };
            }
            0x800E669C => {
                p.cycles += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFEB78));
                                let j_tgt = p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x800E66B4 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000002A)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFA);
                p.w16(p.r[18].wrapping_add(0x0000002A), p.r[2] as u16);
                p.r[2] = p.r[23] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E6968 } else { 0x800E66D0 };
                if b_taken { return; }
            }
            0x800E66D0 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000040));
                p.r[2] = p.r[2].wrapping_add(0xFFFFFE00);
                p.pc = 0x800E6938;
                return;
            }
            0x800E66DC => {
                p.cycles += 11;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x000000BA)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFA);
                p.w16(p.r[18].wrapping_add(0x000000BA), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000102)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFB);
                p.w16(p.r[18].wrapping_add(0x00000102), p.r[2] as u16);
                p.r[2] = p.r[23] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E673C } else { 0x800E6708 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e6708(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E6708 => {
                p.cycles += 13;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000040));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFEAB);
                p.w32(p.r[19].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                p.r[4] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.w16(p.r[19].wrapping_add(0x0000000A), p.r[4] as u16);
                p.pc = 0x800E673C;
            }
            0x800E673C => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[22].wrapping_add(0x00000062)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800E675C } else { 0x800E6758 };
            }
            0x800E6758 => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000003);
                p.pc = 0x800E675C;
            }
            0x800E675C => {
                p.cycles += 2;
                p.r[2] = ((p.r[2] as i32) >> 2) as u32;
                p.pc = 0x800E697C;
                return;
            }
            0x800E6764 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000072)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFF9);
                p.w16(p.r[18].wrapping_add(0x00000072), p.r[2] as u16);
                p.r[2] = p.r[23] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E67BC } else { 0x800E6780 };
            }
            0x800E6780 => {
                p.cycles += 10;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000040));
                                p.r[2] = p.r[2].wrapping_add(0x00000200);
                p.w32(p.r[19].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800E67AC } else { 0x800E67A8 };
            }
            0x800E67A8 => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000003);
                p.pc = 0x800E67AC;
            }
            0x800E67AC => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                p.r[3] = ((p.r[3] as i32) >> 2) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w16(p.r[19].wrapping_add(0x0000000A), p.r[2] as u16);
                p.pc = 0x800E67BC;
            }
            0x800E67BC => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[22].wrapping_add(0x00000062)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = 0x800E697C;
                return;
            }
            0x800E67D0 => {
                p.cycles += 11;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000072)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFF9);
                p.w16(p.r[18].wrapping_add(0x00000072), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000102)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFC);
                p.w16(p.r[18].wrapping_add(0x00000102), p.r[2] as u16);
                p.r[2] = p.r[23] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E6830 } else { 0x800E67FC };
            }
            0x800E67FC => {
                p.cycles += 13;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000040));
                                p.r[2] = p.r[2].wrapping_add(0x00000400);
                p.w32(p.r[19].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                p.r[4] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.w16(p.r[19].wrapping_add(0x0000000A), p.r[4] as u16);
                p.pc = 0x800E6830;
            }
            0x800E6830 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[22].wrapping_add(0x00000062)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 15) as u32;
                p.pc = 0x800E697C;
                return;
            }
            0x800E6844 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000102)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFF7);
                p.w16(p.r[18].wrapping_add(0x00000102), p.r[2] as u16);
                p.r[2] = p.r[23] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E689C } else { 0x800E6860 };
            }
            0x800E6860 => {
                p.cycles += 10;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000040));
                                p.r[2] = p.r[2].wrapping_add(0x00000600);
                p.w32(p.r[19].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800E688C } else { 0x800E6888 };
            }
            0x800E6888 => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000003);
                p.pc = 0x800E688C;
            }
            0x800E688C => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                p.r[3] = ((p.r[3] as i32) >> 2) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w16(p.r[19].wrapping_add(0x0000000A), p.r[2] as u16);
                p.pc = 0x800E689C;
            }
            0x800E689C => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[22].wrapping_add(0x00000062)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = 0x800E697C;
                return;
            }
            0x800E68B0 => {
                p.cycles += 11;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x000000BA)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFF9);
                p.w16(p.r[18].wrapping_add(0x000000BA), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000102)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFB);
                p.w16(p.r[18].wrapping_add(0x00000102), p.r[2] as u16);
                p.r[2] = p.r[23] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E68EC } else { 0x800E68DC };
            }
            0x800E68DC => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000040));
                                p.r[2] = p.r[2].wrapping_add(0x00000155);
                p.w32(p.r[19].wrapping_add(0x00000040), p.r[2]);
                p.pc = 0x800E68EC;
            }
            0x800E68EC => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[22].wrapping_add(0x00000062)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800E6908 } else { 0x800E6904 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e6904(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E6904 => {
                p.cycles += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000003);
                p.pc = 0x800E6908;
            }
            0x800E6908 => {
                p.cycles += 2;
                p.r[2] = ((p.r[2] as i32) >> 2) as u32;
                p.pc = 0x800E697C;
            }
            0x800E6910 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x000000BA)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFA);
                p.w16(p.r[18].wrapping_add(0x000000BA), p.r[2] as u16);
                p.r[2] = p.r[23] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E6968 } else { 0x800E692C };
            }
            0x800E692C => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000040));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFA00);
                p.pc = 0x800E6938;
            }
            0x800E6938 => {
                p.cycles += 7;
                p.w32(p.r[19].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x800E6958 } else { 0x800E6954 };
            }
            0x800E6954 => {
                p.cycles += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000003);
                p.pc = 0x800E6958;
            }
            0x800E6958 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                p.r[3] = ((p.r[3] as i32) >> 2) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w16(p.r[19].wrapping_add(0x0000000A), p.r[2] as u16);
                p.pc = 0x800E6968;
            }
            0x800E6968 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[22].wrapping_add(0x00000062)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800E697C;
            }
            0x800E697C => {
                p.cycles += 2;
                p.w32(p.r[21].wrapping_add(0x00000000), p.r[2]);
                p.r[3] = 0u32 | 0x1;
                p.pc = 0x800E6984;
            }
            0x800E6984 => {
                p.cycles += 12;
                p.w8(p.r[18].wrapping_add(0x00000019), p.r[3] as u8);
                p.w8(p.r[18].wrapping_add(0x00000061), p.r[3] as u8);
                p.w8(p.r[18].wrapping_add(0x000000A9), p.r[3] as u8);
                p.w8(p.r[18].wrapping_add(0x000000F1), p.r[3] as u8);
                p.w8(p.r[18].wrapping_add(0x0000001B), p.r[3] as u8);
                p.w8(p.r[18].wrapping_add(0x00000063), p.r[3] as u8);
                p.w8(p.r[18].wrapping_add(0x000000AB), p.r[3] as u8);
                p.w8(p.r[18].wrapping_add(0x000000F3), p.r[3] as u8);
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000018)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E69D0 } else { 0x800E69B4 };
            }
            0x800E69B4 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000005C));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[18].wrapping_add(0x0000002E), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000022)) as u32;
                                p.w16(p.r[18].wrapping_add(0x00000024), p.r[2] as u16);
                p.pc = 0x800E69D0;
            }
            0x800E69D0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000060)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E69FC } else { 0x800E69E0 };
            }
            0x800E69E0 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000000A4));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[18].wrapping_add(0x00000076), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000006A)) as u32;
                                p.w16(p.r[18].wrapping_add(0x0000006C), p.r[2] as u16);
                p.pc = 0x800E69FC;
            }
            0x800E69FC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x000000A8)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E6A28 } else { 0x800E6A0C };
            }
            0x800E6A0C => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x000000EC));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[18].wrapping_add(0x000000BE), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x000000B2)) as u32;
                                p.w16(p.r[18].wrapping_add(0x000000B4), p.r[2] as u16);
                p.pc = 0x800E6A28;
            }
            0x800E6A28 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x000000F0)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E6A54 } else { 0x800E6A38 };
            }
            0x800E6A38 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000134));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[18].wrapping_add(0x00000106), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x000000FA)) as u32;
                                p.w16(p.r[18].wrapping_add(0x000000FC), p.r[2] as u16);
                p.pc = 0x800E6A54;
            }
            0x800E6A54 => {
                p.cycles += 11;
                p.w8(p.r[18].wrapping_add(0x00000018), p.r[3] as u8);
                p.w8(p.r[18].wrapping_add(0x00000060), p.r[3] as u8);
                p.w8(p.r[18].wrapping_add(0x000000A8), p.r[3] as u8);
                p.w8(p.r[18].wrapping_add(0x000000F0), p.r[3] as u8);
                p.w8(p.r[30].wrapping_add(0x0000000B), p.r[3] as u8);
                p.w8(p.r[30].wrapping_add(0x00000001), p.r[3] as u8);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[2] = if p.r[8] < 0x0000000E { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[8] << 2;
                p.pc = if b_taken { 0x800E6AFC } else { 0x800E6A80 };
                if b_taken { return; }
            }
            0x800E6A80 => {
                p.cycles += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFEB98));
                                let j_tgt = p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x800E6A98 => {
                p.cycles += 10;
                p.r[2] = p.r32(p.r[21].wrapping_add(0x00000000));
                p.r[3] = 0x55550000;
                p.r[3] = p.r[3] | 0x5556;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_sub(p.r[2]);
                p.w32(p.r[21].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x800E6AFC;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e6ac0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E6AC0 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[21].wrapping_add(0x00000000));
                                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.w32(p.r[21].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x800E6AFC;
            }
            0x800E6AE0 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[21].wrapping_add(0x00000000));
                                p.r[2] = p.r[2] << 1;
                p.w32(p.r[21].wrapping_add(0x00000000), p.r[2]);
                p.pc = 0x800E6AFC;
            }
            0x800E6AF8 => {
                p.cycles += 1;
                p.w32(p.r[21].wrapping_add(0x00000000), 0u32);
                p.pc = 0x800E6AFC;
            }
            0x800E6AFC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E6B44 } else { 0x800E6B0C };
            }
            0x800E6B0C => {
                p.cycles += 4;
                p.w32(p.r[21].wrapping_add(0x00000000), 0u32);
                p.w8(p.r[30].wrapping_add(0x00000001), 0u32 as u8);
                p.r[31] = 0x800E6B1C;
                p.pc = 0x80129AF8;
                return;
            }
            0x800E6B1C => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x5;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x800E6B3C } else { 0x800E6B28 };
            }
            0x800E6B28 => {
                p.cycles += 2;
                p.r[31] = 0x800E6B30;
                p.pc = 0x80129AF8;
                return;
            }
            0x800E6B30 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x6;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x800E6B44 } else { 0x800E6B3C };
            }
            0x800E6B3C => {
                p.cycles += 2;
                p.w16(p.r[19].wrapping_add(0x00000008), 0u32 as u16);
                p.w16(p.r[19].wrapping_add(0x0000000A), 0u32 as u16);
                p.pc = 0x800E6B44;
            }
            0x800E6B44 => {
                p.cycles += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000048);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800E6B78 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                let b_taken = p.r[5] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.pc = if b_taken { 0x800E6BB0 } else { 0x800E6B9C };
            }
            0x800E6B9C => {
                p.cycles += 5;
                p.r[16] = p.r[4].wrapping_add(0x000005A4);
                p.r[18] = p.r[4].wrapping_add(0x000006DC);
                p.r[17] = p.r[4].wrapping_add(0x0000009C);
                p.r[19] = p.r[4].wrapping_add(0x000007C4);
                p.pc = 0x800E6BC0;
            }
            0x800E6BB0 => {
                p.cycles += 4;
                p.r[16] = p.r[4].wrapping_add(0x000005E4);
                p.r[18] = p.r[4].wrapping_add(0x0000071C);
                p.r[17] = p.r[4].wrapping_add(0x0000006C);
                p.r[19] = p.r[4].wrapping_add(0x00000804);
                p.pc = 0x800E6BC0;
            }
            0x800E6BC0 => {
                p.cycles += 6;
                p.r[20] = p.r8(p.r[17].wrapping_add(0x0000000F)) as u32;
                p.w8(p.r[17].wrapping_add(0x0000000F), 0u32 as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000001B)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0x00000018);
                p.pc = if b_taken { 0x800E6BE8 } else { 0x800E6BD8 };
            }
            0x800E6BD8 => {
                p.cycles += 2;
                p.r[31] = 0x800E6BE0;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.pc = 0x800E6CF8;
                return;
            }
            0x800E6BE0 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[17].wrapping_add(0x0000000F), p.r[2] as u8);
                p.pc = 0x800E6BE8;
            }
            0x800E6BE8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000063)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0x00000060);
                p.pc = if b_taken { 0x800E6C08 } else { 0x800E6BF8 };
            }
            0x800E6BF8 => {
                p.cycles += 2;
                p.r[31] = 0x800E6C00;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.pc = 0x800E6CF8;
                return;
            }
            0x800E6C00 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[17].wrapping_add(0x0000000F), p.r[2] as u8);
                p.pc = 0x800E6C08;
            }
            0x800E6C08 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000AB)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0x000000A8);
                p.pc = if b_taken { 0x800E6C28 } else { 0x800E6C18 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e6c18(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E6C18 => {
                p.cycles += 2;
                p.r[31] = 0x800E6C20;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.pc = 0x800E6CF8;
                return;
            }
            0x800E6C20 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[17].wrapping_add(0x0000000F), p.r[2] as u8);
                p.pc = 0x800E6C28;
            }
            0x800E6C28 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x000000F3)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0x000000F0);
                p.pc = if b_taken { 0x800E6C48 } else { 0x800E6C38 };
            }
            0x800E6C38 => {
                p.cycles += 2;
                p.r[31] = 0x800E6C40;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.pc = 0x800E6CF8;
                return;
            }
            0x800E6C40 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[17].wrapping_add(0x0000000F), p.r[2] as u8);
                p.pc = 0x800E6C48;
            }
            0x800E6C48 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000000F)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E6CCC } else { 0x800E6C58 };
            }
            0x800E6C58 => {
                p.cycles += 11;
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000014)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[18].wrapping_add(0x00000014), p.r[2] as u16);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000040));
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x800E6C84;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x80156ABC;
                return;
            }
            0x800E6C84 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x800E6C98 } else { 0x800E6C94 };
            }
            0x800E6C94 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x800E6C98;
            }
            0x800E6C98 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 227 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E6CD4 } else { 0x800E6CA4 };
            }
            0x800E6CA4 => {
                p.cycles += 2;
                let b_taken = p.r[20] == 0u32;
                p.pc = if b_taken { 0x800E6CD4 } else { 0x800E6CAC };
            }
            0x800E6CAC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000027)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E6CD4 } else { 0x800E6CBC };
            }
            0x800E6CBC => {
                p.cycles += 2;
                p.r[31] = 0x800E6CC4;
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.pc = 0x800DF990;
                return;
            }
            0x800E6CC4 => {
                p.cycles += 2;
                p.pc = 0x800E6CD4;
            }
            0x800E6CCC => {
                p.cycles += 2;
                p.w8(p.r[17].wrapping_add(0x00000028), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000027), 0u32 as u8);
                p.pc = 0x800E6CD4;
            }
            0x800E6CD4 => {
                p.cycles += 9;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800E6CF8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E6D0C } else { 0x800E6D08 };
            }
            0x800E6D08 => {
                p.cycles += 1;
                p.w8(p.r[4].wrapping_add(0x00000003), 0u32 as u8);
                p.pc = 0x800E6D0C;
            }
            0x800E6D0C => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800E6D14 => {
                p.cycles += 18;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF88);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.r[8] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[21]);
                p.r[21] = p.r[5].wrapping_add(0u32);
                p.r[2] = p.r[21] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000074), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x0000006C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[16]);
                p.w8(p.r[29].wrapping_add(0x00000020), p.r[8] as u8);
                let b_taken = p.r[2] == 0u32;
                p.w8(p.r[29].wrapping_add(0x00000018), p.r[7] as u8);
                p.pc = if b_taken { 0x800E6D7C } else { 0x800E6D5C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e6d5c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E6D5C => {
                p.cycles += 8;
                p.r[23] = p.r[17].wrapping_add(0x0000009C);
                p.r[19] = p.r[17].wrapping_add(0x0000014C);
                p.r[20] = p.r32(p.r[17].wrapping_add(0x00000090));
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[16] = p.r[17].wrapping_add(0x000006DC);
                p.r[30] = p.r[17].wrapping_add(0x000005A4);
                p.r[4] = p.r[17].wrapping_add(0x000007C8);
                p.pc = 0x800E6D98;
            }
            0x800E6D7C => {
                p.cycles += 7;
                p.r[23] = p.r[17].wrapping_add(0x0000006C);
                p.r[19] = p.r[17].wrapping_add(0x000004FC);
                p.r[20] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000006)) as u32;
                p.r[16] = p.r[17].wrapping_add(0x0000071C);
                p.r[30] = p.r[17].wrapping_add(0x000005E4);
                p.r[4] = p.r[17].wrapping_add(0x00000808);
                p.pc = 0x800E6D98;
            }
            0x800E6D98 => {
                p.cycles += 7;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000018)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E6DD4 } else { 0x800E6DB4 };
            }
            0x800E6DB4 => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[6].wrapping_add(0x00000000)) as u32;
                p.r[9] = p.r32(p.r[6].wrapping_add(0x00000090));
                p.r[22] = p.r[6].wrapping_add(0x0000009C);
                p.r[18] = p.r[6].wrapping_add(0x0000014C);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[9]);
                p.r[3] = p.r16(p.r[6].wrapping_add(0x00000004)) as u32;
                p.r[6] = p.r[6].wrapping_add(0x000005A4);
                p.pc = 0x800E6DF0;
            }
            0x800E6DD4 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[6].wrapping_add(0x00000004)) as u32;
                p.r[8] = p.r32(p.r[6].wrapping_add(0x00000030));
                p.r[22] = p.r[6].wrapping_add(0x0000006C);
                p.r[18] = p.r[6].wrapping_add(0x000004FC);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[8]);
                p.r[3] = p.r16(p.r[6].wrapping_add(0x00000006)) as u32;
                p.r[6] = p.r[6].wrapping_add(0x000005E4);
                p.pc = 0x800E6DF0;
            }
            0x800E6DF0 => {
                p.cycles += 11;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[6]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[3]);
                p.r[2] = p.r8(p.r[23].wrapping_add(0x00000014)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800E734C } else { 0x800E6E1C };
                if b_taken { return; }
            }
            0x800E6E1C => {
                p.cycles += 3;
                p.r[2] = p.r[21] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x20;
                p.pc = if b_taken { 0x800E6E54 } else { 0x800E6E28 };
            }
            0x800E6E28 => {
                p.cycles += 2;
                let b_taken = p.r[20] != p.r[2];
                p.r[2] = 0u32 | 0xF0;
                p.pc = if b_taken { 0x800E6ED8 } else { 0x800E6E30 };
                if b_taken { return; }
            }
            0x800E6E30 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800E734C } else { 0x800E6E44 };
                if b_taken { return; }
            }
            0x800E6E44 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w16(p.r[4].wrapping_add(0x0000000E), p.r[2] as u16);
                p.pc = 0x800E6E54;
            }
            0x800E6E54 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x20;
                let b_taken = p.r[20] != p.r[2];
                p.r[2] = 0u32 | 0xF0;
                p.pc = if b_taken { 0x800E6ED8 } else { 0x800E6E60 };
                if b_taken { return; }
            }
            0x800E6E60 => {
                p.cycles += 3;
                p.r[2] = p.r[21] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0u32 | 0x25;
                p.pc = if b_taken { 0x800E6E7C } else { 0x800E6E6C };
            }
            0x800E6E6C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000018)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E6E88 } else { 0x800E6E7C };
            }
            0x800E6E7C => {
                p.cycles += 3;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x800E6ECC;
                return;
            }
            0x800E6E88 => {
                p.cycles += 2;
                p.r[31] = 0x800E6E90;
                p.pc = 0x800D1C18;
                return;
            }
            0x800E6E90 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16].wrapping_add(0x00000020);
                p.pc = if b_taken { 0x800E6EA8 } else { 0x800E6E98 };
            }
            0x800E6E98 => {
                p.cycles += 2;
                p.r[31] = 0x800E6EA0;
                p.r[4] = p.r[16].wrapping_add(0x00000020);
                p.pc = 0x800D3550;
                return;
            }
            0x800E6EA0 => {
                p.cycles += 2;
                p.pc = 0x800E6EB0;
            }
            0x800E6EA8 => {
                p.cycles += 2;
                p.r[31] = 0x800E6EB0;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x800E6EB0 => {
                p.cycles += 2;
                p.r[31] = 0x800E6EB8;
                p.pc = 0x800D3590;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e6eb8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E6EB8 => {
                p.cycles += 2;
                p.r[31] = 0x800E6EC0;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x800E6EC0 => {
                p.cycles += 3;
                p.r[4] = 0u32 | 0x25;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800E6ECC;
            }
            0x800E6ECC => {
                p.cycles += 2;
                p.r[31] = 0x800E6ED4;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x800E6ED4 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0xF0;
                p.pc = 0x800E6ED8;
            }
            0x800E6ED8 => {
                p.cycles += 2;
                let b_taken = p.r[20] == p.r[2];
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E6F0C } else { 0x800E6EE0 };
            }
            0x800E6EE0 => {
                p.cycles += 9;
                p.r[5] = p.r[21] & 0xFF;
                p.r[6] = 0u32 | 0x8;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[16] = 0u32 | 0x1;
                p.r[2] = 0u32 | 0x1E;
                p.w8(p.r[22].wrapping_add(0x0000000D), p.r[16] as u8);
                p.w16(p.r[18].wrapping_add(0x0000001A), p.r[2] as u16);
                p.r[31] = 0x800E6F04;
                p.pc = 0x800E5FFC;
                return;
            }
            0x800E6F04 => {
                p.cycles += 2;
                p.w8(p.r[29].wrapping_add(0x00000020), 0u32 as u8);
                p.w8(p.r[22].wrapping_add(0x00000015), p.r[16] as u8);
                p.pc = 0x800E6F0C;
            }
            0x800E6F0C => {
                p.cycles += 14;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[23].wrapping_add(0x00000014), p.r[2] as u8);
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000040));
                                p.w32(p.r[19].wrapping_add(0x00000098), p.r[9]);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000050)) as u32;
                p.r[3] = p.r16(p.r[18].wrapping_add(0x0000004E)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E6F50 } else { 0x800E6F44 };
            }
            0x800E6F44 => {
                p.cycles += 3;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000004E)) as u32;
                p.pc = 0x800E6F54;
            }
            0x800E6F50 => {
                p.cycles += 1;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000050)) as u32;
                p.pc = 0x800E6F54;
            }
            0x800E6F54 => {
                p.cycles += 24;
                                p.w16(p.r[19].wrapping_add(0x00000030), p.r[2] as u16);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000004A)) as u32;
                p.r[4] = p.r16(p.r[19].wrapping_add(0x00000030)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.w16(p.r[19].wrapping_add(0x00000030), p.r[4] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000042)) as u32;
                p.r[3] = p.r16(p.r[18].wrapping_add(0x00000046)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_add(0x00000018);
                p.w16(p.r[19].wrapping_add(0x00000032), p.r[2] as u16);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000032)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 105 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x68;
                p.pc = if b_taken { 0x800E6FB8 } else { 0x800E6FB4 };
            }
            0x800E6FB4 => {
                p.cycles += 1;
                p.w16(p.r[19].wrapping_add(0x00000032), p.r[2] as u16);
                p.pc = 0x800E6FB8;
            }
            0x800E6FB8 => {
                p.cycles += 2;
                p.r[31] = 0x800E6FC0;
                p.pc = 0x80138888;
                return;
            }
            0x800E6FC0 => {
                p.cycles += 2;
                p.r[31] = 0x800E6FC8;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8015531C;
                return;
            }
            0x800E6FC8 => {
                p.cycles += 7;
                p.r[3] = p.r16(p.r[18].wrapping_add(0x00000042)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_div(p.r[16], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800E6FE8 } else { 0x800E6FE4 };
            }
            0x800E6FE4 => {
                p.cycles += 1;
                p.on_break(0x800E6FE4);
                return;
            }
            0x800E6FE8 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E7000 } else { 0x800E6FF4 };
            }
            0x800E6FF4 => {
                p.cycles += 2;
                let b_taken = p.r[16] != p.r[1];
                p.pc = if b_taken { 0x800E7000 } else { 0x800E6FFC };
            }
            0x800E6FFC => {
                p.cycles += 1;
                p.on_break(0x800E6FFC);
                return;
            }
            0x800E7000 => {
                p.cycles += 8;
                p.r[3] = p.hi;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[8] = p.lo;
                p.w16(p.r[30].wrapping_add(0x00000036), p.r[8] as u16);
                p.r[31] = 0x800E7020;
                p.pc = 0x80138888;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e7020(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E7020 => {
                p.cycles += 2;
                p.r[31] = 0x800E7028;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8015531C;
                return;
            }
            0x800E7028 => {
                p.cycles += 7;
                p.r[3] = p.r16(p.r[18].wrapping_add(0x00000042)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_div(p.r[16], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800E7048 } else { 0x800E7044 };
            }
            0x800E7044 => {
                p.cycles += 1;
                p.on_break(0x800E7044);
                return;
            }
            0x800E7048 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E7060 } else { 0x800E7054 };
            }
            0x800E7054 => {
                p.cycles += 2;
                let b_taken = p.r[16] != p.r[1];
                p.pc = if b_taken { 0x800E7060 } else { 0x800E705C };
            }
            0x800E705C => {
                p.cycles += 1;
                p.on_break(0x800E705C);
                return;
            }
            0x800E7060 => {
                p.cycles += 8;
                p.r[3] = p.hi;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[9] = p.lo;
                p.w16(p.r[30].wrapping_add(0x0000007E), p.r[9] as u16);
                p.r[31] = 0x800E7080;
                p.pc = 0x80138888;
                return;
            }
            0x800E7080 => {
                p.cycles += 2;
                p.r[31] = 0x800E7088;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8015531C;
                return;
            }
            0x800E7088 => {
                p.cycles += 7;
                p.r[3] = p.r16(p.r[18].wrapping_add(0x00000042)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_div(p.r[16], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800E70A8 } else { 0x800E70A4 };
            }
            0x800E70A4 => {
                p.cycles += 1;
                p.on_break(0x800E70A4);
                return;
            }
            0x800E70A8 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E70C0 } else { 0x800E70B4 };
            }
            0x800E70B4 => {
                p.cycles += 2;
                let b_taken = p.r[16] != p.r[1];
                p.pc = if b_taken { 0x800E70C0 } else { 0x800E70BC };
            }
            0x800E70BC => {
                p.cycles += 1;
                p.on_break(0x800E70BC);
                return;
            }
            0x800E70C0 => {
                p.cycles += 8;
                p.r[3] = p.hi;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[8] = p.lo;
                p.w16(p.r[30].wrapping_add(0x000000C6), p.r[8] as u16);
                p.r[31] = 0x800E70E0;
                p.pc = 0x80138888;
                return;
            }
            0x800E70E0 => {
                p.cycles += 2;
                p.r[31] = 0x800E70E8;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8015531C;
                return;
            }
            0x800E70E8 => {
                p.cycles += 7;
                p.r[3] = p.r16(p.r[18].wrapping_add(0x00000042)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_div(p.r[16], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800E7108 } else { 0x800E7104 };
            }
            0x800E7104 => {
                p.cycles += 1;
                p.on_break(0x800E7104);
                return;
            }
            0x800E7108 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E7120 } else { 0x800E7114 };
                if b_taken { return; }
            }
            0x800E7114 => {
                p.cycles += 2;
                let b_taken = p.r[16] != p.r[1];
                p.pc = if b_taken { 0x800E7120 } else { 0x800E711C };
                if b_taken { return; }
            }
            0x800E711C => {
                p.cycles += 1;
                p.on_break(0x800E711C);
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e7120(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E7120 => {
                p.cycles += 8;
                p.r[3] = p.hi;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[9] = p.lo;
                p.w16(p.r[30].wrapping_add(0x0000010E), p.r[9] as u16);
                p.r[31] = 0x800E7140;
                p.pc = 0x80138888;
                return;
            }
            0x800E7140 => {
                p.cycles += 2;
                p.r[31] = 0x800E7148;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8015531C;
                return;
            }
            0x800E7148 => {
                p.cycles += 7;
                p.r[3] = p.r16(p.r[18].wrapping_add(0x00000042)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_div(p.r[16], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800E7168 } else { 0x800E7164 };
            }
            0x800E7164 => {
                p.cycles += 1;
                p.on_break(0x800E7164);
                return;
            }
            0x800E7168 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E7180 } else { 0x800E7174 };
            }
            0x800E7174 => {
                p.cycles += 2;
                let b_taken = p.r[16] != p.r[1];
                p.pc = if b_taken { 0x800E7180 } else { 0x800E717C };
            }
            0x800E717C => {
                p.cycles += 1;
                p.on_break(0x800E717C);
                return;
            }
            0x800E7180 => {
                p.cycles += 9;
                p.r[3] = p.hi;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[9] = p.lo;
                p.w16(p.r[8].wrapping_add(0x00000036), p.r[9] as u16);
                p.r[31] = 0x800E71A4;
                p.pc = 0x80138888;
                return;
            }
            0x800E71A4 => {
                p.cycles += 2;
                p.r[31] = 0x800E71AC;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8015531C;
                return;
            }
            0x800E71AC => {
                p.cycles += 7;
                p.r[3] = p.r16(p.r[18].wrapping_add(0x00000042)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_div(p.r[16], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800E71CC } else { 0x800E71C8 };
            }
            0x800E71C8 => {
                p.cycles += 1;
                p.on_break(0x800E71C8);
                return;
            }
            0x800E71CC => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E71E4 } else { 0x800E71D8 };
            }
            0x800E71D8 => {
                p.cycles += 2;
                let b_taken = p.r[16] != p.r[1];
                p.pc = if b_taken { 0x800E71E4 } else { 0x800E71E0 };
            }
            0x800E71E0 => {
                p.cycles += 1;
                p.on_break(0x800E71E0);
                return;
            }
            0x800E71E4 => {
                p.cycles += 9;
                p.r[3] = p.hi;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[9] = p.lo;
                p.w16(p.r[8].wrapping_add(0x0000007E), p.r[9] as u16);
                p.r[31] = 0x800E7208;
                p.pc = 0x80138888;
                return;
            }
            0x800E7208 => {
                p.cycles += 2;
                p.r[31] = 0x800E7210;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8015531C;
                return;
            }
            0x800E7210 => {
                p.cycles += 7;
                p.r[3] = p.r16(p.r[18].wrapping_add(0x00000042)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_div(p.r[16], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800E7230 } else { 0x800E722C };
            }
            0x800E722C => {
                p.cycles += 1;
                p.on_break(0x800E722C);
                return;
            }
            0x800E7230 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E7248 } else { 0x800E723C };
                if b_taken { return; }
            }
            0x800E723C => {
                p.cycles += 2;
                let b_taken = p.r[16] != p.r[1];
                p.pc = if b_taken { 0x800E7248 } else { 0x800E7244 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e7244(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E7244 => {
                p.cycles += 1;
                p.on_break(0x800E7244);
                return;
            }
            0x800E7248 => {
                p.cycles += 9;
                p.r[3] = p.hi;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[9] = p.lo;
                p.w16(p.r[8].wrapping_add(0x000000C6), p.r[9] as u16);
                p.r[31] = 0x800E726C;
                p.pc = 0x80138888;
                return;
            }
            0x800E726C => {
                p.cycles += 2;
                p.r[31] = 0x800E7274;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8015531C;
                return;
            }
            0x800E7274 => {
                p.cycles += 7;
                p.r[3] = p.r16(p.r[18].wrapping_add(0x00000042)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_div(p.r[16], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x800E7294 } else { 0x800E7290 };
            }
            0x800E7290 => {
                p.cycles += 1;
                p.on_break(0x800E7290);
                return;
            }
            0x800E7294 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x800E72AC } else { 0x800E72A0 };
            }
            0x800E72A0 => {
                p.cycles += 2;
                let b_taken = p.r[16] != p.r[1];
                p.pc = if b_taken { 0x800E72AC } else { 0x800E72A8 };
            }
            0x800E72A8 => {
                p.cycles += 1;
                p.on_break(0x800E72A8);
                return;
            }
            0x800E72AC => {
                p.cycles += 11;
                p.r[3] = p.hi;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[9] = p.lo;
                p.w16(p.r[8].wrapping_add(0x0000010E), p.r[9] as u16);
                p.r[31] = 0x800E72D8;
                p.pc = 0x8011EB78;
                return;
            }
            0x800E72D8 => {
                p.cycles += 5;
                p.r[17] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000018)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E730C } else { 0x800E72EC };
            }
            0x800E72EC => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[31] = 0x800E72F8;
                p.pc = 0x8011CB50;
                return;
            }
            0x800E72F8 => {
                p.cycles += 2;
                p.r[31] = 0x800E7300;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8010B59C;
                return;
            }
            0x800E7300 => {
                p.cycles += 3;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x800E732C;
            }
            0x800E730C => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[31] = 0x800E7318;
                p.pc = 0x8011CB70;
                return;
            }
            0x800E7318 => {
                p.cycles += 2;
                p.r[31] = 0x800E7320;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8010B59C;
                return;
            }
            0x800E7320 => {
                p.cycles += 3;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000030));
                                p.w32(p.r[29].wrapping_add(0x00000010), p.r[9]);
                p.pc = 0x800E732C;
            }
            0x800E732C => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000118));
                p.r[5] = p.r[2].wrapping_add(0u32);
                p.r[6] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x800E7340;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = 0x800E5628;
                return;
            }
            0x800E7340 => {
                p.cycles += 3;
                p.r[8] = p.r8(p.r[29].wrapping_add(0x00000020)) as u32;
                                p.r[2] = p.r[8].wrapping_add(0u32);
                p.pc = 0x800E734C;
            }
            0x800E734C => {
                p.cycles += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000074));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000070));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x0000006C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[29] = p.r[29].wrapping_add(0x00000078);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800E7380 => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.r[17] = p.r[5].wrapping_add(0u32);
                p.r[2] = if p.r[17] < 0x00000005 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.pc = if b_taken { 0x800E73A4 } else { 0x800E73A0 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e73a0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E73A0 => {
                p.cycles += 1;
                p.w32(p.r[16].wrapping_add(0x00000110), p.r[17]);
                p.pc = 0x800E73A4;
            }
            0x800E73A4 => {
                p.cycles += 3;
                p.r[2] = if p.r[17] < 0x00000008 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x800E73E4 } else { 0x800E73B0 };
            }
            0x800E73B0 => {
                p.cycles += 12;
                p.w16(p.r[29].wrapping_add(0x00000010), 0u32 as u16);
                p.w16(p.r[29].wrapping_add(0x00000012), 0u32 as u16);
                p.w16(p.r[29].wrapping_add(0x00000014), 0u32 as u16);
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.r[6] = p.r[29].wrapping_add(0x00000010);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800E73E0;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011D388;
                return;
            }
            0x800E73E0 => {
                p.cycles += 1;
                p.r[3] = 0u32 | 0x1;
                p.pc = 0x800E73E4;
            }
            0x800E73E4 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x3;
                let b_taken = p.r[17] == p.r[2];
                p.r[2] = if p.r[17] < 0x00000004 { 1 } else { 0 };
                p.pc = if b_taken { 0x800E747C } else { 0x800E73F0 };
            }
            0x800E73F0 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x2;
                p.pc = if b_taken { 0x800E7408 } else { 0x800E73F8 };
            }
            0x800E73F8 => {
                p.cycles += 2;
                let b_taken = p.r[17] == p.r[2];
                p.r[2] = p.r[3] & 0xFF;
                p.pc = if b_taken { 0x800E7424 } else { 0x800E7400 };
            }
            0x800E7400 => {
                p.cycles += 2;
                p.pc = 0x800E7578;
                return;
            }
            0x800E7408 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x4;
                let b_taken = p.r[17] == p.r[2];
                p.r[2] = 0u32 | 0x7;
                p.pc = if b_taken { 0x800E7510 } else { 0x800E7414 };
                if b_taken { return; }
            }
            0x800E7414 => {
                p.cycles += 2;
                let b_taken = p.r[17] == p.r[2];
                p.pc = if b_taken { 0x800E74CC } else { 0x800E741C };
            }
            0x800E741C => {
                p.cycles += 2;
                p.pc = 0x800E7578;
                return;
            }
            0x800E7424 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E74BC } else { 0x800E742C };
            }
            0x800E742C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000010C));
                                let b_taken = p.r[2] != p.r[17];
                p.pc = if b_taken { 0x800E74BC } else { 0x800E743C };
            }
            0x800E743C => {
                p.cycles += 16;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000006FC));
                                p.w32(p.r[16].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000700));
                                p.w32(p.r[16].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000704));
                                p.w32(p.r[16].wrapping_add(0x0000001C), p.r[2]);
                p.w16(p.r[16].wrapping_add(0x0000000C), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x0000000E), 0u32 as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000710));
                                p.w16(p.r[16].wrapping_add(0x00000010), p.r[2] as u16);
                p.pc = 0x800E74BC;
            }
            0x800E747C => {
                p.cycles += 3;
                p.r[2] = p.r[3] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E74BC } else { 0x800E7488 };
            }
            0x800E7488 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000010C));
                                let b_taken = p.r[2] != p.r[17];
                p.pc = if b_taken { 0x800E74BC } else { 0x800E7498 };
            }
            0x800E7498 => {
                p.cycles += 9;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000006FC));
                                p.w32(p.r[16].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000700));
                                p.w32(p.r[16].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000704));
                                p.w32(p.r[16].wrapping_add(0x0000001C), p.r[2]);
                p.pc = 0x800E74BC;
            }
            0x800E74BC => {
                p.cycles += 2;
                p.r[31] = 0x800E74C4;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x800D1B94;
                return;
            }
            0x800E74C4 => {
                p.cycles += 2;
                p.pc = 0x800E75B0;
                return;
            }
            0x800E74CC => {
                p.cycles += 2;
                p.r[31] = 0x800E74D4;
                p.pc = 0x8011D128;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e74d4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E74D4 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000073C));
                                p.w32(p.r[16].wrapping_add(0x00000014), p.r[2]);
                p.r[31] = 0x800E74E8;
                p.pc = 0x8011D128;
                return;
            }
            0x800E74E8 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000740));
                                p.w32(p.r[16].wrapping_add(0x00000018), p.r[2]);
                p.r[31] = 0x800E74FC;
                p.pc = 0x8011D128;
                return;
            }
            0x800E74FC => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000744));
                                p.w32(p.r[16].wrapping_add(0x0000001C), p.r[2]);
                p.pc = 0x800E75B0;
            }
            0x800E7510 => {
                p.cycles += 3;
                p.r[2] = p.r[3] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E7550 } else { 0x800E751C };
            }
            0x800E751C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000010C));
                                let b_taken = p.r[2] != p.r[17];
                p.pc = if b_taken { 0x800E7550 } else { 0x800E752C };
            }
            0x800E752C => {
                p.cycles += 9;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000006FC));
                                p.w32(p.r[16].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000700));
                                p.w32(p.r[16].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000704));
                                p.w32(p.r[16].wrapping_add(0x0000001C), p.r[2]);
                p.pc = 0x800E7550;
            }
            0x800E7550 => {
                p.cycles += 2;
                p.r[31] = 0x800E7558;
                p.pc = 0x800D1C00;
                return;
            }
            0x800E7558 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E7568 } else { 0x800E7560 };
            }
            0x800E7560 => {
                p.cycles += 2;
                p.r[31] = 0x800E7568;
                p.pc = 0x800D1BB8;
                return;
            }
            0x800E7568 => {
                p.cycles += 2;
                p.r[31] = 0x800E7570;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x800D1B94;
                return;
            }
            0x800E7570 => {
                p.cycles += 2;
                p.pc = 0x800E75B0;
            }
            0x800E7578 => {
                p.cycles += 14;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000006FC));
                                p.w32(p.r[16].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000700));
                                p.w32(p.r[16].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000704));
                                p.w32(p.r[16].wrapping_add(0x0000001C), p.r[2]);
                p.w16(p.r[16].wrapping_add(0x0000000C), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x0000000E), 0u32 as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000710));
                                p.w16(p.r[16].wrapping_add(0x00000010), p.r[2] as u16);
                p.pc = 0x800E75B0;
            }
            0x800E75B0 => {
                p.cycles += 5;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[4] = p.r[16].wrapping_add(0x00000014);
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800E75C4;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x80156528;
                return;
            }
            0x800E75C4 => {
                p.cycles += 5;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x00000000)) as u32;
                p.r[4] = p.r[16].wrapping_add(0x0000000C);
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800E75D8;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.pc = 0x801564D8;
                return;
            }
            0x800E75D8 => {
                p.cycles += 7;
                p.w32(p.r[16].wrapping_add(0x0000010C), p.r[17]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x800E75F4 => {
                p.cycles += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF98);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[18]);
                p.r[18] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[21]);
                p.r[21] = p.r[5].wrapping_add(0u32);
                p.r[2] = p.r[21] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[16]);
                p.pc = if b_taken { 0x800E764C } else { 0x800E7630 };
            }
            0x800E7630 => {
                p.cycles += 7;
                p.r[19] = p.r[18].wrapping_add(0x0000014C);
                p.r[16] = p.r[18].wrapping_add(0x000006DC);
                p.r[20] = p.r[18].wrapping_add(0x0000009C);
                p.r[30] = p.r32(p.r[18].wrapping_add(0x00000090));
                p.r[22] = p.r[18].wrapping_add(0x000007C8);
                p.r[23] = 0u32 | 0x1;
                p.pc = 0x800E76F4;
                return;
            }
            0x800E764C => {
                p.cycles += 8;
                p.r[30] = p.r32(p.r[18].wrapping_add(0x00000030));
                p.r[4] = p.r16(p.r[18].wrapping_add(0x00000004)) as u32;
                p.r[19] = p.r[18].wrapping_add(0x000004FC);
                p.r[16] = p.r[18].wrapping_add(0x0000071C);
                p.r[5] = p.r[29].wrapping_add(0x00000038);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800E766C;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011CF0C;
                return;
            }
            0x800E766C => {
                p.cycles += 5;
                p.r[3] = p.r8(p.r[29].wrapping_add(0x00000038)) as u32;
                p.r[20] = p.r[18].wrapping_add(0x0000006C);
                p.r[22] = p.r[18].wrapping_add(0x00000808);
                let b_taken = p.r[3] == 0u32;
                p.r[17] = p.r[18].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E7688 } else { 0x800E7680 };
                if b_taken { return; }
            }
            0x800E7680 => {
                p.cycles += 2;
                p.r[4] = p.r[2].wrapping_add(0x000006DC);
                p.pc = 0x800E768C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800e7688(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x800E7688 => {
                p.cycles += 1;
                p.r[4] = p.r[2].wrapping_add(0x0000071C);
                p.pc = 0x800E768C;
            }
            0x800E768C => {
                p.cycles += 14;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.op_mult(p.r[2], p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[5] = p.lo;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                                p.op_mult(p.r[2], p.r[2]);
                p.r[3] = p.lo;
                p.r[31] = 0x800E76C4;
                p.r[4] = p.r[5].wrapping_add(p.r[3]);
                p.pc = 0x8013FC44;
                return;
            }
            0x800E76C4 => {
                p.cycles += 6;
                p.w32(p.r[17].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000028));
                                p.r[2] = if (p.r[2] as i32) < 4320 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800E76E8 } else { 0x800E76DC };
            }
            0x800E76DC => {
                p.cycles += 3;
                p.w8(p.r[17].wrapping_add(0x00000034), p.r[2] as u8);
                p.pc = 0x800E76EC;
            }
            0x800E76E8 => {
                p.cycles += 1;
                p.w8(p.r[17].wrapping_add(0x00000034), 0u32 as u8);
                p.pc = 0x800E76EC;
            }
            0x800E76EC => {
                p.cycles += 2;
                p.r[23] = p.r8(p.r[17].wrapping_add(0x00000034)) as u32;
                p.r[2] = p.r[21] & 0xFF;
                p.pc = 0x800E76F4;
            }
            0x800E76F4 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E7770 } else { 0x800E76FC };
            }
            0x800E76FC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x0000001A)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E776C } else { 0x800E770C };
            }
            0x800E770C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x0000000B)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x800E776C } else { 0x800E771C };
            }
            0x800E771C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x00000021)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x800E776C } else { 0x800E772C };
            }
            0x800E772C => {
                p.cycles += 12;
                p.w8(p.r[20].wrapping_add(0x0000001A), p.r[2] as u8);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000024));
                                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[4] = p.r[16].wrapping_add(0x00000020);
                p.r[5] = 0u32 | 0x1;
                p.r[31] = 0x800E775C;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.pc = 0x80111DEC;
                return;
            }
            0x800E775C => {
                p.cycles += 4;
                p.w32(p.r[22].wrapping_add(0x00000044), p.r[2]);
                p.r[3] = p.r32(p.r[22].wrapping_add(0x00000044));
                p.r[2] = 0u32 | 0x1F4;
                p.w16(p.r[3].wrapping_add(0x0000000C), p.r[2] as u16);
                p.pc = 0x800E776C;
            }
            0x800E776C => {
                p.cycles += 1;
                p.w16(p.r[19].wrapping_add(0x00000022), 0u32 as u16);
                p.pc = 0x800E7770;
            }
            0x800E7770 => {
                p.cycles += 2;
                p.r[31] = 0x800E7778;
                p.pc = 0x80138888;
                return;
            }
            0x800E7778 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 2048 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x800E77E4 } else { 0x800E7784 };
                if b_taken { return; }
            }
            0x800E7784 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[20].wrapping_add(0x0000001A)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16].wrapping_add(0x00000020);
                p.pc = if b_taken { 0x800E77E4 } else { 0x800E7794 };
                if b_taken { return; }
            }
            0x800E7794 => {
                p.cycles += 4;
                p.r[5] = 0u32 | 0x333;
                p.r[6] = 0u32 | 0x333;
                p.r[31] = 0x800E77A4;
                p.r[7] = 0u32 | 0x333;
                p.pc = 0x8010BDE8;
                return;
            }
            0x800E77A4 => {
                p.cycles += 7;
                p.r[17] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_add(0x00000078);
                p.w32(p.r[17].wrapping_add(0x00000008), p.r[2]);
                p.r[31] = 0x800E77C0;
                p.pc = 0x80138888;
                return;
            }
            0x800E77C0 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < 16384 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x800E77DC } else { 0x800E77CC };
                if b_taken { return; }
            }
            0x800E77CC => {
                p.cycles += 2;
                p.r[31] = 0x800E77D4;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8011216C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

