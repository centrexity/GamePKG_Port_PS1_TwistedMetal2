// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800EEFD8 {
        if v_pc >= 0x800EE014 && v_pc <= 0x800EE220 { f_800ee014(p); return; }
        if v_pc >= 0x800EE244 && v_pc <= 0x800EE41C { f_800ee244(p); return; }
        if v_pc >= 0x800EE428 && v_pc <= 0x800EE584 { f_800ee428(p); return; }
        if v_pc >= 0x800EE588 && v_pc <= 0x800EE7C0 { f_800ee588(p); return; }
        if v_pc >= 0x800EE7C4 && v_pc <= 0x800EE9E0 { f_800ee7c4(p); return; }
        if v_pc >= 0x800EE9EC && v_pc <= 0x800EEB9C { f_800ee9ec(p); return; }
        if v_pc >= 0x800EEBA4 && v_pc <= 0x800EEDD0 { f_800eeba4(p); return; }
        if v_pc >= 0x800EEDE8 && v_pc <= 0x800EEFCC { f_800eede8(p); return; }
    } else {
        if v_pc >= 0x800EEFD8 && v_pc <= 0x800EF164 { f_800eefd8(p); return; }
        if v_pc >= 0x800EF174 && v_pc <= 0x800EF324 { f_800ef174(p); return; }
        if v_pc >= 0x800EF340 && v_pc <= 0x800EF528 { f_800ef340(p); return; }
        if v_pc >= 0x800EF56C && v_pc <= 0x800EF7B0 { f_800ef56c(p); return; }
        if v_pc >= 0x800EF844 && v_pc <= 0x800EFB24 { f_800ef844(p); return; }
        if v_pc >= 0x800EFB40 && v_pc <= 0x800EFCF4 { f_800efb40(p); return; }
        if v_pc >= 0x800EFD1C && v_pc <= 0x800EFE90 { f_800efd1c(p); return; }
        if v_pc >= 0x800EFEA8 && v_pc <= 0x800EFFE4 { f_800efea8(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_800ee014(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800EE014 => {
                cyc += 6;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x0000042A)) as i16 as i32) as u32;
                                let b_taken = p.r[5] != p.r[2];
                cur_pc = if b_taken { 0x800EE030 } else { 0x800EE02C };
            }
            0x800EE02C => {
                cyc += 1;
                p.r[8] = 0x00000000;
                cur_pc = 0x800EE030;
            }
            0x800EE030 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[8];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800EE038 => {
                cyc += 19;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.r[2] = p.r[6] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x801B0000;
                p.r[3] = 0x801B0418;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[2] = p.r8(p.r[16]) as u32;
                p.r[19] = p.r[4];
                p.r[3] = 0x00000002;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.r[20] = p.r[5];
                cur_pc = if b_taken { 0x800EE094 } else { 0x800EE084 };
            }
            0x800EE084 => {
                cyc += 2;
                p.r[31] = 0x800EE08C;
                p.cycles = cyc; p.pc = 0x800EE244; return;
            }
            0x800EE08C => {
                cyc += 2;
                cur_pc = 0x800EE220;
            }
            0x800EE094 => {
                cyc += 19;
                p.r[4] = p.r32(p.r[20].wrapping_add(0x0000003C));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[6] = p.r32(p.r[20].wrapping_add(0x00000040));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000018));
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                p.r[18] = p.r[4].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[18], p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                p.r[17] = p.r[6].wrapping_sub(p.r[5]);
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[17], p.r[2]);
                p.r[8] = p.lo;
                p.r[2] = p.r[3].wrapping_sub(p.r[8]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800EE0E4 } else { 0x800EE0E0 };
            }
            0x800EE0E0 => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                cur_pc = 0x800EE0E4;
            }
            0x800EE0E4 => {
                cyc += 16;
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[17], p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[18], p.r[2]);
                p.r[8] = p.lo;
                p.r[2] = p.r[3].wrapping_add(p.r[8]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x800EE128 } else { 0x800EE124 };
            }
            0x800EE124 => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                cur_pc = 0x800EE128;
            }
            0x800EE128 => {
                cyc += 4;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.r[31] = 0x800EE138;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.cycles = cyc; p.pc = 0x800EE950; return;
            }
            0x800EE138 => {
                cyc += 17;
                p.r[4] = p.r32(p.r[19].wrapping_add(0x0000000C));
                p.r[5] = p.r32(p.r[19].wrapping_add(0x00000010));
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                p.r[18] = p.r[18].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_mult(p.r[18], p.r[3]);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                p.r[17] = p.r[17].wrapping_sub(p.r[5]);
                p.r[4] = p.lo;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_mult(p.r[17], p.r[3]);
                p.r[3] = p.lo;
                p.r[3] = p.r[4].wrapping_sub(p.r[3]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[19] = p.r[2];
                cur_pc = if b_taken { 0x800EE180 } else { 0x800EE17C };
            }
            0x800EE17C => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                cur_pc = 0x800EE180;
            }
            0x800EE180 => {
                cyc += 16;
                p.r[2] = ((p.r[3] as i32) >> 12) as u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[17], p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[18], p.r[2]);
                p.r[8] = p.lo;
                p.r[2] = p.r[3].wrapping_add(p.r[8]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x800EE1C4 } else { 0x800EE1C0 };
            }
            0x800EE1C0 => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                cur_pc = 0x800EE1C4;
            }
            0x800EE1C4 => {
                cyc += 4;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.r[31] = 0x800EE1D4;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.cycles = cyc; p.pc = 0x800EE950; return;
            }
            0x800EE1D4 => {
                cyc += 2;
                p.r[31] = 0x800EE1DC;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800EE1DC => {
                cyc += 7;
                p.r[16] = p.r[19].wrapping_sub(p.r[16]);
                p.r[16] = p.r[16] << 5;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_div(p.r[16], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800EE1FC } else { 0x800EE1F8 };
            }
            0x800EE1F8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800EE1F8); return;
            }
            0x800EE1FC => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800EE214 } else { 0x800EE208 };
            }
            0x800EE208 => {
                cyc += 2;
                let b_taken = p.r[16] != p.r[1];
                cur_pc = if b_taken { 0x800EE214 } else { 0x800EE210 };
            }
            0x800EE210 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800EE210); return;
            }
            0x800EE214 => {
                cyc += 3;
                p.r[16] = p.lo;
                                p.w16(p.r[20].wrapping_add(0x00000014), p.r[16] as u16);
                cur_pc = 0x800EE220;
            }
            0x800EE220 => {
                cyc += 9;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ee244(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800EE244 => {
                cyc += 25;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[6] << 3;
                p.r[19] = p.r[19].wrapping_sub(p.r[6]);
                p.r[19] = p.r[19] << 2;
                p.r[2] = 0x801B0000;
                p.r[2] = 0x801B0418;
                p.r[19] = p.r[19].wrapping_add(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[18] = p.r32(p.r[20].wrapping_add(0x0000003C));
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000014));
                p.r[17] = p.r32(p.r[20].wrapping_add(0x00000040));
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000018));
                p.r[16] = p.r[4];
                p.r[18] = p.r[18].wrapping_sub(p.r[3]);
                p.r[17] = p.r[17].wrapping_sub(p.r[2]);
                p.r[4] = p.r[18];
                p.r[31] = 0x800EE2A8;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x800EE2A8 => {
                cyc += 9;
                p.op_mult(p.r[18], p.r[18]);
                p.r[3] = p.lo;
                                                p.op_mult(p.r[17], p.r[17]);
                p.r[21] = p.r[2];
                p.r[8] = p.lo;
                p.r[31] = 0x800EE2CC;
                p.r[4] = p.r[3].wrapping_add(p.r[8]);
                p.cycles = cyc; p.pc = 0x8013FC44; return;
            }
            0x800EE2CC => {
                cyc += 4;
                p.r[4] = p.r[19];
                p.r[5] = p.r[2];
                p.r[31] = 0x800EE2DC;
                p.r[6] = p.r[21];
                p.cycles = cyc; p.pc = 0x800EEE28; return;
            }
            0x800EE2DC => {
                cyc += 8;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[16] = p.r[2];
                p.r[18] = p.r[18].wrapping_sub(p.r[3]);
                p.r[17] = p.r[17].wrapping_sub(p.r[4]);
                p.r[4] = p.r[18];
                p.r[31] = 0x800EE2FC;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x800EE2FC => {
                cyc += 9;
                p.op_mult(p.r[18], p.r[18]);
                p.r[3] = p.lo;
                                                p.op_mult(p.r[17], p.r[17]);
                p.r[21] = p.r[2];
                p.r[8] = p.lo;
                p.r[31] = 0x800EE320;
                p.r[4] = p.r[3].wrapping_add(p.r[8]);
                p.cycles = cyc; p.pc = 0x8013FC44; return;
            }
            0x800EE320 => {
                cyc += 4;
                p.r[4] = p.r[19];
                p.r[5] = p.r[2];
                p.r[31] = 0x800EE330;
                p.r[6] = p.r[21];
                p.cycles = cyc; p.pc = 0x800EEE28; return;
            }
            0x800EE330 => {
                cyc += 2;
                p.r[31] = 0x800EE338;
                p.r[17] = p.r[2];
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800EE338 => {
                cyc += 7;
                p.r[16] = p.r[16].wrapping_sub(p.r[17]);
                p.r[16] = p.r[16] << 5;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_div(p.r[16], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800EE358 } else { 0x800EE354 };
            }
            0x800EE354 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800EE354); return;
            }
            0x800EE358 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800EE370 } else { 0x800EE364 };
            }
            0x800EE364 => {
                cyc += 2;
                let b_taken = p.r[16] != p.r[1];
                cur_pc = if b_taken { 0x800EE370 } else { 0x800EE36C };
            }
            0x800EE36C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800EE36C); return;
            }
            0x800EE370 => {
                cyc += 13;
                p.r[16] = p.lo;
                                p.w16(p.r[20].wrapping_add(0x00000014), p.r[16] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800EE3A4 => {
                cyc += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000003)) as u32;
                p.r[19] = p.r[5];
                let b_taken = (p.r[4] as i32) >= 0;
                p.r[18] = p.r[4];
                cur_pc = if b_taken { 0x800EE3D8 } else { 0x800EE3D4 };
            }
            0x800EE3D4 => {
                cyc += 1;
                p.r[18] = 0u32.wrapping_sub(p.r[18]);
                cur_pc = 0x800EE3D8;
            }
            0x800EE3D8 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[20] = p.r[7];
                if b_taken { p.cycles = cyc; p.pc = 0x800EE474; return; }
                cur_pc = 0x800EE3E0;
            }
            0x800EE3E0 => {
                cyc += 2;
                let b_taken = (p.r[18] as i32) >= 0;
                p.r[16] = p.r[18];
                cur_pc = if b_taken { 0x800EE3EC } else { 0x800EE3E8 };
            }
            0x800EE3E8 => {
                cyc += 1;
                p.r[16] = p.r[18].wrapping_add(0x0000003F);
                cur_pc = 0x800EE3EC;
            }
            0x800EE3EC => {
                cyc += 3;
                p.r[16] = ((p.r[16] as i32) >> 6) as u32;
                let b_taken = (p.r[16] as i32) >= 0;
                cur_pc = if b_taken { 0x800EE3FC } else { 0x800EE3F8 };
            }
            0x800EE3F8 => {
                cyc += 1;
                p.r[16] = 0u32.wrapping_sub(p.r[16]);
                cur_pc = 0x800EE3FC;
            }
            0x800EE3FC => {
                cyc += 2;
                p.r[31] = 0x800EE404;
                p.r[16] = p.r[16] << 5;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800EE404 => {
                cyc += 5;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_div(p.r[16], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800EE41C } else { 0x800EE418 };
            }
            0x800EE418 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800EE418); return;
            }
            0x800EE41C => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                p.cycles = cyc; p.pc = if b_taken { 0x800EE434 } else { 0x800EE428 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ee428(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800EE428 => {
                cyc += 2;
                let b_taken = p.r[16] != p.r[1];
                cur_pc = if b_taken { 0x800EE434 } else { 0x800EE430 };
            }
            0x800EE430 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800EE430); return;
            }
            0x800EE434 => {
                cyc += 8;
                p.r[16] = p.lo;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000014)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800EE470 } else { 0x800EE454 };
            }
            0x800EE454 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000014)) as u32;
                p.r[16] = 0u32.wrapping_sub(p.r[16]);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EE474 } else { 0x800EE470 };
            }
            0x800EE470 => {
                cyc += 1;
                p.w16(p.r[17].wrapping_add(0x00000014), p.r[16] as u16);
                cur_pc = 0x800EE474;
            }
            0x800EE474 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17]) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17];
                cur_pc = if b_taken { 0x800EE494 } else { 0x800EE484 };
            }
            0x800EE484 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EE54C } else { 0x800EE494 };
            }
            0x800EE494 => {
                cyc += 2;
                p.r[31] = 0x800EE49C;
                p.r[5] = p.r[20] & 0xFF;
                p.cycles = cyc; p.pc = 0x800EF0B0; return;
            }
            0x800EE49C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[19] >> 31;
                cur_pc = if b_taken { 0x800EE51C } else { 0x800EE4AC };
            }
            0x800EE4AC => {
                cyc += 5;
                p.r[2] = p.r[19].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[2] as i32) >> 1) as u32;
                p.r[2] = if (p.r[18] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800EE5CC; return; }
                cur_pc = 0x800EE4C0;
            }
            0x800EE4C0 => {
                cyc += 11;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000014)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[2], p.r[18]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x800EE4F0 } else { 0x800EE4EC };
            }
            0x800EE4EC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800EE4EC); return;
            }
            0x800EE4F0 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800EE508 } else { 0x800EE4FC };
            }
            0x800EE4FC => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800EE508 } else { 0x800EE504 };
            }
            0x800EE504 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800EE504); return;
            }
            0x800EE508 => {
                cyc += 5;
                p.r[2] = p.lo;
                                p.w16(p.r[17].wrapping_add(0x00000014), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x800EE5CC; return;
            }
            0x800EE51C => {
                cyc += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000002A)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000044));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800EE5CC; return; }
                cur_pc = 0x800EE538;
            }
            0x800EE538 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000044));
                                p.w16(p.r[17].wrapping_add(0x0000002A), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x800EE5CC; return;
            }
            0x800EE54C => {
                cyc += 2;
                p.r[31] = 0x800EE554;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800EE554 => {
                cyc += 6;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = 0xFFFFFFE0;
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800EE570 } else { 0x800EE56C };
            }
            0x800EE56C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800EE56C); return;
            }
            0x800EE570 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                if b_taken { p.cycles = cyc; p.pc = 0x800EE588; return; }
                cur_pc = 0x800EE57C;
            }
            0x800EE57C => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                if b_taken { p.cycles = cyc; p.pc = 0x800EE588; return; }
                cur_pc = 0x800EE584;
            }
            0x800EE584 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800EE584); return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ee588(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800EE588 => {
                cyc += 11;
                p.r[3] = p.lo;
                                p.w16(p.r[17].wrapping_add(0x00000014), p.r[3] as u16);
                p.w16(p.r[17].wrapping_add(0x00000012), 0u32 as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000028)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 600 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EE5CC } else { 0x800EE5B4 };
            }
            0x800EE5B4 => {
                cyc += 2;
                p.r[31] = 0x800EE5BC;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800EE5BC => {
                cyc += 4;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000028)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w16(p.r[17].wrapping_add(0x00000028), p.r[3] as u16);
                cur_pc = 0x800EE5CC;
            }
            0x800EE5CC => {
                cyc += 9;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800EE5F0 => {
                cyc += 25;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB8);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[22]);
                p.r[22] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.r[19] = p.r[6];
                p.r[2] = p.r[19] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[19]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x801B0000;
                p.r[3] = 0x801B0418;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[2] = p.r8(p.r[16]) as u32;
                p.r[17] = p.r[5];
                p.r[3] = 0x00000002;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.r[23] = 0x00000000;
                cur_pc = if b_taken { 0x800EE664 } else { 0x800EE654 };
            }
            0x800EE654 => {
                cyc += 2;
                p.r[31] = 0x800EE65C;
                p.cycles = cyc; p.pc = 0x800EEBC0; return;
            }
            0x800EE65C => {
                cyc += 2;
                p.r[23] = p.r[2];
                p.cycles = cyc; p.pc = 0x800EE918; return;
            }
            0x800EE664 => {
                cyc += 19;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000003C));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[6] = p.r32(p.r[17].wrapping_add(0x00000040));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000018));
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                p.r[21] = p.r[4].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[21], p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                p.r[20] = p.r[6].wrapping_sub(p.r[5]);
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[20], p.r[2]);
                p.r[8] = p.lo;
                p.r[2] = p.r[3].wrapping_sub(p.r[8]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[5] = ((p.r[2] as i32) >> 12) as u32;
                cur_pc = if b_taken { 0x800EE6B8 } else { 0x800EE6B0 };
            }
            0x800EE6B0 => {
                cyc += 2;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                p.r[5] = ((p.r[2] as i32) >> 12) as u32;
                cur_pc = 0x800EE6B8;
            }
            0x800EE6B8 => {
                cyc += 15;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[5]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[20], p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[21], p.r[2]);
                p.r[8] = p.lo;
                p.r[2] = p.r[3].wrapping_add(p.r[8]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[4] = ((p.r[2] as i32) >> 12) as u32;
                cur_pc = if b_taken { 0x800EE6FC } else { 0x800EE6F4 };
            }
            0x800EE6F4 => {
                cyc += 2;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                p.r[4] = ((p.r[2] as i32) >> 12) as u32;
                cur_pc = 0x800EE6FC;
            }
            0x800EE6FC => {
                cyc += 3;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[4]);
                let b_taken = (p.r[5] as i32) < 0;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x800EE7C0 } else { 0x800EE708 };
            }
            0x800EE708 => {
                cyc += 2;
                let b_taken = (p.r[4] as i32) < 0;
                p.r[2] = p.r[3] & 0xFF;
                if b_taken { p.cycles = cyc; p.pc = 0x800EE7C4; return; }
                cur_pc = 0x800EE710;
            }
            0x800EE710 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[3] & 0xFF;
                if b_taken { p.cycles = cyc; p.pc = 0x800EE7C4; return; }
                cur_pc = 0x800EE72C;
            }
            0x800EE72C => {
                cyc += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000006)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[3] & 0xFF;
                if b_taken { p.cycles = cyc; p.pc = 0x800EE7C4; return; }
                cur_pc = 0x800EE748;
            }
            0x800EE748 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[16]) as u32;
                p.r[3] = 0x00000001;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x800EE7BC } else { 0x800EE75C };
            }
            0x800EE75C => {
                cyc += 12;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000006)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[5], p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800EE790 } else { 0x800EE78C };
            }
            0x800EE78C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800EE78C); return;
            }
            0x800EE790 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800EE7A8 } else { 0x800EE79C };
            }
            0x800EE79C => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                cur_pc = if b_taken { 0x800EE7A8 } else { 0x800EE7A4 };
            }
            0x800EE7A4 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800EE7A4); return;
            }
            0x800EE7A8 => {
                cyc += 5;
                p.r[2] = p.lo;
                                p.r[2] = if (p.r[2] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                p.r[3] = p.r[2] ^ 0x1;
                cur_pc = 0x800EE7C0;
            }
            0x800EE7BC => {
                cyc += 1;
                p.r[3] = 0x00000001;
                cur_pc = 0x800EE7C0;
            }
            0x800EE7C0 => {
                cyc += 1;
                p.r[2] = p.r[3] & 0xFF;
                p.cycles = cyc; p.pc = 0x800EE7C4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ee7c4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800EE7C4 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x800EE918 } else { 0x800EE7CC };
            }
            0x800EE7CC => {
                cyc += 2;
                p.r[31] = 0x800EE7D4;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.cycles = cyc; p.pc = 0x800EE950; return;
            }
            0x800EE7D4 => {
                cyc += 4;
                p.r[3] = p.r8(p.r[17].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[3] == 0u32;
                p.r[18] = p.r[2];
                cur_pc = if b_taken { 0x800EE800 } else { 0x800EE7E4 };
            }
            0x800EE7E4 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000024)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[18] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                p.r[3] = p.r[2] ^ 0x1;
                cur_pc = 0x800EE804;
            }
            0x800EE800 => {
                cyc += 1;
                p.r[3] = 0x00000001;
                cur_pc = 0x800EE804;
            }
            0x800EE804 => {
                cyc += 3;
                p.r[2] = p.r[3] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[23] & 0xFF;
                cur_pc = if b_taken { 0x800EE91C } else { 0x800EE810 };
            }
            0x800EE810 => {
                cyc += 7;
                p.r[30] = p.r32(p.r[22].wrapping_add(0x00000008));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000044));
                                p.r[2] = p.r[18].wrapping_sub(p.r[2]);
                p.r[2] = if (p.r[2] as i32) < (p.r[30] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800EE900 } else { 0x800EE82C };
            }
            0x800EE82C => {
                cyc += 17;
                p.r[3] = p.r32(p.r[22].wrapping_add(0x0000000C));
                p.r[4] = p.r32(p.r[22].wrapping_add(0x00000010));
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                p.r[21] = p.r[21].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[21], p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                p.r[20] = p.r[20].wrapping_sub(p.r[4]);
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[20], p.r[2]);
                p.r[8] = p.lo;
                p.r[2] = p.r[3].wrapping_sub(p.r[8]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800EE874 } else { 0x800EE870 };
            }
            0x800EE870 => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                cur_pc = 0x800EE874;
            }
            0x800EE874 => {
                cyc += 16;
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[20], p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[21], p.r[2]);
                p.r[8] = p.lo;
                p.r[2] = p.r[3].wrapping_add(p.r[8]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x800EE8B8 } else { 0x800EE8B4 };
            }
            0x800EE8B4 => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                cur_pc = 0x800EE8B8;
            }
            0x800EE8B8 => {
                cyc += 4;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.r[31] = 0x800EE8C8;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.cycles = cyc; p.pc = 0x800EE950; return;
            }
            0x800EE8C8 => {
                cyc += 8;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000044));
                p.r[4] = p.r32(p.r[22].wrapping_add(0x00000014));
                                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = if (p.r[2] as i32) < (p.r[30] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800EE900 } else { 0x800EE8E8 };
            }
            0x800EE8E8 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[22]) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[19];
                p.r[2] = p.r[23] & 0xFF;
                cur_pc = if b_taken { 0x800EE91C } else { 0x800EE900 };
            }
            0x800EE900 => {
                cyc += 6;
                p.r[23] = 0x00000001;
                p.r[2] = 0x00000001;
                p.w8(p.r[17].wrapping_add(0x00000005), p.r[2] as u8);
                p.w16(p.r[17].wrapping_add(0x00000024), p.r[18] as u16);
                p.w16(p.r[17].wrapping_add(0x0000000C), p.r[19] as u16);
                p.w8(p.r[17], p.r[2] as u8);
                cur_pc = 0x800EE918;
            }
            0x800EE918 => {
                cyc += 1;
                p.r[2] = p.r[23] & 0xFF;
                cur_pc = 0x800EE91C;
            }
            0x800EE91C => {
                cyc += 13;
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
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800EE950 => {
                cyc += 5;
                p.r[8] = p.r[4];
                p.r[2] = p.r16(p.r[8].wrapping_add(0x00000006)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[9] = p.r[5];
                cur_pc = if b_taken { 0x800EE974 } else { 0x800EE964 };
            }
            0x800EE964 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[8].wrapping_add(0x00000004)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800EE988 } else { 0x800EE974 };
            }
            0x800EE974 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[8].wrapping_add(0x0000000C)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800EEBB8; return;
            }
            0x800EE988 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[8].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800EEAC8; return; }
                cur_pc = 0x800EE998;
            }
            0x800EE998 => {
                cyc += 17;
                p.r[6] = p.r16(p.r[8].wrapping_add(0x0000000C)) as u32;
                p.r[2] = p.r16(p.r[8].wrapping_add(0x0000000E)) as u32;
                p.r[3] = p.r16(p.r[8].wrapping_add(0x0000000C)) as u32;
                p.r[4] = p.r32(p.r[9]);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.op_mult(p.r[2], p.r[4]);
                p.r[4] = p.r16(p.r[8].wrapping_add(0x00000004)) as u32;
                p.r[2] = p.lo;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x800EE9E0 } else { 0x800EE9DC };
            }
            0x800EE9DC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800EE9DC); return;
            }
            0x800EE9E0 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                p.cycles = cyc; p.pc = if b_taken { 0x800EE9F8 } else { 0x800EE9EC }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ee9ec(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800EE9EC => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800EE9F8 } else { 0x800EE9F4 };
            }
            0x800EE9F4 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800EE9F4); return;
            }
            0x800EE9F8 => {
                cyc += 18;
                p.r[4] = p.lo;
                p.r[5] = p.r16(p.r[8].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r16(p.r[8].wrapping_add(0x00000012)) as u32;
                p.r[3] = p.r16(p.r[8].wrapping_add(0x00000010)) as u32;
                p.r[7] = p.r32(p.r[9]);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.op_mult(p.r[2], p.r[7]);
                p.r[2] = p.r16(p.r[8].wrapping_add(0x00000004)) as u32;
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800EEA44 } else { 0x800EEA40 };
            }
            0x800EEA40 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800EEA40); return;
            }
            0x800EEA44 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800EEA5C } else { 0x800EEA50 };
            }
            0x800EEA50 => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                cur_pc = if b_taken { 0x800EEA5C } else { 0x800EEA58 };
            }
            0x800EEA58 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800EEA58); return;
            }
            0x800EEA5C => {
                cyc += 17;
                p.r[2] = p.lo;
                p.r[6] = p.r[6] << 16;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[3] = p.r32(p.r[9].wrapping_add(0x00000004));
                p.r[6] = p.r[6].wrapping_add(p.r[4]);
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[7] = p.r[5].wrapping_sub(p.r[6]);
                p.op_mult(p.r[7], p.r[3]);
                p.r[2] = p.r16(p.r[8].wrapping_add(0x00000006)) as u32;
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800EEAA4 } else { 0x800EEAA0 };
            }
            0x800EEAA0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800EEAA0); return;
            }
            0x800EEAA4 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800EEABC } else { 0x800EEAB0 };
            }
            0x800EEAB0 => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                cur_pc = if b_taken { 0x800EEABC } else { 0x800EEAB8 };
            }
            0x800EEAB8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800EEAB8); return;
            }
            0x800EEABC => {
                cyc += 3;
                p.r[2] = p.lo;
                p.r[2] = p.r[6].wrapping_add(p.r[2]);
                p.cycles = cyc; p.pc = 0x800EEBB8; return;
            }
            0x800EEAC8 => {
                cyc += 9;
                p.r[3] = p.r16(p.r[8].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r16(p.r[8].wrapping_add(0x0000000C)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[7] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = p.r[7] != 0u32;
                cur_pc = if b_taken { 0x800EEB60 } else { 0x800EEAEC };
            }
            0x800EEAEC => {
                cyc += 17;
                p.r[3] = p.r16(p.r[8].wrapping_add(0x0000000E)) as u32;
                p.r[2] = p.r16(p.r[8].wrapping_add(0x0000000C)) as u32;
                p.r[4] = p.r16(p.r[8].wrapping_add(0x0000000C)) as u32;
                p.r[5] = p.r32(p.r[9]);
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[7] = p.r[3].wrapping_sub(p.r[2]);
                p.op_mult(p.r[7], p.r[5]);
                p.r[2] = p.r16(p.r[8].wrapping_add(0x00000004)) as u32;
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800EEB34 } else { 0x800EEB30 };
            }
            0x800EEB30 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800EEB30); return;
            }
            0x800EEB34 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800EEB4C } else { 0x800EEB40 };
            }
            0x800EEB40 => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                cur_pc = if b_taken { 0x800EEB4C } else { 0x800EEB48 };
            }
            0x800EEB48 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800EEB48); return;
            }
            0x800EEB4C => {
                cyc += 5;
                p.r[2] = p.lo;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.cycles = cyc; p.pc = 0x800EEBB8; return;
            }
            0x800EEB60 => {
                cyc += 11;
                p.r[3] = p.r16(p.r[8].wrapping_add(0x0000000C)) as u32;
                p.r[2] = p.r32(p.r[9].wrapping_add(0x00000004));
                                p.op_mult(p.r[7], p.r[2]);
                p.r[2] = p.r16(p.r[8].wrapping_add(0x00000006)) as u32;
                p.r[4] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_div(p.r[4], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800EEB90 } else { 0x800EEB8C };
            }
            0x800EEB8C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800EEB8C); return;
            }
            0x800EEB90 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                if b_taken { p.cycles = cyc; p.pc = 0x800EEBA8; return; }
                cur_pc = 0x800EEB9C;
            }
            0x800EEB9C => {
                cyc += 2;
                let b_taken = p.r[4] != p.r[1];
                p.cycles = cyc; p.pc = if b_taken { 0x800EEBA8 } else { 0x800EEBA4 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800eeba4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800EEBA4 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800EEBA4); return;
            }
            0x800EEBA8 => {
                cyc += 4;
                p.r[2] = p.lo;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                cur_pc = 0x800EEBB8;
            }
            0x800EEBB8 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800EEBC0 => {
                cyc += 29;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[22]);
                p.r[22] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[23]);
                p.r[23] = p.r[6];
                p.r[2] = p.r[23] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[23]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x801B0000;
                p.r[3] = 0x801B0418;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.r[20] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[5] = p.r32(p.r[16].wrapping_add(0x0000003C));
                p.r[3] = p.r32(p.r[20].wrapping_add(0x00000014));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000040));
                p.r[2] = p.r32(p.r[20].wrapping_add(0x00000018));
                p.r[18] = p.r[5].wrapping_sub(p.r[3]);
                p.r[19] = p.r[4].wrapping_sub(p.r[2]);
                p.r[4] = p.r[18];
                p.r[31] = 0x800EEC34;
                p.r[5] = p.r[19];
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x800EEC34 => {
                cyc += 7;
                p.r[3] = p.r16(p.r[20].wrapping_add(0x0000000A)) as u32;
                p.r[17] = p.r[2];
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < 2049 { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.w8(p.r[29].wrapping_add(0x00000010), 0u32 as u8);
                cur_pc = if b_taken { 0x800EEC5C } else { 0x800EEC50 };
            }
            0x800EEC50 => {
                cyc += 2;
                let b_taken = (p.r[17] as i32) >= 0;
                cur_pc = if b_taken { 0x800EEC5C } else { 0x800EEC58 };
            }
            0x800EEC58 => {
                cyc += 1;
                p.r[17] = p.r[17].wrapping_add(0x00001000);
                cur_pc = 0x800EEC5C;
            }
            0x800EEC5C => {
                cyc += 7;
                p.r[2] = p.r16(p.r[20].wrapping_add(0x00000008)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800EEDE8; return; }
                cur_pc = 0x800EEC78;
            }
            0x800EEC78 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[20].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[17] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.op_mult(p.r[18], p.r[18]);
                if b_taken { p.cycles = cyc; p.pc = 0x800EEDE8; return; }
                cur_pc = 0x800EEC94;
            }
            0x800EEC94 => {
                cyc += 7;
                p.r[2] = p.lo;
                                                p.op_mult(p.r[19], p.r[19]);
                p.r[3] = p.lo;
                p.r[31] = 0x800EECB0;
                p.r[4] = p.r[2].wrapping_add(p.r[3]);
                p.cycles = cyc; p.pc = 0x8013FC44; return;
            }
            0x800EECB0 => {
                cyc += 7;
                p.r[3] = p.r16(p.r[20].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r[2];
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = if (p.r[5] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800EEDE8; return; }
                cur_pc = 0x800EECCC;
            }
            0x800EECCC => {
                cyc += 7;
                p.r[2] = p.r16(p.r[20].wrapping_add(0x00000006)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[20];
                if b_taken { p.cycles = cyc; p.pc = 0x800EEDE8; return; }
                cur_pc = 0x800EECE8;
            }
            0x800EECE8 => {
                cyc += 2;
                p.r[31] = 0x800EECF0;
                p.r[6] = p.r[17];
                p.cycles = cyc; p.pc = 0x800EEE28; return;
            }
            0x800EECF0 => {
                cyc += 4;
                p.r[3] = p.r8(p.r[16].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[3] == 0u32;
                p.r[21] = p.r[2];
                cur_pc = if b_taken { 0x800EED1C } else { 0x800EED00 };
            }
            0x800EED00 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000024)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[21] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                p.r[2] = p.r[2] ^ 0x1;
                cur_pc = 0x800EED20;
            }
            0x800EED1C => {
                cyc += 1;
                p.r[2] = 0x00000001;
                cur_pc = 0x800EED20;
            }
            0x800EED20 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800EEDE8; return; }
                cur_pc = 0x800EED2C;
            }
            0x800EED2C => {
                cyc += 7;
                p.r[30] = p.r32(p.r[22].wrapping_add(0x00000008));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000044));
                                p.r[2] = p.r[21].wrapping_sub(p.r[2]);
                p.r[2] = if (p.r[2] as i32) < (p.r[30] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[7] = 0x00000001;
                cur_pc = if b_taken { 0x800EEDD0 } else { 0x800EED48 };
            }
            0x800EED48 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[22].wrapping_add(0x0000000C));
                p.r[3] = p.r32(p.r[22].wrapping_add(0x00000010));
                p.r[18] = p.r[18].wrapping_sub(p.r[2]);
                p.r[19] = p.r[19].wrapping_sub(p.r[3]);
                p.r[4] = p.r[18];
                p.r[31] = 0x800EED64;
                p.r[5] = p.r[19];
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x800EED64 => {
                cyc += 9;
                p.op_mult(p.r[18], p.r[18]);
                p.r[3] = p.lo;
                                                p.op_mult(p.r[19], p.r[19]);
                p.r[17] = p.r[2];
                p.r[8] = p.lo;
                p.r[31] = 0x800EED88;
                p.r[4] = p.r[3].wrapping_add(p.r[8]);
                p.cycles = cyc; p.pc = 0x8013FC44; return;
            }
            0x800EED88 => {
                cyc += 4;
                p.r[4] = p.r[20];
                p.r[5] = p.r[2];
                p.r[31] = 0x800EED98;
                p.r[6] = p.r[17];
                p.cycles = cyc; p.pc = 0x800EEE28; return;
            }
            0x800EED98 => {
                cyc += 8;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000044));
                p.r[4] = p.r32(p.r[22].wrapping_add(0x00000014));
                                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = if (p.r[2] as i32) < (p.r[30] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[7] = 0x00000001;
                cur_pc = if b_taken { 0x800EEDD0 } else { 0x800EEDB8 };
            }
            0x800EEDB8 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[22]) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[23];
                if b_taken { p.cycles = cyc; p.pc = 0x800EEDE8; return; }
                cur_pc = 0x800EEDD0;
            }
            0x800EEDD0 => {
                cyc += 6;
                p.r[2] = 0x00000001;
                p.w8(p.r[29].wrapping_add(0x00000010), p.r[7] as u8);
                p.w8(p.r[16].wrapping_add(0x00000005), p.r[2] as u8);
                p.w16(p.r[16].wrapping_add(0x00000024), p.r[21] as u16);
                p.w16(p.r[16].wrapping_add(0x0000000C), p.r[23] as u16);
                p.w8(p.r[16], p.r[2] as u8);
                p.cycles = cyc; p.pc = 0x800EEDE8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800eede8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800EEDE8 => {
                cyc += 16;
                p.r[7] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                                p.r[2] = p.r[7];
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800EEE28 => {
                cyc += 8;
                p.r[7] = p.r[4];
                p.r[2] = p.r16(p.r[7].wrapping_add(0x00000008)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[8] = p.r[6].wrapping_sub(p.r[2]);
                let b_taken = (p.r[8] as i32) >= 0;
                p.r[2] = if (p.r[8] as i32) < 181 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800EEE64 } else { 0x800EEE48 };
            }
            0x800EEE48 => {
                cyc += 1;
                p.r[8] = p.r[8].wrapping_add(0x00001000);
                cur_pc = 0x800EEE4C;
            }
            0x800EEE4C => {
                cyc += 2;
                let b_taken = (p.r[8] as i32) < 0;
                p.r[8] = p.r[8].wrapping_add(0x00001000);
                cur_pc = if b_taken { 0x800EEE4C } else { 0x800EEE54 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800EEE54 => {
                cyc += 3;
                p.r[8] = p.r[8].wrapping_add(0xFFFFF000);
                p.r[2] = if (p.r[8] as i32) < 181 { 1 } else { 0 };
                cur_pc = 0x800EEE64;
            }
            0x800EEE60 => {
                cyc += 1;
                p.r[2] = if (p.r[8] as i32) < 181 { 1 } else { 0 };
                cur_pc = 0x800EEE64;
            }
            0x800EEE64 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[8].wrapping_add(0xFFFFF000);
                cur_pc = if b_taken { 0x800EEE60 } else { 0x800EEE6C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800EEE6C => {
                cyc += 21;
                p.r[8] = p.r[8].wrapping_add(0x00001000);
                p.r[3] = p.r16(p.r[7].wrapping_add(0x0000000A)) as u32;
                p.r[2] = p.r16(p.r[7].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r16(p.r[7].wrapping_add(0x00000004)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[9] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4] << 16;
                p.r[3] = p.r16(p.r[7].wrapping_add(0x00000006)) as u32;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[11] = p.r[5].wrapping_sub(p.r[4]);
                p.r[2] = p.r16(p.r[7].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r8(p.r[7].wrapping_add(0x00000001)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[4] == 0u32;
                p.r[10] = p.r[3].wrapping_sub(p.r[2]);
                if b_taken { p.cycles = cyc; p.pc = 0x800EEFD8; return; }
                cur_pc = 0x800EEEC0;
            }
            0x800EEEC0 => {
                cyc += 15;
                p.r[5] = p.r16(p.r[7].wrapping_add(0x0000000C)) as u32;
                p.r[2] = p.r16(p.r[7].wrapping_add(0x0000000E)) as u32;
                p.r[3] = p.r16(p.r[7].wrapping_add(0x0000000C)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.op_mult(p.r[2], p.r[8]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[9]);
                let b_taken = p.r[9] != 0u32;
                cur_pc = if b_taken { 0x800EEF00 } else { 0x800EEEFC };
            }
            0x800EEEFC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800EEEFC); return;
            }
            0x800EEF00 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[9] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800EEF18 } else { 0x800EEF0C };
            }
            0x800EEF0C => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800EEF18 } else { 0x800EEF14 };
            }
            0x800EEF14 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800EEF14); return;
            }
            0x800EEF18 => {
                cyc += 16;
                p.r[6] = p.lo;
                p.r[4] = p.r16(p.r[7].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r16(p.r[7].wrapping_add(0x00000012)) as u32;
                p.r[3] = p.r16(p.r[7].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.op_mult(p.r[2], p.r[8]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[9]);
                let b_taken = p.r[9] != 0u32;
                cur_pc = if b_taken { 0x800EEF5C } else { 0x800EEF58 };
            }
            0x800EEF58 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800EEF58); return;
            }
            0x800EEF5C => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[9] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800EEF74 } else { 0x800EEF68 };
            }
            0x800EEF68 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800EEF74 } else { 0x800EEF70 };
            }
            0x800EEF70 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800EEF70); return;
            }
            0x800EEF74 => {
                cyc += 15;
                p.r[2] = p.lo;
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5].wrapping_add(p.r[6]);
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r[4].wrapping_sub(p.r[5]);
                p.op_mult(p.r[2], p.r[11]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[10]);
                let b_taken = p.r[10] != 0u32;
                cur_pc = if b_taken { 0x800EEFB4 } else { 0x800EEFB0 };
            }
            0x800EEFB0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800EEFB0); return;
            }
            0x800EEFB4 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[10] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800EEFCC } else { 0x800EEFC0 };
            }
            0x800EEFC0 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800EEFCC } else { 0x800EEFC8 };
            }
            0x800EEFC8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800EEFC8); return;
            }
            0x800EEFCC => {
                cyc += 3;
                p.r[2] = p.lo;
                p.r[2] = p.r[5].wrapping_add(p.r[2]);
                p.cycles = cyc; p.pc = 0x800EF0A8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800eefd8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800EEFD8 => {
                cyc += 9;
                p.r[3] = p.r16(p.r[7].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r16(p.r[7].wrapping_add(0x0000000C)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = p.r[2] != 0u32;
                p.op_mult(p.r[2], p.r[11]);
                cur_pc = if b_taken { 0x800EF05C } else { 0x800EEFFC };
            }
            0x800EEFFC => {
                cyc += 14;
                p.r[3] = p.r16(p.r[7].wrapping_add(0x0000000E)) as u32;
                p.r[2] = p.r16(p.r[7].wrapping_add(0x0000000C)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[3].wrapping_sub(p.r[2]);
                p.op_mult(p.r[2], p.r[8]);
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[9]);
                let b_taken = p.r[9] != 0u32;
                cur_pc = if b_taken { 0x800EF038 } else { 0x800EF034 };
            }
            0x800EF034 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800EF034); return;
            }
            0x800EF038 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[9] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800EF050 } else { 0x800EF044 };
            }
            0x800EF044 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800EF050 } else { 0x800EF04C };
            }
            0x800EF04C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800EF04C); return;
            }
            0x800EF050 => {
                cyc += 3;
                p.r[3] = p.lo;
                cur_pc = 0x800EF094;
            }
            0x800EF05C => {
                cyc += 6;
                p.r[2] = p.lo;
                                                p.op_div(p.r[2], p.r[10]);
                let b_taken = p.r[10] != 0u32;
                cur_pc = if b_taken { 0x800EF078 } else { 0x800EF074 };
            }
            0x800EF074 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800EF074); return;
            }
            0x800EF078 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[10] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800EF090 } else { 0x800EF084 };
            }
            0x800EF084 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800EF090 } else { 0x800EF08C };
            }
            0x800EF08C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800EF08C); return;
            }
            0x800EF090 => {
                cyc += 1;
                p.r[3] = p.lo;
                cur_pc = 0x800EF094;
            }
            0x800EF094 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[7].wrapping_add(0x0000000C)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                cur_pc = 0x800EF0A8;
            }
            0x800EF0A8 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800EF0B0 => {
                cyc += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[18] = p.r[5];
                if b_taken { p.cycles = cyc; p.pc = 0x800EF280; return; }
                cur_pc = 0x800EF0D8;
            }
            0x800EF0D8 => {
                cyc += 2;
                p.r[31] = 0x800EF0E0;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800EF0E0 => {
                cyc += 9;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000014)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[3] = p.lo;
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800EF108 } else { 0x800EF104 };
            }
            0x800EF104 => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x0000001F);
                cur_pc = 0x800EF108;
            }
            0x800EF108 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000012)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[17] = ((p.r[3] as i32) >> 5) as u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800EF174; return; }
                cur_pc = 0x800EF11C;
            }
            0x800EF11C => {
                cyc += 2;
                p.r[31] = 0x800EF124;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800EF124 => {
                cyc += 15;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000012)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 15) as u32;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000012)) as u32;
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.lo;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800EF164 } else { 0x800EF160 };
            }
            0x800EF160 => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x0000000F);
                cur_pc = 0x800EF164;
            }
            0x800EF164 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 4) as u32;
                p.w16(p.r[16].wrapping_add(0x0000002C), p.r[2] as u16);
                p.r[17] = p.r[17].wrapping_add(0xFFFFFFFF);
                p.cycles = cyc; p.pc = 0x800EF178; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ef174(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800EF174 => {
                cyc += 1;
                p.w16(p.r[16].wrapping_add(0x0000002C), 0u32 as u16);
                cur_pc = 0x800EF178;
            }
            0x800EF178 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000002C)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800EF194 } else { 0x800EF190 };
            }
            0x800EF190 => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x0000001F);
                cur_pc = 0x800EF194;
            }
            0x800EF194 => {
                cyc += 3;
                p.r[2] = ((p.r[2] as i32) >> 5) as u32;
                p.r[31] = 0x800EF1A0;
                p.r[17] = p.r[17].wrapping_add(p.r[2]);
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800EF1A0 => {
                cyc += 6;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 11) as u32;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[2] = if (p.r[2] as i32) < (p.r[17] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EF1D0 } else { 0x800EF1B8 };
            }
            0x800EF1B8 => {
                cyc += 2;
                p.r[31] = 0x800EF1C0;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800EF1C0 => {
                cyc += 4;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000012)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000012), p.r[3] as u16);
                cur_pc = 0x800EF1D0;
            }
            0x800EF1D0 => {
                cyc += 13;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000016)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.w16(p.r[16].wrapping_add(0x00000016), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000016)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000024)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EF274 } else { 0x800EF204 };
            }
            0x800EF204 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000012)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 9 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[18] & 0xFF;
                cur_pc = if b_taken { 0x800EF248 } else { 0x800EF220 };
            }
            0x800EF220 => {
                cyc += 10;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000016)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000024)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0x0000000A);
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[18] & 0xFF;
                cur_pc = if b_taken { 0x800EF274 } else { 0x800EF248 };
            }
            0x800EF248 => {
                cyc += 4;
                p.w8(p.r[16].wrapping_add(0x00000001), 0u32 as u8);
                p.w16(p.r[16].wrapping_add(0x00000012), 0u32 as u16);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800EF268 } else { 0x800EF258 };
            }
            0x800EF258 => {
                cyc += 4;
                p.w8(p.r[16], 0u32 as u8);
                p.w16(p.r[16].wrapping_add(0x00000016), 0u32 as u16);
                cur_pc = 0x800EF274;
            }
            0x800EF268 => {
                cyc += 3;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000024)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000016), p.r[2] as u16);
                cur_pc = 0x800EF274;
            }
            0x800EF274 => {
                cyc += 3;
                p.w16(p.r[16].wrapping_add(0x00000028), 0u32 as u16);
                cur_pc = 0x800EF324;
            }
            0x800EF280 => {
                cyc += 2;
                p.r[31] = 0x800EF288;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800EF288 => {
                cyc += 13;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000024)) as u32;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000016)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3] << 5;
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800EF2C0 } else { 0x800EF2BC };
            }
            0x800EF2BC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800EF2BC); return;
            }
            0x800EF2C0 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800EF2D8 } else { 0x800EF2CC };
            }
            0x800EF2CC => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                cur_pc = if b_taken { 0x800EF2D8 } else { 0x800EF2D4 };
            }
            0x800EF2D4 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800EF2D4); return;
            }
            0x800EF2D8 => {
                cyc += 5;
                p.r[3] = p.lo;
                                p.w16(p.r[16].wrapping_add(0x00000014), p.r[3] as u16);
                p.r[31] = 0x800EF2EC;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800EF2EC => {
                cyc += 12;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000028)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000028), p.r[3] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000024)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000016), p.r[2] as u16);
                p.r[2] = p.r[18] & 0xFF;
                p.w8(p.r[16].wrapping_add(0x00000001), 0u32 as u8);
                p.w16(p.r[16].wrapping_add(0x00000012), 0u32 as u16);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800EF324 } else { 0x800EF31C };
            }
            0x800EF31C => {
                cyc += 2;
                p.w8(p.r[16], 0u32 as u8);
                p.w16(p.r[16].wrapping_add(0x00000016), 0u32 as u16);
                cur_pc = 0x800EF324;
            }
            0x800EF324 => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ef340(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800EF340 => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFE98);
                p.w32(p.r[29].wrapping_add(0x0000015C), p.r[21]);
                p.r[21] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000154), p.r[19]);
                p.r[19] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000160), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000158), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000150), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000014C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000148), p.r[16]);
                p.r[20] = p.r32(p.r[21].wrapping_add(0x00000008));
                p.r[31] = 0x800EF374;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.cycles = cyc; p.pc = 0x800F34D4; return;
            }
            0x800EF374 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[21]);
                p.r[5] = p.r32(p.r[21].wrapping_add(0x00000004));
                p.r[31] = 0x800EF384;
                p.r[6] = p.r[20];
                p.cycles = cyc; p.pc = 0x800EFF34; return;
            }
            0x800EF384 => {
                cyc += 19;
                p.r[3] = 0x00000078;
                p.r[17] = p.r[2];
                p.r[2] = p.r[17] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.r[2] = p.r[2] << 2;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000001C), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), 0u32);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF985C));
                p.r[4] = p.r[29].wrapping_add(0x00000064);
                p.r[5] = p.r[21];
                p.r[6] = 0x0000000C;
                p.w8(p.r[29].wrapping_add(0x0000002D), 0u32 as u8);
                p.w16(p.r[29].wrapping_add(0x0000004E), p.r[2] as u16);
                p.r[31] = 0x800EF3D0;
                p.w16(p.r[29].wrapping_add(0x0000004C), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x80138878; return;
            }
            0x800EF3D0 => {
                cyc += 12;
                p.w8(p.r[29].wrapping_add(0x00000028), 0u32 as u8);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAF92)) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[3] = p.r8(p.r[1].wrapping_add(0xFFFFAFB5)) as u32;
                p.r[16] = p.r[2];
                p.r[18] = p.r[3] & 0xFF;
                p.r[2] = if (p.r[18] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x800EF42C } else { 0x800EF400 };
            }
            0x800EF400 => {
                cyc += 3;
                p.r[5] = p.r[29].wrapping_add(0x00000028);
                p.r[31] = 0x800EF40C;
                p.r[6] = p.r[16];
                p.cycles = cyc; p.pc = 0x800EE5F0; return;
            }
            0x800EF40C => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EF41C } else { 0x800EF418 };
            }
            0x800EF418 => {
                cyc += 1;
                p.r[19] = 0x00000001;
                cur_pc = 0x800EF41C;
            }
            0x800EF41C => {
                cyc += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[18] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x800EF400 } else { 0x800EF42C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800EF42C => {
                cyc += 6;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAA3D)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800EF450 } else { 0x800EF444 };
            }
            0x800EF444 => {
                cyc += 3;
                p.r[20] = p.r[20].wrapping_add(0xFFFFFFD8);
                let b_taken = (p.r[20] as i32) >= 0;
                p.r[2] = p.r[19] & 0xFF;
                cur_pc = if b_taken { 0x800EF458 } else { 0x800EF450 };
            }
            0x800EF450 => {
                cyc += 2;
                p.r[19] = 0x00000001;
                p.r[2] = 0x00000001;
                cur_pc = 0x800EF458;
            }
            0x800EF458 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EF374 } else { 0x800EF460 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800EF460 => {
                cyc += 11;
                p.r[2] = (p.r16(p.r[29].wrapping_add(0x0000004C)) as i16 as i32) as u32;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000160));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000015C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000158));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000154));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000150));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000014C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000148));
                p.r[29] = p.r[29].wrapping_add(0x00000168);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800EF48C => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                let b_taken = p.r[5] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                cur_pc = if b_taken { 0x800EF4B8 } else { 0x800EF4A4 };
            }
            0x800EF4A4 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x000000C8)) as u32;
                p.r[16] = p.r[4].wrapping_add(0x000006DC);
                p.r[2] = p.r[2] << 16;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                cur_pc = 0x800EF4EC;
            }
            0x800EF4B8 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000046A)) as u32;
                p.r[16] = p.r[4].wrapping_add(0x0000071C);
                p.r[2] = p.r[2] << 16;
                p.r[31] = 0x800EF4CC;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x800EF4CC => {
                cyc += 3;
                p.r[3] = 0x00000008;
                let b_taken = p.r[2] != p.r[3];
                p.r[11] = 0x7FFF0000;
                cur_pc = if b_taken { 0x800EF4F0 } else { 0x800EF4D8 };
            }
            0x800EF4D8 => {
                cyc += 4;
                p.r[2] = p.r[17].wrapping_add(0xFFFFFFFC);
                p.r[2] = if p.r[2] < 0x00000004 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EF4F0 } else { 0x800EF4E8 };
            }
            0x800EF4E8 => {
                cyc += 1;
                p.r[17] = 0x00000018;
                cur_pc = 0x800EF4EC;
            }
            0x800EF4EC => {
                cyc += 1;
                p.r[11] = 0x7FFF0000;
                cur_pc = 0x800EF4F0;
            }
            0x800EF4F0 => {
                cyc += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x602B6];
                p.r[11] = p.r[11] | 0xFFFF;
                p.r[9] = 0x00000000;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[10] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x800EF5B4; return; }
                cur_pc = 0x800EF508;
            }
            0x800EF508 => {
                cyc += 2;
                p.r[12] = p.r[2];
                p.r[8] = 0x00000000;
                cur_pc = 0x800EF510;
            }
            0x800EF510 => {
                cyc += 6;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[8]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00001DFF)) as i8 as i32) as u32;
                                let b_taken = p.r[2] != p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x800EF5A4; return; }
                cur_pc = 0x800EF528;
            }
            0x800EF528 => {
                cyc += 17;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[8]);
                p.r[7] = p.r32(p.r[1].wrapping_add(0x00001DE8));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[8]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x00001DEC));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[8]);
                p.r[6] = (p.r16(p.r[1].wrapping_add(0x00001DF0)) as i16 as i32) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[2] = p.r[2].wrapping_sub(p.r[7]);
                p.r[4] = p.r[4].wrapping_sub(p.r[5]);
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.cycles = cyc; p.pc = if b_taken { 0x800EF570 } else { 0x800EF56C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ef56c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800EF56C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800EF570;
            }
            0x800EF570 => {
                cyc += 2;
                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x800EF57C } else { 0x800EF578 };
            }
            0x800EF578 => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x800EF57C;
            }
            0x800EF57C => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800EF58C } else { 0x800EF588 };
            }
            0x800EF588 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800EF58C;
            }
            0x800EF58C => {
                cyc += 4;
                p.r[3] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = if (p.r[3] as i32) < (p.r[11] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EF5A4 } else { 0x800EF59C };
            }
            0x800EF59C => {
                cyc += 2;
                p.r[10] = p.r[9];
                p.r[11] = p.r[3];
                cur_pc = 0x800EF5A4;
            }
            0x800EF5A4 => {
                cyc += 4;
                p.r[9] = p.r[9].wrapping_add(0x00000001);
                p.r[2] = if (p.r[9] as i32) < (p.r[12] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[8] = p.r[8].wrapping_add(0x00000018);
                if b_taken { p.cycles = cyc; p.pc = 0x800EF510; return; }
                cur_pc = 0x800EF5B4;
            }
            0x800EF5B4 => {
                cyc += 7;
                p.r[2] = p.r[10];
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800EF5D0 => {
                cyc += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB0);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[23]);
                p.r[23] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[30]);
                p.r[30] = p.r[5];
                p.r[2] = p.r[30] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                cur_pc = if b_taken { 0x800EF61C } else { 0x800EF60C };
            }
            0x800EF60C => {
                cyc += 4;
                p.r[18] = p.r[23].wrapping_add(0x000006DC);
                p.r[19] = p.r[23].wrapping_add(0x0000014C);
                p.r[17] = p.r[23].wrapping_add(0x000005A4);
                cur_pc = 0x800EF628;
            }
            0x800EF61C => {
                cyc += 3;
                p.r[18] = p.r[23].wrapping_add(0x0000071C);
                p.r[19] = p.r[23].wrapping_add(0x000004FC);
                p.r[17] = p.r[23].wrapping_add(0x000005E4);
                cur_pc = 0x800EF628;
            }
            0x800EF628 => {
                cyc += 23;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000048)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000004E)) as u32;
                p.r[16] = p.r[18].wrapping_add(0x00000050);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000042)) as u32;
                p.r[4] = p.r[16];
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.r[6] = p.r[17].wrapping_add(0x00000048);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[31] = 0x800EF684;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x800EF684 => {
                cyc += 37;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000048));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000054), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000004C));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000058), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000050));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x0000005C), p.r[2]);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000048)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[3]);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000004E)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000042)) as u32;
                p.r[4] = p.r[16];
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.r[6] = p.r[17].wrapping_add(0x00000090);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[31] = 0x800EF718;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x800EF718 => {
                cyc += 38;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000090));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x0000009C), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000094));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x000000A0), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000098));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x000000A4), p.r[2]);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000048)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000050)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000042)) as u32;
                p.r[4] = p.r[16];
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.r[6] = p.r[17].wrapping_add(0x000000D8);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[31] = 0x800EF7B0;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x800EF7B0 => {
                cyc += 37;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000000D8));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x000000E4), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000000DC));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x000000E8), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000000E0));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x000000EC), p.r[2]);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000048)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[3]);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000050)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000042)) as u32;
                p.r[4] = p.r[16];
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.r[6] = p.r[17].wrapping_add(0x00000120);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[31] = 0x800EF844;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ef844(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800EF844 => {
                cyc += 21;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000120));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x0000012C), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000124));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000130), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000128));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000134), p.r[2]);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000008)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800EF89C } else { 0x800EF898 };
            }
            0x800EF898 => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x0000001F);
                cur_pc = 0x800EF89C;
            }
            0x800EF89C => {
                cyc += 8;
                p.r[2] = ((p.r[2] as i32) >> 5) as u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800EF8C0 } else { 0x800EF8BC };
            }
            0x800EF8BC => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x0000001F);
                cur_pc = 0x800EF8C0;
            }
            0x800EF8C0 => {
                cyc += 8;
                p.r[2] = ((p.r[2] as i32) >> 5) as u32;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000C)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[4] = p.r[18].wrapping_add(0x00000090);
                cur_pc = if b_taken { 0x800EF8E4 } else { 0x800EF8E0 };
            }
            0x800EF8E0 => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x0000001F);
                cur_pc = 0x800EF8E4;
            }
            0x800EF8E4 => {
                cyc += 5;
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.r[6] = p.r[17].wrapping_add(0x0000000C);
                p.r[2] = ((p.r[2] as i32) >> 5) as u32;
                p.r[31] = 0x800EF8F8;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x800EF8F8 => {
                cyc += 48;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000054));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000000C));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000054), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000058));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000058), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000005C));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000014));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x0000005C), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000005C));
                                p.w16(p.r[17].wrapping_add(0x00000034), p.r[2] as u16);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000009C));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000000C));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x0000009C), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000000A0));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x000000A0), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000000A4));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000014));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x000000A4), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000000A4));
                                p.w16(p.r[17].wrapping_add(0x0000007C), p.r[2] as u16);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000000E4));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000000C));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x000000E4), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000000E8));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x000000E8), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000000EC));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000014));
                cur_pc = 0x800EF9B8;
            }
            0x800EF9B8 => {
                cyc += 29;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x000000EC), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000000EC));
                                p.w16(p.r[17].wrapping_add(0x000000C4), p.r[2] as u16);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000012C));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000000C));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x0000012C), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000130));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000130), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000134));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000014));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x00000134), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000134));
                                p.w16(p.r[17].wrapping_add(0x0000010C), p.r[2] as u16);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000054));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000058));
                p.r[6] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[31] = 0x800EFA2C;
                p.cycles = cyc; p.pc = 0x800EFF34; return;
            }
            0x800EFA2C => {
                cyc += 5;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000009C));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x000000A0));
                p.r[6] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[31] = 0x800EFA40;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800EFF34; return;
            }
            0x800EFA40 => {
                cyc += 5;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x000000E4));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x000000E8));
                p.r[6] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[31] = 0x800EFA54;
                p.r[21] = p.r[2];
                p.cycles = cyc; p.pc = 0x800EFF34; return;
            }
            0x800EFA54 => {
                cyc += 5;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000012C));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000130));
                p.r[6] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[31] = 0x800EFA68;
                p.r[20] = p.r[2];
                p.cycles = cyc; p.pc = 0x800EFF34; return;
            }
            0x800EFA68 => {
                cyc += 8;
                p.r[3] = p.r16(p.r[18].wrapping_add(0x0000000A)) as u32;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000070)) as u32;
                p.r[18] = p.r[2];
                p.r[3] = if 0u32 < p.r[3] { 1 } else { 0 };
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let b_taken = p.r[16] == p.r[4];
                p.r[22] = p.r[3];
                cur_pc = if b_taken { 0x800EFAB8 } else { 0x800EFA88 };
            }
            0x800EFA88 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000000B8)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[16] == p.r[2];
                p.r[7] = 0x00000001;
                cur_pc = if b_taken { 0x800EFABC } else { 0x800EFAA0 };
            }
            0x800EFAA0 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000100)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[16] != p.r[2];
                p.r[7] = 0x00000000;
                cur_pc = if b_taken { 0x800EFABC } else { 0x800EFAB8 };
            }
            0x800EFAB8 => {
                cyc += 1;
                p.r[7] = 0x00000001;
                cur_pc = 0x800EFABC;
            }
            0x800EFABC => {
                cyc += 7;
                p.r[6] = p.r16(p.r[19].wrapping_add(0x0000003E)) as u32;
                p.r[4] = p.r[17].wrapping_add(0x00000018);
                p.r[5] = p.r[16];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[22]);
                p.r[6] = p.r[6] << 16;
                p.r[31] = 0x800EFAD8;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800EFCBC; return;
            }
            0x800EFAD8 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000028)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[21] == p.r[2];
                p.r[7] = 0x00000001;
                cur_pc = if b_taken { 0x800EFB24 } else { 0x800EFAF0 };
            }
            0x800EFAF0 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000000B8)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[21] == p.r[2];
                cur_pc = if b_taken { 0x800EFB24 } else { 0x800EFB08 };
            }
            0x800EFB08 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000100)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[21] != p.r[2];
                p.r[7] = 0x00000000;
                cur_pc = if b_taken { 0x800EFB24 } else { 0x800EFB20 };
            }
            0x800EFB20 => {
                cyc += 1;
                p.r[7] = 0x00000001;
                cur_pc = 0x800EFB24;
            }
            0x800EFB24 => {
                cyc += 7;
                p.r[6] = p.r16(p.r[19].wrapping_add(0x0000003E)) as u32;
                p.r[4] = p.r[17].wrapping_add(0x00000060);
                p.r[5] = p.r[21];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[22]);
                p.r[6] = p.r[6] << 16;
                p.r[31] = 0x800EFB40;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800EFCBC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800efb40(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800EFB40 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000028)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[20] == p.r[2];
                p.r[7] = 0x00000001;
                cur_pc = if b_taken { 0x800EFB8C } else { 0x800EFB58 };
            }
            0x800EFB58 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000070)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[20] == p.r[2];
                cur_pc = if b_taken { 0x800EFB8C } else { 0x800EFB70 };
            }
            0x800EFB70 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000100)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[20] != p.r[2];
                p.r[7] = 0x00000000;
                cur_pc = if b_taken { 0x800EFB8C } else { 0x800EFB88 };
            }
            0x800EFB88 => {
                cyc += 1;
                p.r[7] = 0x00000001;
                cur_pc = 0x800EFB8C;
            }
            0x800EFB8C => {
                cyc += 7;
                p.r[6] = p.r16(p.r[19].wrapping_add(0x0000003E)) as u32;
                p.r[4] = p.r[17].wrapping_add(0x000000A8);
                p.r[5] = p.r[20];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[22]);
                p.r[6] = p.r[6] << 16;
                p.r[31] = 0x800EFBA8;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800EFCBC; return;
            }
            0x800EFBA8 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000028)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[18] == p.r[2];
                p.r[7] = 0x00000001;
                cur_pc = if b_taken { 0x800EFBF4 } else { 0x800EFBC0 };
            }
            0x800EFBC0 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000070)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[18] == p.r[2];
                cur_pc = if b_taken { 0x800EFBF4 } else { 0x800EFBD8 };
            }
            0x800EFBD8 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000000B8)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[18] != p.r[2];
                p.r[7] = 0x00000000;
                cur_pc = if b_taken { 0x800EFBF4 } else { 0x800EFBF0 };
            }
            0x800EFBF0 => {
                cyc += 1;
                p.r[7] = 0x00000001;
                cur_pc = 0x800EFBF4;
            }
            0x800EFBF4 => {
                cyc += 7;
                p.r[6] = p.r16(p.r[19].wrapping_add(0x0000003E)) as u32;
                p.r[4] = p.r[17].wrapping_add(0x000000F0);
                p.r[5] = p.r[18];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[22]);
                p.r[6] = p.r[6] << 16;
                p.r[31] = 0x800EFC10;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800EFCBC; return;
            }
            0x800EFC10 => {
                cyc += 3;
                p.r[2] = p.r[30] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EFC84 } else { 0x800EFC1C };
            }
            0x800EFC1C => {
                cyc += 2;
                let b_taken = p.r[16] != p.r[21];
                cur_pc = if b_taken { 0x800EFC38 } else { 0x800EFC24 };
            }
            0x800EFC24 => {
                cyc += 2;
                let b_taken = p.r[16] != p.r[20];
                cur_pc = if b_taken { 0x800EFC38 } else { 0x800EFC2C };
            }
            0x800EFC2C => {
                cyc += 2;
                let b_taken = p.r[16] != p.r[18];
                cur_pc = if b_taken { 0x800EFC38 } else { 0x800EFC34 };
            }
            0x800EFC34 => {
                cyc += 1;
                p.w16(p.r[23].wrapping_add(0x000000C8), p.r[16] as u16);
                cur_pc = 0x800EFC38;
            }
            0x800EFC38 => {
                cyc += 7;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAAA6)) as u32;
                p.r[3] = 0x00000001;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x800EFC88 } else { 0x800EFC54 };
            }
            0x800EFC54 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[23].wrapping_add(0x0000010C));
                p.r[2] = 0x00000003;
                let b_taken = p.r[3] == p.r[2];
                p.r[4] = p.r[23];
                cur_pc = if b_taken { 0x800EFC74 } else { 0x800EFC64 };
            }
            0x800EFC64 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[23].wrapping_add(0x0000010C));
                p.r[2] = 0x00000004;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x800EFC88 } else { 0x800EFC74 };
            }
            0x800EFC74 => {
                cyc += 2;
                p.r[31] = 0x800EFC7C;
                p.r[5] = 0x00000002;
                p.cycles = cyc; p.pc = 0x800E7380; return;
            }
            0x800EFC7C => {
                cyc += 2;
                cur_pc = 0x800EFC88;
            }
            0x800EFC84 => {
                cyc += 1;
                p.w16(p.r[23].wrapping_add(0x0000046A), p.r[16] as u16);
                cur_pc = 0x800EFC88;
            }
            0x800EFC88 => {
                cyc += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[29] = p.r[29].wrapping_add(0x00000050);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800EFCBC => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000010)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAA3D)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x800EFD1C; return; }
                cur_pc = 0x800EFCF4;
            }
            0x800EFCF4 => {
                cyc += 10;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000010)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0xFFFF985C));
                p.cycles = cyc; p.pc = 0x800EFD1C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800efd1c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800EFD1C => {
                cyc += 6;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAA3D)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5] << 1;
                cur_pc = if b_taken { 0x800EFD50 } else { 0x800EFD34 };
            }
            0x800EFD34 => {
                cyc += 7;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0xFFFF985C));
                cur_pc = 0x800EFD54;
            }
            0x800EFD50 => {
                cyc += 1;
                p.r[4] = 0x00000000;
                cur_pc = 0x800EFD54;
            }
            0x800EFD54 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000010)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[5];
                if b_taken { p.cycles = cyc; p.pc = 0x800EFF04; return; }
                cur_pc = 0x800EFD6C;
            }
            0x800EFD6C => {
                cyc += 10;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000010)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAA60)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[4].wrapping_sub(p.r[3]);
                cur_pc = if b_taken { 0x800EFDA0 } else { 0x800EFD94 };
            }
            0x800EFD94 => {
                cyc += 2;
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800EFDA0 } else { 0x800EFD9C };
            }
            0x800EFD9C => {
                cyc += 1;
                p.r[3] = 0x00000000;
                cur_pc = 0x800EFDA0;
            }
            0x800EFDA0 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000044));
                let b_taken = (p.r[3] as i32) <= 0;
                p.r[8] = p.r[2].wrapping_sub(p.r[4]);
                cur_pc = if b_taken { 0x800EFDF0 } else { 0x800EFDAC };
            }
            0x800EFDAC => {
                cyc += 4;
                p.r[2] = 0u32.wrapping_sub(p.r[6]);
                p.r[2] = if (p.r[2] as i32) < (p.r[8] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[7] & 0xFF;
                cur_pc = if b_taken { 0x800EFDC4 } else { 0x800EFDBC };
            }
            0x800EFDBC => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800EFF20; return; }
                cur_pc = 0x800EFDC4;
            }
            0x800EFDC4 => {
                cyc += 6;
                p.w16(p.r[16].wrapping_add(0x00000010), p.r[5] as u16);
                p.w16(p.r[16].wrapping_add(0x00000026), p.r[4] as u16);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800EFF20; return; }
                cur_pc = 0x800EFDDC;
            }
            0x800EFDDC => {
                cyc += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000044));
                                p.w16(p.r[16].wrapping_add(0x00000016), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x800EFEF0; return;
            }
            0x800EFDF0 => {
                cyc += 2;
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800EFE90 } else { 0x800EFDF8 };
            }
            0x800EFDF8 => {
                cyc += 6;
                p.w16(p.r[16].wrapping_add(0x00000010), p.r[5] as u16);
                p.w16(p.r[16].wrapping_add(0x00000026), p.r[4] as u16);
                p.r[2] = p.r8(p.r[16]) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800EFEA8; return; }
                cur_pc = 0x800EFE10;
            }
            0x800EFE10 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800EFE38 } else { 0x800EFE20 };
            }
            0x800EFE20 => {
                cyc += 6;
                p.w8(p.r[16].wrapping_add(0x00000001), p.r[2] as u8);
                p.w16(p.r[16].wrapping_add(0x00000012), 0u32 as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000044));
                                p.w16(p.r[16].wrapping_add(0x0000002A), p.r[2] as u16);
                p.r[2] = 0x00000001;
                cur_pc = 0x800EFE38;
            }
            0x800EFE38 => {
                cyc += 3;
                p.w8(p.r[16], p.r[2] as u8);
                p.r[31] = 0x800EFE44;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800EFE44 => {
                cyc += 6;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = 0xFFFFFFE0;
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800EFE60 } else { 0x800EFE5C };
            }
            0x800EFE5C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800EFE5C); return;
            }
            0x800EFE60 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800EFE78 } else { 0x800EFE6C };
            }
            0x800EFE6C => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                cur_pc = if b_taken { 0x800EFE78 } else { 0x800EFE74 };
            }
            0x800EFE74 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800EFE74); return;
            }
            0x800EFE78 => {
                cyc += 6;
                p.r[3] = p.lo;
                                p.w16(p.r[16].wrapping_add(0x00000014), p.r[3] as u16);
                p.w16(p.r[16].wrapping_add(0x00000028), 0u32 as u16);
                cur_pc = 0x800EFDDC;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800EFE90 => {
                cyc += 6;
                p.w16(p.r[16].wrapping_add(0x00000010), p.r[5] as u16);
                p.w16(p.r[16].wrapping_add(0x00000026), p.r[4] as u16);
                p.r[2] = p.r8(p.r[16]) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800EFF20 } else { 0x800EFEA8 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800efea8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800EFEA8 => {
                cyc += 9;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[3] = p.r8(p.r[1].wrapping_add(0xFFFFAF92)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800EFEF0 } else { 0x800EFECC };
            }
            0x800EFECC => {
                cyc += 9;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000A)) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.r[3] = p.r8(p.r[1].wrapping_add(0xFFFFAFB5)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x800EFF20 } else { 0x800EFEF0 };
            }
            0x800EFEF0 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000026)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000024), p.r[2] as u16);
                cur_pc = 0x800EFF20;
            }
            0x800EFF04 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000026)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[4];
                cur_pc = if b_taken { 0x800EFF20 } else { 0x800EFF1C };
            }
            0x800EFF1C => {
                cyc += 1;
                p.w16(p.r[16].wrapping_add(0x00000026), p.r[4] as u16);
                cur_pc = 0x800EFF20;
            }
            0x800EFF20 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800EFF34 => {
                cyc += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF0);
                p.r[2] = 0x801B0000;
                p.r[2] = 0x801AAFD8;
                p.w32(p.r[29].wrapping_add(0x0000000C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000008), p.r[16]);
                p.r[3] = p.ram[0x6ABF6] & 0xFF;
                p.r[25] = p.r[4];
                p.r[10] = 0x00000000;
                let b_taken = p.r[3] == 0u32;
                p.r[15] = p.r[3].wrapping_add(0xFFFFFFFF);
                if b_taken { p.cycles = cyc; p.pc = 0x800F02B8; return; }
                cur_pc = 0x800EFF5C;
            }
            0x800EFF5C => {
                cyc += 7;
                p.r[16] = p.r[2].wrapping_add(0xFFFFEAAC);
                p.r[6] = p.r[6].wrapping_add(0x00000050);
                p.r[24] = p.r[3];
                p.r[12] = 0x00000000;
                p.r[11] = p.r[2].wrapping_add(0xFFFFEA20);
                p.r[14] = p.r[2].wrapping_add(0xFFFFEB38);
                p.r[13] = p.r[2].wrapping_add(0xFFFFEB7E);
                cur_pc = 0x800EFF78;
            }
            0x800EFF78 => {
                cyc += 12;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[12]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF9854));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[12]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0xFFFF9858));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[10]);
                p.r[4] = p.r8(p.r[1].wrapping_add(0xFFFFAA1A)) as u32;
                p.r[8] = p.r[25].wrapping_sub(p.r[2]);
                let b_taken = p.r[4] == 0u32;
                p.r[7] = p.r[5].wrapping_sub(p.r[3]);
                if b_taken { p.cycles = cyc; p.pc = 0x800F0024; return; }
                cur_pc = 0x800EFFA8;
            }
            0x800EFFA8 => {
                cyc += 14;
                p.r[2] = p.r16(p.r[13]) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[8], p.r[2]);
                p.r[2] = p.r16(p.r[14]) as u32;
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[7], p.r[2]);
                p.r[9] = p.lo;
                p.r[3] = p.r[3].wrapping_sub(p.r[9]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800EFFE4 } else { 0x800EFFE0 };
            }
            0x800EFFE0 => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                cur_pc = 0x800EFFE4;
            }
            0x800EFFE4 => {
                cyc += 14;
                p.r[2] = p.r16(p.r[13]) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[7], p.r[2]);
                p.r[2] = p.r16(p.r[14]) as u32;
                p.r[4] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[8], p.r[2]);
                p.r[7] = p.lo;
                p.r[2] = p.r[4].wrapping_add(p.r[7]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[8] = ((p.r[3] as i32) >> 12) as u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800F0020 } else { 0x800F001C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

