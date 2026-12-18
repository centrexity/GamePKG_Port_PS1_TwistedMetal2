// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x8012B044 {
        if v_pc >= 0x8012A014 && v_pc <= 0x8012A284 { f_8012a014(p); return; }
        if v_pc >= 0x8012A29C && v_pc <= 0x8012A578 { f_8012a29c(p); return; }
        if v_pc >= 0x8012A5A4 && v_pc <= 0x8012A848 { f_8012a5a4(p); return; }
        if v_pc >= 0x8012A858 && v_pc <= 0x8012AA0C { f_8012a858(p); return; }
        if v_pc >= 0x8012AA18 && v_pc <= 0x8012AC18 { f_8012aa18(p); return; }
        if v_pc >= 0x8012AC28 && v_pc <= 0x8012AD90 { f_8012ac28(p); return; }
        if v_pc >= 0x8012AD98 && v_pc <= 0x8012AEF8 { f_8012ad98(p); return; }
        if v_pc >= 0x8012AF08 && v_pc <= 0x8012B03C { f_8012af08(p); return; }
    } else {
        if v_pc < 0x8012B958 {
            if v_pc >= 0x8012B044 && v_pc <= 0x8012B194 { f_8012b044(p); return; }
            if v_pc >= 0x8012B19C && v_pc <= 0x8012B3FC { f_8012b19c(p); return; }
            if v_pc >= 0x8012B410 && v_pc <= 0x8012B71C { f_8012b410(p); return; }
            if v_pc >= 0x8012B728 && v_pc <= 0x8012B940 { f_8012b728(p); return; }
        } else {
            if v_pc >= 0x8012B958 && v_pc <= 0x8012BB38 { f_8012b958(p); return; }
            if v_pc >= 0x8012BB40 && v_pc <= 0x8012BCE0 { f_8012bb40(p); return; }
            if v_pc >= 0x8012BCF8 && v_pc <= 0x8012BEB8 { f_8012bcf8(p); return; }
            if v_pc >= 0x8012BEC0 && v_pc <= 0x8012BFEC { f_8012bec0(p); return; }
            if v_pc >= 0x8012BFF4 && v_pc <= 0x8012BFF4 { f_8012bff4(p); return; }
        }
    }
    p.on_uncompiled();
}

