// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800F6FD0 {
        if v_pc >= 0x800F600C && v_pc <= 0x800F6250 { f_800f600c(p); return; }
        if v_pc >= 0x800F6284 && v_pc <= 0x800F64AC { f_800f6284(p); return; }
        if v_pc >= 0x800F64B8 && v_pc <= 0x800F6640 { f_800f64b8(p); return; }
        if v_pc >= 0x800F666C && v_pc <= 0x800F6964 { f_800f666c(p); return; }
        if v_pc >= 0x800F696C && v_pc <= 0x800F6B5C { f_800f696c(p); return; }
        if v_pc >= 0x800F6B64 && v_pc <= 0x800F6E58 { f_800f6b64(p); return; }
        if v_pc >= 0x800F6E6C && v_pc <= 0x800F6FC0 { f_800f6e6c(p); return; }
    } else {
        if v_pc >= 0x800F6FD0 && v_pc <= 0x800F7238 { f_800f6fd0(p); return; }
        if v_pc >= 0x800F7254 && v_pc <= 0x800F74E4 { f_800f7254(p); return; }
        if v_pc >= 0x800F74E8 && v_pc <= 0x800F7768 { f_800f74e8(p); return; }
        if v_pc >= 0x800F77E0 && v_pc <= 0x800F7AE4 { f_800f77e0(p); return; }
        if v_pc >= 0x800F7AE8 && v_pc <= 0x800F7D54 { f_800f7ae8(p); return; }
        if v_pc >= 0x800F7D9C && v_pc <= 0x800F7FD4 { f_800f7d9c(p); return; }
        if v_pc >= 0x800F7FE0 && v_pc <= 0x800F7FFC { f_800f7fe0(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_800f600c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F600C => {
                cyc += 12;
                p.r[3] = 0x00000036;
                p.r[2] = 0x00000042;
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6ABE7, 24, p.r[3] as u8);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6ABF0, 16, p.r[2] as u8);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6ABE8, 8, p.r[3] as u8);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6ABF1, 0, p.r[2] as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800F603C => {
                cyc += 17;
                p.r[2] = 0x00000002;
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6C99B, 16, p.r[2] as u8);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6C9A7, 16, p.r[2] as u8);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6C9AD, 16, p.r[2] as u8);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6C9B9, 16, p.r[2] as u8);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6C9D7, 16, p.r[2] as u8);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6C9EF, 16, p.r[2] as u8);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6C9FB, 16, p.r[2] as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800F6080 => {
                cyc += 48;
                p.r[7] = 0x00000054;
                p.r[11] = 0xFFFFED40;
                p.r[10] = 0x00000001;
                p.r[9] = 0x00000004;
                p.r[8] = 0x000007E0;
                p.r[2] = 0x00000003;
                p.r[3] = 0x00000002;
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6C77F, 16, p.r[2] as u8);
                p.r[2] = 0x00000001;
                p.r[6] = 0x00000028;
                p.r[4] = 0x0000002C;
                p.r[5] = 0x00000002;
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6C815, 16, p.r[2] as u8);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6C8A5, 16, p.r[2] as u8);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6C8B1, 16, p.r[2] as u8);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6C8BD, 16, p.r[2] as u8);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6C8C9, 16, p.r[2] as u8);
                p.r[2] = 0x0000000B;
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6C797, 16, p.r[3] as u8);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6C7B5, 16, p.r[3] as u8);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6C875, 16, p.r[3] as u8);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6C881, 16, p.r[3] as u8);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6C88D, 16, p.r[3] as u8);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6C79D, 16, p.r[3] as u8);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6C7AF, 16, p.r[3] as u8);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6C85D, 16, p.r[3] as u8);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6C869, 16, p.r[3] as u8);
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6C78A, 0, p.r[6] as u16);
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6C7C0, 0, p.r[4] as u16);
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6C86D, 0, p.r[5] as u16);
                cur_pc = 0x800F6140;
            }
            0x800F6140 => {
                cyc += 14;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6C884, 16, p.r[2] as u16);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CA1F, 16, p.r[3] as u8);
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CA1C, 16, p.r[2] as u16);
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CA1D, 0, p.r[4] as u16);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CA3D, 16, p.r[3] as u8);
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CA3A, 16, p.r[5] as u16);
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CA3B, 0, p.r[6] as u16);
                cur_pc = 0x800F6178;
            }
            0x800F6178 => {
                cyc += 13;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[8]);
                p.w32(p.r[1].wrapping_add(0x00001DE8), p.r[11]);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[8]);
                p.w8(p.r[1].wrapping_add(0x00001DFE), p.r[10] as u8);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[8]);
                p.w16(p.r[1].wrapping_add(0x00001DF2), p.r[9] as u16);
                p.r[7] = p.r[7].wrapping_add(0x00000001);
                p.r[2] = if (p.r[7] as i32) < 87 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[8] = p.r[8].wrapping_add(0x00000018);
                cur_pc = if b_taken { 0x800F6178 } else { 0x800F61AC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800F61AC => {
                cyc += 5;
                p.r[7] = 0x00000057;
                p.r[6] = 0x000012C0;
                p.r[5] = 0x00000001;
                p.r[4] = 0x00000009;
                p.r[3] = 0x00000828;
                cur_pc = 0x800F61C0;
            }
            0x800F61C0 => {
                cyc += 13;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x00001DE8), p.r[6]);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1].wrapping_add(0x00001DFE), p.r[5] as u8);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x00001DF2), p.r[4] as u16);
                p.r[7] = p.r[7].wrapping_add(0x00000001);
                p.r[2] = if (p.r[7] as i32) < 90 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000018);
                cur_pc = if b_taken { 0x800F61C0 } else { 0x800F61F4 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800F61F4 => {
                cyc += 5;
                p.r[7] = 0x0000005A;
                p.r[6] = 0x000012C0;
                p.r[5] = 0x00000001;
                p.r[4] = 0x0000000B;
                p.r[3] = 0x00000870;
                cur_pc = 0x800F6208;
            }
            0x800F6208 => {
                cyc += 13;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x00001DE8), p.r[6]);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1].wrapping_add(0x00001DFE), p.r[5] as u8);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x00001DF2), p.r[4] as u16);
                p.r[7] = p.r[7].wrapping_add(0x00000001);
                p.r[2] = if (p.r[7] as i32) < 93 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000018);
                cur_pc = if b_taken { 0x800F6208 } else { 0x800F623C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800F623C => {
                cyc += 5;
                p.r[7] = 0x0000005D;
                p.r[6] = 0xFFFFED40;
                p.r[5] = 0x00000001;
                p.r[4] = 0x00000002;
                p.r[3] = 0x000008B8;
                cur_pc = 0x800F6250;
            }
            0x800F6250 => {
                cyc += 13;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x00001DE8), p.r[6]);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w8(p.r[1].wrapping_add(0x00001DFE), p.r[5] as u8);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w16(p.r[1].wrapping_add(0x00001DF2), p.r[4] as u16);
                p.r[7] = p.r[7].wrapping_add(0x00000001);
                p.r[2] = if (p.r[7] as i32) < 96 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000018);
                if !b_taken { p.cycles = cyc; p.pc = 0x800F6284; return; }
                cur_pc = 0x800F6250;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f6284(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F6284 => {
                cyc += 48;
                p.r[2] = 0x00000031;
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6AA22, 16, p.r[2] as u8);
                p.r[2] = 0x00000033;
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6AA22, 24, p.r[2] as u8);
                p.r[2] = 0x00000035;
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6AA23, 0, p.r[2] as u8);
                p.r[2] = 0x0000002C;
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6AA1E, 16, p.r[2] as u8);
                p.r[2] = 0x00000028;
                p.r[5] = 0x00000004;
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6AA1E, 24, p.r[2] as u8);
                p.r[2] = 0x00000009;
                p.r[4] = 0x00000025;
                p.r[3] = 0x00000027;
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6AA1F, 8, p.r[2] as u8);
                p.r[2] = 0x00000005;
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6AA1F, 0, p.r[5] as u8);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6A7BB, 0, p.r[4] as u8);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6A8ED, 8, p.r[5] as u8);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6A7BB, 8, p.r[3] as u8);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6A8ED, 16, p.r[2] as u8);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6A7BB, 16, p.r[3] as u8);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6A8ED, 24, p.r[2] as u8);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6A7BB, 24, p.r[4] as u8);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6A8EE, 0, p.r[2] as u8);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6A7BC, 16, p.r[4] as u8);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6A8EE, 24, p.r[5] as u8);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6A7BC, 24, p.r[3] as u8);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6A8EF, 0, p.r[2] as u8);
                cur_pc = 0x800F6344;
            }
            0x800F6344 => {
                cyc += 10;
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6A7BD, 8, p.r[3] as u8);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6A8EF, 16, p.r[2] as u8);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6A7BD, 16, p.r[4] as u8);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6A8EF, 24, p.r[5] as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800F636C => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.r[18] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[31] = 0x800F6388;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800F6388 => {
                cyc += 3;
                p.op_div(p.r[2], p.r[18]);
                let b_taken = p.r[18] != 0u32;
                cur_pc = if b_taken { 0x800F6398 } else { 0x800F6394 };
            }
            0x800F6394 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800F6394); return;
            }
            0x800F6398 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[18] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800F63B0 } else { 0x800F63A4 };
            }
            0x800F63A4 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800F63B0 } else { 0x800F63AC };
            }
            0x800F63AC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800F63AC); return;
            }
            0x800F63B0 => {
                cyc += 6;
                p.r[5] = p.hi;
                p.r[16] = 0x00000000;
                p.r[17] = 0xFFFFFFFF;
                p.r[2] = if (p.r[5] as i32) < (p.r[18] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[5];
                cur_pc = if b_taken { 0x800F642C } else { 0x800F63C8 };
            }
            0x800F63C8 => {
                cyc += 5;
                p.r[6] = 0x00000001;
                p.r[3] = 0x801B0000;
                p.r[3] = 0x801B2B28;
                p.r[2] = p.r[5] << 1;
                p.r[3] = p.r[2].wrapping_add(p.r[3]);
                cur_pc = 0x800F63DC;
            }
            0x800F63DC => {
                cyc += 6;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00002B46)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F6410 } else { 0x800F63F4 };
            }
            0x800F63F4 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[3]) as u32;
                p.r[16] = 0x00000001;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w8(p.r[1].wrapping_add(0x00002B46), p.r[6] as u8);
                p.r[2] = p.r[2] << 16;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                cur_pc = 0x800F6410;
            }
            0x800F6410 => {
                cyc += 4;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < (p.r[18] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000002);
                cur_pc = if b_taken { 0x800F642C } else { 0x800F6420 };
            }
            0x800F6420 => {
                cyc += 3;
                p.r[2] = p.r[16] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F63DC } else { 0x800F642C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800F642C => {
                cyc += 2;
                let b_taken = (p.r[5] as i32) <= 0;
                p.r[4] = 0x00000000;
                cur_pc = if b_taken { 0x800F649C } else { 0x800F6434 };
            }
            0x800F6434 => {
                cyc += 3;
                p.r[2] = p.r[16] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F649C } else { 0x800F6440 };
            }
            0x800F6440 => {
                cyc += 3;
                p.r[6] = 0x00000001;
                p.r[3] = 0x801B0000;
                p.r[3] = 0x801B2B28;
                cur_pc = 0x800F644C;
            }
            0x800F644C => {
                cyc += 6;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00002B46)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F6480 } else { 0x800F6464 };
            }
            0x800F6464 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[3]) as u32;
                p.r[16] = 0x00000001;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w8(p.r[1].wrapping_add(0x00002B46), p.r[6] as u8);
                p.r[2] = p.r[2] << 16;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                cur_pc = 0x800F6480;
            }
            0x800F6480 => {
                cyc += 4;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000002);
                cur_pc = if b_taken { 0x800F649C } else { 0x800F6490 };
            }
            0x800F6490 => {
                cyc += 3;
                p.r[2] = p.r[16] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F644C } else { 0x800F649C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800F649C => {
                cyc += 2;
                let b_taken = (p.r[17] as i32) >= 0;
                p.r[2] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x800F64FC; return; }
                cur_pc = 0x800F64A4;
            }
            0x800F64A4 => {
                cyc += 2;
                p.r[31] = 0x800F64AC;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800F64AC => {
                cyc += 3;
                p.op_div(p.r[2], p.r[18]);
                let b_taken = p.r[18] != 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800F64BC } else { 0x800F64B8 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f64b8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F64B8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800F64B8); return;
            }
            0x800F64BC => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[18] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800F64D4 } else { 0x800F64C8 };
            }
            0x800F64C8 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800F64D4 } else { 0x800F64D0 };
            }
            0x800F64D0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800F64D0); return;
            }
            0x800F64D4 => {
                cyc += 10;
                p.r[5] = p.hi;
                p.r[3] = 0x801B0000;
                p.r[3] = 0x801B2B28;
                p.r[2] = p.r[5] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r16(p.r[2]) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[17];
                cur_pc = 0x800F64FC;
            }
            0x800F64FC => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800F6518 => {
                cyc += 17;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000005D0));
                                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00001DFE)) as i8 as i32) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[16] = 0x00000000;
                cur_pc = if b_taken { 0x800F65C4 } else { 0x800F655C };
            }
            0x800F655C => {
                cyc += 2;
                p.r[31] = 0x800F6564;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800F6564 => {
                cyc += 12;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x000005D0));
                                p.r[3] = p.r[4] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[3] = (p.r8(p.r[1].wrapping_add(0x00001DFE)) as i8 as i32) as u32;
                                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x800F6598 } else { 0x800F6594 };
            }
            0x800F6594 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800F6594); return;
            }
            0x800F6598 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800F65B0 } else { 0x800F65A4 };
            }
            0x800F65A4 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800F65B0 } else { 0x800F65AC };
            }
            0x800F65AC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800F65AC); return;
            }
            0x800F65B0 => {
                cyc += 3;
                p.r[16] = p.hi;
                cur_pc = 0x800F65C4;
            }
            0x800F65BC => {
                cyc += 2;
                p.r[16] = p.r[4];
                p.cycles = cyc; p.pc = 0x800F66E0; return;
            }
            0x800F65C4 => {
                cyc += 14;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000005D0));
                p.r[18] = 0x801B0000;
                p.r[18] = 0x801B1DF2;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[3] = p.r[16] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[5] = p.r16(p.r[3]) as u32;
                p.r[4] = p.r[17];
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800F65FC;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800F763C; return;
            }
            0x800F65FC => {
                cyc += 2;
                p.r[31] = 0x800F6604;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800E8DFC; return;
            }
            0x800F6604 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x800F6610;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800F6F6C; return;
            }
            0x800F6610 => {
                cyc += 2;
                p.r[31] = 0x800F6618;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800F68D8; return;
            }
            0x800F6618 => {
                cyc += 3;
                p.r[5] = p.r32(p.r[17].wrapping_add(0x000005D0));
                p.r[31] = 0x800F6624;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800F763C; return;
            }
            0x800F6624 => {
                cyc += 2;
                p.r[31] = 0x800F662C;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800E8DFC; return;
            }
            0x800F662C => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x800F6638;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800F6F6C; return;
            }
            0x800F6638 => {
                cyc += 2;
                p.r[31] = 0x800F6640;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800F68D8; return;
            }
            0x800F6640 => {
                cyc += 11;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000005D0));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00001DFE)) as i8 as i32) as u32;
                p.r[16] = 0x00000000;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = if b_taken { 0x800F66E0 } else { 0x800F666C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f666c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F666C => {
                cyc += 1;
                p.r[5] = p.r[18];
                cur_pc = 0x800F6670;
            }
            0x800F6670 => {
                cyc += 16;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000005D0));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[3] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r16(p.r[3]) as u32;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000053C)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800F65BC; return; }
                cur_pc = 0x800F66B0;
            }
            0x800F66B0 => {
                cyc += 12;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000005D0));
                                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00001DFE)) as i8 as i32) as u32;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F6670 } else { 0x800F66E0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800F66E0 => {
                cyc += 17;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000005D0));
                p.r[18] = 0x801B0000;
                p.r[18] = 0x801B1DF2;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[3] = p.r[16] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[3]) as u32;
                                p.w16(p.r[17].wrapping_add(0x0000053C), p.r[2] as u16);
                p.r[5] = p.r16(p.r[17].wrapping_add(0x0000053C)) as u32;
                p.r[4] = p.r[17];
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800F6724;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800F763C; return;
            }
            0x800F6724 => {
                cyc += 2;
                p.r[31] = 0x800F672C;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800E8DFC; return;
            }
            0x800F672C => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x800F6738;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800F6F6C; return;
            }
            0x800F6738 => {
                cyc += 2;
                p.r[31] = 0x800F6740;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800F68D8; return;
            }
            0x800F6740 => {
                cyc += 12;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000005D0));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00001DFE)) as i8 as i32) as u32;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F6774 } else { 0x800F6770 };
            }
            0x800F6770 => {
                cyc += 1;
                p.r[16] = 0x00000000;
                cur_pc = 0x800F6774;
            }
            0x800F6774 => {
                cyc += 48;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000005D0));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[3] = p.r[16] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[3]) as u32;
                                p.w16(p.r[17].wrapping_add(0x0000053C), p.r[2] as u16);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000005D0));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00001DE8));
                                p.w32(p.r[17].wrapping_add(0x0000073C), p.r[2]);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000005D0));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00001DEC));
                                p.w32(p.r[17].wrapping_add(0x00000740), p.r[2]);
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000005D0));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = (p.r8(p.r[1].wrapping_add(0x00001DFF)) as i8 as i32) as u32;
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFF985C));
                                p.w32(p.r[17].wrapping_add(0x00000744), p.r[2]);
                cur_pc = 0x800F6834;
            }
            0x800F6834 => {
                cyc += 11;
                p.w16(p.r[17].wrapping_add(0x00000726), 0u32 as u16);
                p.w8(p.r[17].wrapping_add(0x0000006D), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x0000045E), 0u32 as u8);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000488)) as u32;
                p.r[16] = p.r[17].wrapping_add(0x000005E4);
                p.r[4] = p.r[16];
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[17].wrapping_add(0x00000750), p.r[2]);
                p.r[31] = 0x800F6860;
                p.cycles = cyc; p.pc = 0x800F34D4; return;
            }
            0x800F6860 => {
                cyc += 10;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000005D0));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[5] = (p.r8(p.r[1].wrapping_add(0x00001DFF)) as i8 as i32) as u32;
                p.r[31] = 0x800F6888;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800F3628; return;
            }
            0x800F6888 => {
                cyc += 10;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000005D0));
                                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[5] = (p.r16(p.r[1].wrapping_add(0x00001DF0)) as i16 as i32) as u32;
                p.r[31] = 0x800F68B0;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800F3670; return;
            }
            0x800F68B0 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x800F68BC;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800F0944; return;
            }
            0x800F68BC => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800F68D8 => {
                cyc += 23;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000462), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000466)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000464), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000048A)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000488), p.r[2] as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000004D4));
                                p.w32(p.r[16].wrapping_add(0x000004D0), p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000047C)) as u32;
                                p.w16(p.r[16].wrapping_add(0x0000047A), p.r[2] as u16);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000071)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F6A44; return; }
                cur_pc = 0x800F6934;
            }
            0x800F6934 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000047A)) as u32;
                p.r[3] = 0xFFFFFFFE;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x800F696C; return; }
                cur_pc = 0x800F694C;
            }
            0x800F694C => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[31] = 0x800F6958;
                p.cycles = cyc; p.pc = 0x800FE4F0; return;
            }
            0x800F6958 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.r[4] = p.r[16].wrapping_add(0x000004FC);
                cur_pc = if b_taken { 0x800F6964 } else { 0x800F6960 };
            }
            0x800F6960 => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000003);
                cur_pc = 0x800F6964;
            }
            0x800F6964 => {
                cyc += 2;
                p.r[5] = ((p.r[2] as i32) >> 2) as u32;
                p.cycles = cyc; p.pc = 0x800F6A3C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f696c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F696C => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000047A)) as u32;
                p.r[3] = 0xFFFFFFFF;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x800F69B0 } else { 0x800F6984 };
            }
            0x800F6984 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[31] = 0x800F6990;
                p.cycles = cyc; p.pc = 0x800FE4F0; return;
            }
            0x800F6990 => {
                cyc += 8;
                p.r[3] = 0x55550000;
                p.r[3] = 0x55555556;
                p.op_mult(p.r[2], p.r[3]);
                p.r[4] = p.r[16].wrapping_add(0x000004FC);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[5] = p.r[6].wrapping_sub(p.r[2]);
                cur_pc = 0x800F6A3C;
            }
            0x800F69B0 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000047A)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F69E0 } else { 0x800F69C0 };
            }
            0x800F69C0 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[31] = 0x800F69CC;
                p.cycles = cyc; p.pc = 0x800FE4F0; return;
            }
            0x800F69CC => {
                cyc += 5;
                p.r[4] = p.r[16].wrapping_add(0x000004FC);
                p.r[5] = p.r[2] >> 31;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[5] = ((p.r[5] as i32) >> 1) as u32;
                cur_pc = 0x800F6A3C;
            }
            0x800F69E0 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000047A)) as u32;
                p.r[3] = 0x00000001;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x800F6A28 } else { 0x800F69F8 };
            }
            0x800F69F8 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[31] = 0x800F6A04;
                p.cycles = cyc; p.pc = 0x800FE4F0; return;
            }
            0x800F6A04 => {
                cyc += 9;
                p.r[3] = 0x55550000;
                p.r[3] = 0x55555556;
                p.r[2] = p.r[2] << 1;
                p.op_mult(p.r[2], p.r[3]);
                p.r[4] = p.r[16].wrapping_add(0x000004FC);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[5] = p.r[6].wrapping_sub(p.r[2]);
                cur_pc = 0x800F6A3C;
            }
            0x800F6A28 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[31] = 0x800F6A34;
                p.cycles = cyc; p.pc = 0x800FE4F0; return;
            }
            0x800F6A34 => {
                cyc += 2;
                p.r[4] = p.r[16].wrapping_add(0x000004FC);
                p.r[5] = p.r[2];
                cur_pc = 0x800F6A3C;
            }
            0x800F6A3C => {
                cyc += 2;
                p.r[31] = 0x800F6A44;
                p.cycles = cyc; p.pc = 0x800FE478; return;
            }
            0x800F6A44 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000047A)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                cur_pc = if b_taken { 0x800F6A68 } else { 0x800F6A58 };
            }
            0x800F6A58 => {
                cyc += 4;
                p.w8(p.r[16].wrapping_add(0x00000451), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000450), 0u32 as u8);
                cur_pc = 0x800F6ACC;
            }
            0x800F6A68 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[2] = 0x000000F0;
                let b_taken = p.r[3] == p.r[2];
                cur_pc = if b_taken { 0x800F6A9C } else { 0x800F6A78 };
            }
            0x800F6A78 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000047A)) as u32;
                p.r[3] = 0x00000003;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0x00000048;
                cur_pc = if b_taken { 0x800F6A9C } else { 0x800F6A90 };
            }
            0x800F6A90 => {
                cyc += 3;
                p.w16(p.r[16].wrapping_add(0x00000478), p.r[2] as u16);
                cur_pc = 0x800F6AA0;
            }
            0x800F6A9C => {
                cyc += 1;
                p.w16(p.r[16].wrapping_add(0x00000478), 0u32 as u16);
                cur_pc = 0x800F6AA0;
            }
            0x800F6AA0 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800F6AC4 } else { 0x800F6AB4 };
            }
            0x800F6AB4 => {
                cyc += 4;
                p.w8(p.r[16].wrapping_add(0x00000451), p.r[2] as u8);
                p.w8(p.r[16].wrapping_add(0x00000450), 0u32 as u8);
                cur_pc = 0x800F6ACC;
            }
            0x800F6AC4 => {
                cyc += 2;
                p.w8(p.r[16].wrapping_add(0x00000451), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000450), p.r[2] as u8);
                cur_pc = 0x800F6ACC;
            }
            0x800F6ACC => {
                cyc += 33;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000004E4));
                                p.w32(p.r[16].wrapping_add(0x000004DC), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000004E8));
                                p.w32(p.r[16].wrapping_add(0x000004E0), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000004EC));
                                p.w32(p.r[16].wrapping_add(0x000004E4), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000004F0));
                                p.w32(p.r[16].wrapping_add(0x000004E8), p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000462)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[2] << 1;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = p.r[4] << 3;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = (p.r8(p.r[1].wrapping_add(0x00001DFF)) as i8 as i32) as u32;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00001DFF)) as i8 as i32) as u32;
                                let b_taken = p.r[3] != p.r[2];
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800F6B5C } else { 0x800F6B50 };
            }
            0x800F6B50 => {
                cyc += 3;
                p.w8(p.r[16].wrapping_add(0x00000454), 0u32 as u8);
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800F6B64; return;
            }
            0x800F6B5C => {
                cyc += 2;
                p.w8(p.r[16].wrapping_add(0x00000454), p.r[2] as u8);
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800F6B64; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f6b64(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F6B64 => {
                cyc += 2;
                p.r[31] = 0x800F6B6C;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800F6F6C; return;
            }
            0x800F6B6C => {
                cyc += 48;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000484)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[16].wrapping_add(0x000004D8), p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000462)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[2] << 1;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = p.r[4] << 3;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00001DE8));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00001DE8));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x0000049C), p.r[3]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000462)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[2] << 1;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = p.r[4] << 3;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00001DEC));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00001DEC));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x000004A0), p.r[3]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000049C));
                cur_pc = 0x800F6C2C;
            }
            0x800F6C2C => {
                cyc += 3;
                                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800F6C3C } else { 0x800F6C38 };
            }
            0x800F6C38 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800F6C3C;
            }
            0x800F6C3C => {
                cyc += 6;
                p.r[2] = if (p.r[2] as i32) < 40 { 1 } else { 0 };
                p.w8(p.r[16].wrapping_add(0x0000044B), p.r[2] as u8);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000004A0));
                                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800F6C58 } else { 0x800F6C54 };
            }
            0x800F6C54 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800F6C58;
            }
            0x800F6C58 => {
                cyc += 6;
                p.r[2] = if (p.r[2] as i32) < 40 { 1 } else { 0 };
                p.w8(p.r[16].wrapping_add(0x0000044C), p.r[2] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000044B)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x800F6C80 } else { 0x800F6C70 };
            }
            0x800F6C70 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000044C)) as u32;
                                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[3] = p.r[2];
                cur_pc = 0x800F6C80;
            }
            0x800F6C80 => {
                cyc += 5;
                p.w8(p.r[16].wrapping_add(0x0000044A), p.r[3] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000044A)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F6D14 } else { 0x800F6C94 };
            }
            0x800F6C94 => {
                cyc += 32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000462)) as u32;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000049C));
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00001DE8));
                p.r[2] = p.r[4] >> 31;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = ((p.r[4] as i32) >> 1) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.w32(p.r[16].wrapping_add(0x000004B4), p.r[3]);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000462)) as u32;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x000004A0));
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00001DEC));
                p.r[2] = p.r[4] >> 31;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = ((p.r[4] as i32) >> 1) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.w32(p.r[16].wrapping_add(0x000004B8), p.r[3]);
                p.r[4] = p.r[16];
                cur_pc = 0x800F6D90;
            }
            0x800F6D14 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000044B)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F6D5C } else { 0x800F6D24 };
            }
            0x800F6D24 => {
                cyc += 14;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000462)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00001DE8));
                                p.w32(p.r[16].wrapping_add(0x000004B4), p.r[2]);
                p.r[4] = p.r[16];
                cur_pc = 0x800F6D90;
            }
            0x800F6D5C => {
                cyc += 13;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000462)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00001DEC));
                                p.w32(p.r[16].wrapping_add(0x000004B8), p.r[2]);
                p.r[4] = p.r[16];
                cur_pc = 0x800F6D90;
            }
            0x800F6D90 => {
                cyc += 2;
                p.r[31] = 0x800F6D98;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800EB5F4; return;
            }
            0x800F6D98 => {
                cyc += 10;
                p.w8(p.r[16].wrapping_add(0x00000448), 0u32 as u8);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000462)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000466), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x00000472), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x0000047E), 0u32 as u16);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[2] = 0x000000F0;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x800F6DC8 } else { 0x800F6DC0 };
            }
            0x800F6DC0 => {
                cyc += 2;
                p.r[31] = 0x800F6DC8;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x800F6DDC; return;
            }
            0x800F6DC8 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800F6DDC => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.w8(p.r[17].wrapping_add(0x0000045C), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x0000045D), 0u32 as u8);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000464)) as u32;
                p.r[3] = 0x00000002;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                cur_pc = if b_taken { 0x800F6E58 } else { 0x800F6E10 };
            }
            0x800F6E10 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000464)) as u32;
                p.r[3] = 0x00000028;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                cur_pc = if b_taken { 0x800F6E58 } else { 0x800F6E28 };
            }
            0x800F6E28 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000464)) as u32;
                p.r[3] = 0x0000000B;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                cur_pc = if b_taken { 0x800F6E58 } else { 0x800F6E40 };
            }
            0x800F6E40 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000464)) as u32;
                p.r[3] = 0x0000002C;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x800F6F54; return; }
                cur_pc = 0x800F6E58;
            }
            0x800F6E58 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000740));
                                p.r[2] = if (p.r[2] as i32) < -8799 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = 0x00000000;
                p.cycles = cyc; p.pc = if b_taken { 0x800F6ED4 } else { 0x800F6E6C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f6e6c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F6E6C => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000740));
                                p.r[2] = if (p.r[2] as i32) < -5600 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] & 0xFF;
                cur_pc = if b_taken { 0x800F6ED8 } else { 0x800F6E80 };
            }
            0x800F6E80 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000073C));
                                p.r[2] = if (p.r[2] as i32) < 4321 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F6EA8 } else { 0x800F6E94 };
            }
            0x800F6E94 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000740));
                                p.r[2] = if (p.r[2] as i32) < 5280 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F6ED0 } else { 0x800F6EA8 };
            }
            0x800F6EA8 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000073C));
                                p.r[2] = if (p.r[2] as i32) < -5279 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[3] & 0xFF;
                cur_pc = if b_taken { 0x800F6ED8 } else { 0x800F6EBC };
            }
            0x800F6EBC => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000740));
                                p.r[2] = if (p.r[2] as i32) < -4320 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] & 0xFF;
                cur_pc = if b_taken { 0x800F6ED8 } else { 0x800F6ED0 };
            }
            0x800F6ED0 => {
                cyc += 1;
                p.r[3] = 0x00000001;
                cur_pc = 0x800F6ED4;
            }
            0x800F6ED4 => {
                cyc += 1;
                p.r[2] = p.r[3] & 0xFF;
                cur_pc = 0x800F6ED8;
            }
            0x800F6ED8 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F6F54 } else { 0x800F6EE0 };
            }
            0x800F6EE0 => {
                cyc += 5;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800F6EF4;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011CF0C; return;
            }
            0x800F6EF4 => {
                cyc += 4;
                p.r[3] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x800F6F10 } else { 0x800F6F04 };
            }
            0x800F6F04 => {
                cyc += 3;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x000000C8)) as u32;
                p.r[2] = p.r[2] << 16;
                cur_pc = 0x800F6F1C;
            }
            0x800F6F10 => {
                cyc += 3;
                p.r[2] = p.r16(p.r[2].wrapping_add(0x0000046A)) as u32;
                                p.r[2] = p.r[2] << 16;
                cur_pc = 0x800F6F1C;
            }
            0x800F6F1C => {
                cyc += 3;
                p.r[16] = ((p.r[2] as i32) >> 16) as u32;
                p.r[31] = 0x800F6F28;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x8011ED4C; return;
            }
            0x800F6F28 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[16] as i32) < 8 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800F6F40 } else { 0x800F6F34 };
            }
            0x800F6F34 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800F6F40 } else { 0x800F6F3C };
            }
            0x800F6F3C => {
                cyc += 1;
                p.w8(p.r[17].wrapping_add(0x0000045D), p.r[2] as u8);
                cur_pc = 0x800F6F40;
            }
            0x800F6F40 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000045D)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800F6F54 } else { 0x800F6F50 };
            }
            0x800F6F50 => {
                cyc += 1;
                p.w8(p.r[17].wrapping_add(0x0000045C), p.r[2] as u8);
                cur_pc = 0x800F6F54;
            }
            0x800F6F54 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800F6F6C => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.r[5] = p.r[5] & 0xFF;
                let b_taken = p.r[5] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                if b_taken { p.cycles = cyc; p.pc = 0x800F730C; return; }
                cur_pc = 0x800F6F84;
            }
            0x800F6F84 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000452)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F7004; return; }
                cur_pc = 0x800F6F94;
            }
            0x800F6F94 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000047C)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                if b_taken { p.cycles = cyc; p.pc = 0x800F6FD0; return; }
                cur_pc = 0x800F6FA8;
            }
            0x800F6FA8 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000526)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000484), p.r[2] as u16);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[31] = 0x800F6FC0;
                p.cycles = cyc; p.pc = 0x800FE4F0; return;
            }
            0x800F6FC0 => {
                cyc += 4;
                p.r[3] = 0x55550000;
                p.r[3] = 0x55555556;
                p.op_mult(p.r[2], p.r[3]);
                p.cycles = cyc; p.pc = 0x800F7128; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f6fd0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F6FD0 => {
                cyc += 8;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000526)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 15) as u32;
                p.w16(p.r[16].wrapping_add(0x00000484), p.r[2] as u16);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[31] = 0x800F6FF0;
                p.cycles = cyc; p.pc = 0x800FE4F0; return;
            }
            0x800F6FF0 => {
                cyc += 5;
                p.r[3] = 0x55550000;
                p.r[3] = 0x55555556;
                p.r[2] = p.r[2] << 1;
                p.op_mult(p.r[2], p.r[3]);
                cur_pc = 0x800F7128;
            }
            0x800F7004 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000048C)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800F7020 } else { 0x800F701C };
            }
            0x800F701C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800F7020;
            }
            0x800F7020 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 455 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F7060 } else { 0x800F702C };
            }
            0x800F702C => {
                cyc += 13;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000526)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.w16(p.r[16].wrapping_add(0x00000484), p.r[3] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000054E)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000554), p.r[2] as u16);
                cur_pc = 0x800F7238;
            }
            0x800F7060 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000048C)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800F707C } else { 0x800F7078 };
            }
            0x800F7078 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800F707C;
            }
            0x800F707C => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 1285 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F71E8 } else { 0x800F7088 };
            }
            0x800F7088 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[31] = 0x800F7094;
                p.cycles = cyc; p.pc = 0x800FE4F0; return;
            }
            0x800F7094 => {
                cyc += 6;
                p.w16(p.r[16].wrapping_add(0x00000554), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000047C)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800F70E0 } else { 0x800F70AC };
            }
            0x800F70AC => {
                cyc += 13;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000526)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.w16(p.r[16].wrapping_add(0x00000484), p.r[3] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000554)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                cur_pc = 0x800F71CC;
            }
            0x800F70E0 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000047A)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F7140 } else { 0x800F70F0 };
            }
            0x800F70F0 => {
                cyc += 14;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000526)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.w16(p.r[16].wrapping_add(0x00000484), p.r[3] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000554)) as u32;
                p.r[4] = 0x55550000;
                p.r[4] = 0x55555556;
                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[4]);
                cur_pc = 0x800F7128;
            }
            0x800F7128 => {
                cyc += 6;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[2] = p.r[6].wrapping_sub(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000554), p.r[2] as u16);
                cur_pc = 0x800F7238;
            }
            0x800F7140 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000047A)) as u32;
                p.r[3] = 0x00000001;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x800F71A8 } else { 0x800F7158 };
            }
            0x800F7158 => {
                cyc += 20;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000526)) as u32;
                p.r[3] = 0x55550000;
                p.r[3] = 0x55555556;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 15) as u32;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[2] = p.r[6].wrapping_sub(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000484), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000554)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[3] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2] >> 31;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = ((p.r[3] as i32) >> 1) as u32;
                p.w16(p.r[16].wrapping_add(0x00000554), p.r[3] as u16);
                cur_pc = 0x800F7238;
            }
            0x800F71A8 => {
                cyc += 9;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000526)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000484), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000554)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                cur_pc = 0x800F71CC;
            }
            0x800F71CC => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800F71D8 } else { 0x800F71D4 };
            }
            0x800F71D4 => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000003);
                cur_pc = 0x800F71D8;
            }
            0x800F71D8 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 2) as u32;
                p.w16(p.r[16].wrapping_add(0x00000554), p.r[2] as u16);
                cur_pc = 0x800F7238;
            }
            0x800F71E8 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[31] = 0x800F71F4;
                p.cycles = cyc; p.pc = 0x800FE4F0; return;
            }
            0x800F71F4 => {
                cyc += 17;
                p.r[3] = 0x55550000;
                p.r[3] = 0x55555556;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[2] = p.r[6].wrapping_sub(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000554), p.r[2] as u16);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000526)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r[2] >> 31;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 1) as u32;
                p.w16(p.r[16].wrapping_add(0x00000484), p.r[2] as u16);
                cur_pc = 0x800F7238;
            }
            0x800F7238 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000484)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 160 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000000A0;
                p.cycles = cyc; p.pc = if b_taken { 0x800F7258 } else { 0x800F7254 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f7254(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F7254 => {
                cyc += 1;
                p.w16(p.r[16].wrapping_add(0x00000484), p.r[2] as u16);
                cur_pc = 0x800F7258;
            }
            0x800F7258 => {
                cyc += 2;
                p.r[31] = 0x800F7260;
                p.cycles = cyc; p.pc = 0x8011D94C; return;
            }
            0x800F7260 => {
                cyc += 4;
                p.r[3] = p.r[2];
                p.r[2] = 0x00000078;
                let b_taken = p.r[3] == p.r[2];
                p.r[2] = if (p.r[3] as i32) < 121 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800F732C } else { 0x800F7270 };
            }
            0x800F7270 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x0000004B;
                cur_pc = if b_taken { 0x800F7288 } else { 0x800F7278 };
            }
            0x800F7278 => {
                cyc += 2;
                let b_taken = p.r[3] == p.r[2];
                cur_pc = if b_taken { 0x800F729C } else { 0x800F7280 };
            }
            0x800F7280 => {
                cyc += 2;
                cur_pc = 0x800F732C;
            }
            0x800F7288 => {
                cyc += 3;
                p.r[2] = 0x0000008C;
                let b_taken = p.r[3] == p.r[2];
                cur_pc = if b_taken { 0x800F72CC } else { 0x800F7294 };
            }
            0x800F7294 => {
                cyc += 2;
                cur_pc = 0x800F732C;
            }
            0x800F729C => {
                cyc += 12;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000484)) as u32;
                p.r[3] = 0x55550000;
                p.r[3] = 0x55555556;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 15) as u32;
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[2] = p.r[6].wrapping_sub(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000484), p.r[2] as u16);
                cur_pc = 0x800F732C;
            }
            0x800F72CC => {
                cyc += 16;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000484)) as u32;
                p.r[4] = 0x66660000;
                p.r[4] = 0x66666667;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 1;
                p.op_mult(p.r[2], p.r[4]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[3] = ((p.r[6] as i32) >> 1) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w16(p.r[16].wrapping_add(0x00000484), p.r[3] as u16);
                cur_pc = 0x800F732C;
            }
            0x800F730C => {
                cyc += 8;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000526)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 15) as u32;
                p.w16(p.r[16].wrapping_add(0x00000484), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000054E)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000554), p.r[2] as u16);
                cur_pc = 0x800F732C;
            }
            0x800F732C => {
                cyc += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000572)) as u32;
                p.r[3] = 0x000007D0;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_div(p.r[3], p.r[2]);
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F734C } else { 0x800F7348 };
            }
            0x800F7348 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800F7348); return;
            }
            0x800F734C => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[2] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800F7364 } else { 0x800F7358 };
            }
            0x800F7358 => {
                cyc += 2;
                let b_taken = p.r[3] != p.r[1];
                cur_pc = if b_taken { 0x800F7364 } else { 0x800F7360 };
            }
            0x800F7360 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800F7360); return;
            }
            0x800F7364 => {
                cyc += 8;
                p.r[3] = p.lo;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000554)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F7388 } else { 0x800F7384 };
            }
            0x800F7384 => {
                cyc += 1;
                p.w16(p.r[16].wrapping_add(0x00000554), p.r[3] as u16);
                cur_pc = 0x800F7388;
            }
            0x800F7388 => {
                cyc += 2;
                p.r[31] = 0x800F7390;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800F7390 => {
                cyc += 48;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000554)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.op_mult(p.r[4], p.r[3]);
                p.r[4] = p.lo;
                p.r[5] = 0x51EB0000;
                p.r[5] = 0x51EB851F;
                p.op_mult(p.r[4], p.r[5]);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000572)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 11) as u32;
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[2] = ((p.r[6] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.op_mult(p.r[2], p.r[3]);
                p.r[2] = p.lo;
                                                p.op_mult(p.r[2], p.r[5]);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[3] = ((p.r[6] as i32) >> 5) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x000005C0), p.r[3]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000466)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[2] << 1;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = p.r[4] << 3;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00001DE8));
                p.r[1] = 0x801B0000;
                cur_pc = 0x800F7450;
            }
            0x800F7450 => {
                cyc += 30;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00001DE8));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x000004A4), p.r[3]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000466)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[2] << 1;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = p.r[4] << 3;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00001DEC));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00001DEC));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x000004A8), p.r[3]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000004A4));
                                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800F74CC } else { 0x800F74C8 };
            }
            0x800F74C8 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800F74CC;
            }
            0x800F74CC => {
                cyc += 6;
                p.r[2] = if (p.r[2] as i32) < 40 { 1 } else { 0 };
                p.w8(p.r[16].wrapping_add(0x0000044E), p.r[2] as u8);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x000004A8));
                                let b_taken = (p.r[2] as i32) >= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x800F74E8; return; }
                cur_pc = 0x800F74E4;
            }
            0x800F74E4 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.cycles = cyc; p.pc = 0x800F74E8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f74e8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F74E8 => {
                cyc += 6;
                p.r[2] = if (p.r[2] as i32) < 40 { 1 } else { 0 };
                p.w8(p.r[16].wrapping_add(0x0000044F), p.r[2] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000044E)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x800F7510 } else { 0x800F7500 };
            }
            0x800F7500 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000044F)) as u32;
                                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[3] = p.r[2];
                cur_pc = 0x800F7510;
            }
            0x800F7510 => {
                cyc += 5;
                p.w8(p.r[16].wrapping_add(0x0000044D), p.r[3] as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000044D)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F75A4 } else { 0x800F7524 };
            }
            0x800F7524 => {
                cyc += 32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x000004A4));
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00001DE8));
                p.r[2] = p.r[4] >> 31;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = ((p.r[4] as i32) >> 1) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.w32(p.r[16].wrapping_add(0x000004BC), p.r[3]);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x000004A8));
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00001DEC));
                p.r[2] = p.r[4] >> 31;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = ((p.r[4] as i32) >> 1) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.w32(p.r[16].wrapping_add(0x000004C0), p.r[3]);
                cur_pc = 0x800F761C;
            }
            0x800F75A4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000044E)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F75EC } else { 0x800F75B4 };
            }
            0x800F75B4 => {
                cyc += 14;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00001DE8));
                                p.w32(p.r[16].wrapping_add(0x000004BC), p.r[2]);
                cur_pc = 0x800F761C;
            }
            0x800F75EC => {
                cyc += 12;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00001DEC));
                                p.w32(p.r[16].wrapping_add(0x000004C0), p.r[2]);
                cur_pc = 0x800F761C;
            }
            0x800F761C => {
                cyc += 8;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000484)) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000486), p.r[2] as u16);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800F763C => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.r[16] = p.r[4];
                p.r[2] = 0xFFFFFFFF;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                let b_taken = p.r[5] == p.r[2];
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                cur_pc = if b_taken { 0x800F7668 } else { 0x800F7658 };
            }
            0x800F7658 => {
                cyc += 4;
                p.w16(p.r[16].wrapping_add(0x00000466), p.r[5] as u16);
                p.w16(p.r[16].wrapping_add(0x0000047C), 0u32 as u16);
                p.cycles = cyc; p.pc = 0x800F781C; return;
            }
            0x800F7668 => {
                cyc += 6;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                p.r[3] = 0x00000003;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[2] != p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x800F77E0; return; }
                cur_pc = 0x800F7680;
            }
            0x800F7680 => {
                cyc += 14;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00001DFE)) as i8 as i32) as u32;
                                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = 0x00000000;
                cur_pc = if b_taken { 0x800F7768 } else { 0x800F76B8 };
            }
            0x800F76B8 => {
                cyc += 2;
                p.r[17] = 0x801B0000;
                p.r[17] = 0x801B1DF2;
                cur_pc = 0x800F76C0;
            }
            0x800F76C0 => {
                cyc += 2;
                p.r[31] = 0x800F76C8;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800F76C8 => {
                cyc += 14;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[3] = p.r[4] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[3] = (p.r8(p.r[1].wrapping_add(0x00001DFE)) as i8 as i32) as u32;
                                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x800F7704 } else { 0x800F7700 };
            }
            0x800F7700 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800F7700); return;
            }
            0x800F7704 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800F771C } else { 0x800F7710 };
            }
            0x800F7710 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800F771C } else { 0x800F7718 };
            }
            0x800F7718 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800F7718); return;
            }
            0x800F771C => {
                cyc += 19;
                p.r[5] = p.hi;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.r[3] = p.r[5] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r16(p.r[3]) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000462)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] == p.r[2];
                cur_pc = if b_taken { 0x800F76C0 } else { 0x800F7768 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800F7768 => {
                cyc += 30;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                p.r[4] = 0x801B0000;
                p.r[4] = 0x801B1DF2;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[3] = p.r[5] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[3]) as u32;
                                p.w16(p.r[16].wrapping_add(0x00000466), p.r[2] as u16);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                p.r[4] = 0x801B1DFA;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r8(p.r[2]) as u32;
                                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.w16(p.r[16].wrapping_add(0x0000047C), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x800F781C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f77e0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F77E0 => {
                cyc += 12;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                p.r[4] = p.r[16];
                p.r[6] = p.r[29].wrapping_add(0x00000020);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[5] = p.r[2] << 1;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[5] = p.r[5] << 3;
                p.r[2] = 0x801B0000;
                p.r[2] = 0x801B1DE8;
                p.r[31] = 0x800F7810;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.cycles = cyc; p.pc = 0x800F7B00; return;
            }
            0x800F7810 => {
                cyc += 3;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.w16(p.r[16].wrapping_add(0x00000466), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x0000047C), p.r[3] as u16);
                cur_pc = 0x800F781C;
            }
            0x800F781C => {
                cyc += 48;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000466)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[2] << 1;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = p.r[4] << 3;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x00001DE8));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00001DE8));
                                p.r[5] = p.r[5].wrapping_sub(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[5]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000466)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                p.op_mult(p.r[5], p.r[5]);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[2] << 1;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = p.r[4] << 3;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00001DEC));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00001DEC));
                p.r[5] = p.lo;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                                p.op_mult(p.r[3], p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[3]);
                p.r[8] = p.lo;
                p.r[31] = 0x800F78DC;
                p.r[4] = p.r[5].wrapping_add(p.r[8]);
                p.cycles = cyc; p.pc = 0x8013FC44; return;
            }
            0x800F78DC => {
                cyc += 5;
                p.w32(p.r[16].wrapping_add(0x000004D4), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000014));
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800F78F4 } else { 0x800F78F0 };
            }
            0x800F78F0 => {
                cyc += 1;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                cur_pc = 0x800F78F4;
            }
            0x800F78F4 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[31] = 0x800F7904;
                p.cycles = cyc; p.pc = 0x80140E04; return;
            }
            0x800F7904 => {
                cyc += 4;
                p.r[4] = p.r[16].wrapping_add(0x0000048A);
                p.w16(p.r[16].wrapping_add(0x0000048A), p.r[2] as u16);
                p.r[31] = 0x800F7914;
                p.cycles = cyc; p.pc = 0x80156B1C; return;
            }
            0x800F7914 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000451)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F79A4 } else { 0x800F7924 };
            }
            0x800F7924 => {
                cyc += 32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000466)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000478)) as u32;
                p.r[3] = p.r[3] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00001DE8));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x000004EC), p.r[3]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000466)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000478)) as u32;
                p.r[3] = p.r[3] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00001DEC));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x000004F0), p.r[3]);
                cur_pc = 0x800F7A94;
            }
            0x800F79A4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000450)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F7A34 } else { 0x800F79B4 };
            }
            0x800F79B4 => {
                cyc += 32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000466)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000478)) as u32;
                p.r[3] = p.r[3] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00001DE8));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x000004EC), p.r[3]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000466)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000478)) as u32;
                p.r[3] = p.r[3] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00001DEC));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.w32(p.r[16].wrapping_add(0x000004F0), p.r[3]);
                cur_pc = 0x800F7A94;
            }
            0x800F7A34 => {
                cyc += 24;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000466)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00001DE8));
                                p.w32(p.r[16].wrapping_add(0x000004EC), p.r[2]);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000466)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00001DEC));
                                p.w32(p.r[16].wrapping_add(0x000004F0), p.r[2]);
                cur_pc = 0x800F7A94;
            }
            0x800F7A94 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000048A)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000488)) as u32;
                p.r[4] = p.r[16].wrapping_add(0x0000048C);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.w16(p.r[16].wrapping_add(0x0000048C), p.r[2] as u16);
                p.r[31] = 0x800F7AB0;
                p.cycles = cyc; p.pc = 0x80156B1C; return;
            }
            0x800F7AB0 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000048C)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800F7ACC } else { 0x800F7AC8 };
            }
            0x800F7AC8 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800F7ACC;
            }
            0x800F7ACC => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 1593 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800F7AE4 } else { 0x800F7AD8 };
            }
            0x800F7AD8 => {
                cyc += 3;
                p.w8(p.r[16].wrapping_add(0x00000452), p.r[2] as u8);
                p.cycles = cyc; p.pc = 0x800F7AE8; return;
            }
            0x800F7AE4 => {
                cyc += 1;
                p.w8(p.r[16].wrapping_add(0x00000452), 0u32 as u8);
                p.cycles = cyc; p.pc = 0x800F7AE8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f7ae8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F7AE8 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800F7B00 => {
                cyc += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.r[17] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[18]);
                p.r[18] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[31]);
                p.r[31] = 0x800F7B28;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.cycles = cyc; p.pc = 0x800F7D54; return;
            }
            0x800F7B28 => {
                cyc += 21;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r8(p.r[17].wrapping_add(0x00000012)) as u32;
                p.r[7] = 0x7FFF0000;
                p.r[7] = 0x7FFFFFFF;
                p.r[8] = 0x00000000;
                p.r[11] = p.r[2];
                p.r[3] = p.r[3] << 24;
                p.r[3] = ((p.r[3] as i32) >> 24) as u32;
                p.w32(p.r[18], p.r[3]);
                p.r[3] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[9] = ((p.r[4] as i32) >> 16) as u32;
                p.r[4] = p.r8(p.r[17].wrapping_add(0x00000016)) as u32;
                p.r[3] = p.r[3] << 24;
                p.r[3] = ((p.r[3] as i32) >> 24) as u32;
                p.r[3] = p.r[3] ^ 0x2;
                p.r[3] = if 0u32 < p.r[3] { 1 } else { 0 };
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.r[4] = p.r[4] << 24;
                let b_taken = (p.r[4] as i32) <= 0;
                p.r[7] = p.r[3] & p.r[7];
                cur_pc = if b_taken { 0x800F7CFC } else { 0x800F7B7C };
            }
            0x800F7B7C => {
                cyc += 1;
                p.r[10] = p.r[17];
                cur_pc = 0x800F7B80;
            }
            0x800F7B80 => {
                cyc += 8;
                p.r[3] = p.r16(p.r[10].wrapping_add(0x0000000A)) as u32;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[5] = ((p.r[3] as i32) >> 16) as u32;
                cur_pc = if b_taken { 0x800F7BC8 } else { 0x800F7BA0 };
            }
            0x800F7BA0 => {
                cyc += 2;
                let b_taken = (p.r[11] as i32) < 0;
                p.r[2] = p.r[5] << 1;
                cur_pc = if b_taken { 0x800F7BC8 } else { 0x800F7BA8 };
            }
            0x800F7BA8 => {
                cyc += 8;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00001DFF)) as i8 as i32) as u32;
                                let b_taken = p.r[2] != p.r[11];
                cur_pc = if b_taken { 0x800F7CE0 } else { 0x800F7BC8 };
            }
            0x800F7BC8 => {
                cyc += 30;
                p.r[4] = p.r[5] << 1;
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                p.r[4] = p.r[4] << 3;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00001DE8));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.op_mult(p.r[2], p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0x00001DEC));
                p.r[6] = p.lo;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                                p.op_mult(p.r[2], p.r[2]);
                p.r[2] = p.r[17].wrapping_add(p.r[8]);
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00000012)) as u32;
                p.r[3] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                p.r[2] = p.r[2] << 24;
                p.r[3] = p.r[3] << 24;
                p.r[3] = ((p.r[3] as i32) >> 24) as u32;
                p.r[13] = p.lo;
                p.r[4] = p.r[6].wrapping_add(p.r[13]);
                p.r[6] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = 0x00000002;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = if (p.r[4] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                cur_pc = if b_taken { 0x800F7C8C } else { 0x800F7C40 };
            }
            0x800F7C40 => {
                cyc += 3;
                p.r[2] = if (p.r[7] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F7CE0 } else { 0x800F7C4C };
            }
            0x800F7C4C => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000462)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[5] != p.r[2];
                cur_pc = if b_taken { 0x800F7C80 } else { 0x800F7C64 };
            }
            0x800F7C64 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000470)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F7CE0 } else { 0x800F7C80 };
            }
            0x800F7C80 => {
                cyc += 3;
                p.r[9] = p.r[5];
                p.r[7] = p.r[4];
                cur_pc = 0x800F7CDC;
            }
            0x800F7C8C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F7CE0 } else { 0x800F7C94 };
            }
            0x800F7C94 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000462)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[5] == p.r[2];
                cur_pc = if b_taken { 0x800F7CB8 } else { 0x800F7CAC };
            }
            0x800F7CAC => {
                cyc += 3;
                p.r[9] = p.r[5];
                p.r[7] = p.r[4];
                cur_pc = 0x800F7CDC;
            }
            0x800F7CB8 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000470)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F7CE0 } else { 0x800F7CD4 };
            }
            0x800F7CD4 => {
                cyc += 2;
                p.r[9] = p.r[5];
                p.r[7] = p.r[4].wrapping_add(0x00000050);
                cur_pc = 0x800F7CDC;
            }
            0x800F7CDC => {
                cyc += 1;
                p.w32(p.r[18], p.r[6]);
                cur_pc = 0x800F7CE0;
            }
            0x800F7CE0 => {
                cyc += 7;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000016)) as u32;
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if (p.r[8] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[10] = p.r[10].wrapping_add(0x00000002);
                cur_pc = if b_taken { 0x800F7B80 } else { 0x800F7CFC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800F7CFC => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000462)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[9] != p.r[2];
                cur_pc = if b_taken { 0x800F7D30 } else { 0x800F7D14 };
            }
            0x800F7D14 => {
                cyc += 7;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000470)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[16].wrapping_add(0x00000470), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000470)) as u32;
                p.r[2] = p.r[9];
                cur_pc = 0x800F7D38;
            }
            0x800F7D30 => {
                cyc += 2;
                p.w16(p.r[16].wrapping_add(0x00000470), 0u32 as u16);
                p.r[2] = p.r[9];
                cur_pc = 0x800F7D38;
            }
            0x800F7D38 => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800F7D54 => {
                cyc += 18;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF98);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[17]);
                p.r[4] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[23] = p.r[5];
                p.r[5] = p.r[29].wrapping_add(0x00000030);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800F7D9C;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8011CF0C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f7d9c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F7D9C => {
                cyc += 4;
                p.r[3] = p.r8(p.r[29].wrapping_add(0x00000030)) as u32;
                                let b_taken = p.r[3] == 0u32;
                p.r[4] = p.r[2];
                cur_pc = if b_taken { 0x800F7DBC } else { 0x800F7DAC };
            }
            0x800F7DAC => {
                cyc += 4;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x000000C8)) as u32;
                p.r[22] = p.r[4].wrapping_add(0x000006DC);
                p.r[18] = p.r[4].wrapping_add(0x0000014C);
                cur_pc = 0x800F7DC8;
            }
            0x800F7DBC => {
                cyc += 3;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x0000046A)) as u32;
                p.r[22] = p.r[4].wrapping_add(0x0000071C);
                p.r[18] = p.r[4].wrapping_add(0x000004FC);
                cur_pc = 0x800F7DC8;
            }
            0x800F7DC8 => {
                cyc += 14;
                p.r[2] = p.r[2] << 16;
                p.r[6] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                p.r[4] = p.r8(p.r[16].wrapping_add(0x00000455)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[20] = (p.r8(p.r[1].wrapping_add(0x00001DFF)) as i8 as i32) as u32;
                let b_taken = p.r[4] == 0u32;
                cur_pc = if b_taken { 0x800F7EB4 } else { 0x800F7E00 };
            }
            0x800F7E00 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000468)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                cur_pc = if b_taken { 0x800F7EB4 } else { 0x800F7E14 };
            }
            0x800F7E14 => {
                cyc += 16;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000468)) as u32;
                p.r[5] = 0x801B0000;
                p.r[5] = 0x801AA52E;
                p.r[2] = p.r[20] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[20]);
                p.r[2] = p.r[2] << 2;
                p.r[4] = p.r[2].wrapping_sub(p.r[20]);
                p.r[2] = p.r[4].wrapping_add(p.r[5]);
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[2] = p.r8(p.r[2]) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[19] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                let b_taken = p.r[19] == p.r[2];
                p.r[2] = 0x801A9B9C;
                cur_pc = if b_taken { 0x800F7E84 } else { 0x800F7E54 };
            }
            0x800F7E54 => {
                cyc += 12;
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.w8(p.r[16].wrapping_add(0x00000455), 0u32 as u8);
                p.r[3] = p.r8(p.r[2]) as u32;
                p.r[2] = p.r[5].wrapping_add(0xFFFFFB37);
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[2] = p.r8(p.r[2]) as u32;
                p.r[17] = 0x00000000;
                p.r[3] = p.r[3] << 24;
                p.r[19] = ((p.r[3] as i32) >> 24) as u32;
                cur_pc = 0x800F7EF4;
            }
            0x800F7E84 => {
                cyc += 12;
                p.r[2] = p.r[19] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[3] = (p.r8(p.r[1].wrapping_add(0x00001DFF)) as i8 as i32) as u32;
                p.r[2] = p.r[5].wrapping_add(0xFFFFFB37);
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r8(p.r[2]) as u32;
                p.r[17] = 0x00000001;
                cur_pc = 0x800F7EF4;
            }
            0x800F7EB4 => {
                cyc += 16;
                p.r[5] = 0x801B0000;
                p.r[5] = 0x801A9B9C;
                p.r[3] = p.r[20] << 3;
                p.r[3] = p.r[3].wrapping_add(p.r[20]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[20]);
                p.r[2] = p.r[3].wrapping_add(p.r[5]);
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[4] = p.r8(p.r[2]) as u32;
                p.r[5] = 0x801AA065;
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[3] = p.r[3].wrapping_add(p.r[6]);
                p.r[2] = p.r8(p.r[3]) as u32;
                p.r[17] = 0x00000000;
                p.r[4] = p.r[4] << 24;
                p.r[19] = ((p.r[4] as i32) >> 24) as u32;
                cur_pc = 0x800F7EF4;
            }
            0x800F7EF4 => {
                cyc += 5;
                p.r[2] = p.r[2] << 24;
                p.r[30] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = p.r[17] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[19] << 1;
                cur_pc = if b_taken { 0x800F7F28 } else { 0x800F7F08 };
            }
            0x800F7F08 => {
                cyc += 8;
                p.r[2] = p.r[2].wrapping_add(p.r[19]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x00001DFF)) as i8 as i32) as u32;
                                let b_taken = p.r[20] == p.r[2];
                cur_pc = if b_taken { 0x800F7F30 } else { 0x800F7F28 };
            }
            0x800F7F28 => {
                cyc += 2;
                let b_taken = p.r[6] != p.r[20];
                cur_pc = if b_taken { 0x800F7F3C } else { 0x800F7F30 };
            }
            0x800F7F30 => {
                cyc += 3;
                p.w8(p.r[16].wrapping_add(0x00000040), 0u32 as u8);
                p.cycles = cyc; p.pc = 0x800F8028; return;
            }
            0x800F7F3C => {
                cyc += 2;
                let b_taken = (p.r[19] as i32) >= 0;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x800F7FE0; return; }
                cur_pc = 0x800F7F44;
            }
            0x800F7F44 => {
                cyc += 5;
                p.w8(p.r[16].wrapping_add(0x00000040), 0u32 as u8);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[2] = 0x000000F0;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = if (p.r[6] as i32) < 5 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800F8028; return; }
                cur_pc = 0x800F7F58;
            }
            0x800F7F58 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[20] as i32) < 4 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800F8028; return; }
                cur_pc = 0x800F7F60;
            }
            0x800F7F60 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F8028; return; }
                cur_pc = 0x800F7F68;
            }
            0x800F7F68 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                p.r[3] = 0x00000042;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.r[4] = 0x00000001;
                cur_pc = if b_taken { 0x800F7FC8 } else { 0x800F7F80 };
            }
            0x800F7F80 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                p.r[3] = 0x00000044;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.r[5] = p.r[16];
                cur_pc = if b_taken { 0x800F7FCC } else { 0x800F7F98 };
            }
            0x800F7F98 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                p.r[3] = 0x00000046;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                cur_pc = if b_taken { 0x800F7FCC } else { 0x800F7FB0 };
            }
            0x800F7FB0 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000464)) as u32;
                p.r[3] = 0x00000048;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] != p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x800F8028; return; }
                cur_pc = 0x800F7FC8;
            }
            0x800F7FC8 => {
                cyc += 1;
                p.r[5] = p.r[16];
                cur_pc = 0x800F7FCC;
            }
            0x800F7FCC => {
                cyc += 2;
                p.r[31] = 0x800F7FD4;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011566C; return;
            }
            0x800F7FD4 => {
                cyc += 3;
                p.w8(p.r[16].wrapping_add(0x00000040), 0u32 as u8);
                p.r[20] = 0x00000018;
                p.cycles = cyc; p.pc = 0x800F8028; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f7fe0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F7FE0 => {
                cyc += 5;
                p.w8(p.r[16].wrapping_add(0x00000040), p.r[2] as u8);
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000030));
                p.r[2] = 0x000000F0;
                let b_taken = p.r[3] != p.r[2];
                p.r[2] = if (p.r[6] as i32) < 4 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800F8028; return; }
                cur_pc = 0x800F7FF4;
            }
            0x800F7FF4 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = if (p.r[20] as i32) < 4 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800F8028; return; }
                cur_pc = 0x800F7FFC;
            }
            0x800F7FFC => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800F8028 } else { 0x800F8004 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

