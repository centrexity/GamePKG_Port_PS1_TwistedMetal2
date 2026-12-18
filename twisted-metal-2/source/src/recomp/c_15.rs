// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800EAFA0 {
        if v_pc < 0x800EA770 {
            if v_pc >= 0x800EA00C && v_pc <= 0x800EA154 { f_800ea00c(p); return; }
            if v_pc >= 0x800EA164 && v_pc <= 0x800EA2EC { f_800ea164(p); return; }
            if v_pc >= 0x800EA2F8 && v_pc <= 0x800EA464 { f_800ea2f8(p); return; }
            if v_pc >= 0x800EA4A4 && v_pc <= 0x800EA63C { f_800ea4a4(p); return; }
            if v_pc >= 0x800EA640 && v_pc <= 0x800EA760 { f_800ea640(p); return; }
        } else {
            if v_pc >= 0x800EA770 && v_pc <= 0x800EA920 { f_800ea770(p); return; }
            if v_pc >= 0x800EA928 && v_pc <= 0x800EAAE0 { f_800ea928(p); return; }
            if v_pc >= 0x800EAAEC && v_pc <= 0x800EAC7C { f_800eaaec(p); return; }
            if v_pc >= 0x800EAC8C && v_pc <= 0x800EADA4 { f_800eac8c(p); return; }
            if v_pc >= 0x800EADB4 && v_pc <= 0x800EAF88 { f_800eadb4(p); return; }
        }
    } else {
        if v_pc < 0x800EB804 {
            if v_pc >= 0x800EAFA0 && v_pc <= 0x800EB0B0 { f_800eafa0(p); return; }
            if v_pc >= 0x800EB0B8 && v_pc <= 0x800EB29C { f_800eb0b8(p); return; }
            if v_pc >= 0x800EB2B4 && v_pc <= 0x800EB4B0 { f_800eb2b4(p); return; }
            if v_pc >= 0x800EB4B8 && v_pc <= 0x800EB650 { f_800eb4b8(p); return; }
            if v_pc >= 0x800EB658 && v_pc <= 0x800EB7F8 { f_800eb658(p); return; }
        } else {
            if v_pc >= 0x800EB804 && v_pc <= 0x800EB980 { f_800eb804(p); return; }
            if v_pc >= 0x800EB990 && v_pc <= 0x800EBADC { f_800eb990(p); return; }
            if v_pc >= 0x800EBAE4 && v_pc <= 0x800EBC50 { f_800ebae4(p); return; }
            if v_pc >= 0x800EBC78 && v_pc <= 0x800EBDA4 { f_800ebc78(p); return; }
            if v_pc >= 0x800EBDC0 && v_pc <= 0x800EBF04 { f_800ebdc0(p); return; }
            if v_pc >= 0x800EBF18 && v_pc <= 0x800EBFF8 { f_800ebf18(p); return; }
        }
    }
    p.on_uncompiled();
}