pub fn f_8012a014(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8012A014 => {
                cyc += 7;
                p.r[2] = 0x000000A0;
                p.w16(p.r[28].wrapping_add(0x000006CC), p.r[2] as u16);
                p.r[2] = 0x00000140;
                p.w16(p.r[28].wrapping_add(0x000006D0), p.r[2] as u16);
                p.w16(p.r[28].wrapping_add(0x000006D4), 0u32 as u16);
                let b_taken = (p.r[4] as i32) < 0;
                p.r[2] = p.r[4] << 2;
                cur_pc = if b_taken { 0x8012A0D8 } else { 0x8012A030 };
            }
            0x8012A030 => {
                cyc += 42;
                p.r[3] = 0x80190000;
                p.r[3] = p.ram[0x6447F] & 0xFFFF;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 3;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00001094), p.r[3] as u16);
                p.r[3] = 0x80190000;
                p.r[3] = p.ram[0x6447F] >> 16;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x00001096), p.r[3] as u16);
                p.r[3] = 0x80190000;
                p.r[3] = p.ram[0x64481] & 0xFFFF;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x0000109C), p.r[3] as u16);
                p.r[3] = 0x80190000;
                p.r[3] = p.ram[0x64481] >> 16;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x0000109E), p.r[3] as u16);
                p.r[3] = 0x80190000;
                p.r[3] = p.ram[0x64483] & 0xFFFF;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x000010A4), p.r[3] as u16);
                p.r[3] = 0x80190000;
                p.r[3] = p.ram[0x64483] >> 16;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x000010A6), p.r[3] as u16);
                p.r[3] = 0x80190000;
                p.r[3] = p.ram[0x64485] & 0xFFFF;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x000010AC), p.r[3] as u16);
                p.r[3] = 0x80190000;
                p.r[3] = p.ram[0x64485] >> 16;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x000010AE), p.r[3] as u16);
                cur_pc = 0x8012A0D8;
            }
            0x8012A0D8 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012A0E0 => {
                cyc += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF78);
                p.w32(p.r[29].wrapping_add(0x0000007C), p.r[21]);
                p.r[21] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x0000006C), p.r[17]);
                p.r[17] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[16]);
                p.r[16] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000080), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000078), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000074), p.r[19]);
                let b_taken = (p.r[21] as i32) < 0;
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[18]);
                if b_taken { p.cycles = cyc; p.pc = 0x8012A5EC; return; }
                cur_pc = 0x8012A110;
            }
            0x8012A110 => {
                cyc += 11;
                p.r[2] = p.r16(p.r[28].wrapping_add(0x000006C0)) as u32;
                p.r[3] = 0x80190000;
                p.r[3] = 0x8019121C;
                p.r[2] = p.r[2] ^ 0x1;
                p.w16(p.r[28].wrapping_add(0x000006C0), p.r[2] as u16);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 13) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[28].wrapping_add(0x000006C4), p.r[2]);
                p.r[31] = 0x8012A13C;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801414CC; return;
            }
            0x8012A13C => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000006C4));
                p.r[31] = 0x8012A148;
                p.r[5] = 0x00000002;
                p.cycles = cyc; p.pc = 0x80141938; return;
            }
            0x8012A148 => {
                cyc += 2;
                let b_taken = p.r[16] != 0u32;
                p.r[4] = p.r[21];
                if b_taken { p.cycles = cyc; p.pc = 0x8012A51C; return; }
                cur_pc = 0x8012A150;
            }
            0x8012A150 => {
                cyc += 3;
                p.r[5] = p.r[29].wrapping_add(0x00000060);
                p.r[31] = 0x8012A15C;
                p.r[6] = p.r[29].wrapping_add(0x00000062);
                p.cycles = cyc; p.pc = 0x80129C7C; return;
            }
            0x8012A15C => {
                cyc += 2;
                let b_taken = p.r[17] != 0u32;
                p.r[5] = 0x00000003;
                cur_pc = if b_taken { 0x8012A1A4 } else { 0x8012A164 };
            }
            0x8012A164 => {
                cyc += 4;
                p.r[4] = (p.r16(p.r[28].wrapping_add(0x000006CC)) as i16 as i32) as u32;
                p.r[5] = (p.r16(p.r[29].wrapping_add(0x00000060)) as i16 as i32) as u32;
                p.r[31] = 0x8012A174;
                p.r[6] = 0x00000055;
                p.cycles = cyc; p.pc = 0x80156C70; return;
            }
            0x8012A174 => {
                cyc += 5;
                p.r[4] = (p.r16(p.r[28].wrapping_add(0x000006D0)) as i16 as i32) as u32;
                p.r[5] = (p.r16(p.r[29].wrapping_add(0x00000062)) as i16 as i32) as u32;
                p.w16(p.r[28].wrapping_add(0x000006CC), p.r[2] as u16);
                p.r[31] = 0x8012A188;
                p.r[6] = 0x00000055;
                p.cycles = cyc; p.pc = 0x80156C70; return;
            }
            0x8012A188 => {
                cyc += 5;
                p.r[4] = (p.r16(p.r[28].wrapping_add(0x000006D4)) as i16 as i32) as u32;
                p.r[5] = 0x00000438;
                p.w16(p.r[28].wrapping_add(0x000006D0), p.r[2] as u16);
                p.r[31] = 0x8012A19C;
                p.r[6] = 0x00000055;
                p.cycles = cyc; p.pc = 0x80156C70; return;
            }
            0x8012A19C => {
                cyc += 2;
                cur_pc = 0x8012A24C;
            }
            0x8012A1A4 => {
                cyc += 17;
                p.r[8] = p.r32(p.r[28].wrapping_add(0x000001F4));
                                p.r[3] = p.r32(p.r[8].wrapping_add(0x000000C8));
                                p.r[4] = p.r16(p.r[3].wrapping_add(0x00000008)) as u32;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[2] = 0x00000063;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0xFFFFFFFF;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x0000000C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8012A1E8;
                p.r[4] = p.r[8].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012A1E8 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000001F4));
                p.r[31] = 0x8012A1F4;
                p.cycles = cyc; p.pc = 0x80160428; return;
            }
            0x8012A1F4 => {
                cyc += 10;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001F4));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000C8));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8012A21C;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012A21C => {
                cyc += 6;
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000060)) as u32;
                p.r[3] = p.r16(p.r[29].wrapping_add(0x00000062)) as u32;
                p.w16(p.r[28].wrapping_add(0x000006CC), p.r[2] as u16);
                p.w16(p.r[28].wrapping_add(0x000006D0), p.r[3] as u16);
                p.r[31] = 0x8012A234;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8012A234 => {
                cyc += 4;
                p.r[3] = p.r[2];
                p.r[2] = p.r[3] & 0x8;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] & 0x6;
                cur_pc = if b_taken { 0x8012A248 } else { 0x8012A244 };
            }
            0x8012A244 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x8012A248;
            }
            0x8012A248 => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000168);
                cur_pc = 0x8012A24C;
            }
            0x8012A24C => {
                cyc += 4;
                p.w16(p.r[28].wrapping_add(0x000006D4), p.r[2] as u16);
                p.r[5] = 0x00000000;
                p.r[6] = p.r[29].wrapping_add(0x00000020);
                p.r[7] = p.r[6];
                cur_pc = 0x8012A25C;
            }
            0x8012A25C => {
                cyc += 2;
                p.r[3] = 0x00000000;
                p.r[4] = p.r[7];
                cur_pc = 0x8012A264;
            }
            0x8012A264 => {
                cyc += 8;
                p.r[2] = p.r[5] ^ p.r[3];
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.r[2] = p.r[2] << 12;
                p.w16(p.r[4], p.r[2] as u16);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000002);
                cur_pc = if b_taken { 0x8012A264 } else { 0x8012A284 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8012A284 => {
                cyc += 6;
                p.w32(p.r[6].wrapping_add(0x00000014), 0u32);
                p.r[6] = p.r[6].wrapping_add(0x00000004);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[7] = p.r[7].wrapping_add(0x00000006);
                if !b_taken { p.cycles = cyc; p.pc = 0x8012A29C; return; }
                cur_pc = 0x8012A25C;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012a29c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8012A29C => {
                cyc += 21;
                p.r[3] = (p.r16(p.r[28].wrapping_add(0x000006D4)) as i16 as i32) as u32;
                p.r[2] = 0xB60B0000;
                p.r[2] = 0xB60B60B7;
                p.r[3] = p.r[3] << 12;
                p.op_mult(p.r[3], p.r[2]);
                p.r[6] = (p.r16(p.r[28].wrapping_add(0x000006D0)) as i16 as i32) as u32;
                p.r[2] = (p.r16(p.r[28].wrapping_add(0x000006CC)) as i16 as i32) as u32;
                p.r[4] = p.r[29].wrapping_add(0x00000040);
                p.r[5] = p.r[29].wrapping_add(0x00000020);
                p.w32(p.r[29].wrapping_add(0x0000003C), 0u32);
                p.w16(p.r[29].wrapping_add(0x00000040), 0u32 as u16);
                p.w16(p.r[29].wrapping_add(0x00000042), 0u32 as u16);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[6]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[2]);
                p.r[9] = p.hi;
                p.r[2] = p.r[9].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 8) as u32;
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x8012A2F0;
                p.w16(p.r[29].wrapping_add(0x00000044), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x801409D4; return;
            }
            0x8012A2F0 => {
                cyc += 2;
                p.r[31] = 0x8012A2F8;
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x801404A0; return;
            }
            0x8012A2F8 => {
                cyc += 2;
                p.r[31] = 0x8012A300;
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x80140410; return;
            }
            0x8012A300 => {
                cyc += 18;
                p.r[16] = p.r[21] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[21]);
                p.r[16] = p.r[16] << 3;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x00001094)) as u32;
                p.r[19] = p.r[29].wrapping_add(0x00000048);
                p.r[4] = p.r[19];
                p.r[18] = p.r[29].wrapping_add(0x00000050);
                p.w16(p.r[29].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x00001096)) as u32;
                p.r[5] = p.r[18];
                p.r[17] = p.r[29].wrapping_add(0x00000064);
                p.r[6] = p.r[17];
                p.r[31] = 0x8012A348;
                p.w16(p.r[29].wrapping_add(0x0000004A), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x80140544; return;
            }
            0x8012A348 => {
                cyc += 20;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[20] = 0x80190000;
                p.r[20] = 0x801911FC;
                p.w16_ram(0x6447F, 0, p.r[2] as u16);
                p.r[1] = 0x80190000;
                p.w16_ram(0x6447F, 16, p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x0000109C)) as u32;
                                p.w16(p.r[29].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x0000109E)) as u32;
                p.r[4] = p.r[19];
                p.r[5] = p.r[18];
                p.r[6] = p.r[17];
                p.r[31] = 0x8012A398;
                p.w16(p.r[29].wrapping_add(0x0000004A), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x80140544; return;
            }
            0x8012A398 => {
                cyc += 19;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[1] = 0x80190000;
                p.w16_ram(0x64481, 0, p.r[2] as u16);
                p.r[1] = 0x80190000;
                p.w16_ram(0x64481, 16, p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x000010A4)) as u32;
                                p.w16(p.r[29].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x000010A6)) as u32;
                p.r[4] = p.r[19];
                p.r[5] = p.r[18];
                p.r[6] = p.r[17];
                p.r[31] = 0x8012A3E4;
                p.w16(p.r[29].wrapping_add(0x0000004A), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x80140544; return;
            }
            0x8012A3E4 => {
                cyc += 19;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[1] = 0x80190000;
                p.w16_ram(0x64483, 0, p.r[2] as u16);
                p.r[1] = 0x80190000;
                p.w16_ram(0x64483, 16, p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x000010AC)) as u32;
                                p.w16(p.r[29].wrapping_add(0x00000048), p.r[2] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x000010AE)) as u32;
                p.r[4] = p.r[19];
                p.r[5] = p.r[18];
                p.r[6] = p.r[17];
                p.r[31] = 0x8012A430;
                p.w16(p.r[29].wrapping_add(0x0000004A), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x80140544; return;
            }
            0x8012A430 => {
                cyc += 48;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000006C4));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[1] = 0x80190000;
                p.w16_ram(0x64485, 0, p.r[2] as u16);
                p.r[1] = 0x80190000;
                p.w16_ram(0x64485, 16, p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00001098)) as u32;
                p.r[1] = 0x80190000;
                p.w8_ram(0x64480, 0, p.r[2] as u8);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x000010A0)) as u32;
                p.r[1] = 0x80190000;
                p.w8_ram(0x64482, 0, p.r[2] as u8);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x000010A8)) as u32;
                p.r[1] = 0x80190000;
                p.w8_ram(0x64484, 0, p.r[2] as u8);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x000010B0)) as u32;
                p.r[1] = 0x80190000;
                p.w8_ram(0x64486, 0, p.r[2] as u8);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00001099)) as u32;
                p.r[1] = 0x80190000;
                p.w8_ram(0x64480, 8, p.r[2] as u8);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x000010A1)) as u32;
                p.r[1] = 0x80190000;
                p.w8_ram(0x64482, 8, p.r[2] as u8);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x000010A9)) as u32;
                p.r[1] = 0x80190000;
                p.w8_ram(0x64484, 8, p.r[2] as u8);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x000010B1)) as u32;
                p.r[1] = 0x80190000;
                p.w8_ram(0x64486, 8, p.r[2] as u8);
                p.r[1] = 0x80190000;
                cur_pc = 0x8012A4F0;
            }
            0x8012A4F0 => {
                cyc += 11;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x0000109A)) as u32;
                p.r[1] = 0x80190000;
                p.w16_ram(0x64480, 16, p.r[2] as u16);
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x000010A2)) as u32;
                p.r[1] = 0x80190000;
                p.w16_ram(0x64482, 16, p.r[2] as u16);
                p.r[31] = 0x8012A51C;
                p.r[5] = p.r[20].wrapping_add(0xFFFFFFF8);
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x8012A51C => {
                cyc += 2;
                let b_taken = (p.r[21] as i32) <= 0;
                p.r[16] = 0x00000000;
                cur_pc = if b_taken { 0x8012A568 } else { 0x8012A524 };
            }
            0x8012A524 => {
                cyc += 2;
                p.r[17] = 0x80190000;
                p.r[17] = 0x8019108C;
                cur_pc = 0x8012A52C;
            }
            0x8012A52C => {
                cyc += 8;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000006C4));
                p.r[2] = p.r[16] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[5] = p.r[2] << 2;
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[5] = p.r[5] << 3;
                p.r[31] = 0x8012A54C;
                p.r[5] = p.r[5].wrapping_add(p.r[17]);
                p.cycles = cyc; p.pc = 0x80144BA0; return;
            }
            0x8012A54C => {
                cyc += 7;
                p.r[2] = p.r[16].wrapping_add(0x00000001);
                p.r[16] = p.r[2];
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[21] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8012A52C } else { 0x8012A568 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8012A568 => {
                cyc += 2;
                p.r[31] = 0x8012A570;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801414CC; return;
            }
            0x8012A570 => {
                cyc += 2;
                p.r[31] = 0x8012A578;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8014510C; return;
            }
            0x8012A578 => {
                cyc += 11;
                p.r[2] = (p.r16(p.r[28].wrapping_add(0x000006C0)) as i16 as i32) as u32;
                                p.r[4] = p.r[2] << 1;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = p.r[4] << 3;
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[4] = p.r[4] << 2;
                p.r[2] = 0x80160000;
                p.r[2] = 0x80164788;
                p.r[31] = 0x8012A5A4;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.cycles = cyc; p.pc = 0x80141AA4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012a5a4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8012A5A4 => {
                cyc += 9;
                p.r[2] = (p.r16(p.r[28].wrapping_add(0x000006C0)) as i16 as i32) as u32;
                                p.r[4] = p.r[2] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = p.r[4] << 2;
                p.r[2] = 0x80160000;
                p.r[2] = 0x80164840;
                p.r[31] = 0x8012A5C8;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.cycles = cyc; p.pc = 0x80141BA0; return;
            }
            0x8012A5C8 => {
                cyc += 6;
                p.r[4] = (p.r16(p.r[28].wrapping_add(0x000006C0)) as i16 as i32) as u32;
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x60356];
                p.r[6] = 0x00000000;
                p.r[31] = 0x8012A5E0;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80121C8C; return;
            }
            0x8012A5E0 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000006C4));
                p.r[31] = 0x8012A5EC;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.cycles = cyc; p.pc = 0x80141A30; return;
            }
            0x8012A5EC => {
                cyc += 10;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000080));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000007C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000078));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000074));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000070));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000006C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.r[29] = p.r[29].wrapping_add(0x00000088);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012A614 => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFA0);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[18]);
                p.r[18] = 0x80180000;
                p.r[18] = p.ram[0x60357];
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[17]);
                p.r[17] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[19]);
                p.r[19] = 0x80160000;
                p.r[19] = 0x8016475C;
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[20]);
                p.r[20] = 0x80190000;
                p.r[20] = 0x80191074;
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[16]);
                cur_pc = 0x8012A64C;
            }
            0x8012A64C => {
                cyc += 4;
                p.r[4] = p.r[19];
                p.r[2] = p.r[17] << 16;
                p.r[31] = 0x8012A65C;
                p.r[16] = ((p.r[2] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x8012CBEC; return;
            }
            0x8012A65C => {
                cyc += 3;
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[19];
                cur_pc = if b_taken { 0x8012A794 } else { 0x8012A668 };
            }
            0x8012A668 => {
                cyc += 2;
                p.r[31] = 0x8012A670;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x8012CBAC; return;
            }
            0x8012A670 => {
                cyc += 4;
                p.r[4] = p.r[19];
                p.r[2] = p.r[2] << 24;
                p.r[31] = 0x8012A680;
                p.r[5] = ((p.r[2] as i32) >> 24) as u32;
                p.cycles = cyc; p.pc = 0x8012ADA0; return;
            }
            0x8012A680 => {
                cyc += 10;
                p.r[4] = p.r[20];
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CF678;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80180C04;
                p.r[6] = 0x80180000;
                p.r[6] = 0x80180BFC;
                p.r[7] = p.r[2];
                p.r[31] = 0x8012A6A8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.cycles = cyc; p.pc = 0x801388B8; return;
            }
            0x8012A6A8 => {
                cyc += 3;
                p.r[4] = p.r[18];
                p.r[31] = 0x8012A6B4;
                p.r[5] = p.r[20];
                p.cycles = cyc; p.pc = 0x8014DA30; return;
            }
            0x8012A6B4 => {
                cyc += 17;
                p.r[2] = p.r[16] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[2] = p.r[2] << 3;
                p.r[3] = 0x80190000;
                p.r[3] = 0x8019108C;
                p.r[16] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000016)) as u32;
                p.r[4] = p.r[18].wrapping_add(0x00000004);
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000016)) as u32;
                p.r[5] = p.r[29].wrapping_add(0x00000020);
                p.r[2] = p.r[2] << 4;
                p.r[2] = p.r[2] & 0x100;
                p.r[3] = p.r[3] << 6;
                p.r[3] = p.r[3] & 0x3FF;
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[2]);
                p.r[31] = 0x8012A6F8;
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[3]);
                p.cycles = cyc; p.pc = 0x8013E8B0; return;
            }
            0x8012A6F8 => {
                cyc += 16;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000001C)) as u32;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[6] = p.r16(p.r[29].wrapping_add(0x0000002A)) as u32;
                p.r[2] = p.r[2] >> 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[29].wrapping_add(0x00000018), p.r[2] as u16);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000001D)) as u32;
                p.r[3] = p.r16(p.r[29].wrapping_add(0x00000028)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.w16(p.r[29].wrapping_add(0x0000001E), p.r[6] as u16);
                p.r[2] = p.r[2].wrapping_add(p.r[7]);
                p.w16(p.r[29].wrapping_add(0x0000001C), p.r[3] as u16);
                p.r[31] = 0x8012A738;
                p.w16(p.r[29].wrapping_add(0x0000001A), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x801416F4; return;
            }
            0x8012A738 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                                p.r[2] = p.r[2] >> 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                cur_pc = if b_taken { 0x8012A78C } else { 0x8012A750 };
            }
            0x8012A750 => {
                cyc += 15;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000000E)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000000E)) as u32;
                p.r[6] = p.r16(p.r[29].wrapping_add(0x00000034)) as u32;
                p.r[7] = p.r16(p.r[29].wrapping_add(0x00000036)) as u32;
                p.r[2] = p.r[2] & 0x3F;
                p.r[2] = p.r[2] << 4;
                p.r[3] = p.r[3] >> 6;
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[3]);
                p.w16(p.r[29].wrapping_add(0x00000018), p.r[2] as u16);
                p.w16(p.r[29].wrapping_add(0x0000001A), p.r[3] as u16);
                p.w16(p.r[29].wrapping_add(0x0000001C), p.r[6] as u16);
                p.r[31] = 0x8012A78C;
                p.w16(p.r[29].wrapping_add(0x0000001E), p.r[7] as u16);
                p.cycles = cyc; p.pc = 0x801416F4; return;
            }
            0x8012A78C => {
                cyc += 2;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                cur_pc = 0x8012A64C;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8012A794 => {
                cyc += 9;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[29] = p.r[29].wrapping_add(0x00000060);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012A7B8 => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[31] = 0x8012A7D4;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.cycles = cyc; p.pc = 0x80150E00; return;
            }
            0x8012A7D4 => {
                cyc += 4;
                p.r[17] = 0x80160000;
                p.r[17] = 0x8016475C;
                p.r[31] = 0x8012A7E4;
                p.r[4] = 0x8016475C;
                p.cycles = cyc; p.pc = 0x8012CB90; return;
            }
            0x8012A7E4 => {
                cyc += 11;
                p.r[16] = 0x80190000;
                p.r[16] = 0x80191074;
                p.r[4] = 0x80191074;
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CF684;
                p.r[6] = 0x80180000;
                p.r[6] = 0x80180BFC;
                p.r[7] = 0x80180000;
                p.r[7] = 0x80180C0C;
                p.r[31] = 0x8012A810;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = 0x801388B8; return;
            }
            0x8012A810 => {
                cyc += 5;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x60356];
                p.r[19] = 0x00000000;
                p.r[31] = 0x8012A824;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x8014DA30; return;
            }
            0x8012A824 => {
                cyc += 7;
                p.r[4] = (p.r16(p.r[28].wrapping_add(0x000006C0)) as i16 as i32) as u32;
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x60356];
                p.r[18] = 0xFFFFFFFF;
                p.r[6] = 0x00000000;
                p.r[31] = 0x8012A840;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80121C8C; return;
            }
            0x8012A840 => {
                cyc += 2;
                p.r[31] = 0x8012A848;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8012CBEC; return;
            }
            0x8012A848 => {
                cyc += 4;
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[2] = if (p.r[18] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x8012A8F0 } else { 0x8012A858 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012a858(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8012A858 => {
                cyc += 2;
                p.r[31] = 0x8012A860;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8012CBEC; return;
            }
            0x8012A860 => {
                cyc += 4;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = if (p.r[2] as i32) < (p.r[18] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x2E8B0000;
                cur_pc = if b_taken { 0x8012A890 } else { 0x8012A870 };
            }
            0x8012A870 => {
                cyc += 2;
                p.r[31] = 0x8012A878;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8012CBEC; return;
            }
            0x8012A878 => {
                cyc += 4;
                p.r[4] = p.r[2];
                p.r[5] = 0x00000000;
                p.r[31] = 0x8012A888;
                p.r[6] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8012A0E0; return;
            }
            0x8012A888 => {
                cyc += 2;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = 0x8012A840; return;
            }
            0x8012A890 => {
                cyc += 12;
                p.r[2] = p.r[2] | 0xA2E9;
                p.op_mult(p.r[19], p.r[2]);
                p.r[2] = ((p.r[19] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[3] = ((p.r[8] as i32) >> 1) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = p.r[19] != p.r[2];
                p.r[4] = p.r[18];
                cur_pc = if b_taken { 0x8012A8DC } else { 0x8012A8C0 };
            }
            0x8012A8C0 => {
                cyc += 3;
                p.r[5] = 0x00000001;
                p.r[31] = 0x8012A8CC;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8012A0E0; return;
            }
            0x8012A8CC => {
                cyc += 2;
                p.r[31] = 0x8012A8D4;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x8012A014; return;
            }
            0x8012A8D4 => {
                cyc += 2;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                cur_pc = 0x8012A8E8;
            }
            0x8012A8DC => {
                cyc += 3;
                p.r[5] = 0x00000000;
                p.r[31] = 0x8012A8E8;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8012A0E0; return;
            }
            0x8012A8E8 => {
                cyc += 2;
                p.r[19] = p.r[19].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = 0x8012A840; return;
            }
            0x8012A8F0 => {
                cyc += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012A910 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8012A920;
                p.cycles = cyc; p.pc = 0x80129D34; return;
            }
            0x8012A920 => {
                cyc += 2;
                p.r[31] = 0x8012A928;
                p.cycles = cyc; p.pc = 0x8012A614; return;
            }
            0x8012A928 => {
                cyc += 2;
                p.r[31] = 0x8012A930;
                p.cycles = cyc; p.pc = 0x8012A7B8; return;
            }
            0x8012A930 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012A940 => {
                cyc += 22;
                p.r[2] = 0x00000001;
                p.w8(p.r[4].wrapping_add(0x00000004), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000005), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000006), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000007), 0u32 as u8);
                p.w32(p.r[4].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0x00000001;
                p.w8(p.r[4].wrapping_add(0x0000001C), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x0000001D), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x0000001E), 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000024), p.r[2] as u8);
                p.w8(p.r[4].wrapping_add(0x00000025), p.r[2] as u8);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x60383];
                                p.w8(p.r[4].wrapping_add(0x00000028), p.r[2] as u8);
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x60386];
                                p.w8(p.r[4].wrapping_add(0x00000029), p.r[2] as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012A998 => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[3] = p.r32(p.r[4]);
                p.r[2] = 0x00000004;
                let b_taken = p.r[3] == p.r[2];
                cur_pc = if b_taken { 0x8012A9C0 } else { 0x8012A9B0 };
            }
            0x8012A9B0 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[4]);
                p.r[2] = 0x00000002;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x8012AA0C } else { 0x8012A9C0 };
            }
            0x8012A9C0 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000018));
                p.r[2] = 0x00000003;
                let b_taken = p.r[3] == p.r[2];
                cur_pc = if b_taken { 0x8012A9E8 } else { 0x8012A9D0 };
            }
            0x8012A9D0 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000018));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFB);
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8012AA0C } else { 0x8012A9E8 };
            }
            0x8012A9E8 => {
                cyc += 3;
                p.r[5] = p.r32(p.r[4].wrapping_add(0x00000018));
                p.r[31] = 0x8012A9F4;
                p.cycles = cyc; p.pc = 0x8012ABD0; return;
            }
            0x8012A9F4 => {
                cyc += 6;
                p.r[4] = 0x80190000;
                p.r[4] = 0x80191074;
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CF690;
                p.cycles = cyc; p.pc = 0x8012AA28; return;
            }
            0x8012AA0C => {
                cyc += 3;
                p.r[5] = p.r32(p.r[4].wrapping_add(0x00000018));
                p.r[31] = 0x8012AA18;
                p.cycles = cyc; p.pc = 0x8012ABD0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012aa18(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8012AA18 => {
                cyc += 4;
                p.r[4] = 0x80190000;
                p.r[4] = 0x80191074;
                p.r[5] = 0x80180000;
                p.r[5] = 0x80180C1C;
                cur_pc = 0x8012AA28;
            }
            0x8012AA28 => {
                cyc += 7;
                p.r[6] = 0x80180000;
                p.r[6] = 0x80180C14;
                p.r[7] = p.r[2];
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180BD8;
                p.r[31] = 0x8012AA44;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = 0x801388B8; return;
            }
            0x8012AA44 => {
                cyc += 6;
                p.r[2] = 0x80190000;
                p.r[2] = 0x80191074;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012AA5C => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[3] = p.r32(p.r[4]);
                p.r[2] = 0x00000004;
                let b_taken = p.r[3] == p.r[2];
                cur_pc = if b_taken { 0x8012AA84 } else { 0x8012AA74 };
            }
            0x8012AA74 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[4]);
                p.r[2] = 0x00000002;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x8012AAD0 } else { 0x8012AA84 };
            }
            0x8012AA84 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000018));
                p.r[2] = 0x00000003;
                let b_taken = p.r[3] == p.r[2];
                cur_pc = if b_taken { 0x8012AAAC } else { 0x8012AA94 };
            }
            0x8012AA94 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000018));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFB);
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8012AAD0 } else { 0x8012AAAC };
            }
            0x8012AAAC => {
                cyc += 3;
                p.r[5] = p.r32(p.r[4].wrapping_add(0x00000018));
                p.r[31] = 0x8012AAB8;
                p.cycles = cyc; p.pc = 0x8012ABD0; return;
            }
            0x8012AAB8 => {
                cyc += 6;
                p.r[4] = 0x80190000;
                p.r[4] = 0x80191074;
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CF690;
                cur_pc = 0x8012AAEC;
            }
            0x8012AAD0 => {
                cyc += 3;
                p.r[5] = p.r32(p.r[4].wrapping_add(0x00000018));
                p.r[31] = 0x8012AADC;
                p.cycles = cyc; p.pc = 0x8012ABD0; return;
            }
            0x8012AADC => {
                cyc += 4;
                p.r[4] = 0x80190000;
                p.r[4] = 0x80191074;
                p.r[5] = 0x80180000;
                p.r[5] = 0x80180C1C;
                cur_pc = 0x8012AAEC;
            }
            0x8012AAEC => {
                cyc += 7;
                p.r[6] = 0x80180000;
                p.r[6] = 0x80180C24;
                p.r[7] = p.r[2];
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180BDC;
                p.r[31] = 0x8012AB08;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = 0x801388B8; return;
            }
            0x8012AB08 => {
                cyc += 6;
                p.r[2] = 0x80190000;
                p.r[2] = 0x80191074;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012AB20 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.r[31] = 0x8012AB30;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.cycles = cyc; p.pc = 0x8012ADA0; return;
            }
            0x8012AB30 => {
                cyc += 12;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80180BD8;
                p.r[16] = 0x80190000;
                p.r[16] = 0x80191074;
                p.r[4] = 0x80191074;
                p.r[5] = 0x80180000;
                p.r[5] = 0x80180C1C;
                p.r[6] = 0x80180000;
                p.r[6] = 0x80180C14;
                p.r[7] = p.r[2];
                p.r[31] = 0x8012AB60;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.cycles = cyc; p.pc = 0x801388B8; return;
            }
            0x8012AB60 => {
                cyc += 6;
                p.r[2] = p.r[16];
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012AB78 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.r[31] = 0x8012AB88;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.cycles = cyc; p.pc = 0x8012ADA0; return;
            }
            0x8012AB88 => {
                cyc += 12;
                p.r[3] = 0x80180000;
                p.r[3] = 0x80180BDC;
                p.r[16] = 0x80190000;
                p.r[16] = 0x80191074;
                p.r[4] = 0x80191074;
                p.r[5] = 0x80180000;
                p.r[5] = 0x80180C1C;
                p.r[6] = 0x80180000;
                p.r[6] = 0x80180C24;
                p.r[7] = p.r[2];
                p.r[31] = 0x8012ABB8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.cycles = cyc; p.pc = 0x801388B8; return;
            }
            0x8012ABB8 => {
                cyc += 6;
                p.r[2] = p.r[16];
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012ABD0 => {
                cyc += 4;
                p.r[5] = p.r[5].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[5] < 0x0000000C { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5] << 2;
                if b_taken { p.cycles = cyc; p.pc = 0x8012ACA8; return; }
                cur_pc = 0x8012ABE0;
            }
            0x8012ABE0 => {
                cyc += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFFB58));
                                let j_tgt = p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012ABF8 => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180C2C;
                p.cycles = cyc; p.pc = 0x8012ACB0; return;
            }
            0x8012AC08 => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180C34;
                p.cycles = cyc; p.pc = 0x8012ACB0; return;
            }
            0x8012AC18 => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180C3C;
                p.cycles = cyc; p.pc = 0x8012ACB0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012ac28(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8012AC28 => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180C44;
                cur_pc = 0x8012ACB0;
            }
            0x8012AC38 => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180C4C;
                cur_pc = 0x8012ACB0;
            }
            0x8012AC48 => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180C54;
                cur_pc = 0x8012ACB0;
            }
            0x8012AC58 => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180C5C;
                cur_pc = 0x8012ACB0;
            }
            0x8012AC68 => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180C64;
                cur_pc = 0x8012ACB0;
            }
            0x8012AC78 => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180C68;
                cur_pc = 0x8012ACB0;
            }
            0x8012AC88 => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180C70;
                cur_pc = 0x8012ACB0;
            }
            0x8012AC98 => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180C78;
                cur_pc = 0x8012ACB0;
            }
            0x8012ACA8 => {
                cyc += 2;
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800CF69C;
                cur_pc = 0x8012ACB0;
            }
            0x8012ACB0 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012ACB8 => {
                cyc += 4;
                p.r[5] = p.r[5].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[5] < 0x0000000C { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5] << 2;
                cur_pc = if b_taken { 0x8012AD90 } else { 0x8012ACC8 };
            }
            0x8012ACC8 => {
                cyc += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFFB88));
                                let j_tgt = p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012ACE0 => {
                cyc += 4;
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800CF6AC;
                p.cycles = cyc; p.pc = 0x8012AD98; return;
            }
            0x8012ACF0 => {
                cyc += 4;
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800CF6CC;
                p.cycles = cyc; p.pc = 0x8012AD98; return;
            }
            0x8012AD00 => {
                cyc += 4;
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800CF6E4;
                p.cycles = cyc; p.pc = 0x8012AD98; return;
            }
            0x8012AD10 => {
                cyc += 4;
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800CF700;
                p.cycles = cyc; p.pc = 0x8012AD98; return;
            }
            0x8012AD20 => {
                cyc += 4;
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800CF720;
                p.cycles = cyc; p.pc = 0x8012AD98; return;
            }
            0x8012AD30 => {
                cyc += 4;
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800CF738;
                p.cycles = cyc; p.pc = 0x8012AD98; return;
            }
            0x8012AD40 => {
                cyc += 4;
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800CF754;
                p.cycles = cyc; p.pc = 0x8012AD98; return;
            }
            0x8012AD50 => {
                cyc += 4;
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800CF76C;
                p.cycles = cyc; p.pc = 0x8012AD98; return;
            }
            0x8012AD60 => {
                cyc += 4;
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800CF788;
                p.cycles = cyc; p.pc = 0x8012AD98; return;
            }
            0x8012AD70 => {
                cyc += 4;
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800CF7A0;
                p.cycles = cyc; p.pc = 0x8012AD98; return;
            }
            0x8012AD80 => {
                cyc += 4;
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800CF7B8;
                p.cycles = cyc; p.pc = 0x8012AD98; return;
            }
            0x8012AD90 => {
                cyc += 2;
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800CF7D0;
                p.cycles = cyc; p.pc = 0x8012AD98; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012ad98(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8012AD98 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012ADA0 => {
                cyc += 3;
                p.r[2] = if p.r[5] < 0x0000000F { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5] << 2;
                cur_pc = if b_taken { 0x8012AEB4 } else { 0x8012ADAC };
            }
            0x8012ADAC => {
                cyc += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFFBB8));
                                let j_tgt = p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012ADC4 => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180C80;
                cur_pc = 0x8012AEBC;
            }
            0x8012ADD4 => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180C84;
                cur_pc = 0x8012AEBC;
            }
            0x8012ADE4 => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180C88;
                cur_pc = 0x8012AEBC;
            }
            0x8012ADF4 => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180C8C;
                cur_pc = 0x8012AEBC;
            }
            0x8012AE04 => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180C90;
                cur_pc = 0x8012AEBC;
            }
            0x8012AE14 => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180C94;
                cur_pc = 0x8012AEBC;
            }
            0x8012AE24 => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180C98;
                cur_pc = 0x8012AEBC;
            }
            0x8012AE34 => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180C9C;
                cur_pc = 0x8012AEBC;
            }
            0x8012AE44 => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180CA0;
                cur_pc = 0x8012AEBC;
            }
            0x8012AE54 => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180CA4;
                cur_pc = 0x8012AEBC;
            }
            0x8012AE64 => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180CA8;
                cur_pc = 0x8012AEBC;
            }
            0x8012AE74 => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180CAC;
                cur_pc = 0x8012AEBC;
            }
            0x8012AE84 => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180CB0;
                cur_pc = 0x8012AEBC;
            }
            0x8012AE94 => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180CB4;
                cur_pc = 0x8012AEBC;
            }
            0x8012AEA4 => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180CB8;
                cur_pc = 0x8012AEBC;
            }
            0x8012AEB4 => {
                cyc += 2;
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800CF7E0;
                cur_pc = 0x8012AEBC;
            }
            0x8012AEBC => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012AEC4 => {
                cyc += 3;
                p.r[2] = if p.r[5] < 0x0000000F { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5] << 2;
                if b_taken { p.cycles = cyc; p.pc = 0x8012AFD8; return; }
                cur_pc = 0x8012AED0;
            }
            0x8012AED0 => {
                cyc += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFFBF8));
                                let j_tgt = p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012AEE8 => {
                cyc += 4;
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800CF7EC;
                p.cycles = cyc; p.pc = 0x8012AFE0; return;
            }
            0x8012AEF8 => {
                cyc += 4;
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800CF7F8;
                p.cycles = cyc; p.pc = 0x8012AFE0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012af08(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8012AF08 => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180CBC;
                cur_pc = 0x8012AFE0;
            }
            0x8012AF18 => {
                cyc += 4;
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800CF804;
                cur_pc = 0x8012AFE0;
            }
            0x8012AF28 => {
                cyc += 4;
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800CF810;
                cur_pc = 0x8012AFE0;
            }
            0x8012AF38 => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180CC4;
                cur_pc = 0x8012AFE0;
            }
            0x8012AF48 => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180CCC;
                cur_pc = 0x8012AFE0;
            }
            0x8012AF58 => {
                cyc += 4;
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800CF81C;
                cur_pc = 0x8012AFE0;
            }
            0x8012AF68 => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180CD4;
                cur_pc = 0x8012AFE0;
            }
            0x8012AF78 => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180CDC;
                cur_pc = 0x8012AFE0;
            }
            0x8012AF88 => {
                cyc += 4;
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800CF828;
                cur_pc = 0x8012AFE0;
            }
            0x8012AF98 => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180CE4;
                cur_pc = 0x8012AFE0;
            }
            0x8012AFA8 => {
                cyc += 4;
                p.r[2] = 0x80180000;
                p.r[2] = 0x80180CEC;
                cur_pc = 0x8012AFE0;
            }
            0x8012AFB8 => {
                cyc += 4;
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800CF834;
                cur_pc = 0x8012AFE0;
            }
            0x8012AFC8 => {
                cyc += 4;
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800CF840;
                cur_pc = 0x8012AFE0;
            }
            0x8012AFD8 => {
                cyc += 2;
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800CF7E0;
                cur_pc = 0x8012AFE0;
            }
            0x8012AFE0 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012AFE8 => {
                cyc += 4;
                p.r[5] = p.r[5].wrapping_add(0xFFFFFFFF);
                p.r[2] = if p.r[5] < 0x0000000C { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5] << 2;
                cur_pc = if b_taken { 0x8012B038 } else { 0x8012AFF8 };
            }
            0x8012AFF8 => {
                cyc += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFFC38));
                                let j_tgt = p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012B010 => {
                cyc += 2;
                p.r[2] = 0x00000006;
                cur_pc = 0x8012B03C;
            }
            0x8012B018 => {
                cyc += 2;
                p.r[2] = 0x00000008;
                cur_pc = 0x8012B03C;
            }
            0x8012B020 => {
                cyc += 2;
                p.r[2] = 0x00000007;
                cur_pc = 0x8012B03C;
            }
            0x8012B028 => {
                cyc += 2;
                p.r[2] = 0x00000009;
                cur_pc = 0x8012B03C;
            }
            0x8012B030 => {
                cyc += 2;
                p.r[2] = 0x0000000A;
                cur_pc = 0x8012B03C;
            }
            0x8012B038 => {
                cyc += 1;
                p.r[2] = 0x00000000;
                cur_pc = 0x8012B03C;
            }
            0x8012B03C => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012b044(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8012B044 => {
                cyc += 3;
                p.r[2] = if p.r[5] < 0x0000000F { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5] << 2;
                cur_pc = if b_taken { 0x8012B0E0 } else { 0x8012B050 };
            }
            0x8012B050 => {
                cyc += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFFC68));
                                let j_tgt = p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012B068 => {
                cyc += 2;
                p.r[2] = 0x00000020;
                cur_pc = 0x8012B0E4;
            }
            0x8012B070 => {
                cyc += 2;
                p.r[2] = 0x00000030;
                cur_pc = 0x8012B0E4;
            }
            0x8012B078 => {
                cyc += 2;
                p.r[2] = 0x00000040;
                cur_pc = 0x8012B0E4;
            }
            0x8012B080 => {
                cyc += 2;
                p.r[2] = 0x00000050;
                cur_pc = 0x8012B0E4;
            }
            0x8012B088 => {
                cyc += 2;
                p.r[2] = 0x00000060;
                cur_pc = 0x8012B0E4;
            }
            0x8012B090 => {
                cyc += 2;
                p.r[2] = 0x00000070;
                cur_pc = 0x8012B0E4;
            }
            0x8012B098 => {
                cyc += 2;
                p.r[2] = 0x00000080;
                cur_pc = 0x8012B0E4;
            }
            0x8012B0A0 => {
                cyc += 2;
                p.r[2] = 0x00000090;
                cur_pc = 0x8012B0E4;
            }
            0x8012B0A8 => {
                cyc += 2;
                p.r[2] = 0x000000A0;
                cur_pc = 0x8012B0E4;
            }
            0x8012B0B0 => {
                cyc += 2;
                p.r[2] = 0x000000B0;
                cur_pc = 0x8012B0E4;
            }
            0x8012B0B8 => {
                cyc += 2;
                p.r[2] = 0x000000C0;
                cur_pc = 0x8012B0E4;
            }
            0x8012B0C0 => {
                cyc += 2;
                p.r[2] = 0x000000D0;
                cur_pc = 0x8012B0E4;
            }
            0x8012B0C8 => {
                cyc += 2;
                p.r[2] = 0x00000010;
                cur_pc = 0x8012B0E4;
            }
            0x8012B0D0 => {
                cyc += 2;
                p.r[2] = 0x000000E0;
                cur_pc = 0x8012B0E4;
            }
            0x8012B0D8 => {
                cyc += 2;
                p.r[2] = 0x000000F0;
                cur_pc = 0x8012B0E4;
            }
            0x8012B0E0 => {
                cyc += 1;
                p.r[2] = 0xFFFFFFFF;
                cur_pc = 0x8012B0E4;
            }
            0x8012B0E4 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012B0EC => {
                cyc += 21;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001F8));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000008));
                p.r[16] = p.r[5];
                p.r[21] = p.r[6];
                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000018)) as u32;
                p.r[22] = p.r[7];
                p.r[5] = 0x00000002;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000001C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8012B140;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012B140 => {
                cyc += 13;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x6038A];
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x60389];
                p.r[18] = 0x00000014;
                p.r[19] = 0x0000009F;
                p.r[20] = 0x00000050;
                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[2] = p.r[2] & p.r[3];
                p.r[1] = 0x80180000;
                p.w32_ram(0x60383, p.r[2]);
                let b_taken = (p.r[4] as i32) > 0;
                p.r[5] = p.r[4];
                cur_pc = if b_taken { 0x8012B178 } else { 0x8012B174 };
            }
            0x8012B174 => {
                cyc += 1;
                p.r[5] = 0x00000000;
                cur_pc = 0x8012B178;
            }
            0x8012B178 => {
                cyc += 7;
                p.r[1] = 0x80180000;
                p.w32_ram(0x60383, p.r[5]);
                p.r[4] = 0x00000000;
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[31] = 0x8012B194;
                p.r[6] = p.r[5];
                p.cycles = cyc; p.pc = 0x80145F8C; return;
            }
            0x8012B194 => {
                cyc += 2;
                p.r[31] = 0x8012B19C;
                p.cycles = cyc; p.pc = 0x8012940C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012b19c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8012B19C => {
                cyc += 3;
                p.r[2] = p.r[16] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[5] = 0x0000009F;
                cur_pc = if b_taken { 0x8012B1BC } else { 0x8012B1A8 };
            }
            0x8012B1A8 => {
                cyc += 5;
                p.r[4] = 0x00000006;
                p.r[7] = 0x80180000;
                p.r[7] = 0x80180CF4;
                p.r[6] = 0x00000050;
                cur_pc = 0x8012B1CC;
            }
            0x8012B1BC => {
                cyc += 4;
                p.r[4] = 0x00000006;
                p.r[6] = 0x00000050;
                p.r[7] = 0x800D0000;
                p.r[7] = 0x800CF84C;
                cur_pc = 0x8012B1CC;
            }
            0x8012B1CC => {
                cyc += 2;
                p.r[31] = 0x8012B1D4;
                p.cycles = cyc; p.pc = 0x801136B8; return;
            }
            0x8012B1D4 => {
                cyc += 17;
                p.r[8] = p.r32(p.r[28].wrapping_add(0x000001F4));
                                p.r[3] = p.r32(p.r[8].wrapping_add(0x000000C8));
                p.r[5] = 0x0000001C;
                p.r[4] = p.r16(p.r[3].wrapping_add(0x00000008)) as u32;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[2] = 0x00000063;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0xFFFFFFFF;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x0000000C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8012B218;
                p.r[4] = p.r[8].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012B218 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000001F4));
                p.r[31] = 0x8012B224;
                p.cycles = cyc; p.pc = 0x80160428; return;
            }
            0x8012B224 => {
                cyc += 10;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001F4));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000C8));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8012B24C;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012B24C => {
                cyc += 7;
                p.r[4] = 0x00000000;
                p.r[5] = p.r[19];
                p.r[16] = p.r[18] << 1;
                p.r[7] = 0x800D0000;
                p.r[7] = 0x800CF858;
                p.r[31] = 0x8012B268;
                p.r[6] = p.r[20] | p.r[16];
                p.cycles = cyc; p.pc = 0x801136B8; return;
            }
            0x8012B268 => {
                cyc += 10;
                p.r[17] = 0x80190000;
                p.r[17] = 0x80191074;
                p.r[4] = 0x80191074;
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CF868;
                p.r[6] = p.r[21] << 16;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.r[7] = p.r[22] << 16;
                p.r[31] = 0x8012B290;
                p.r[7] = ((p.r[7] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x801388B8; return;
            }
            0x8012B290 => {
                cyc += 6;
                p.r[4] = 0x00000000;
                p.r[5] = p.r[19];
                p.r[16] = p.r[16].wrapping_add(p.r[18]);
                p.r[6] = p.r[20].wrapping_add(p.r[16]);
                p.r[31] = 0x8012B2A8;
                p.r[7] = p.r[17];
                p.cycles = cyc; p.pc = 0x801136B8; return;
            }
            0x8012B2A8 => {
                cyc += 11;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000040);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012B2D4 => {
                cyc += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB0);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.r[16] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.r[17] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[18]);
                p.r[31] = 0x8012B310;
                p.w16(p.r[29].wrapping_add(0x00000020), p.r[7] as u16);
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x8012B310 => {
                cyc += 3;
                p.r[3] = 0x00000001;
                let b_taken = p.r[2] != p.r[3];
                p.r[20] = 0x00000014;
                cur_pc = if b_taken { 0x8012B330 } else { 0x8012B31C };
            }
            0x8012B31C => {
                cyc += 5;
                p.r[18] = 0x0000004F;
                p.r[19] = 0x0000006E;
                p.r[30] = 0x000000EF;
                p.r[23] = 0x0000006E;
                cur_pc = 0x8012B340;
            }
            0x8012B330 => {
                cyc += 4;
                p.r[18] = 0x0000009F;
                p.r[19] = 0x00000028;
                p.r[30] = 0x0000009F;
                p.r[23] = 0x000000A0;
                cur_pc = 0x8012B340;
            }
            0x8012B340 => {
                cyc += 11;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001F8));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000008));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000018)) as u32;
                p.r[5] = 0x00000002;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000001C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8012B36C;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012B36C => {
                cyc += 11;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x6038A];
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x60389];
                                p.r[3] = ((p.r[2] as i32) >> 31) as u32;
                p.r[2] = p.r[2] & p.r[3];
                p.r[1] = 0x80180000;
                p.w32_ram(0x60383, p.r[2]);
                let b_taken = (p.r[4] as i32) > 0;
                p.r[5] = p.r[4];
                cur_pc = if b_taken { 0x8012B39C } else { 0x8012B398 };
            }
            0x8012B398 => {
                cyc += 1;
                p.r[5] = 0x00000000;
                cur_pc = 0x8012B39C;
            }
            0x8012B39C => {
                cyc += 7;
                p.r[1] = 0x80180000;
                p.w32_ram(0x60383, p.r[5]);
                p.r[4] = 0x00000000;
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[31] = 0x8012B3B8;
                p.r[6] = p.r[5];
                p.cycles = cyc; p.pc = 0x80145F8C; return;
            }
            0x8012B3B8 => {
                cyc += 2;
                p.r[31] = 0x8012B3C0;
                p.cycles = cyc; p.pc = 0x8012940C; return;
            }
            0x8012B3C0 => {
                cyc += 5;
                p.r[2] = p.r[16] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = 0x00000001;
                let b_taken = p.r[2] != p.r[3];
                p.r[5] = p.r[30];
                cur_pc = if b_taken { 0x8012B3FC } else { 0x8012B3D4 };
            }
            0x8012B3D4 => {
                cyc += 6;
                p.r[4] = 0x00000006;
                p.r[5] = p.r[18];
                p.r[7] = 0x80180000;
                p.r[7] = 0x80180CF4;
                p.r[31] = 0x8012B3EC;
                p.r[6] = p.r[19];
                p.cycles = cyc; p.pc = 0x801136B8; return;
            }
            0x8012B3EC => {
                cyc += 4;
                p.r[4] = 0x00000006;
                p.r[5] = p.r[30];
                p.r[6] = p.r[23];
                p.cycles = cyc; p.pc = 0x8012B41C; return;
            }
            0x8012B3FC => {
                cyc += 5;
                p.r[4] = 0x00000006;
                p.r[7] = 0x80180000;
                p.r[7] = 0x80180CF4;
                p.r[31] = 0x8012B410;
                p.r[6] = p.r[23];
                p.cycles = cyc; p.pc = 0x801136B8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012b410(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8012B410 => {
                cyc += 3;
                p.r[4] = 0x00000006;
                p.r[5] = p.r[18];
                p.r[6] = p.r[19];
                cur_pc = 0x8012B41C;
            }
            0x8012B41C => {
                cyc += 4;
                p.r[7] = 0x800D0000;
                p.r[7] = 0x800CF84C;
                p.r[31] = 0x8012B42C;
                p.cycles = cyc; p.pc = 0x801136B8; return;
            }
            0x8012B42C => {
                cyc += 17;
                p.r[8] = p.r32(p.r[28].wrapping_add(0x000001F4));
                                p.r[3] = p.r32(p.r[8].wrapping_add(0x000000C8));
                p.r[5] = 0x0000001C;
                p.r[4] = p.r16(p.r[3].wrapping_add(0x00000008)) as u32;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[2] = 0x00000063;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0xFFFFFFFF;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x0000000C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8012B470;
                p.r[4] = p.r[8].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012B470 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000001F4));
                p.r[31] = 0x8012B47C;
                p.cycles = cyc; p.pc = 0x80160428; return;
            }
            0x8012B47C => {
                cyc += 10;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001F4));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000C8));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8012B4A4;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012B4A4 => {
                cyc += 7;
                p.r[4] = 0x00000000;
                p.r[5] = p.r[18];
                p.r[22] = p.r[20] << 1;
                p.r[7] = 0x800D0000;
                p.r[7] = 0x800CF874;
                p.r[31] = 0x8012B4C0;
                p.r[6] = p.r[19].wrapping_add(p.r[22]);
                p.cycles = cyc; p.pc = 0x801136B8; return;
            }
            0x8012B4C0 => {
                cyc += 41;
                p.r[6] = 0x51EB0000;
                p.r[6] = 0x51EB851F;
                p.r[2] = p.r[17] << 16;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[17], p.r[6]);
                p.r[21] = 0x80190000;
                p.r[21] = 0x80191074;
                p.r[9] = p.hi;
                p.r[3] = ((p.r[9] as i32) >> 5) as u32;
                p.r[9] = p.r16(p.r[29].wrapping_add(0x00000020)) as u32;
                p.r[4] = 0x80191074;
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CF868;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[7] = p.r[9] << 16;
                p.r[16] = ((p.r[7] as i32) >> 16) as u32;
                p.op_mult(p.r[16], p.r[6]);
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[17] = p.r[17].wrapping_sub(p.r[2]);
                p.r[17] = p.r[17] << 16;
                p.r[17] = ((p.r[17] as i32) >> 16) as u32;
                p.r[6] = p.r[17];
                p.r[7] = ((p.r[7] as i32) >> 31) as u32;
                p.r[9] = p.hi;
                p.r[3] = ((p.r[9] as i32) >> 5) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[7]);
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[16] = p.r[16].wrapping_sub(p.r[2]);
                p.r[16] = p.r[16] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.r[31] = 0x8012B564;
                p.r[7] = p.r[16];
                p.cycles = cyc; p.pc = 0x801388B8; return;
            }
            0x8012B564 => {
                cyc += 6;
                p.r[4] = 0x00000000;
                p.r[5] = p.r[18];
                p.r[20] = p.r[22].wrapping_add(p.r[20]);
                p.r[6] = p.r[19].wrapping_add(p.r[20]);
                p.r[31] = 0x8012B57C;
                p.r[7] = p.r[21];
                p.cycles = cyc; p.pc = 0x801136B8; return;
            }
            0x8012B57C => {
                cyc += 8;
                p.r[4] = 0x00000000;
                p.r[19] = p.r[30];
                p.r[5] = p.r[19];
                p.r[18] = p.r[23];
                p.r[7] = 0x800D0000;
                p.r[7] = 0x800CF874;
                p.r[31] = 0x8012B59C;
                p.r[6] = p.r[18].wrapping_add(p.r[22]);
                p.cycles = cyc; p.pc = 0x801136B8; return;
            }
            0x8012B59C => {
                cyc += 6;
                p.r[4] = p.r[21];
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CF868;
                p.r[6] = p.r[16];
                p.r[31] = 0x8012B5B4;
                p.r[7] = p.r[17];
                p.cycles = cyc; p.pc = 0x801388B8; return;
            }
            0x8012B5B4 => {
                cyc += 5;
                p.r[4] = 0x00000000;
                p.r[5] = p.r[19];
                p.r[6] = p.r[18].wrapping_add(p.r[20]);
                p.r[31] = 0x8012B5C8;
                p.r[7] = p.r[21];
                p.cycles = cyc; p.pc = 0x801136B8; return;
            }
            0x8012B5C8 => {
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
            0x8012B5FC => {
                cyc += 17;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB8);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[22]);
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[23]);
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000070));
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.r[18] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.r[19] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = p.r[7];
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[21]);
                p.r[31] = 0x8012B640;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.cycles = cyc; p.pc = 0x8012940C; return;
            }
            0x8012B640 => {
                cyc += 17;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001F4));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000C8));
                p.r[5] = 0x0000001C;
                p.r[6] = 0x00000000;
                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000008)) as u32;
                p.r[7] = 0x00000000;
                p.r[21] = 0x00000063;
                p.r[20] = 0xFFFFFFFF;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8012B684;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012B684 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000001F4));
                p.r[31] = 0x8012B690;
                p.cycles = cyc; p.pc = 0x80160428; return;
            }
            0x8012B690 => {
                cyc += 10;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001F4));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000C8));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8012B6B8;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012B6B8 => {
                cyc += 5;
                p.r[4] = p.r[18];
                p.r[5] = p.r[16];
                p.r[6] = p.r[17];
                p.r[31] = 0x8012B6CC;
                p.r[7] = p.r[19];
                p.cycles = cyc; p.pc = 0x801136B8; return;
            }
            0x8012B6CC => {
                cyc += 2;
                let b_taken = p.r[22] == 0u32;
                p.r[4] = 0x0000001E;
                if b_taken { p.cycles = cyc; p.pc = 0x8012B764; return; }
                cur_pc = 0x8012B6D4;
            }
            0x8012B6D4 => {
                cyc += 2;
                p.r[31] = 0x8012B6DC;
                p.r[5] = 0x0000001E;
                p.cycles = cyc; p.pc = 0x801290CC; return;
            }
            0x8012B6DC => {
                cyc += 16;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001F4));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000C8));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000008)) as u32;
                p.r[5] = 0x0000001C;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8012B71C;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012B71C => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000001F4));
                p.r[31] = 0x8012B728;
                p.cycles = cyc; p.pc = 0x80160428; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012b728(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8012B728 => {
                cyc += 10;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001F4));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000C8));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8012B750;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012B750 => {
                cyc += 5;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.r[31] = 0x8012B764;
                p.r[7] = p.r[22];
                p.cycles = cyc; p.pc = 0x801136B8; return;
            }
            0x8012B764 => {
                cyc += 2;
                let b_taken = p.r[23] == 0u32;
                p.r[4] = 0x0000001E;
                cur_pc = if b_taken { 0x8012B7FC } else { 0x8012B76C };
            }
            0x8012B76C => {
                cyc += 2;
                p.r[31] = 0x8012B774;
                p.r[5] = 0x0000001E;
                p.cycles = cyc; p.pc = 0x801290CC; return;
            }
            0x8012B774 => {
                cyc += 16;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001F4));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000C8));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000008)) as u32;
                p.r[5] = 0x0000001C;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8012B7B4;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012B7B4 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000001F4));
                p.r[31] = 0x8012B7C0;
                p.cycles = cyc; p.pc = 0x80160428; return;
            }
            0x8012B7C0 => {
                cyc += 10;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000001F4));
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000C8));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8012B7E8;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012B7E8 => {
                cyc += 5;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x0000006C));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000074));
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000078));
                p.r[31] = 0x8012B7FC;
                p.r[7] = p.r[23];
                p.cycles = cyc; p.pc = 0x801136B8; return;
            }
            0x8012B7FC => {
                cyc += 12;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000040));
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
            0x8012B82C => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x8012B840;
                p.r[16] = p.r[4];
                p.cycles = cyc; p.pc = 0x80150E00; return;
            }
            0x8012B840 => {
                cyc += 3;
                p.r[16] = if (p.r[16] as i32) < 35 { 1 } else { 0 };
                let b_taken = p.r[16] != 0u32;
                p.r[2] = 0x00000000;
                cur_pc = if b_taken { 0x8012B884 } else { 0x8012B84C };
            }
            0x8012B84C => {
                cyc += 4;
                p.r[16] = 0x00000000;
                p.r[4] = 0x0000000A;
                p.r[31] = 0x8012B85C;
                p.r[5] = 0x00000002;
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x8012B85C => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x00000008;
                cur_pc = if b_taken { 0x8012B87C } else { 0x8012B868 };
            }
            0x8012B868 => {
                cyc += 2;
                p.r[31] = 0x8012B870;
                p.r[5] = 0x00000002;
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x8012B870 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16];
                cur_pc = if b_taken { 0x8012B884 } else { 0x8012B87C };
            }
            0x8012B87C => {
                cyc += 2;
                p.r[16] = 0x00000001;
                p.r[2] = 0x00000001;
                cur_pc = 0x8012B884;
            }
            0x8012B884 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012B898 => {
                cyc += 19;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF90);
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[23]);
                p.r[23] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[30]);
                p.r[30] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[20]);
                p.r[20] = p.r[7];
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[19]);
                p.r[19] = 0x00000140;
                p.r[4] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[18]);
                p.r[18] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x0000006C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[16]);
                p.r[31] = 0x8012B8E4;
                p.w8(p.r[29].wrapping_add(0x00000038), p.r[18] as u8);
                p.cycles = cyc; p.pc = 0x8014510C; return;
            }
            0x8012B8E4 => {
                cyc += 4;
                p.r[4] = 0x00000000;
                p.r[22] = 0x00000140;
                p.r[31] = 0x8012B8F4;
                p.r[21] = 0x000000F0;
                p.cycles = cyc; p.pc = 0x801414CC; return;
            }
            0x8012B8F4 => {
                cyc += 2;
                p.r[31] = 0x8012B8FC;
                p.cycles = cyc; p.pc = 0x80121BAC; return;
            }
            0x8012B8FC => {
                cyc += 2;
                let b_taken = p.r[20] == 0u32;
                p.r[5] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8012B9B8; return; }
                cur_pc = 0x8012B904;
            }
            0x8012B904 => {
                cyc += 8;
                p.r[19] = 0x000001E0;
                p.r[16] = 0x80190000;
                p.r[16] = 0x8019122C;
                p.r[4] = 0x8019122C;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000140;
                p.r[31] = 0x8012B924;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.cycles = cyc; p.pc = 0x80143E64; return;
            }
            0x8012B924 => {
                cyc += 7;
                p.r[16] = p.r[16].wrapping_add(0x00000014);
                p.r[4] = p.r[16];
                p.r[5] = 0x000001E0;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000140;
                p.r[31] = 0x8012B940;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.cycles = cyc; p.pc = 0x80143E64; return;
            }
            0x8012B940 => {
                cyc += 6;
                p.r[1] = 0x80190000;
                p.w8_ram(0x6448F, 8, 0u32 as u8);
                p.r[1] = 0x80190000;
                p.w8_ram(0x64494, 8, p.r[18] as u8);
                p.r[31] = 0x8012B958;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80141BA0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012b958(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8012B958 => {
                cyc += 9;
                p.r[16] = 0x80190000;
                p.r[16] = 0x80190FBC;
                p.r[4] = 0x80190FBC;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[7] = 0x000001E0;
                p.r[17] = 0x00000100;
                p.r[31] = 0x8012B97C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.cycles = cyc; p.pc = 0x80143DA4; return;
            }
            0x8012B97C => {
                cyc += 7;
                p.r[16] = p.r[16].wrapping_add(0x0000005C);
                p.r[4] = p.r[16];
                p.r[5] = 0x000001E0;
                p.r[6] = 0x00000000;
                p.r[7] = 0x000001E0;
                p.r[31] = 0x8012B998;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.cycles = cyc; p.pc = 0x80143DA4; return;
            }
            0x8012B998 => {
                cyc += 6;
                p.r[1] = 0x80190000;
                p.w8_ram(0x643F5, 0, p.r[18] as u8);
                p.r[1] = 0x80190000;
                p.w8_ram(0x6440C, 0, p.r[18] as u8);
                p.r[31] = 0x8012B9B0;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80141AA4; return;
            }
            0x8012B9B0 => {
                cyc += 2;
                p.r[4] = p.r[23];
                cur_pc = 0x8012B9F0;
            }
            0x8012B9B8 => {
                cyc += 7;
                p.r[16] = 0x80190000;
                p.r[16] = 0x8019122C;
                p.r[4] = 0x8019122C;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000140;
                p.r[31] = 0x8012B9D4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.cycles = cyc; p.pc = 0x80143E64; return;
            }
            0x8012B9D4 => {
                cyc += 6;
                p.r[4] = p.r[16].wrapping_add(0x00000014);
                p.r[5] = 0x00000140;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000140;
                p.r[31] = 0x8012B9EC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.cycles = cyc; p.pc = 0x80143E64; return;
            }
            0x8012B9EC => {
                cyc += 1;
                p.r[4] = p.r[23];
                cur_pc = 0x8012B9F0;
            }
            0x8012B9F0 => {
                cyc += 16;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000080));
                p.r[6] = 0x00000000;
                p.r[7] = p.r[20] & 0xFF;
                p.r[2] = 0x80190000;
                p.r[2] = 0x8019122C;
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r[29].wrapping_add(0x00000038);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[21]);
                p.r[31] = 0x8012BA30;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.cycles = cyc; p.pc = 0x801384C4; return;
            }
            0x8012BA30 => {
                cyc += 4;
                p.r[3] = p.r8(p.r[29].wrapping_add(0x00000038)) as u32;
                                let b_taken = p.r[3] != 0u32;
                p.r[16] = p.r[2];
                cur_pc = if b_taken { 0x8012BAC4 } else { 0x8012BA40 };
            }
            0x8012BA40 => {
                cyc += 2;
                p.r[31] = 0x8012BA48;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801414CC; return;
            }
            0x8012BA48 => {
                cyc += 2;
                p.r[31] = 0x8012BA50;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8014510C; return;
            }
            0x8012BA50 => {
                cyc += 5;
                p.r[5] = p.r[19];
                p.r[6] = 0x00000000;
                p.w16(p.r[29].wrapping_add(0x00000040), 0u32 as u16);
                let b_taken = p.r[20] == 0u32;
                p.w16(p.r[29].wrapping_add(0x00000042), 0u32 as u16);
                cur_pc = if b_taken { 0x8012BA88 } else { 0x8012BA64 };
            }
            0x8012BA64 => {
                cyc += 2;
                let b_taken = (p.r[22] as i32) >= 0;
                p.r[3] = p.r[22];
                cur_pc = if b_taken { 0x8012BA70 } else { 0x8012BA6C };
            }
            0x8012BA6C => {
                cyc += 1;
                p.r[3] = p.r[22].wrapping_add(0x0000000F);
                cur_pc = 0x8012BA70;
            }
            0x8012BA70 => {
                cyc += 6;
                p.r[3] = ((p.r[3] as i32) >> 4) as u32;
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.w16(p.r[29].wrapping_add(0x00000044), p.r[2] as u16);
                cur_pc = 0x8012BA8C;
            }
            0x8012BA88 => {
                cyc += 1;
                p.w16(p.r[29].wrapping_add(0x00000044), p.r[22] as u16);
                cur_pc = 0x8012BA8C;
            }
            0x8012BA8C => {
                cyc += 3;
                p.r[4] = p.r[29].wrapping_add(0x00000040);
                p.r[31] = 0x8012BA98;
                p.w16(p.r[29].wrapping_add(0x00000046), p.r[21] as u16);
                p.cycles = cyc; p.pc = 0x801417BC; return;
            }
            0x8012BA98 => {
                cyc += 2;
                p.r[31] = 0x8012BAA0;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801414CC; return;
            }
            0x8012BAA0 => {
                cyc += 4;
                p.r[4] = 0x80190000;
                p.r[4] = 0x80191240;
                p.r[31] = 0x8012BAB0;
                p.cycles = cyc; p.pc = 0x80141BA0; return;
            }
            0x8012BAB0 => {
                cyc += 5;
                p.r[2] = 0x80190000;
                p.r[2] = 0x80191030;
                p.r[4] = 0x80191018;
                p.r[31] = 0x8012BAC4;
                p.w8_ram(0x6440C, 0, 0u32 as u8);
                p.cycles = cyc; p.pc = 0x80141AA4; return;
            }
            0x8012BAC4 => {
                cyc += 14;
                p.r[2] = p.r[16];
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000006C));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[29] = p.r[29].wrapping_add(0x00000070);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012BAFC => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB0);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[18]);
                p.r[18] = p.r[4];
                p.r[4] = 0x00000001;
                p.r[5] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[17]);
                p.r[31] = 0x8012BB30;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[16]);
                p.cycles = cyc; p.pc = 0x80121D38; return;
            }
            0x8012BB30 => {
                cyc += 2;
                p.r[31] = 0x8012BB38;
                p.cycles = cyc; p.pc = 0x80121550; return;
            }
            0x8012BB38 => {
                cyc += 2;
                p.r[31] = 0x8012BB40;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x8012AA5C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012bb40(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8012BB40 => {
                cyc += 4;
                p.r[4] = 0x80010000;
                p.r[4] = 0x80019C40;
                p.r[31] = 0x8012BB50;
                p.r[5] = p.r[2];
                p.cycles = cyc; p.pc = 0x8014DA30; return;
            }
            0x8012BB50 => {
                cyc += 4;
                p.r[4] = 0x80010000;
                p.r[4] = 0x80019C40;
                p.r[31] = 0x8012BB60;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80121A2C; return;
            }
            0x8012BB60 => {
                cyc += 9;
                p.r[4] = 0x00000000;
                p.r[5] = 0x0000009F;
                p.r[6] = 0x00000028;
                p.r[16] = 0x80180000;
                p.r[16] = 0x80180CFC;
                p.r[7] = 0x80180CFC;
                p.w32(p.r[18].wrapping_add(0x00000020), p.r[2]);
                p.r[31] = 0x8012BB84;
                p.cycles = cyc; p.pc = 0x801136B8; return;
            }
            0x8012BB84 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000004)) as u32;
                p.r[21] = 0x00000000;
                p.r[20] = 0x00000001;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[17] = 0x00000000;
                cur_pc = if b_taken { 0x8012BBE8 } else { 0x8012BB98 };
            }
            0x8012BB98 => {
                cyc += 6;
                p.r[2] = p.r[18].wrapping_add(p.r[17]);
                p.r[5] = p.r8(p.r[2].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r[18];
                p.r[5] = p.r[5] << 24;
                p.r[31] = 0x8012BBB0;
                p.r[5] = ((p.r[5] as i32) >> 24) as u32;
                p.cycles = cyc; p.pc = 0x8012AB78; return;
            }
            0x8012BBB0 => {
                cyc += 4;
                p.r[4] = 0x80010000;
                p.r[4] = 0x80019C40;
                p.r[31] = 0x8012BBC0;
                p.r[5] = p.r[2];
                p.cycles = cyc; p.pc = 0x8014DA30; return;
            }
            0x8012BBC0 => {
                cyc += 4;
                p.r[4] = 0x80010000;
                p.r[4] = 0x80019C40;
                p.r[31] = 0x8012BBD0;
                p.r[5] = p.r[20];
                p.cycles = cyc; p.pc = 0x80121A2C; return;
            }
            0x8012BBD0 => {
                cyc += 6;
                p.w32(p.r[18].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000004)) as u32;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x8012BB98 } else { 0x8012BBE8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8012BBE8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000005)) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[17] = 0x00000000;
                cur_pc = if b_taken { 0x8012BC48 } else { 0x8012BBF8 };
            }
            0x8012BBF8 => {
                cyc += 6;
                p.r[2] = p.r[18].wrapping_add(p.r[17]);
                p.r[5] = p.r8(p.r[2].wrapping_add(0x0000000A)) as u32;
                p.r[4] = p.r[18];
                p.r[5] = p.r[5] << 24;
                p.r[31] = 0x8012BC10;
                p.r[5] = ((p.r[5] as i32) >> 24) as u32;
                p.cycles = cyc; p.pc = 0x8012AB78; return;
            }
            0x8012BC10 => {
                cyc += 4;
                p.r[4] = 0x80010000;
                p.r[4] = 0x80019C40;
                p.r[31] = 0x8012BC20;
                p.r[5] = p.r[2];
                p.cycles = cyc; p.pc = 0x8014DA30; return;
            }
            0x8012BC20 => {
                cyc += 4;
                p.r[4] = 0x80010000;
                p.r[4] = 0x80019C40;
                p.r[31] = 0x8012BC30;
                p.r[5] = p.r[20];
                p.cycles = cyc; p.pc = 0x80121A2C; return;
            }
            0x8012BC30 => {
                cyc += 6;
                p.w32(p.r[18].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000005)) as u32;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x8012BBF8 } else { 0x8012BC48 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8012BC48 => {
                cyc += 3;
                p.r[4] = 0x00000000;
                p.r[31] = 0x8012BC54;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80121D38; return;
            }
            0x8012BC54 => {
                cyc += 2;
                p.r[31] = 0x8012BC5C;
                p.r[4] = p.r[18];
                p.cycles = cyc; p.pc = 0x8012A998; return;
            }
            0x8012BC5C => {
                cyc += 4;
                p.r[4] = 0x80010000;
                p.r[4] = 0x80019C40;
                p.r[31] = 0x8012BC6C;
                p.r[5] = p.r[2];
                p.cycles = cyc; p.pc = 0x8014DA30; return;
            }
            0x8012BC6C => {
                cyc += 3;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000020));
                p.r[31] = 0x8012BC78;
                p.r[19] = p.r[2];
                p.cycles = cyc; p.pc = 0x80128CE4; return;
            }
            0x8012BC78 => {
                cyc += 5;
                p.r[4] = 0x00000000;
                p.r[5] = 0x0000009F;
                p.r[6] = 0x00000028;
                p.r[31] = 0x8012BC8C;
                p.r[7] = p.r[16];
                p.cycles = cyc; p.pc = 0x801136B8; return;
            }
            0x8012BC8C => {
                cyc += 5;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000004)) as u32;
                p.r[21] = p.r[21].wrapping_add(p.r[19]);
                p.r[20] = 0x00000001;
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[17] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8012BCF8; return; }
                cur_pc = 0x8012BCA0;
            }
            0x8012BCA0 => {
                cyc += 2;
                p.r[22] = 0x80010000;
                p.r[22] = 0x80019C40;
                cur_pc = 0x8012BCA8;
            }
            0x8012BCA8 => {
                cyc += 6;
                p.r[2] = p.r[18].wrapping_add(p.r[17]);
                p.r[5] = p.r8(p.r[2].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r[18];
                p.r[5] = p.r[5] << 24;
                p.r[31] = 0x8012BCC0;
                p.r[5] = ((p.r[5] as i32) >> 24) as u32;
                p.cycles = cyc; p.pc = 0x8012AB20; return;
            }
            0x8012BCC0 => {
                cyc += 4;
                p.r[16] = p.r[21].wrapping_add(p.r[22]);
                p.r[4] = p.r[16];
                p.r[31] = 0x8012BCD0;
                p.r[5] = p.r[2];
                p.cycles = cyc; p.pc = 0x8014DA30; return;
            }
            0x8012BCD0 => {
                cyc += 4;
                p.r[19] = p.r[2];
                p.r[4] = p.r[16];
                p.r[31] = 0x8012BCE0;
                p.r[5] = p.r[20];
                p.cycles = cyc; p.pc = 0x80120EF4; return;
            }
            0x8012BCE0 => {
                cyc += 6;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000004)) as u32;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[21] = p.r[21].wrapping_add(p.r[19]);
                if !b_taken { p.cycles = cyc; p.pc = 0x8012BCF8; return; }
                cur_pc = 0x8012BCA8;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012bcf8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8012BCF8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000005)) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[17] = 0x00000000;
                cur_pc = if b_taken { 0x8012BD60 } else { 0x8012BD08 };
            }
            0x8012BD08 => {
                cyc += 2;
                p.r[22] = 0x80010000;
                p.r[22] = 0x80019C40;
                cur_pc = 0x8012BD10;
            }
            0x8012BD10 => {
                cyc += 6;
                p.r[2] = p.r[18].wrapping_add(p.r[17]);
                p.r[5] = p.r8(p.r[2].wrapping_add(0x0000000A)) as u32;
                p.r[4] = p.r[18];
                p.r[5] = p.r[5] << 24;
                p.r[31] = 0x8012BD28;
                p.r[5] = ((p.r[5] as i32) >> 24) as u32;
                p.cycles = cyc; p.pc = 0x8012AB20; return;
            }
            0x8012BD28 => {
                cyc += 4;
                p.r[16] = p.r[21].wrapping_add(p.r[22]);
                p.r[4] = p.r[16];
                p.r[31] = 0x8012BD38;
                p.r[5] = p.r[2];
                p.cycles = cyc; p.pc = 0x8014DA30; return;
            }
            0x8012BD38 => {
                cyc += 4;
                p.r[19] = p.r[2];
                p.r[4] = p.r[16];
                p.r[31] = 0x8012BD48;
                p.r[5] = p.r[20];
                p.cycles = cyc; p.pc = 0x80120EF4; return;
            }
            0x8012BD48 => {
                cyc += 6;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000005)) as u32;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[21] = p.r[21].wrapping_add(p.r[19]);
                cur_pc = if b_taken { 0x8012BD10 } else { 0x8012BD60 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8012BD60 => {
                cyc += 2;
                p.r[31] = 0x8012BD68;
                p.cycles = cyc; p.pc = 0x801215EC; return;
            }
            0x8012BD68 => {
                cyc += 11;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[29] = p.r[29].wrapping_add(0x00000050);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012BD94 => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000018));
                p.r[31] = 0x8012BDB4;
                p.cycles = cyc; p.pc = 0x8011995C; return;
            }
            0x8012BDB4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000004)) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[16] = 0x00000000;
                cur_pc = if b_taken { 0x8012BDFC } else { 0x8012BDC4 };
            }
            0x8012BDC4 => {
                cyc += 1;
                p.r[2] = p.r[17].wrapping_add(p.r[16]);
                cur_pc = 0x8012BDC8;
            }
            0x8012BDC8 => {
                cyc += 5;
                p.r[5] = p.r8(p.r[2].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r[17];
                p.r[5] = p.r[5] << 24;
                p.r[31] = 0x8012BDDC;
                p.r[5] = ((p.r[5] as i32) >> 24) as u32;
                p.cycles = cyc; p.pc = 0x8012B044; return;
            }
            0x8012BDDC => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x8012BDE8;
                p.r[5] = p.r[2];
                p.cycles = cyc; p.pc = 0x8011A29C; return;
            }
            0x8012BDE8 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[17].wrapping_add(p.r[16]);
                cur_pc = if b_taken { 0x8012BDC8 } else { 0x8012BDFC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8012BDFC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000005)) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[16] = 0x00000000;
                cur_pc = if b_taken { 0x8012BE44 } else { 0x8012BE0C };
            }
            0x8012BE0C => {
                cyc += 1;
                p.r[2] = p.r[17].wrapping_add(p.r[16]);
                cur_pc = 0x8012BE10;
            }
            0x8012BE10 => {
                cyc += 5;
                p.r[5] = p.r8(p.r[2].wrapping_add(0x0000000A)) as u32;
                p.r[4] = p.r[17];
                p.r[5] = p.r[5] << 24;
                p.r[31] = 0x8012BE24;
                p.r[5] = ((p.r[5] as i32) >> 24) as u32;
                p.cycles = cyc; p.pc = 0x8012B044; return;
            }
            0x8012BE24 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x8012BE30;
                p.r[5] = p.r[2];
                p.cycles = cyc; p.pc = 0x8011A54C; return;
            }
            0x8012BE30 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000005)) as u32;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[17].wrapping_add(p.r[16]);
                cur_pc = if b_taken { 0x8012BE10 } else { 0x8012BE44 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8012BE44 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012BE5C => {
                cyc += 18;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF90);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[20]);
                p.r[20] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[18]);
                p.r[18] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[23]);
                p.r[23] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x0000006C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[16]);
                p.w16(p.r[29].wrapping_add(0x00000038), 0u32 as u16);
                p.w16(p.r[29].wrapping_add(0x00000040), 0u32 as u16);
                p.r[4] = 0x00000006;
                cur_pc = 0x8012BEA4;
            }
            0x8012BEA4 => {
                cyc += 2;
                p.r[31] = 0x8012BEAC;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80150CFC; return;
            }
            0x8012BEAC => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8012BEC8; return; }
                cur_pc = 0x8012BEB8;
            }
            0x8012BEB8 => {
                cyc += 2;
                p.r[31] = 0x8012BEC0;
                p.cycles = cyc; p.pc = 0x80150E00; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012bec0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8012BEC0 => {
                cyc += 2;
                p.r[4] = 0x00000006;
                p.cycles = cyc; p.pc = 0x8012BEA4; return;
            }
            0x8012BEC8 => {
                cyc += 2;
                p.r[31] = 0x8012BED0;
                p.cycles = cyc; p.pc = 0x80113F30; return;
            }
            0x8012BED0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000001D)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8012BF0C } else { 0x8012BEE0 };
            }
            0x8012BEE0 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17]);
                                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8012BF04 } else { 0x8012BEF4 };
            }
            0x8012BEF4 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[17]);
                p.r[2] = 0x00000002;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x8012BF0C } else { 0x8012BF04 };
            }
            0x8012BF04 => {
                cyc += 2;
                p.r[31] = 0x8012BF0C;
                p.cycles = cyc; p.pc = 0x8012A910; return;
            }
            0x8012BF0C => {
                cyc += 2;
                p.r[31] = 0x8012BF14;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801414CC; return;
            }
            0x8012BF14 => {
                cyc += 2;
                p.r[31] = 0x8012BF1C;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8014510C; return;
            }
            0x8012BF1C => {
                cyc += 2;
                p.r[31] = 0x8012BF24;
                p.cycles = cyc; p.pc = 0x80121BAC; return;
            }
            0x8012BF24 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[17]);
                p.r[2] = 0x00000001;
                let b_taken = p.r[3] != p.r[2];
                p.r[4] = 0x00000001;
                cur_pc = if b_taken { 0x8012BFB0 } else { 0x8012BF34 };
            }
            0x8012BF34 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000018));
                                p.r[2] = if (p.r[2] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8012BFB0 } else { 0x8012BF48 };
            }
            0x8012BF48 => {
                cyc += 6;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000008)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFF4);
                p.r[2] = if p.r[2] < 0x00000002 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8012BFB0 } else { 0x8012BF60 };
            }
            0x8012BF60 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000001D)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8012BFB0 } else { 0x8012BF70 };
            }
            0x8012BF70 => {
                cyc += 2;
                p.r[31] = 0x8012BF78;
                p.cycles = cyc; p.pc = 0x801292A4; return;
            }
            0x8012BF78 => {
                cyc += 5;
                p.r[4] = 0x00000005;
                p.r[5] = 0x000000FF;
                p.r[6] = 0x000000A1;
                p.r[31] = 0x8012BF8C;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80114284; return;
            }
            0x8012BF8C => {
                cyc += 6;
                p.r[4] = 0x00000005;
                p.r[5] = 0x0000009F;
                p.r[7] = 0x80190000;
                p.r[7] = 0x80191074;
                p.r[31] = 0x8012BFA4;
                p.r[6] = 0x000000DE;
                p.cycles = cyc; p.pc = 0x801136B8; return;
            }
            0x8012BFA4 => {
                cyc += 2;
                p.r[31] = 0x8012BFAC;
                p.r[4] = 0x00000005;
                p.cycles = cyc; p.pc = 0x801142B0; return;
            }
            0x8012BFAC => {
                cyc += 1;
                p.r[4] = 0x00000001;
                cur_pc = 0x8012BFB0;
            }
            0x8012BFB0 => {
                cyc += 2;
                p.r[31] = 0x8012BFB8;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80121D38; return;
            }
            0x8012BFB8 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[17]);
                p.r[2] = 0x00000004;
                let b_taken = p.r[3] == p.r[2];
                cur_pc = if b_taken { 0x8012BFD8 } else { 0x8012BFC8 };
            }
            0x8012BFC8 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[17]);
                p.r[2] = 0x00000002;
                let b_taken = p.r[3] != p.r[2];
                p.r[4] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x8012C024; return; }
                cur_pc = 0x8012BFD8;
            }
            0x8012BFD8 => {
                cyc += 2;
                p.r[31] = 0x8012BFE0;
                p.r[16] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x8012BFE0 => {
                cyc += 3;
                p.r[3] = 0x00000002;
                let b_taken = p.r[2] == p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x8012C014; return; }
                cur_pc = 0x8012BFEC;
            }
            0x8012BFEC => {
                cyc += 2;
                p.r[31] = 0x8012BFF4;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012bff4(p: &mut Psx) {
    match p.pc {
            0x8012BFF4 => {
                p.cycles += 3;
                p.r[3] = 0x00000003;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x8012C014 } else { 0x8012C000 }; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