pub fn f_800ea00c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800EA00C => {
                cyc += 6;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000071C)) as u32;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000560)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800EA028 } else { 0x800EA024 };
            }
            0x800EA024 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800EA028;
            }
            0x800EA028 => {
                cyc += 11;
                p.r[2] = p.r[3] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[5] = p.r[2] << 4;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.op_div(p.r[2], p.r[4]);
                let b_taken = p.r[4] != 0u32;
                cur_pc = if b_taken { 0x800EA058 } else { 0x800EA054 };
            }
            0x800EA054 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800EA054); return;
            }
            0x800EA058 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[4] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800EA070 } else { 0x800EA064 };
            }
            0x800EA064 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800EA070 } else { 0x800EA06C };
            }
            0x800EA06C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800EA06C); return;
            }
            0x800EA070 => {
                cyc += 6;
                p.r[3] = p.lo;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[2] = 0u32.wrapping_sub(p.r[3]);
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[3] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                cur_pc = if b_taken { 0x800EA094 } else { 0x800EA088 };
            }
            0x800EA088 => {
                cyc += 3;
                p.w8(p.r[16].wrapping_add(0x00000054), p.r[17] as u8);
                cur_pc = 0x800EA0A0;
            }
            0x800EA094 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EA0A0 } else { 0x800EA09C };
            }
            0x800EA09C => {
                cyc += 1;
                p.w8(p.r[16].wrapping_add(0x00000053), p.r[17] as u8);
                cur_pc = 0x800EA0A0;
            }
            0x800EA0A0 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                                p.r[2] = if (p.r[2] as i32) < 3201 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800EA258; return; }
                cur_pc = 0x800EA0B4;
            }
            0x800EA0B4 => {
                cyc += 2;
                p.r[31] = 0x800EA0BC;
                p.r[17] = 0x00000008;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x800EA0BC => {
                cyc += 11;
                p.r[2] = p.r[17].wrapping_sub(p.r[2]);
                p.r[3] = p.r[2] << 4;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x0000083E)) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(0x00000078);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800EA1BC; return; }
                cur_pc = 0x800EA0E8;
            }
            0x800EA0E8 => {
                cyc += 2;
                p.r[31] = 0x800EA0F0;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x800EA0F0 => {
                cyc += 2;
                let b_taken = p.r[2] == p.r[17];
                cur_pc = if b_taken { 0x800EA108 } else { 0x800EA0F8 };
            }
            0x800EA0F8 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[2] = 0x00000020;
                let b_taken = p.r[3] != p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800EA1A0; return; }
                cur_pc = 0x800EA108;
            }
            0x800EA108 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000045E)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000006;
                cur_pc = if b_taken { 0x800EA14C } else { 0x800EA118 };
            }
            0x800EA118 => {
                cyc += 6;
                p.w8(p.r[16].wrapping_add(0x00000815), p.r[2] as u8);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                                p.r[2] = if (p.r[2] as i32) < 4000 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x800EA1A8; return; }
                cur_pc = 0x800EA130;
            }
            0x800EA130 => {
                cyc += 2;
                p.r[31] = 0x800EA138;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800EA138 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x800EA1A8; return; }
                cur_pc = 0x800EA144;
            }
            0x800EA144 => {
                cyc += 2;
                p.r[2] = 0x00000002;
                p.cycles = cyc; p.pc = 0x800EA184; return;
            }
            0x800EA14C => {
                cyc += 2;
                p.r[31] = 0x800EA154;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800EA154 => {
                cyc += 4;
                p.r[2] = p.r[2] & 0x5;
                p.r[3] = 0x00000001;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0x00000005;
                p.cycles = cyc; p.pc = if b_taken { 0x800EA170 } else { 0x800EA164 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ea164(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800EA164 => {
                cyc += 3;
                p.w8(p.r[16].wrapping_add(0x00000815), p.r[2] as u8);
                p.r[2] = 0x00000001;
                cur_pc = 0x800EA1A8;
            }
            0x800EA170 => {
                cyc += 2;
                p.r[31] = 0x800EA178;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800EA178 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000002;
                cur_pc = if b_taken { 0x800EA190 } else { 0x800EA184 };
            }
            0x800EA184 => {
                cyc += 3;
                p.w8(p.r[16].wrapping_add(0x00000815), p.r[2] as u8);
                p.r[2] = 0x00000001;
                cur_pc = 0x800EA1A8;
            }
            0x800EA190 => {
                cyc += 4;
                p.r[2] = 0x00000001;
                p.w8(p.r[16].wrapping_add(0x00000815), p.r[2] as u8);
                p.r[2] = 0x00000001;
                cur_pc = 0x800EA1A8;
            }
            0x800EA1A0 => {
                cyc += 2;
                p.w8(p.r[16].wrapping_add(0x00000815), 0u32 as u8);
                p.r[2] = 0x00000001;
                cur_pc = 0x800EA1A8;
            }
            0x800EA1A8 => {
                cyc += 5;
                p.w16(p.r[16].wrapping_add(0x0000082E), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x0000083E), 0u32 as u16);
                p.w8(p.r[16].wrapping_add(0x0000005E), p.r[2] as u8);
                cur_pc = 0x800EA258;
            }
            0x800EA1BC => {
                cyc += 2;
                p.r[31] = 0x800EA1C4;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800EA1C4 => {
                cyc += 6;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000083E)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x0000083E), p.r[3] as u16);
                cur_pc = 0x800EA258;
            }
            0x800EA1DC => {
                cyc += 11;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000004C4));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000005C8));
                                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000726)) as u32;
                p.r[3] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800EA20C } else { 0x800EA208 };
            }
            0x800EA208 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800EA208); return;
            }
            0x800EA20C => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800EA224 } else { 0x800EA218 };
            }
            0x800EA218 => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                cur_pc = if b_taken { 0x800EA224 } else { 0x800EA220 };
            }
            0x800EA220 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800EA220); return;
            }
            0x800EA224 => {
                cyc += 9;
                p.r[2] = p.lo;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000726)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 5;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800EA254 } else { 0x800EA248 };
            }
            0x800EA248 => {
                cyc += 3;
                p.w8(p.r[16].wrapping_add(0x00000057), p.r[2] as u8);
                cur_pc = 0x800EA258;
            }
            0x800EA254 => {
                cyc += 1;
                p.w8(p.r[16].wrapping_add(0x00000057), 0u32 as u8);
                cur_pc = 0x800EA258;
            }
            0x800EA258 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800EA270 => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[18]);
                p.r[31] = 0x800EA28C;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.cycles = cyc; p.pc = 0x800E89E8; return;
            }
            0x800EA28C => {
                cyc += 4;
                p.r[5] = p.r32(p.r[17].wrapping_add(0x000004CC));
                p.r[18] = 0x00000000;
                p.r[31] = 0x800EA29C;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800EBB74; return;
            }
            0x800EA29C => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800EA378; return; }
                cur_pc = 0x800EA2A8;
            }
            0x800EA2A8 => {
                cyc += 13;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000022)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000750));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[2] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[3]);
                p.w8(p.r[17].wrapping_add(0x0000003B), p.r[2] as u8);
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800EA2DC;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011CF0C; return;
            }
            0x800EA2DC => {
                cyc += 4;
                p.r[3] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[3] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800EA2F8; return; }
                cur_pc = 0x800EA2EC;
            }
            0x800EA2EC => {
                cyc += 3;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x000001C6)) as u32;
                p.r[2] = p.r[2] << 16;
                p.cycles = cyc; p.pc = 0x800EA304; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ea2f8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800EA2F8 => {
                cyc += 3;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000576)) as u32;
                                p.r[2] = p.r[2] << 16;
                cur_pc = 0x800EA304;
            }
            0x800EA304 => {
                cyc += 5;
                p.r[4] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[2] = 0x00000020;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800EA328 } else { 0x800EA318 };
            }
            0x800EA318 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000458)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800EA32C } else { 0x800EA328 };
            }
            0x800EA328 => {
                cyc += 1;
                p.w8(p.r[17].wrapping_add(0x0000003C), p.r[2] as u8);
                cur_pc = 0x800EA32C;
            }
            0x800EA32C => {
                cyc += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000576)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800EA36C } else { 0x800EA348 };
            }
            0x800EA348 => {
                cyc += 2;
                p.r[31] = 0x800EA350;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800EA350 => {
                cyc += 4;
                p.r[2] = p.r[2] & 0x3;
                p.r[3] = 0x00000001;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800EA36C } else { 0x800EA360 };
            }
            0x800EA360 => {
                cyc += 3;
                p.w8(p.r[17].wrapping_add(0x0000003C), p.r[2] as u8);
                cur_pc = 0x800EA398;
            }
            0x800EA36C => {
                cyc += 3;
                p.w8(p.r[17].wrapping_add(0x0000003C), 0u32 as u8);
                cur_pc = 0x800EA398;
            }
            0x800EA378 => {
                cyc += 8;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000048E)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000750));
                p.r[4] = p.r[17];
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[31] = 0x800EA398;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[3]);
                p.cycles = cyc; p.pc = 0x800E9504; return;
            }
            0x800EA398 => {
                cyc += 2;
                p.r[31] = 0x800EA3A0;
                p.r[4] = p.r[29].wrapping_add(0x00000014);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800EA3A0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000456)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800EA59C; return; }
                cur_pc = 0x800EA3B0;
            }
            0x800EA3B0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000452)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EA420 } else { 0x800EA3C0 };
            }
            0x800EA3C0 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000726)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000005B0));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800EA3DC } else { 0x800EA3D8 };
            }
            0x800EA3D8 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800EA3DC;
            }
            0x800EA3DC => {
                cyc += 4;
                p.r[3] = p.r[3] << 1;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800EA548; return; }
                cur_pc = 0x800EA3EC;
            }
            0x800EA3EC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000078)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800EA54C; return; }
                cur_pc = 0x800EA3FC;
            }
            0x800EA3FC => {
                cyc += 6;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000726)) as u32;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000050;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800EA414;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80156C70; return;
            }
            0x800EA414 => {
                cyc += 3;
                p.w16(p.r[17].wrapping_add(0x00000726), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x800EA54C; return;
            }
            0x800EA420 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[2] = 0x000000F0;
                let b_taken = p.r[3] != p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800EA548; return; }
                cur_pc = 0x800EA430;
            }
            0x800EA430 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000750));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000075C));
                p.r[16] = p.r[29].wrapping_add(0x00000018);
                p.r[4] = p.r[16];
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x800EA44C;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800EA44C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                                let b_taken = (p.r[2] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x800EA4BC; return; }
                cur_pc = 0x800EA45C;
            }
            0x800EA45C => {
                cyc += 2;
                p.r[31] = 0x800EA464;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800EA464 => {
                cyc += 16;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000075C));
                p.r[2] = p.r[3] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 1;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x0000075C), p.r[4]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000750));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000075C));
                p.r[4] = p.r[16];
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x800EA4A4;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ea4a4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800EA4A4 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.r[4] = p.r[17].wrapping_add(0x0000071C);
                cur_pc = if b_taken { 0x800EA520 } else { 0x800EA4B4 };
            }
            0x800EA4B4 => {
                cyc += 2;
                cur_pc = 0x800EA514;
            }
            0x800EA4BC => {
                cyc += 2;
                p.r[31] = 0x800EA4C4;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800EA4C4 => {
                cyc += 16;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000075C));
                p.r[2] = p.r[3] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 1;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.w32(p.r[17].wrapping_add(0x0000075C), p.r[4]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000750));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x0000075C));
                p.r[4] = p.r[16];
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x800EA504;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800EA504 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[4] = p.r[17].wrapping_add(0x0000071C);
                cur_pc = if b_taken { 0x800EA520 } else { 0x800EA514 };
            }
            0x800EA514 => {
                cyc += 2;
                p.r[31] = 0x800EA51C;
                p.r[5] = p.r[17].wrapping_add(0x0000006C);
                p.cycles = cyc; p.pc = 0x800DF990; return;
            }
            0x800EA51C => {
                cyc += 1;
                p.r[18] = 0x00000001;
                cur_pc = 0x800EA520;
            }
            0x800EA520 => {
                cyc += 10;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000071C)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.w16(p.r[17].wrapping_add(0x0000071C), p.r[3] as u16);
                cur_pc = 0x800EA54C;
            }
            0x800EA548 => {
                cyc += 1;
                p.r[18] = 0x00000001;
                cur_pc = 0x800EA54C;
            }
            0x800EA54C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000078)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[18] & 0xFF;
                if b_taken { p.cycles = cyc; p.pc = 0x800EA6CC; return; }
                cur_pc = 0x800EA55C;
            }
            0x800EA55C => {
                cyc += 6;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000071C)) as u32;
                p.r[5] = 0x00000000;
                p.r[6] = 0x0000005A;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800EA574;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80156B8C; return;
            }
            0x800EA574 => {
                cyc += 7;
                p.w16(p.r[17].wrapping_add(0x0000071C), p.r[2] as u16);
                p.r[5] = p.r16(p.r[17].wrapping_add(0x0000048A)) as u32;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000750));
                p.r[6] = 0x0000005A;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800EA590;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80156B8C; return;
            }
            0x800EA590 => {
                cyc += 3;
                p.w32(p.r[17].wrapping_add(0x00000750), p.r[2]);
                p.r[2] = p.r[18] & 0xFF;
                p.cycles = cyc; p.pc = 0x800EA6CC; return;
            }
            0x800EA59C => {
                cyc += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000472)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 601 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800EA6C4; return; }
                cur_pc = 0x800EA5B8;
            }
            0x800EA5B8 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000047E)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 6145 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800EA6C4; return; }
                cur_pc = 0x800EA5D4;
            }
            0x800EA5D4 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000014));
                                let b_taken = (p.r[4] as i32) >= 0;
                p.r[3] = p.r[4];
                cur_pc = if b_taken { 0x800EA5E8 } else { 0x800EA5E4 };
            }
            0x800EA5E4 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800EA5E8;
            }
            0x800EA5E8 => {
                cyc += 3;
                p.r[2] = if (p.r[3] as i32) < 57 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[3] as i32) < 342 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800EA61C } else { 0x800EA5F4 };
            }
            0x800EA5F4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000452)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x800EA66C; return; }
                cur_pc = 0x800EA604;
            }
            0x800EA604 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[2] = 0x000000F0;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x800EA66C; return; }
                cur_pc = 0x800EA614;
            }
            0x800EA614 => {
                cyc += 2;
                p.r[18] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800EA6C8; return;
            }
            0x800EA61C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800EA688; return; }
                cur_pc = 0x800EA624;
            }
            0x800EA624 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000490)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x800EA640; return; }
                cur_pc = 0x800EA63C;
            }
            0x800EA63C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.cycles = cyc; p.pc = 0x800EA640; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ea640(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800EA640 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EA67C } else { 0x800EA64C };
            }
            0x800EA64C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000452)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800EA66C } else { 0x800EA65C };
            }
            0x800EA65C => {
                cyc += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[2] = 0x000000F0;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800EA6C4 } else { 0x800EA66C };
            }
            0x800EA66C => {
                cyc += 4;
                p.w8(p.r[17].wrapping_add(0x00000456), p.r[2] as u8);
                p.w16(p.r[17].wrapping_add(0x00000554), 0u32 as u16);
                p.r[2] = p.r[18] & 0xFF;
                cur_pc = 0x800EA6CC;
            }
            0x800EA67C => {
                cyc += 3;
                p.w16(p.r[17].wrapping_add(0x00000490), p.r[4] as u16);
                p.r[2] = p.r[18] & 0xFF;
                cur_pc = 0x800EA6CC;
            }
            0x800EA688 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[2] = 0x000000F0;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = p.r[18] & 0xFF;
                cur_pc = if b_taken { 0x800EA6CC } else { 0x800EA698 };
            }
            0x800EA698 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000004C4));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000004C8));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800EA6C4 } else { 0x800EA6B0 };
            }
            0x800EA6B0 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000004C4));
                                p.r[2] = if (p.r[2] as i32) < 80 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[18] & 0xFF;
                cur_pc = if b_taken { 0x800EA6CC } else { 0x800EA6C4 };
            }
            0x800EA6C4 => {
                cyc += 1;
                p.r[18] = 0x00000001;
                cur_pc = 0x800EA6C8;
            }
            0x800EA6C8 => {
                cyc += 1;
                p.r[2] = p.r[18] & 0xFF;
                cur_pc = 0x800EA6CC;
            }
            0x800EA6CC => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EA718 } else { 0x800EA6D4 };
            }
            0x800EA6D4 => {
                cyc += 2;
                p.r[31] = 0x800EA6DC;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800F68D8; return;
            }
            0x800EA6DC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000452)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EA6F8 } else { 0x800EA6EC };
            }
            0x800EA6EC => {
                cyc += 3;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000005B0));
                                p.w16(p.r[17].wrapping_add(0x00000726), p.r[2] as u16);
                cur_pc = 0x800EA6F8;
            }
            0x800EA6F8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000006D)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0x0000071C);
                if b_taken { p.cycles = cyc; p.pc = 0x800EAA4C; return; }
                cur_pc = 0x800EA708;
            }
            0x800EA708 => {
                cyc += 2;
                p.r[31] = 0x800EA710;
                p.r[5] = p.r[17].wrapping_add(0x0000006C);
                p.cycles = cyc; p.pc = 0x800DF990; return;
            }
            0x800EA710 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800EAA4C; return;
            }
            0x800EA718 => {
                cyc += 3;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[31] = 0x800EA724;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800EAAAC; return;
            }
            0x800EA724 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800EA758 } else { 0x800EA730 };
            }
            0x800EA730 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000014));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800EA74C } else { 0x800EA740 };
            }
            0x800EA740 => {
                cyc += 3;
                p.w8(p.r[17].wrapping_add(0x00000053), p.r[2] as u8);
                cur_pc = 0x800EA760;
            }
            0x800EA74C => {
                cyc += 3;
                p.w8(p.r[17].wrapping_add(0x00000054), p.r[2] as u8);
                cur_pc = 0x800EA760;
            }
            0x800EA758 => {
                cyc += 2;
                p.w8(p.r[17].wrapping_add(0x00000054), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000053), 0u32 as u8);
                cur_pc = 0x800EA760;
            }
            0x800EA760 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000452)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800EA780 } else { 0x800EA770 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ea770(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800EA770 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[2] = 0x000000F0;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x800EA7C8 } else { 0x800EA780 };
            }
            0x800EA780 => {
                cyc += 2;
                p.r[31] = 0x800EA788;
                p.r[4] = p.r[17].wrapping_add(0x0000071C);
                p.cycles = cyc; p.pc = 0x800DFDF0; return;
            }
            0x800EA788 => {
                cyc += 6;
                p.r[3] = 0x00000001;
                p.w8(p.r[17].wrapping_add(0x00000046), p.r[3] as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000053)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EA7AC } else { 0x800EA7A0 };
            }
            0x800EA7A0 => {
                cyc += 3;
                p.w8(p.r[17].wrapping_add(0x00000045), p.r[3] as u8);
                cur_pc = 0x800EA7E0;
            }
            0x800EA7AC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000054)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EA7E0 } else { 0x800EA7BC };
            }
            0x800EA7BC => {
                cyc += 3;
                p.w8(p.r[17].wrapping_add(0x00000044), p.r[3] as u8);
                cur_pc = 0x800EA7E0;
            }
            0x800EA7C8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000006D)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0x0000071C);
                cur_pc = if b_taken { 0x800EA7E0 } else { 0x800EA7D8 };
            }
            0x800EA7D8 => {
                cyc += 2;
                p.r[31] = 0x800EA7E0;
                p.r[5] = p.r[17].wrapping_add(0x0000006C);
                p.cycles = cyc; p.pc = 0x800DF990; return;
            }
            0x800EA7E0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000457)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800EA9EC; return; }
                cur_pc = 0x800EA7F0;
            }
            0x800EA7F0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000077)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800EA9EC; return; }
                cur_pc = 0x800EA800;
            }
            0x800EA800 => {
                cyc += 6;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000073C));
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000740));
                p.r[6] = p.r32(p.r[17].wrapping_add(0x000004F4));
                p.r[7] = p.r32(p.r[17].wrapping_add(0x000004F8));
                p.r[31] = 0x800EA818;
                p.cycles = cyc; p.pc = 0x800E9DF0; return;
            }
            0x800EA818 => {
                cyc += 7;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x0000048A)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x0000001C);
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[31] = 0x800EA834;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[3]);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800EA834 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000482)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[16] = 0x00000000;
                cur_pc = if b_taken { 0x800EA894 } else { 0x800EA844 };
            }
            0x800EA844 => {
                cyc += 12;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000482)) as u32;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x800EA878 } else { 0x800EA874 };
            }
            0x800EA874 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800EA874); return;
            }
            0x800EA878 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800EA890 } else { 0x800EA884 };
            }
            0x800EA884 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800EA890 } else { 0x800EA88C };
            }
            0x800EA88C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800EA88C); return;
            }
            0x800EA890 => {
                cyc += 1;
                p.r[16] = p.lo;
                cur_pc = 0x800EA894;
            }
            0x800EA894 => {
                cyc += 10;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000048A)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000480)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x800EA8BC;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800EA8BC => {
                cyc += 20;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.op_mult(p.r[6], p.r[16]);
                p.r[6] = p.lo;
                p.r[2] = 0x51EB0000;
                p.r[2] = 0x51EB851F;
                p.op_mult(p.r[6], p.r[2]);
                p.r[5] = p.r16(p.r[17].wrapping_add(0x0000048A)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x00000024);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000750));
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[6] = ((p.r[6] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = ((p.r[8] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                p.r[18] = p.r[5].wrapping_sub(p.r[2]);
                p.r[3] = p.r[18].wrapping_sub(p.r[3]);
                p.r[31] = 0x800EA90C;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[3]);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800EA90C => {
                cyc += 4;
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000024));
                                let b_taken = (p.r[16] as i32) >= 0;
                cur_pc = if b_taken { 0x800EA920 } else { 0x800EA91C };
            }
            0x800EA91C => {
                cyc += 1;
                p.r[16] = 0u32.wrapping_sub(p.r[16]);
                cur_pc = 0x800EA920;
            }
            0x800EA920 => {
                cyc += 2;
                p.r[31] = 0x800EA928;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ea928(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800EA928 => {
                cyc += 9;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 4;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = if (p.r[3] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[4] = p.r[17].wrapping_add(0x00000750);
                cur_pc = if b_taken { 0x800EA958 } else { 0x800EA94C };
            }
            0x800EA94C => {
                cyc += 3;
                p.w8(p.r[17].wrapping_add(0x00000457), 0u32 as u8);
                cur_pc = 0x800EAA4C;
            }
            0x800EA958 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000024));
                                p.w16(p.r[17].wrapping_add(0x0000071C), p.r[2] as u16);
                p.r[2] = p.r[18].wrapping_sub(p.r[2]);
                p.w32(p.r[17].wrapping_add(0x00000750), p.r[2]);
                p.r[31] = 0x800EA974;
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800EA974 => {
                cyc += 9;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x0000071C)) as u32;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000560)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EA9AC } else { 0x800EA998 };
            }
            0x800EA998 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000560)) as u32;
                                p.w16(p.r[17].wrapping_add(0x0000071C), p.r[2] as u16);
                cur_pc = 0x800EAA4C;
            }
            0x800EA9AC => {
                cyc += 10;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x0000071C)) as u32;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000560)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x800EAA4C } else { 0x800EA9D4 };
            }
            0x800EA9D4 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000560)) as u32;
                                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.w16(p.r[17].wrapping_add(0x0000071C), p.r[2] as u16);
                cur_pc = 0x800EAA4C;
            }
            0x800EA9EC => {
                cyc += 7;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[3] = p.r16(p.r[17].wrapping_add(0x0000071C)) as u32;
                p.r[4] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[4] = p.r[2];
                cur_pc = if b_taken { 0x800EAA0C } else { 0x800EAA08 };
            }
            0x800EAA08 => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x800EAA0C;
            }
            0x800EAA0C => {
                cyc += 5;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x800EAA2C } else { 0x800EAA20 };
            }
            0x800EAA20 => {
                cyc += 3;
                p.w16(p.r[17].wrapping_add(0x0000071C), p.r[4] as u16);
                cur_pc = 0x800EAA4C;
            }
            0x800EAA2C => {
                cyc += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000071C)) as u32;
                p.r[3] = 0u32.wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EAA4C } else { 0x800EAA48 };
            }
            0x800EAA48 => {
                cyc += 1;
                p.w16(p.r[17].wrapping_add(0x0000071C), p.r[3] as u16);
                cur_pc = 0x800EAA4C;
            }
            0x800EAA4C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000456)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800EAA90 } else { 0x800EAA5C };
            }
            0x800EAA5C => {
                cyc += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000726)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000005C0));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EAA90 } else { 0x800EAA78 };
            }
            0x800EAA78 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000452)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800EAA90 } else { 0x800EAA88 };
            }
            0x800EAA88 => {
                cyc += 2;
                p.w8(p.r[17].wrapping_add(0x00000056), p.r[2] as u8);
                p.w8(p.r[17].wrapping_add(0x00000057), 0u32 as u8);
                cur_pc = 0x800EAA90;
            }
            0x800EAA90 => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800EAAAC => {
                cyc += 3;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000071C)) as u32;
                let b_taken = (p.r[5] as i32) >= 0;
                p.r[3] = p.r[5];
                cur_pc = if b_taken { 0x800EAABC } else { 0x800EAAB8 };
            }
            0x800EAAB8 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800EAABC;
            }
            0x800EAABC => {
                cyc += 4;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800EAAD0 } else { 0x800EAACC };
            }
            0x800EAACC => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800EAAD0;
            }
            0x800EAAD0 => {
                cyc += 4;
                p.r[2] = p.r[2] << 1;
                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[6] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x800EAAF8; return; }
                cur_pc = 0x800EAAE0;
            }
            0x800EAAE0 => {
                cyc += 3;
                p.r[2] = if (p.r[3] as i32) < 1025 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[3] as i32) < 57 { 1 } else { 0 };
                p.cycles = cyc; p.pc = if b_taken { 0x800EAAF4 } else { 0x800EAAEC }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800eaaec(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800EAAEC => {
                cyc += 2;
                p.r[6] = 0x00000000;
                cur_pc = 0x800EAAF8;
            }
            0x800EAAF4 => {
                cyc += 1;
                p.r[6] = p.r[2];
                cur_pc = 0x800EAAF8;
            }
            0x800EAAF8 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000730)) as u32;
                p.r[3] = p.r16(p.r[4].wrapping_add(0x0000056C)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800EAB14 } else { 0x800EAB10 };
            }
            0x800EAB10 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800EAB14;
            }
            0x800EAB14 => {
                cyc += 5;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EAB2C } else { 0x800EAB28 };
            }
            0x800EAB28 => {
                cyc += 1;
                p.r[6] = 0x00000000;
                cur_pc = 0x800EAB2C;
            }
            0x800EAB2C => {
                cyc += 2;
                let b_taken = (p.r[5] as i32) >= 0;
                p.r[2] = p.r[5];
                cur_pc = if b_taken { 0x800EAB38 } else { 0x800EAB34 };
            }
            0x800EAB34 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800EAB38;
            }
            0x800EAB38 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 170 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EAB48 } else { 0x800EAB44 };
            }
            0x800EAB44 => {
                cyc += 1;
                p.w8(p.r[4].wrapping_add(0x00000457), 0u32 as u8);
                cur_pc = 0x800EAB48;
            }
            0x800EAB48 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[6];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800EAB50 => {
                cyc += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000006D)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[20] = 0x00000000;
                cur_pc = if b_taken { 0x800EAB8C } else { 0x800EAB80 };
            }
            0x800EAB80 => {
                cyc += 3;
                p.r[4] = p.r[17].wrapping_add(0x0000071C);
                p.r[31] = 0x800EAB8C;
                p.r[5] = p.r[17].wrapping_add(0x0000006C);
                p.cycles = cyc; p.pc = 0x800DF990; return;
            }
            0x800EAB8C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000004D8));
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800EABA4 } else { 0x800EAB9C };
            }
            0x800EAB9C => {
                cyc += 2;
                p.r[31] = 0x800EABA4;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800EB544; return;
            }
            0x800EABA4 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000004C4));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000004C8));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EABD4 } else { 0x800EABBC };
            }
            0x800EABBC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000452)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800EABD4 } else { 0x800EABCC };
            }
            0x800EABCC => {
                cyc += 2;
                p.w8(p.r[17].wrapping_add(0x0000045B), p.r[2] as u8);
                p.w8(p.r[17].wrapping_add(0x0000003B), 0u32 as u8);
                cur_pc = 0x800EABD4;
            }
            0x800EABD4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000045B)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[16] = p.r[17].wrapping_add(0x0000071C);
                if b_taken { p.cycles = cyc; p.pc = 0x800EACB0; return; }
                cur_pc = 0x800EABE4;
            }
            0x800EABE4 => {
                cyc += 2;
                p.r[31] = 0x800EABEC;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800DFDF0; return;
            }
            0x800EABEC => {
                cyc += 10;
                p.r[2] = 0x00000001;
                p.w8(p.r[17].wrapping_add(0x00000057), p.r[2] as u8);
                p.w8(p.r[17].wrapping_add(0x00000056), 0u32 as u8);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000726)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000005B8));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800EB100; return; }
                cur_pc = 0x800EAC14;
            }
            0x800EAC14 => {
                cyc += 17;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000726)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.w16(p.r[17].wrapping_add(0x00000726), p.r[3] as u16);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000004C4));
                                p.w32(p.r[17].wrapping_add(0x000004C8), p.r[2]);
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000494)) as u32;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000750));
                p.r[6] = 0x0000005F;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800EAC58;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80156B8C; return;
            }
            0x800EAC58 => {
                cyc += 9;
                p.w32(p.r[17].wrapping_add(0x00000750), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000494)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000750));
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[31] = 0x800EAC7C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800EAC7C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.cycles = cyc; p.pc = if b_taken { 0x800EAC90 } else { 0x800EAC8C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800eac8c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800EAC8C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800EAC90;
            }
            0x800EAC90 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 56 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16];
                if b_taken { p.cycles = cyc; p.pc = 0x800EB100; return; }
                cur_pc = 0x800EAC9C;
            }
            0x800EAC9C => {
                cyc += 2;
                p.r[31] = 0x800EACA4;
                p.r[5] = p.r[17].wrapping_add(0x0000006C);
                p.cycles = cyc; p.pc = 0x800DF990; return;
            }
            0x800EACA4 => {
                cyc += 3;
                p.w8(p.r[17].wrapping_add(0x0000045B), 0u32 as u8);
                p.cycles = cyc; p.pc = 0x800EB100; return;
            }
            0x800EACB0 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000486)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000004C4));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x800EAD5C } else { 0x800EACCC };
            }
            0x800EACCC => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000004D8));
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17];
                cur_pc = if b_taken { 0x800EAD04 } else { 0x800EACDC };
            }
            0x800EACDC => {
                cyc += 2;
                p.r[31] = 0x800EACE4;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800F763C; return;
            }
            0x800EACE4 => {
                cyc += 2;
                p.r[31] = 0x800EACEC;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800E8DFC; return;
            }
            0x800EACEC => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x800EACF8;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800F6F6C; return;
            }
            0x800EACF8 => {
                cyc += 3;
                p.w32(p.r[17].wrapping_add(0x000004D8), 0u32);
                p.cycles = cyc; p.pc = 0x800EB100; return;
            }
            0x800EAD04 => {
                cyc += 2;
                p.r[31] = 0x800EAD0C;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800E971C; return;
            }
            0x800EAD0C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000452)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800EB100; return; }
                cur_pc = 0x800EAD1C;
            }
            0x800EAD1C => {
                cyc += 2;
                p.r[31] = 0x800EAD24;
                p.cycles = cyc; p.pc = 0x8011EDC4; return;
            }
            0x800EAD24 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EAD4C } else { 0x800EAD30 };
            }
            0x800EAD30 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000047A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800EB100; return; }
                cur_pc = 0x800EAD4C;
            }
            0x800EAD4C => {
                cyc += 2;
                p.r[31] = 0x800EAD54;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800E9BB4; return;
            }
            0x800EAD54 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800EB100; return;
            }
            0x800EAD5C => {
                cyc += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000004C4));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000004D8));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17];
                cur_pc = if b_taken { 0x800EAD94 } else { 0x800EAD74 };
            }
            0x800EAD74 => {
                cyc += 2;
                p.r[31] = 0x800EAD7C;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800F763C; return;
            }
            0x800EAD7C => {
                cyc += 2;
                p.r[31] = 0x800EAD84;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800E8DFC; return;
            }
            0x800EAD84 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x800EAD90;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800F6F6C; return;
            }
            0x800EAD90 => {
                cyc += 1;
                p.w32(p.r[17].wrapping_add(0x000004D8), 0u32);
                cur_pc = 0x800EAD94;
            }
            0x800EAD94 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000003B)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800EAE0C; return; }
                cur_pc = 0x800EADA4;
            }
            0x800EADA4 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[2] = 0x000000C0;
                let b_taken = p.r[3] != p.r[2];
                p.cycles = cyc; p.pc = if b_taken { 0x800EADC0 } else { 0x800EADB4 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800eadb4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800EADB4 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000028));
                p.r[19] = p.r[2].wrapping_add(0xFFFFFF88);
                cur_pc = 0x800EADF8;
            }
            0x800EADC0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000003C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EADE4 } else { 0x800EADD0 };
            }
            0x800EADD0 => {
                cyc += 3;
                p.r[19] = p.r32(p.r[17].wrapping_add(0x00000028));
                p.r[31] = 0x800EADDC;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800EBFF8; return;
            }
            0x800EADDC => {
                cyc += 2;
                p.r[4] = p.r[17];
                cur_pc = 0x800EADFC;
            }
            0x800EADE4 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000016)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000028));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[19] = p.r[3].wrapping_sub(p.r[2]);
                cur_pc = 0x800EADF8;
            }
            0x800EADF8 => {
                cyc += 1;
                p.r[4] = p.r[17];
                cur_pc = 0x800EADFC;
            }
            0x800EADFC => {
                cyc += 2;
                p.r[31] = 0x800EAE04;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800EB5F4; return;
            }
            0x800EAE04 => {
                cyc += 2;
                cur_pc = 0x800EAE14;
            }
            0x800EAE0C => {
                cyc += 2;
                p.r[19] = p.r32(p.r[17].wrapping_add(0x000004C4));
                p.r[18] = p.r32(p.r[17].wrapping_add(0x000005C0));
                cur_pc = 0x800EAE14;
            }
            0x800EAE14 => {
                cyc += 2;
                let b_taken = (p.r[19] as i32) > 0;
                cur_pc = if b_taken { 0x800EAE54 } else { 0x800EAE1C };
            }
            0x800EAE1C => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000020)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800EAE38 } else { 0x800EAE34 };
            }
            0x800EAE34 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800EAE38;
            }
            0x800EAE38 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 113 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x800EB0FC; return; }
                cur_pc = 0x800EAE44;
            }
            0x800EAE44 => {
                cyc += 4;
                p.w8(p.r[17].wrapping_add(0x00000056), p.r[2] as u8);
                p.w8(p.r[17].wrapping_add(0x0000003B), 0u32 as u8);
                p.cycles = cyc; p.pc = 0x800EB100; return;
            }
            0x800EAE54 => {
                cyc += 6;
                p.r[16] = p.r16(p.r[17].wrapping_add(0x00000726)) as u32;
                                p.r[16] = p.r[16] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                let b_taken = (p.r[16] as i32) >= 0;
                cur_pc = if b_taken { 0x800EAE70 } else { 0x800EAE6C };
            }
            0x800EAE6C => {
                cyc += 1;
                p.r[16] = 0u32.wrapping_sub(p.r[16]);
                cur_pc = 0x800EAE70;
            }
            0x800EAE70 => {
                cyc += 2;
                p.r[31] = 0x800EAE78;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800EAE78 => {
                cyc += 18;
                p.r[4] = 0x51EB0000;
                p.r[4] = 0x51EB851F;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.op_mult(p.r[3], p.r[4]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = ((p.r[8] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.r[16] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[16] != 0u32;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x800EB0E4; return; }
                cur_pc = 0x800EAEC0;
            }
            0x800EAEC0 => {
                cyc += 5;
                p.r[2] = 0x001F0000;
                p.r[2] = 0x001FFFFF;
                p.r[2] = if (p.r[2] as i32) < (p.r[19] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x800EB0E4; return; }
                cur_pc = 0x800EAED4;
            }
            0x800EAED4 => {
                cyc += 15;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000464)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000046A)) as u32;
                p.r[3] = p.r[3] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[3] = (p.r8(p.r[1].wrapping_add(0x00001DFF)) as i8 as i32) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x800EAFE4; return; }
                cur_pc = 0x800EAF10;
            }
            0x800EAF10 => {
                cyc += 20;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000462)) as u32;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x00000464)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[4] = (p.r8(p.r[1].wrapping_add(0x00001DFF)) as i8 as i32) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[2] = p.r[5] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[5] = (p.r8(p.r[1].wrapping_add(0x00001DFF)) as i8 as i32) as u32;
                p.r[31] = 0x800EAF60;
                p.cycles = cyc; p.pc = 0x800F3718; return;
            }
            0x800EAF60 => {
                cyc += 3;
                p.r[18] = p.r[2];
                let b_taken = p.r[18] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800EAFE4; return; }
                cur_pc = 0x800EAF6C;
            }
            0x800EAF6C => {
                cyc += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000726)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[18] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[20] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x800EAFAC; return; }
                cur_pc = 0x800EAF88;
            }
            0x800EAF88 => {
                cyc += 6;
                p.w8(p.r[17].wrapping_add(0x00000056), p.r[20] as u8);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000005B4));
                                p.r[2] = if (p.r[2] as i32) < (p.r[18] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[20] & 0xFF;
                p.cycles = cyc; p.pc = if b_taken { 0x800EAFEC } else { 0x800EAFA0 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800eafa0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800EAFA0 => {
                cyc += 3;
                p.w8(p.r[17].wrapping_add(0x00000047), p.r[20] as u8);
                p.r[2] = p.r[20] & 0xFF;
                cur_pc = 0x800EAFEC;
            }
            0x800EAFAC => {
                cyc += 5;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000726)) as u32;
                p.r[3] = p.r[18];
                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[18] as i32) >= 0;
                p.r[4] = ((p.r[2] as i32) >> 16) as u32;
                cur_pc = if b_taken { 0x800EAFC4 } else { 0x800EAFC0 };
            }
            0x800EAFC0 => {
                cyc += 1;
                p.r[3] = p.r[18].wrapping_add(0x00000003);
                cur_pc = 0x800EAFC4;
            }
            0x800EAFC4 => {
                cyc += 5;
                p.r[2] = ((p.r[3] as i32) >> 2) as u32;
                p.r[2] = p.r[18].wrapping_add(p.r[2]);
                p.r[2] = if (p.r[2] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[20] & 0xFF;
                cur_pc = if b_taken { 0x800EAFEC } else { 0x800EAFD8 };
            }
            0x800EAFD8 => {
                cyc += 3;
                p.w8(p.r[17].wrapping_add(0x00000057), p.r[20] as u8);
                p.r[2] = p.r[20] & 0xFF;
                cur_pc = 0x800EAFEC;
            }
            0x800EAFE4 => {
                cyc += 2;
                p.r[18] = p.r32(p.r[17].wrapping_add(0x000005C0));
                p.r[2] = p.r[20] & 0xFF;
                cur_pc = 0x800EAFEC;
            }
            0x800EAFEC => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800EB100; return; }
                cur_pc = 0x800EAFF4;
            }
            0x800EAFF4 => {
                cyc += 3;
                p.r[16] = p.r32(p.r[17].wrapping_add(0x000005C8));
                p.r[31] = 0x800EB000;
                p.cycles = cyc; p.pc = 0x8011D5F4; return;
            }
            0x800EB000 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) > 0;
                cur_pc = if b_taken { 0x800EB01C } else { 0x800EB008 };
            }
            0x800EB008 => {
                cyc += 2;
                let b_taken = (p.r[16] as i32) >= 0;
                p.r[2] = p.r[16];
                cur_pc = if b_taken { 0x800EB014 } else { 0x800EB010 };
            }
            0x800EB010 => {
                cyc += 1;
                p.r[2] = p.r[16].wrapping_add(0x00000007);
                cur_pc = 0x800EB014;
            }
            0x800EB014 => {
                cyc += 2;
                p.r[16] = ((p.r[2] as i32) >> 3) as u32;
                cur_pc = 0x800EB038;
            }
            0x800EB01C => {
                cyc += 2;
                p.r[31] = 0x800EB024;
                p.cycles = cyc; p.pc = 0x8011D5F4; return;
            }
            0x800EB024 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16] >> 31;
                cur_pc = if b_taken { 0x800EB038 } else { 0x800EB030 };
            }
            0x800EB030 => {
                cyc += 2;
                p.r[2] = p.r[16].wrapping_add(p.r[2]);
                p.r[16] = ((p.r[2] as i32) >> 1) as u32;
                cur_pc = 0x800EB038;
            }
            0x800EB038 => {
                cyc += 9;
                p.r[7] = 0x00000000;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000726)) as u32;
                p.r[6] = 0x00000000;
                p.r[4] = p.r[19] << 5;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000726)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] == 0u32;
                p.r[5] = p.r[2].wrapping_sub(p.r[18]);
                cur_pc = if b_taken { 0x800EB0A8 } else { 0x800EB05C };
            }
            0x800EB05C => {
                cyc += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000726)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_div(p.r[4], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800EB07C } else { 0x800EB078 };
            }
            0x800EB078 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800EB078); return;
            }
            0x800EB07C => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800EB094 } else { 0x800EB088 };
            }
            0x800EB088 => {
                cyc += 2;
                let b_taken = p.r[4] != p.r[1];
                cur_pc = if b_taken { 0x800EB094 } else { 0x800EB090 };
            }
            0x800EB090 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800EB090); return;
            }
            0x800EB094 => {
                cyc += 5;
                p.r[2] = p.lo;
                                                p.op_mult(p.r[2], p.r[16]);
                p.r[4] = p.lo;
                cur_pc = 0x800EB0A8;
            }
            0x800EB0A8 => {
                cyc += 2;
                let b_taken = (p.r[5] as i32) < 0;
                p.r[2] = if (p.r[4] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800EB0D4; return; }
                cur_pc = 0x800EB0B0;
            }
            0x800EB0B0 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] >> 31;
                p.cycles = cyc; p.pc = if b_taken { 0x800EB0C0 } else { 0x800EB0B8 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800eb0b8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800EB0B8 => {
                cyc += 2;
                p.r[7] = 0x00000001;
                cur_pc = 0x800EB0D8;
            }
            0x800EB0C0 => {
                cyc += 5;
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.r[2] = if (p.r[5] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[6] & 0xFF;
                cur_pc = if b_taken { 0x800EB0DC } else { 0x800EB0D4 };
            }
            0x800EB0D4 => {
                cyc += 1;
                p.r[6] = 0x00000001;
                cur_pc = 0x800EB0D8;
            }
            0x800EB0D8 => {
                cyc += 1;
                p.r[2] = p.r[6] & 0xFF;
                cur_pc = 0x800EB0DC;
            }
            0x800EB0DC => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800EB0F0 } else { 0x800EB0E4 };
            }
            0x800EB0E4 => {
                cyc += 3;
                p.w8(p.r[17].wrapping_add(0x00000056), p.r[2] as u8);
                cur_pc = 0x800EB100;
            }
            0x800EB0F0 => {
                cyc += 3;
                p.r[2] = p.r[7] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800EB100 } else { 0x800EB0FC };
            }
            0x800EB0FC => {
                cyc += 1;
                p.w8(p.r[17].wrapping_add(0x00000057), p.r[2] as u8);
                cur_pc = 0x800EB100;
            }
            0x800EB100 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[2] = 0x000000F0;
                let b_taken = p.r[3] != p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800EB520; return; }
                cur_pc = 0x800EB110;
            }
            0x800EB110 => {
                cyc += 2;
                p.r[31] = 0x800EB118;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800F6DDC; return;
            }
            0x800EB118 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000045C)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800EB138 } else { 0x800EB128 };
            }
            0x800EB128 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000045D)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800EB308; return; }
                cur_pc = 0x800EB138;
            }
            0x800EB138 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000004C4));
                                p.r[2] = if (p.r[2] as i32) < 3600 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800EB520; return; }
                cur_pc = 0x800EB14C;
            }
            0x800EB14C => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000004C4));
                                p.r[2] = if (p.r[2] as i32) < 3201 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800EB520; return; }
                cur_pc = 0x800EB160;
            }
            0x800EB160 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000045C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17];
                cur_pc = if b_taken { 0x800EB1E4 } else { 0x800EB170 };
            }
            0x800EB170 => {
                cyc += 6;
                p.r[5] = 0x00000000;
                p.r[6] = 0x0000000C;
                p.r[7] = 0x00000000;
                p.w8(p.r[17].wrapping_add(0x0000045C), 0u32 as u8);
                p.r[31] = 0x800EB188;
                p.cycles = cyc; p.pc = 0x800E5FFC; return;
            }
            0x800EB188 => {
                cyc += 2;
                p.r[31] = 0x800EB190;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800EB190 => {
                cyc += 21;
                p.r[4] = 0x51EB0000;
                p.r[4] = 0x51EB851F;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.op_mult(p.r[3], p.r[4]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = ((p.r[8] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.w16(p.r[17].wrapping_add(0x00000726), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x800EB2B8; return;
            }
            0x800EB1E4 => {
                cyc += 8;
                p.r[5] = 0x00000000;
                p.r[6] = 0x0000000D;
                p.r[7] = 0x00000000;
                p.r[2] = 0x00000001;
                p.w8(p.r[17].wrapping_add(0x0000045D), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x0000045E), p.r[2] as u8);
                p.r[31] = 0x800EB204;
                p.cycles = cyc; p.pc = 0x800E5FFC; return;
            }
            0x800EB204 => {
                cyc += 2;
                p.r[31] = 0x800EB20C;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800EB20C => {
                cyc += 24;
                p.r[4] = 0x51EB0000;
                p.r[4] = 0x51EB851F;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 1;
                p.op_mult(p.r[3], p.r[4]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = ((p.r[8] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 5;
                p.w16(p.r[17].wrapping_add(0x00000726), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000464)) as u32;
                p.r[3] = 0x00000002;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.r[2] = 0x00000075;
                if b_taken { p.cycles = cyc; p.pc = 0x800EB2B4; return; }
                cur_pc = 0x800EB26C;
            }
            0x800EB26C => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000464)) as u32;
                p.r[3] = 0x00000028;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.r[2] = 0x00000075;
                if b_taken { p.cycles = cyc; p.pc = 0x800EB2B4; return; }
                cur_pc = 0x800EB284;
            }
            0x800EB284 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000464)) as u32;
                p.r[3] = 0x0000000B;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.r[2] = 0x00000070;
                if b_taken { p.cycles = cyc; p.pc = 0x800EB2B4; return; }
                cur_pc = 0x800EB29C;
            }
            0x800EB29C => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000464)) as u32;
                p.r[3] = 0x0000002C;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0x00000070;
                p.cycles = cyc; p.pc = if b_taken { 0x800EB2B8 } else { 0x800EB2B4 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800eb2b4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800EB2B4 => {
                cyc += 1;
                p.w16(p.r[17].wrapping_add(0x00000464), p.r[2] as u16);
                cur_pc = 0x800EB2B8;
            }
            0x800EB2B8 => {
                cyc += 8;
                p.r[5] = p.r32(p.r[17].wrapping_add(0x000004E4));
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000073C));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000004E8));
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000740));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = p.r[3] != 0u32;
                p.r[4] = p.r[5].wrapping_sub(p.r[4]);
                cur_pc = if b_taken { 0x800EB2DC } else { 0x800EB2D8 };
            }
            0x800EB2D8 => {
                cyc += 1;
                p.r[3] = 0x00000001;
                cur_pc = 0x800EB2DC;
            }
            0x800EB2DC => {
                cyc += 2;
                p.r[31] = 0x800EB2E4;
                p.r[5] = p.r[3];
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x800EB2E4 => {
                cyc += 4;
                p.r[4] = p.r[17].wrapping_add(0x0000075C);
                p.w32(p.r[17].wrapping_add(0x0000075C), p.r[2]);
                p.r[31] = 0x800EB2F4;
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800EB2F4 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000075C));
                                p.w32(p.r[17].wrapping_add(0x00000750), p.r[2]);
                p.cycles = cyc; p.pc = 0x800EB520; return;
            }
            0x800EB308 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000045E)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800EB520; return; }
                cur_pc = 0x800EB318;
            }
            0x800EB318 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000022)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x800EB338 } else { 0x800EB32C };
            }
            0x800EB32C => {
                cyc += 3;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000750));
                p.r[5] = 0x00000400;
                cur_pc = 0x800EB340;
            }
            0x800EB338 => {
                cyc += 2;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000750));
                p.r[5] = 0xFFFFFC00;
                cur_pc = 0x800EB340;
            }
            0x800EB340 => {
                cyc += 2;
                p.r[31] = 0x800EB348;
                p.r[6] = 0x0000005A;
                p.cycles = cyc; p.pc = 0x80156B8C; return;
            }
            0x800EB348 => {
                cyc += 5;
                p.w32(p.r[17].wrapping_add(0x00000750), p.r[2]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000078)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x800EB508; return; }
                cur_pc = 0x800EB35C;
            }
            0x800EB35C => {
                cyc += 11;
                p.w16(p.r[17].wrapping_add(0x00000726), 0u32 as u16);
                p.w8(p.r[17].wrapping_add(0x00000056), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000057), p.r[4] as u8);
                p.w8(p.r[17].wrapping_add(0x00000455), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000460), 0u32 as u8);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000464)) as u32;
                p.r[3] = 0x00000070;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                cur_pc = if b_taken { 0x800EB3A0 } else { 0x800EB388 };
            }
            0x800EB388 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000464)) as u32;
                p.r[3] = 0x00000075;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x800EB3B0 } else { 0x800EB3A0 };
            }
            0x800EB3A0 => {
                cyc += 4;
                p.w8(p.r[17].wrapping_add(0x00000455), p.r[4] as u8);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000464)) as u32;
                                p.w16(p.r[17].wrapping_add(0x00000468), p.r[2] as u16);
                cur_pc = 0x800EB3B0;
            }
            0x800EB3B0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000455)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800EB474 } else { 0x800EB3C0 };
            }
            0x800EB3C0 => {
                cyc += 12;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000464)) as u32;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000073C));
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x00001DE8));
                p.r[31] = 0x800EB3F0;
                p.r[6] = 0x0000005A;
                p.cycles = cyc; p.pc = 0x80156C70; return;
            }
            0x800EB3F0 => {
                cyc += 13;
                p.w32(p.r[17].wrapping_add(0x0000073C), p.r[2]);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000464)) as u32;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000740));
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x00001DEC));
                p.r[31] = 0x800EB424;
                p.r[6] = 0x0000005A;
                p.cycles = cyc; p.pc = 0x80156C70; return;
            }
            0x800EB424 => {
                cyc += 17;
                p.w32(p.r[17].wrapping_add(0x00000740), p.r[2]);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000464)) as u32;
                p.r[5] = p.r16(p.r[17].wrapping_add(0x0000053E)) as u32;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000744));
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = (p.r16(p.r[1].wrapping_add(0x00001DF0)) as i16 as i32) as u32;
                p.r[6] = 0x0000005A;
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[31] = 0x800EB468;
                p.r[5] = p.r[2].wrapping_add(p.r[5]);
                p.cycles = cyc; p.pc = 0x80156C70; return;
            }
            0x800EB468 => {
                cyc += 3;
                p.w32(p.r[17].wrapping_add(0x00000744), p.r[2]);
                cur_pc = 0x800EB47C;
            }
            0x800EB474 => {
                cyc += 2;
                p.w8(p.r[17].wrapping_add(0x0000045E), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x0000045F), p.r[2] as u8);
                cur_pc = 0x800EB47C;
            }
            0x800EB47C => {
                cyc += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000083E)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 121 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000006;
                if b_taken { p.cycles = cyc; p.pc = 0x800EB4F0; return; }
                cur_pc = 0x800EB498;
            }
            0x800EB498 => {
                cyc += 6;
                p.w8(p.r[17].wrapping_add(0x00000815), p.r[2] as u8);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000028));
                                p.r[2] = if (p.r[2] as i32) < 4000 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x800EB4CC; return; }
                cur_pc = 0x800EB4B0;
            }
            0x800EB4B0 => {
                cyc += 2;
                p.r[31] = 0x800EB4B8;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800eb4b8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800EB4B8 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000002;
                cur_pc = if b_taken { 0x800EB4C8 } else { 0x800EB4C4 };
            }
            0x800EB4C4 => {
                cyc += 1;
                p.w8(p.r[17].wrapping_add(0x00000815), p.r[2] as u8);
                cur_pc = 0x800EB4C8;
            }
            0x800EB4C8 => {
                cyc += 1;
                p.r[4] = p.r[17];
                cur_pc = 0x800EB4CC;
            }
            0x800EB4CC => {
                cyc += 7;
                p.r[5] = 0x00000000;
                p.r[2] = 0x00000001;
                p.w16(p.r[17].wrapping_add(0x0000082E), 0u32 as u16);
                p.w16(p.r[17].wrapping_add(0x0000083E), 0u32 as u16);
                p.w8(p.r[17].wrapping_add(0x0000005E), p.r[2] as u8);
                p.r[31] = 0x800EB4E8;
                p.cycles = cyc; p.pc = 0x8010388C; return;
            }
            0x800EB4E8 => {
                cyc += 2;
                cur_pc = 0x800EB508;
            }
            0x800EB4F0 => {
                cyc += 2;
                p.r[31] = 0x800EB4F8;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800EB4F8 => {
                cyc += 4;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x0000083E)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w16(p.r[17].wrapping_add(0x0000083E), p.r[3] as u16);
                cur_pc = 0x800EB508;
            }
            0x800EB508 => {
                cyc += 2;
                p.r[31] = 0x800EB510;
                p.cycles = cyc; p.pc = 0x80118B20; return;
            }
            0x800EB510 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800EB520 } else { 0x800EB51C };
            }
            0x800EB51C => {
                cyc += 1;
                p.w8(p.r[17].wrapping_add(0x0000045E), 0u32 as u8);
                cur_pc = 0x800EB520;
            }
            0x800EB520 => {
                cyc += 9;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800EB544 => {
                cyc += 10;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000484)) as u32;
                                p.w16(p.r[4].wrapping_add(0x00000486), p.r[2] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000726)) as u32;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x000005C0));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EB5EC } else { 0x800EB56C };
            }
            0x800EB56C => {
                cyc += 14;
                p.r[3] = p.r16(p.r[4].wrapping_add(0x00000484)) as u32;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000726)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x000005C0));
                p.r[3] = p.lo;
                                                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800EB5A8 } else { 0x800EB5A4 };
            }
            0x800EB5A4 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800EB5A4); return;
            }
            0x800EB5A8 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800EB5C0 } else { 0x800EB5B4 };
            }
            0x800EB5B4 => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                cur_pc = if b_taken { 0x800EB5C0 } else { 0x800EB5BC };
            }
            0x800EB5BC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800EB5BC); return;
            }
            0x800EB5C0 => {
                cyc += 10;
                p.r[2] = p.lo;
                                p.w16(p.r[4].wrapping_add(0x00000486), p.r[2] as u16);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000486)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 160 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000000A0;
                cur_pc = if b_taken { 0x800EB5EC } else { 0x800EB5E8 };
            }
            0x800EB5E8 => {
                cyc += 1;
                p.w16(p.r[4].wrapping_add(0x00000486), p.r[2] as u16);
                cur_pc = 0x800EB5EC;
            }
            0x800EB5EC => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800EB5F4 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[5];
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.r[31] = 0x800EB618;
                p.r[6] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800F37B4; return;
            }
            0x800EB618 => {
                cyc += 9;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.w32(p.r[16].wrapping_add(0x000004B0), p.r[2]);
                p.w32(p.r[16].wrapping_add(0x000004AC), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000498), 0u32);
                p.w8(p.r[16].wrapping_add(0x00000449), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000459), 0u32 as u8);
                let b_taken = p.r[17] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800EB6FC; return; }
                cur_pc = 0x800EB63C;
            }
            0x800EB63C => {
                cyc += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000047A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[2] = 0x00000002;
                if b_taken { p.cycles = cyc; p.pc = 0x800EB6FC; return; }
                cur_pc = 0x800EB650;
            }
            0x800EB650 => {
                cyc += 2;
                let b_taken = p.r[17] != p.r[2];
                p.r[2] = 0xFFFFFFB8;
                p.cycles = cyc; p.pc = if b_taken { 0x800EB65C } else { 0x800EB658 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800eb658(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800EB658 => {
                cyc += 1;
                p.r[2] = 0x00000048;
                cur_pc = 0x800EB65C;
            }
            0x800EB65C => {
                cyc += 8;
                p.w32(p.r[16].wrapping_add(0x000004AC), p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000047A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800EB68C } else { 0x800EB67C };
            }
            0x800EB67C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000004AC));
                                p.r[2] = p.r[2] << 1;
                p.w32(p.r[16].wrapping_add(0x000004AC), p.r[2]);
                cur_pc = 0x800EB68C;
            }
            0x800EB68C => {
                cyc += 8;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000004C4));
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000486)) as u32;
                p.r[3] = p.r[3].wrapping_add(0xFFFFFE70);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[4] as i32) >= 0;
                p.r[2] = if (p.r[4] as i32) < 800 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800EB6B8 } else { 0x800EB6AC };
            }
            0x800EB6AC => {
                cyc += 3;
                p.w32(p.r[16].wrapping_add(0x000004AC), 0u32);
                cur_pc = 0x800EB6FC;
            }
            0x800EB6B8 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800EB6F4 } else { 0x800EB6C0 };
            }
            0x800EB6C0 => {
                cyc += 13;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000004AC));
                                p.op_mult(p.r[3], p.r[4]);
                p.r[3] = p.lo;
                p.r[2] = 0x51EB0000;
                p.r[2] = 0x51EB851F;
                p.op_mult(p.r[3], p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[7] = p.hi;
                p.r[2] = ((p.r[7] as i32) >> 8) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w32(p.r[16].wrapping_add(0x000004AC), p.r[2]);
                p.r[2] = 0x00000001;
                cur_pc = 0x800EB6F4;
            }
            0x800EB6F4 => {
                cyc += 2;
                p.w32(p.r[16].wrapping_add(0x00000498), p.r[17]);
                p.w8(p.r[16].wrapping_add(0x00000449), p.r[2] as u8);
                cur_pc = 0x800EB6FC;
            }
            0x800EB6FC => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800EB714 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[17]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000045E)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800EBB5C; return; }
                cur_pc = 0x800EB738;
            }
            0x800EB738 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000003B)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EB790 } else { 0x800EB748 };
            }
            0x800EB748 => {
                cyc += 3;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x000004C4));
                p.r[31] = 0x800EB754;
                p.cycles = cyc; p.pc = 0x800EBB74; return;
            }
            0x800EB754 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EB784 } else { 0x800EB760 };
            }
            0x800EB760 => {
                cyc += 6;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x00000022)) as u32;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000750));
                p.r[6] = 0x0000005A;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800EB778;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80156B8C; return;
            }
            0x800EB778 => {
                cyc += 3;
                p.w32(p.r[16].wrapping_add(0x00000750), p.r[2]);
                p.cycles = cyc; p.pc = 0x800EBB5C; return;
            }
            0x800EB784 => {
                cyc += 3;
                p.w8(p.r[16].wrapping_add(0x0000003B), 0u32 as u8);
                p.cycles = cyc; p.pc = 0x800EBB5C; return;
            }
            0x800EB790 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000498));
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800EB9A0; return; }
                cur_pc = 0x800EB7A0;
            }
            0x800EB7A0 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000474)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EB7C0 } else { 0x800EB7B0 };
            }
            0x800EB7B0 => {
                cyc += 4;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x00000494)) as u32;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000750));
                p.r[6] = 0x00000050;
                cur_pc = 0x800EB7CC;
            }
            0x800EB7C0 => {
                cyc += 3;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x00000494)) as u32;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000750));
                p.r[6] = 0x0000005A;
                cur_pc = 0x800EB7CC;
            }
            0x800EB7CC => {
                cyc += 3;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800EB7D8;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80156B8C; return;
            }
            0x800EB7D8 => {
                cyc += 7;
                p.w32(p.r[16].wrapping_add(0x00000750), p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000024)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800EB7F8 } else { 0x800EB7F4 };
            }
            0x800EB7F4 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800EB7F8;
            }
            0x800EB7F8 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 113 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800EBB5C } else { 0x800EB804 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800eb804(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800EB804 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000020)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800EB820 } else { 0x800EB81C };
            }
            0x800EB81C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800EB820;
            }
            0x800EB820 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 227 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[17] = 0x00000000;
                cur_pc = if b_taken { 0x800EB8D4 } else { 0x800EB82C };
            }
            0x800EB82C => {
                cyc += 5;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r[29].wrapping_add(0x00000020);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800EB840;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011CF0C; return;
            }
            0x800EB840 => {
                cyc += 4;
                p.r[3] = p.r8(p.r[29].wrapping_add(0x00000020)) as u32;
                                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x800EB85C } else { 0x800EB850 };
            }
            0x800EB850 => {
                cyc += 3;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x000001C6)) as u32;
                p.r[2] = p.r[2] << 16;
                cur_pc = 0x800EB868;
            }
            0x800EB85C => {
                cyc += 3;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x00000576)) as u32;
                                p.r[2] = p.r[2] << 16;
                cur_pc = 0x800EB868;
            }
            0x800EB868 => {
                cyc += 8;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000576)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[17] & 0xFF;
                cur_pc = if b_taken { 0x800EB96C } else { 0x800EB888 };
            }
            0x800EB888 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                                p.r[2] = if (p.r[2] as i32) < 600 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x800EB8B8 } else { 0x800EB89C };
            }
            0x800EB89C => {
                cyc += 5;
                p.r[17] = 0x00000000;
                p.r[5] = p.r8(p.r[29].wrapping_add(0x00000020)) as u32;
                p.r[6] = 0x00000007;
                p.r[31] = 0x800EB8B0;
                p.r[7] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800E5FFC; return;
            }
            0x800EB8B0 => {
                cyc += 2;
                p.r[2] = p.r[17] & 0xFF;
                cur_pc = 0x800EB96C;
            }
            0x800EB8B8 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                                p.r[2] = if (p.r[2] as i32) < 1200 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[17] & 0xFF;
                cur_pc = if b_taken { 0x800EB96C } else { 0x800EB8CC };
            }
            0x800EB8CC => {
                cyc += 2;
                p.r[17] = 0x00000001;
                cur_pc = 0x800EB968;
            }
            0x800EB8D4 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000020)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800EB8F0 } else { 0x800EB8EC };
            }
            0x800EB8EC => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800EB8F0;
            }
            0x800EB8F0 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 1821 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[17] & 0xFF;
                cur_pc = if b_taken { 0x800EB96C } else { 0x800EB8FC };
            }
            0x800EB8FC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000045A)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[17] & 0xFF;
                cur_pc = if b_taken { 0x800EB96C } else { 0x800EB90C };
            }
            0x800EB90C => {
                cyc += 2;
                p.r[31] = 0x800EB914;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800EB914 => {
                cyc += 19;
                p.r[3] = 0x51EB0000;
                p.r[3] = 0x51EB851F;
                p.op_mult(p.r[2], p.r[3]);
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[4] = ((p.r[8] as i32) >> 5) as u32;
                p.r[5] = p.r[4].wrapping_sub(p.r[3]);
                p.r[3] = p.r[5] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[3] = p.r[3] << 3;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x0000058C)) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[3] = p.r[3] << 2;
                p.r[5] = p.r[2].wrapping_sub(p.r[3]);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[4] = if (p.r[5] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[4] == 0u32;
                p.r[2] = p.r[17] & 0xFF;
                cur_pc = if b_taken { 0x800EB96C } else { 0x800EB960 };
            }
            0x800EB960 => {
                cyc += 2;
                p.r[17] = 0x00000001;
                p.w8(p.r[16].wrapping_add(0x0000045A), p.r[17] as u8);
                cur_pc = 0x800EB968;
            }
            0x800EB968 => {
                cyc += 1;
                p.r[2] = p.r[17] & 0xFF;
                cur_pc = 0x800EB96C;
            }
            0x800EB96C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16];
                if b_taken { p.cycles = cyc; p.pc = 0x800EBB5C; return; }
                cur_pc = 0x800EB974;
            }
            0x800EB974 => {
                cyc += 3;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x800EB980;
                p.r[6] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800F37B4; return;
            }
            0x800EB980 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = if b_taken { 0x800EB998 } else { 0x800EB990 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800eb990(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800EB990 => {
                cyc += 2;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800EBB54; return;
            }
            0x800EB998 => {
                cyc += 2;
                p.r[5] = 0x00000002;
                p.cycles = cyc; p.pc = 0x800EBB54; return;
            }
            0x800EB9A0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000459)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x800EBA00 } else { 0x800EB9B0 };
            }
            0x800EB9B0 => {
                cyc += 3;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x800EB9BC;
                p.r[6] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800F37B4; return;
            }
            0x800EB9BC => {
                cyc += 6;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000004B0));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000004AC));
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x800EB9D8 } else { 0x800EB9D4 };
            }
            0x800EB9D4 => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x800EB9D8;
            }
            0x800EB9D8 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800EB9E4 } else { 0x800EB9E0 };
            }
            0x800EB9E0 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800EB9E4;
            }
            0x800EB9E4 => {
                cyc += 6;
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800EBA18 } else { 0x800EB9FC };
            }
            0x800EB9FC => {
                cyc += 1;
                p.w8(p.r[16].wrapping_add(0x00000459), p.r[2] as u8);
                cur_pc = 0x800EBA00;
            }
            0x800EBA00 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000494)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[2]);
                cur_pc = 0x800EBA60;
            }
            0x800EBA18 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000498));
                p.r[2] = 0x00000002;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x800EBA40 } else { 0x800EBA28 };
            }
            0x800EBA28 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000494)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0x000000AA);
                cur_pc = 0x800EBA54;
            }
            0x800EBA40 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000494)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFF56);
                cur_pc = 0x800EBA54;
            }
            0x800EBA54 => {
                cyc += 3;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[2]);
                p.r[31] = 0x800EBA60;
                p.r[4] = p.r[29].wrapping_add(0x00000024);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800EBA60 => {
                cyc += 10;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000730)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x00000028);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000750));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[5] = p.r[5].wrapping_sub(p.r[3]);
                p.r[31] = 0x800EBA88;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[5]);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800EBA88 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000028));
                                let b_taken = (p.r[4] as i32) >= 0;
                p.r[2] = p.r[4];
                cur_pc = if b_taken { 0x800EBA9C } else { 0x800EBA98 };
            }
            0x800EBA98 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800EBA9C;
            }
            0x800EBA9C => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 57 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800EBB40; return; }
                cur_pc = 0x800EBAA8;
            }
            0x800EBAA8 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000498));
                p.r[2] = 0x00000002;
                let b_taken = p.r[3] != p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800EBAF4; return; }
                cur_pc = 0x800EBAB8;
            }
            0x800EBAB8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000459)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EBADC } else { 0x800EBAC8 };
            }
            0x800EBAC8 => {
                cyc += 2;
                let b_taken = (p.r[4] as i32) >= 0;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x800EBB5C; return; }
                cur_pc = 0x800EBAD0;
            }
            0x800EBAD0 => {
                cyc += 3;
                p.w8(p.r[16].wrapping_add(0x00000053), p.r[2] as u8);
                p.cycles = cyc; p.pc = 0x800EBB5C; return;
            }
            0x800EBADC => {
                cyc += 2;
                let b_taken = (p.r[4] as i32) <= 0;
                p.r[2] = 0x00000001;
                p.cycles = cyc; p.pc = if b_taken { 0x800EBB5C } else { 0x800EBAE4 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ebae4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800EBAE4 => {
                cyc += 4;
                p.w8(p.r[16].wrapping_add(0x00000054), p.r[2] as u8);
                p.w8(p.r[16].wrapping_add(0x00000044), p.r[2] as u8);
                cur_pc = 0x800EBB5C;
            }
            0x800EBAF4 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000498));
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x800EBB5C } else { 0x800EBB04 };
            }
            0x800EBB04 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000459)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EBB28 } else { 0x800EBB14 };
            }
            0x800EBB14 => {
                cyc += 2;
                let b_taken = (p.r[4] as i32) <= 0;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800EBB5C } else { 0x800EBB1C };
            }
            0x800EBB1C => {
                cyc += 3;
                p.w8(p.r[16].wrapping_add(0x00000054), p.r[2] as u8);
                cur_pc = 0x800EBB5C;
            }
            0x800EBB28 => {
                cyc += 2;
                let b_taken = (p.r[4] as i32) >= 0;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800EBB5C } else { 0x800EBB30 };
            }
            0x800EBB30 => {
                cyc += 4;
                p.w8(p.r[16].wrapping_add(0x00000053), p.r[2] as u8);
                p.w8(p.r[16].wrapping_add(0x00000045), p.r[2] as u8);
                cur_pc = 0x800EBB5C;
            }
            0x800EBB40 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000459)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x800EBB5C } else { 0x800EBB50 };
            }
            0x800EBB50 => {
                cyc += 1;
                p.r[5] = 0x00000000;
                cur_pc = 0x800EBB54;
            }
            0x800EBB54 => {
                cyc += 2;
                p.r[31] = 0x800EBB5C;
                p.cycles = cyc; p.pc = 0x800EB5F4; return;
            }
            0x800EBB5C => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800EBB74 => {
                cyc += 16;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[18] = p.r[5];
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800EBBB4;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011CF0C; return;
            }
            0x800EBBB4 => {
                cyc += 4;
                p.r[3] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                p.r[21] = 0x00000000;
                let b_taken = p.r[3] == 0u32;
                p.r[4] = p.r[2];
                cur_pc = if b_taken { 0x800EBBDC } else { 0x800EBBC4 };
            }
            0x800EBBC4 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x000000C8)) as u32;
                p.r[22] = p.r[4].wrapping_add(0x000006DC);
                p.r[17] = p.r[4].wrapping_add(0x0000014C);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000090));
                p.r[2] = p.r[2] << 16;
                cur_pc = 0x800EBBF0;
            }
            0x800EBBDC => {
                cyc += 5;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000046A)) as u32;
                p.r[22] = p.r[4].wrapping_add(0x0000071C);
                p.r[17] = p.r[4].wrapping_add(0x000004FC);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[2] = p.r[2] << 16;
                cur_pc = 0x800EBBF0;
            }
            0x800EBBF0 => {
                cyc += 2;
                p.r[31] = 0x800EBBF8;
                p.r[19] = ((p.r[2] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x800EBBF8 => {
                cyc += 3;
                p.r[3] = 0x00000005;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x800EBC50 } else { 0x800EBC04 };
            }
            0x800EBC04 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[31] = 0x800EBC10;
                p.cycles = cyc; p.pc = 0x8011D854; return;
            }
            0x800EBC10 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EBC40 } else { 0x800EBC1C };
            }
            0x800EBC1C => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000046A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[19] != p.r[2];
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800EBC44 } else { 0x800EBC34 };
            }
            0x800EBC34 => {
                cyc += 3;
                p.w8(p.r[16].wrapping_add(0x0000003B), p.r[2] as u8);
                cur_pc = 0x800EBC44;
            }
            0x800EBC40 => {
                cyc += 1;
                p.w8(p.r[16].wrapping_add(0x0000003B), 0u32 as u8);
                cur_pc = 0x800EBC44;
            }
            0x800EBC44 => {
                cyc += 3;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000003B)) as u32;
                p.cycles = cyc; p.pc = 0x800EBE48; return;
            }
            0x800EBC50 => {
                cyc += 10;
                p.r[2] = p.r16(p.r[22].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000000B8));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[3] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800EBC9C } else { 0x800EBC78 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ebc78(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800EBC78 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000455)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EBCA4 } else { 0x800EBC88 };
            }
            0x800EBC88 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000468)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x800EBCA4 } else { 0x800EBC9C };
            }
            0x800EBC9C => {
                cyc += 2;
                p.r[21] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800EBE18; return;
            }
            0x800EBCA4 => {
                cyc += 6;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                p.r[3] = 0x00000001;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x800EBE18; return; }
                cur_pc = 0x800EBCBC;
            }
            0x800EBCBC => {
                cyc += 8;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000046A)) as u32;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000744));
                p.r[3] = p.r32(p.r[22].wrapping_add(0x00000028));
                p.r[5] = p.r16(p.r[16].wrapping_add(0x00000474)) as u32;
                p.r[20] = p.r[4].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 16;
                let b_taken = p.r[5] != 0u32;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800EBE18; return; }
                cur_pc = 0x800EBCDC;
            }
            0x800EBCDC => {
                cyc += 2;
                p.r[31] = 0x800EBCE4;
                p.cycles = cyc; p.pc = 0x8011D514; return;
            }
            0x800EBCE4 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EBD08 } else { 0x800EBCF0 };
            }
            0x800EBCF0 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[19] = p.r[17];
                p.r[2] = if (p.r[2] as i32) < 601 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[18] = 0x00000C80;
                cur_pc = if b_taken { 0x800EBD08 } else { 0x800EBD04 };
            }
            0x800EBD04 => {
                cyc += 1;
                p.r[20] = 0x00000000;
                cur_pc = 0x800EBD08;
            }
            0x800EBD08 => {
                cyc += 2;
                let b_taken = p.r[17] == p.r[19];
                p.r[3] = 0x00000001;
                cur_pc = if b_taken { 0x800EBD98 } else { 0x800EBD10 };
            }
            0x800EBD10 => {
                cyc += 2;
                p.r[31] = 0x800EBD18;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x800EBD18 => {
                cyc += 3;
                p.r[3] = 0x00000005;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x800EBD38 } else { 0x800EBD24 };
            }
            0x800EBD24 => {
                cyc += 5;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFAA60)) as u32;
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                cur_pc = 0x800EBD94;
            }
            0x800EBD38 => {
                cyc += 3;
                p.r[2] = if (p.r[20] as i32) < 401 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800EBD84 } else { 0x800EBD44 };
            }
            0x800EBD44 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000024)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800EBD60 } else { 0x800EBD5C };
            }
            0x800EBD5C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800EBD60;
            }
            0x800EBD60 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 796 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0x00000001;
                cur_pc = if b_taken { 0x800EBD7C } else { 0x800EBD6C };
            }
            0x800EBD6C => {
                cyc += 4;
                p.r[18] = 0x00000640;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[2] = p.r[3] & 0xFF;
                cur_pc = 0x800EBD9C;
            }
            0x800EBD7C => {
                cyc += 2;
                p.r[3] = 0x00000000;
                cur_pc = 0x800EBD98;
            }
            0x800EBD84 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000047A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = if (0u32 as i32) < (p.r[2] as i32) { 1 } else { 0 };
                cur_pc = 0x800EBD94;
            }
            0x800EBD94 => {
                cyc += 1;
                p.r[3] = p.r[2];
                cur_pc = 0x800EBD98;
            }
            0x800EBD98 => {
                cyc += 1;
                p.r[2] = p.r[3] & 0xFF;
                cur_pc = 0x800EBD9C;
            }
            0x800EBD9C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800EBE18; return; }
                cur_pc = 0x800EBDA4;
            }
            0x800EBDA4 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000524)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[20] as i32) < -199 { 1 } else { 0 };
                p.cycles = cyc; p.pc = if b_taken { 0x800EBE18 } else { 0x800EBDC0 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ebdc0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800EBDC0 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800EBE18 } else { 0x800EBDC8 };
            }
            0x800EBDC8 => {
                cyc += 2;
                p.r[31] = 0x800EBDD0;
                p.cycles = cyc; p.pc = 0x8011D508; return;
            }
            0x800EBDD0 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[18] as i32) < 320 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800EBDE4 } else { 0x800EBDDC };
            }
            0x800EBDDC => {
                cyc += 2;
                p.r[18] = p.r[18] << 1;
                p.r[2] = if (p.r[18] as i32) < 320 { 1 } else { 0 };
                cur_pc = 0x800EBDE4;
            }
            0x800EBDE4 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[18] as i32) < 4801 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800EBDF4 } else { 0x800EBDEC };
            }
            0x800EBDEC => {
                cyc += 2;
                p.r[18] = 0x00000140;
                cur_pc = 0x800EBE00;
            }
            0x800EBDF4 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800EBE00 } else { 0x800EBDFC };
            }
            0x800EBDFC => {
                cyc += 1;
                p.r[18] = 0x000012C0;
                cur_pc = 0x800EBE00;
            }
            0x800EBE00 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000028));
                                p.r[2] = if (p.r[2] as i32) < (p.r[18] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EBE18 } else { 0x800EBE14 };
            }
            0x800EBE14 => {
                cyc += 1;
                p.r[21] = 0x00000001;
                cur_pc = 0x800EBE18;
            }
            0x800EBE18 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[2] = 0x000000F0;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = p.r[21];
                cur_pc = if b_taken { 0x800EBE48 } else { 0x800EBE28 };
            }
            0x800EBE28 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x800EBE34;
                p.r[5] = p.r[22];
                p.cycles = cyc; p.pc = 0x800EBE74; return;
            }
            0x800EBE34 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[21];
                cur_pc = if b_taken { 0x800EBE48 } else { 0x800EBE40 };
            }
            0x800EBE40 => {
                cyc += 2;
                p.r[21] = 0x00000000;
                p.r[2] = 0x00000000;
                cur_pc = 0x800EBE48;
            }
            0x800EBE48 => {
                cyc += 11;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800EBE74 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000024));
                                p.r[2] = if (p.r[2] as i32) < -12000 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x800EBFEC; return; }
                cur_pc = 0x800EBE88;
            }
            0x800EBE88 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000024));
                                p.r[2] = if (p.r[2] as i32) < -9840 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EBECC } else { 0x800EBE9C };
            }
            0x800EBE9C => {
                cyc += 5;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000020));
                                p.r[2] = if (p.r[2] as i32) < -8000 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800EBFEC; return; }
                cur_pc = 0x800EBEB0;
            }
            0x800EBEB0 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000020));
                                p.r[2] = if (p.r[2] as i32) < 9601 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800EBFF0; return; }
                cur_pc = 0x800EBEC4;
            }
            0x800EBEC4 => {
                cyc += 2;
                p.r[3] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800EBFF0; return;
            }
            0x800EBECC => {
                cyc += 5;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000024));
                                p.r[2] = if (p.r[2] as i32) < 801 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800EBF04 } else { 0x800EBEE0 };
            }
            0x800EBEE0 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000046A)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800EBFF0; return; }
                cur_pc = 0x800EBEFC;
            }
            0x800EBEFC => {
                cyc += 2;
                p.r[3] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800EBFF0; return;
            }
            0x800EBF04 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000024));
                                p.r[2] = if (p.r[2] as i32) < -8799 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800EBF74 } else { 0x800EBF18 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800ebf18(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800EBF18 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000024));
                                p.r[2] = if (p.r[2] as i32) < -5600 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EBF74 } else { 0x800EBF2C };
            }
            0x800EBF2C => {
                cyc += 5;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000020));
                                p.r[2] = if (p.r[2] as i32) < 4321 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800EBF54 } else { 0x800EBF40 };
            }
            0x800EBF40 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000024));
                                p.r[2] = if (p.r[2] as i32) < 5280 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800EBFEC } else { 0x800EBF54 };
            }
            0x800EBF54 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000020));
                                p.r[2] = if (p.r[2] as i32) < -5279 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800EBFF0 } else { 0x800EBF68 };
            }
            0x800EBF68 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000024));
                p.r[2] = if (p.r[2] as i32) < -4320 { 1 } else { 0 };
                cur_pc = 0x800EBFE4;
            }
            0x800EBF74 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000740));
                                p.r[2] = if (p.r[2] as i32) < -8799 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800EBFF0 } else { 0x800EBF88 };
            }
            0x800EBF88 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000740));
                                p.r[2] = if (p.r[2] as i32) < -5600 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EBFF0 } else { 0x800EBF9C };
            }
            0x800EBF9C => {
                cyc += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000073C));
                                p.r[2] = if (p.r[2] as i32) < 4321 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800EBFC4 } else { 0x800EBFB0 };
            }
            0x800EBFB0 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000740));
                                p.r[2] = if (p.r[2] as i32) < 5280 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800EBFEC } else { 0x800EBFC4 };
            }
            0x800EBFC4 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000073C));
                                p.r[2] = if (p.r[2] as i32) < -5279 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800EBFF0 } else { 0x800EBFD8 };
            }
            0x800EBFD8 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000740));
                                p.r[2] = if (p.r[2] as i32) < -4320 { 1 } else { 0 };
                cur_pc = 0x800EBFE4;
            }
            0x800EBFE4 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800EBFF0 } else { 0x800EBFEC };
            }
            0x800EBFEC => {
                cyc += 1;
                p.r[3] = 0x00000000;
                cur_pc = 0x800EBFF0;
            }
            0x800EBFF0 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[3];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800EBFF8 => {
                cyc += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800EC024;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011CF0C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

