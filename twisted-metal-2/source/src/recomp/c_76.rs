// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x80149B14 {
        if v_pc >= 0x80148BEC && v_pc <= 0x80148DF0 { f_80148bec(p); return; }
        if v_pc >= 0x80148DF4 && v_pc <= 0x80148F98 { f_80148df4(p); return; }
        if v_pc >= 0x80148F9C && v_pc <= 0x801490E8 { f_80148f9c(p); return; }
        if v_pc >= 0x80149100 && v_pc <= 0x80149288 { f_80149100(p); return; }
        if v_pc >= 0x80149298 && v_pc <= 0x801493F0 { f_80149298(p); return; }
        if v_pc >= 0x80149404 && v_pc <= 0x801495F8 { f_80149404(p); return; }
        if v_pc >= 0x80149604 && v_pc <= 0x801497C4 { f_80149604(p); return; }
        if v_pc >= 0x80149864 && v_pc <= 0x80149A54 { f_80149864(p); return; }
    } else {
        if v_pc >= 0x80149B14 && v_pc <= 0x80149D50 { f_80149b14(p); return; }
        if v_pc >= 0x80149D60 && v_pc <= 0x80149FC4 { f_80149d60(p); return; }
        if v_pc >= 0x80149FD8 && v_pc <= 0x8014A25C { f_80149fd8(p); return; }
        if v_pc >= 0x8014A274 && v_pc <= 0x8014A408 { f_8014a274(p); return; }
        if v_pc >= 0x8014A418 && v_pc <= 0x8014A558 { f_8014a418(p); return; }
        if v_pc >= 0x8014A55C && v_pc <= 0x8014A64C { f_8014a55c(p); return; }
        if v_pc >= 0x8014A654 && v_pc <= 0x8014A718 { f_8014a654(p); return; }
        if v_pc >= 0x8014A720 && v_pc <= 0x8014A7B8 { f_8014a720(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_80148bec(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80148BEC => {
                p.cycles += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000000C));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[16].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80148D68 } else { 0x80148C28 };
            }
            0x80148C28 => {
                p.cycles += 12;
                p.w32(p.r[16].wrapping_add(0x0000000C), 0u32);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000010));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80148C7C } else { 0x80148C58 };
            }
            0x80148C58 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000010));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80148C7C } else { 0x80148C70 };
            }
            0x80148C70 => {
                p.cycles += 3;
                p.w32(p.r[16].wrapping_add(0x00000000), 0u32);
                p.pc = 0x80148D3C;
            }
            0x80148C7C => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000010));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0u32 | 0x8000;
                p.pc = if b_taken { 0x80148CB0 } else { 0x80148C94 };
            }
            0x80148C94 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                p.r[2] = p.r[2] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.w16(p.r[2].wrapping_add(0x00000024), p.r[3] as u16);
                p.pc = 0x80148D3C;
            }
            0x80148CB0 => {
                p.cycles += 8;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000010));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFE);
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x80148D00 } else { 0x80148CD0 };
            }
            0x80148CD0 => {
                p.cycles += 12;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[3] = p.r[3] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[16]);
                p.r[2] = 0u32 | 0x8000;
                p.w16(p.r[3].wrapping_add(0x00000024), p.r[2] as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[2] = p.r[2] << 1;
                p.pc = 0x80148D34;
            }
            0x80148D00 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000010));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80148D3C } else { 0x80148D18 };
            }
            0x80148D18 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[2] = p.r[2] << 1;
                p.pc = 0x80148D34;
            }
            0x80148D34 => {
                p.cycles += 2;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.w16(p.r[2].wrapping_add(0x00000024), 0u32 as u16);
                p.pc = 0x80148D3C;
            }
            0x80148D3C => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.r[5] = p.r32(p.r[2].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[7] = p.r32(p.r[2].wrapping_add(0x00000010));
                p.r[31] = 0x80148D58;
                p.r[4] = p.r[16].wrapping_add(0x00000024);
                p.pc = 0x8014DCEC;
                return;
            }
            0x80148D58 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000018));
                                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.w32(p.r[16].wrapping_add(0x00000018), p.r[2]);
                p.pc = 0x80148D68;
            }
            0x80148D68 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80148D7C => {
                p.cycles += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000000C));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80148E24 } else { 0x80148D94 };
                if b_taken { return; }
            }
            0x80148D94 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000014));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80148E08 } else { 0x80148DA4 };
                if b_taken { return; }
            }
            0x80148DA4 => {
                p.cycles += 1;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x80148DA8;
            }
            0x80148DA8 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x0000001C));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80148DF0 } else { 0x80148DC0 };
            }
            0x80148DC0 => {
                p.cycles += 12;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                                p.r[2] = p.r[2] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w16(p.r[2].wrapping_add(0x00000024), 0u32 as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[4].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.pc = 0x80148DF4;
                return;
            }
            0x80148DF0 => {
                p.cycles += 1;
                p.w32(p.r[4].wrapping_add(0x0000000C), p.r[6]);
                p.pc = 0x80148DF4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80148df4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80148DF4 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000014));
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80148DA8 } else { 0x80148E08 };
                if b_taken { return; }
            }
            0x80148E08 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x80148EAC } else { 0x80148E18 };
            }
            0x80148E18 => {
                p.cycles += 3;
                p.w32(p.r[4].wrapping_add(0x00000004), 0u32);
                p.pc = 0x80148EAC;
            }
            0x80148E24 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[2] = 0u32 | 0x2;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x80148EC8 } else { 0x80148E34 };
            }
            0x80148E34 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000014));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80148EAC } else { 0x80148E44 };
            }
            0x80148E44 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x0000001C));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80148E94 } else { 0x80148E5C };
            }
            0x80148E5C => {
                p.cycles += 14;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                                p.r[2] = p.r[2] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[3] = p.r16(p.r[2].wrapping_add(0x00000224)) as u32;
                                p.w16(p.r[2].wrapping_add(0x00000024), p.r[3] as u16);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[4].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.pc = 0x80148E98;
            }
            0x80148E94 => {
                p.cycles += 1;
                p.w32(p.r[4].wrapping_add(0x00000000), 0u32);
                p.pc = 0x80148E98;
            }
            0x80148E98 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000014));
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80148E44 } else { 0x80148EAC };
                if p.cycles >= p.next_event { return; }
            }
            0x80148EAC => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000020));
                                p.r[5] = p.r32(p.r[2].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[7] = p.r32(p.r[2].wrapping_add(0x00000010));
                p.r[31] = 0x80148EC8;
                p.r[4] = p.r[4].wrapping_add(0x00000024);
                p.pc = 0x8014DCEC;
                return;
            }
            0x80148EC8 => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80148ED8 => {
                p.cycles += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000000C));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[16].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000014));
                                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80149004 } else { 0x80148F14 };
                if b_taken { return; }
            }
            0x80148F14 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000018));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80148F88 } else { 0x80148F24 };
            }
            0x80148F24 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80148F5C } else { 0x80148F34 };
            }
            0x80148F34 => {
                p.cycles += 1;
                p.r[3] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80148F38;
            }
            0x80148F38 => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000024)) as u32;
                                p.w16(p.r[3].wrapping_add(0x00000226), p.r[2] as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000002);
                p.pc = if b_taken { 0x80148F38 } else { 0x80148F58 };
                if p.cycles >= p.next_event { return; }
            }
            0x80148F58 => {
                p.cycles += 1;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.pc = 0x80148F5C;
            }
            0x80148F5C => {
                p.cycles += 11;
                                p.r[2] = p.r[2] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[3] = p.r16(p.r[2].wrapping_add(0x00000024)) as u32;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.w16(p.r[16].wrapping_add(0x00000224), p.r[3] as u16);
                p.r[5] = p.r32(p.r[2].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[7] = p.r32(p.r[2].wrapping_add(0x00000010));
                p.r[4] = p.r[16].wrapping_add(0x00000224);
                p.pc = 0x80148FE8;
                return;
            }
            0x80148F88 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80148FC0 } else { 0x80148F98 };
                if b_taken { return; }
            }
            0x80148F98 => {
                p.cycles += 1;
                p.r[3] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80148F9C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80148f9c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80148F9C => {
                p.cycles += 8;
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000224)) as u32;
                                p.w16(p.r[3].wrapping_add(0x00000026), p.r[2] as u16);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000002);
                p.pc = if b_taken { 0x80148F9C } else { 0x80148FBC };
                if p.cycles >= p.next_event { return; }
            }
            0x80148FBC => {
                p.cycles += 1;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.pc = 0x80148FC0;
            }
            0x80148FC0 => {
                p.cycles += 10;
                                p.r[2] = p.r[2] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[16]);
                p.r[3] = p.r16(p.r[2].wrapping_add(0x00000224)) as u32;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.w16(p.r[16].wrapping_add(0x00000024), p.r[3] as u16);
                p.r[5] = p.r32(p.r[2].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[7] = p.r32(p.r[2].wrapping_add(0x00000010));
                p.r[4] = p.r[16].wrapping_add(0x00000024);
                p.pc = 0x80148FE8;
            }
            0x80148FE8 => {
                p.cycles += 2;
                p.r[31] = 0x80148FF0;
                p.pc = 0x8014DCEC;
                return;
            }
            0x80148FF0 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000018));
                                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.w32(p.r[16].wrapping_add(0x00000018), p.r[2]);
                p.w32(p.r[16].wrapping_add(0x0000000C), 0u32);
                p.pc = 0x80149004;
            }
            0x80149004 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80149018 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000358));
                                let b_taken = (p.r[2] as i32) < 0;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80149074 } else { 0x80149028 };
            }
            0x80149028 => {
                p.cycles += 2;
                p.r[7] = p.r[2].wrapping_add(0u32);
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = 0x80149030;
            }
            0x80149030 => {
                p.cycles += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x00007E58)) as u32;
                                let b_taken = p.r[2] != p.r[4];
                p.pc = if b_taken { 0x80149060 } else { 0x80149048 };
            }
            0x80149048 => {
                p.cycles += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x00007E5A)) as u32;
                                let b_taken = p.r[2] == p.r[5];
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x801490A8 } else { 0x80149060 };
            }
            0x80149060 => {
                p.cycles += 4;
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.r[2] = if (p.r[7] as i32) < (p.r[6] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000014);
                p.pc = if b_taken { 0x80149030 } else { 0x80149070 };
                if p.cycles >= p.next_event { return; }
            }
            0x80149070 => {
                p.cycles += 1;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000358));
                p.pc = 0x80149074;
            }
            0x80149074 => {
                p.cycles += 6;
                                p.r[3] = p.r[2].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 20 { 1 } else { 0 };
                p.w32(p.r[28].wrapping_add(0x00000358), p.r[3]);
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[3] << 2;
                p.pc = if b_taken { 0x80149094 } else { 0x8014908C };
            }
            0x8014908C => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x801490A8;
            }
            0x80149094 => {
                p.cycles += 5;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x80190000;
                p.r[3] = p.r[3].wrapping_add(0x00007E58);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.pc = 0x801490A8;
            }
            0x801490A8 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801490B0 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000358));
                                let b_taken = (p.r[2] as i32) < 0;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x80149114 } else { 0x801490C0 };
                if b_taken { return; }
            }
            0x801490C0 => {
                p.cycles += 4;
                p.r[8] = p.r[2].wrapping_add(0u32);
                p.r[6] = 0x80190000;
                p.r[6] = p.r[6].wrapping_add(0x00007E58);
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = 0x801490D0;
            }
            0x801490D0 => {
                p.cycles += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x00007E58)) as u32;
                                let b_taken = p.r[2] != p.r[4];
                p.pc = if b_taken { 0x80149100 } else { 0x801490E8 };
                if b_taken { return; }
            }
            0x801490E8 => {
                p.cycles += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x00007E5A)) as u32;
                                let b_taken = p.r[2] == p.r[5];
                p.r[2] = p.r[6].wrapping_add(0u32);
                p.pc = if b_taken { 0x80149118 } else { 0x80149100 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80149100(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80149100 => {
                p.cycles += 5;
                p.r[6] = p.r[6].wrapping_add(0x00000014);
                p.r[7] = p.r[7].wrapping_add(0x00000001);
                p.r[2] = if (p.r[8] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000014);
                p.pc = if b_taken { 0x801490D0 } else { 0x80149114 };
                if b_taken { return; }
            }
            0x80149114 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x80149118;
            }
            0x80149118 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80149120 => {
                p.cycles += 4;
                p.r[7] = 0u32.wrapping_add(0u32);
                p.r[8] = 0x80190000;
                p.r[8] = p.r[8].wrapping_add(0x00007FE8);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x80149130;
            }
            0x80149130 => {
                p.cycles += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[6]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00007FE8));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80149180 } else { 0x80149148 };
            }
            0x80149148 => {
                p.cycles += 9;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[6]);
                p.r[3] = p.r32(p.r[1].wrapping_add(0xFFFF8008));
                                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000000)) as u32;
                                p.r[2] = p.r[2] & 0xFFFF;
                let b_taken = p.r[2] != p.r[4];
                p.pc = if b_taken { 0x80149180 } else { 0x8014916C };
            }
            0x8014916C => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000002)) as u32;
                                p.r[2] = p.r[2] & 0xFFFF;
                let b_taken = p.r[2] == p.r[5];
                p.r[2] = p.r[8].wrapping_add(0u32);
                p.pc = if b_taken { 0x80149198 } else { 0x80149180 };
            }
            0x80149180 => {
                p.cycles += 5;
                p.r[8] = p.r[8].wrapping_add(0x00000424);
                p.r[7] = p.r[7].wrapping_add(0x00000001);
                p.r[2] = if (p.r[7] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[6] = p.r[6].wrapping_add(0x00000424);
                p.pc = if b_taken { 0x80149130 } else { 0x80149194 };
                if p.cycles >= p.next_event { return; }
            }
            0x80149194 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x80149198;
            }
            0x80149198 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801491A0 => {
                p.cycles += 4;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.r[5] = 0x80190000;
                p.r[5] = p.r[5].wrapping_add(0x00007FE8);
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = 0x801491B0;
            }
            0x801491B0 => {
                p.cycles += 6;
                p.r[1] = 0x80190000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00007FE8));
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[5].wrapping_add(0u32);
                p.pc = if b_taken { 0x801491E0 } else { 0x801491C8 };
            }
            0x801491C8 => {
                p.cycles += 5;
                p.r[5] = p.r[5].wrapping_add(0x00000424);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000424);
                p.pc = if b_taken { 0x801491B0 } else { 0x801491DC };
                if p.cycles >= p.next_event { return; }
            }
            0x801491DC => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x801491E0;
            }
            0x801491E0 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801491E8 => {
                p.cycles += 32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFA8);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[17]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000010));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000010));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[20] = p.r[5].wrapping_add(0u32);
                p.r[19] = p.r[6].wrapping_add(0u32);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000001C));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000B0));
                p.r[18] = p.r[29].wrapping_add(0x00000030);
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[31] = 0x80149268;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[2]);
                p.pc = 0x80149344;
                return;
            }
            0x80149268 => {
                p.cycles += 3;
                p.w32(p.r[16].wrapping_add(0x00000124), p.r[2]);
                let b_taken = p.r[19] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x80149278 } else { 0x80149274 };
            }
            0x80149274 => {
                p.cycles += 1;
                p.w32(p.r[16].wrapping_add(0x00000124), p.r[2]);
                p.pc = 0x80149278;
            }
            0x80149278 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000124));
                                let b_taken = p.r[2] == 0u32;
                p.r[17] = p.r[16].wrapping_add(0x00000080);
                p.pc = if b_taken { 0x80149320 } else { 0x80149288 };
                if b_taken { return; }
            }
            0x80149288 => {
                p.cycles += 4;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[31] = 0x80149298;
                p.r[6] = p.r[16].wrapping_add(0x00000014);
                p.pc = 0x80153FE4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80149298(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80149298 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x801492A4;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x80140984;
                return;
            }
            0x801492A4 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[31] = 0x801492B0;
                p.r[4] = p.r[4].wrapping_add(0x00000020);
                p.pc = 0x80140410;
                return;
            }
            0x801492B0 => {
                p.cycles += 3;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x801492BC;
                p.r[5] = p.r[16].wrapping_add(0x00000020);
                p.pc = 0x80149970;
                return;
            }
            0x801492BC => {
                p.cycles += 2;
                let b_taken = p.r[19] == 0u32;
                p.pc = if b_taken { 0x801492F4 } else { 0x801492C4 };
            }
            0x801492C4 => {
                p.cycles += 2;
                p.r[31] = 0x801492CC;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80140410;
                return;
            }
            0x801492CC => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[5] = p.r[16].wrapping_add(0x00000040);
                p.r[31] = 0x801492DC;
                p.r[4] = p.r[4].wrapping_add(0x00000040);
                p.pc = 0x80149970;
                return;
            }
            0x801492DC => {
                p.cycles += 2;
                p.r[31] = 0x801492E4;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = 0x80140410;
                return;
            }
            0x801492E4 => {
                p.cycles += 4;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[5] = p.r[16].wrapping_add(0x00000060);
                p.r[31] = 0x801492F4;
                p.r[4] = p.r[4].wrapping_add(0x00000060);
                p.pc = 0x80149970;
                return;
            }
            0x801492F4 => {
                p.cycles += 3;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x80149300;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x80140984;
                return;
            }
            0x80149300 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000010));
                                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000004));
                p.r[31] = 0x80149314;
                p.r[4] = p.r[4].wrapping_add(0x0000002C);
                p.pc = 0x80140410;
                return;
            }
            0x80149314 => {
                p.cycles += 3;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x80149320;
                p.r[5] = p.r[20].wrapping_add(0u32);
                p.pc = 0x80149970;
                return;
            }
            0x80149320 => {
                p.cycles += 9;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[29] = p.r[29].wrapping_add(0x00000058);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80149344 => {
                p.cycles += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000011C));
                                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[3] = 0u32 | 0x1;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                p.r[18] = p.r[5].wrapping_add(0u32);
                p.pc = if b_taken { 0x80149418 } else { 0x80149378 };
                if b_taken { return; }
            }
            0x80149378 => {
                p.cycles += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000015)) as u32;
                                p.r[2] = p.r[2] & 0x4;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8014941C } else { 0x8014938C };
                if b_taken { return; }
            }
            0x8014938C => {
                p.cycles += 5;
                p.r[16] = p.r32(p.r[4].wrapping_add(0x00000010));
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000010));
                p.r[6] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x801493A0;
                p.r[4] = p.r[4].wrapping_add(0x00000040);
                p.pc = 0x80154118;
                return;
            }
            0x801493A0 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[16] = 0u32.wrapping_sub(p.r[16]);
                p.r[2] = if (p.r[2] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8014941C } else { 0x801493B4 };
                if b_taken { return; }
            }
            0x801493B4 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000014));
                                p.r[2] = if (p.r[2] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8014941C } else { 0x801493C8 };
                if b_taken { return; }
            }
            0x801493C8 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[2] = if (p.r[2] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8014941C } else { 0x801493DC };
                if b_taken { return; }
            }
            0x801493DC => {
                p.cycles += 5;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000010));
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[6] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x801493F0;
                p.r[4] = p.r[4].wrapping_add(0x00000060);
                p.pc = 0x80154118;
                return;
            }
            0x801493F0 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000010));
                                p.r[2] = if (p.r[2] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8014941C } else { 0x80149404 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80149404(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80149404 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000014));
                                p.r[2] = if (p.r[2] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8014941C } else { 0x80149418 };
            }
            0x80149418 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x1;
                p.pc = 0x8014941C;
            }
            0x8014941C => {
                p.cycles += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80149438 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000035C));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80149444 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000035C));
                p.w32(p.r[28].wrapping_add(0x0000035C), p.r[4]);
                p.w32(p.r[4].wrapping_add(0x00000120), p.r[2]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80149458 => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.r[4] = p.r[16].wrapping_add(0x00000080);
                p.r[5] = 0x80180000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFE89C);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x8014947C;
                p.r[6] = 0u32 | 0x20;
                p.pc = 0x80138878;
                return;
            }
            0x8014947C => {
                p.cycles += 5;
                p.r[4] = p.r[16].wrapping_add(0x00000020);
                p.r[5] = 0x80180000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFE89C);
                p.r[31] = 0x80149490;
                p.r[6] = 0u32 | 0x20;
                p.pc = 0x80138878;
                return;
            }
            0x80149490 => {
                p.cycles += 33;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000006FC));
                p.r[4] = 0u32.wrapping_add(0u32);
                p.w16(p.r[16].wrapping_add(0x000000A0), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x000000A2), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x000000A4), 0u32 as u16);
                p.w32(p.r[16].wrapping_add(0x000000A8), 0u32);
                p.w32(p.r[16].wrapping_add(0x000000AC), 0u32);
                p.w32(p.r[16].wrapping_add(0x000000B0), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000018), 0u32);
                p.w32(p.r[16].wrapping_add(0x0000001C), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000094), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000098), 0u32);
                p.w32(p.r[16].wrapping_add(0x0000009C), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000034), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000038), 0u32);
                p.w32(p.r[16].wrapping_add(0x0000003C), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000054), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000058), 0u32);
                p.w32(p.r[16].wrapping_add(0x0000005C), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000074), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000078), 0u32);
                p.w32(p.r[16].wrapping_add(0x0000007C), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0u32 | 0x1;
                p.w32(p.r[16].wrapping_add(0x0000011C), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000000), 0u32);
                p.w32(p.r[16].wrapping_add(0x0000000C), p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000118), 0u32);
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.w32(p.r[16].wrapping_add(0x00000120), 0u32);
                p.r[31] = 0x80149514;
                p.pc = 0x80153E3C;
                return;
            }
            0x80149514 => {
                p.cycles += 6;
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014952C => {
                p.cycles += 6;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x00000708));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[2] = if (p.r[5] as i32) < 128 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = if b_taken { 0x8014955C } else { 0x80149544 };
            }
            0x80149544 => {
                p.cycles += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = p.r[4].wrapping_add(0x00000E4C);
                p.r[31] = 0x80149554;
                p.pc = 0x801388A8;
                return;
            }
            0x80149554 => {
                p.cycles += 2;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x80149594;
            }
            0x8014955C => {
                p.cycles += 10;
                p.r[16] = p.r[5] << 3;
                p.r[16] = p.r[16].wrapping_add(p.r[5]);
                p.r[16] = p.r[16] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[5]);
                p.r[16] = p.r[16] << 3;
                p.r[2] = 0x801A0000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFA950);
                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.r[31] = 0x80149584;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80149458;
                return;
            }
            0x80149584 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000708));
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x00000708), p.r[3]);
                p.pc = 0x80149594;
            }
            0x80149594 => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801495A8 => {
                p.cycles += 3;
                p.w32(p.r[4].wrapping_add(0x0000011C), p.r[5]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801495B4 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x00000704), p.r[4]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801495C0 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x00000708), 0u32);
                p.r[31] = 0x801495D4;
                p.pc = 0x8014952C;
                return;
            }
            0x801495D4 => {
                p.cycles += 9;
                p.r[3] = 0u32 | 0x8;
                p.w32(p.r[28].wrapping_add(0x000006FC), p.r[2]);
                p.w32(p.r[2].wrapping_add(0x00000118), p.r[3]);
                p.w32(p.r[28].wrapping_add(0x0000035C), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000700), 0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x801495F8 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000006FC));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80149604(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80149604 => {
                p.cycles += 4;
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[5]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80149614 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000700));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.pc = if b_taken { 0x8014963C } else { 0x8014962C };
            }
            0x8014962C => {
                p.cycles += 2;
                p.r[31] = 0x80149634;
                p.pc = 0x8014952C;
                return;
            }
            0x80149634 => {
                p.cycles += 2;
                p.w32(p.r[28].wrapping_add(0x00000700), p.r[2]);
                p.w32(p.r[2].wrapping_add(0x0000011C), p.r[16]);
                p.pc = 0x8014963C;
            }
            0x8014963C => {
                p.cycles += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80149650 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000700));
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014965C => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[31] = 0x8014967C;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.pc = 0x801495F8;
                return;
            }
            0x8014967C => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80149688;
                p.r[18] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80156694;
                return;
            }
            0x80149688 => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80149694;
                p.r[17] = p.r[2].wrapping_add(0u32);
                p.pc = 0x801566B0;
                return;
            }
            0x80149694 => {
                p.cycles += 5;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x801496A8;
                p.r[6] = p.r[19].wrapping_add(0u32);
                p.pc = 0x8015424C;
                return;
            }
            0x801496A8 => {
                p.cycles += 2;
                p.r[31] = 0x801496B0;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.pc = 0x80140410;
                return;
            }
            0x801496B0 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000004));
                p.r[31] = 0x801496BC;
                p.r[4] = p.r[4].wrapping_add(0x0000002C);
                p.pc = 0x80140440;
                return;
            }
            0x801496BC => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000004));
                p.r[31] = 0x801496C8;
                p.r[4] = p.r[4].wrapping_add(0x0000000C);
                p.pc = 0x80140470;
                return;
            }
            0x801496C8 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000004));
                                p.r[4] = p.r32(p.r[2].wrapping_add(0x00000000));
                p.r[5] = p.r32(p.r[2].wrapping_add(0x00000004));
                p.r[6] = p.r32(p.r[2].wrapping_add(0x00000008));
                p.r[31] = 0x801496E4;
                p.pc = 0x8014A1A8;
                return;
            }
            0x801496E4 => {
                p.cycles += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80149704 => {
                p.cycles += 48;
                p.r[8] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[9] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[10] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[11] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[12] = p.r32(p.r[4].wrapping_add(0x00000010));
                p.gte.write_ctrl(0, p.r[8]);
                p.gte.write_ctrl(1, p.r[9]);
                p.gte.write_ctrl(2, p.r[10]);
                p.gte.write_ctrl(3, p.r[11]);
                p.gte.write_ctrl(4, p.r[12]);
                p.r[8] = p.r16(p.r[5].wrapping_add(0x00000000)) as u32;
                p.r[9] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[10] = p.r32(p.r[5].wrapping_add(0x0000000C));
                p.r[1] = 0xFFFF0000;
                p.r[9] = p.r[9] & p.r[1];
                p.r[8] = p.r[8] | p.r[9];
                p.gte.write_data(0, p.r[8]);
                p.gte.write_data(1, p.r[10]);
                                p.gte.execute(0x4A486012);
                p.r[8] = p.r16(p.r[5].wrapping_add(0x00000002)) as u32;
                p.r[9] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[10] = (p.r16(p.r[5].wrapping_add(0x0000000E)) as i16 as i32) as u32;
                p.r[9] = p.r[9] << 16;
                p.r[8] = p.r[8] | p.r[9];
                p.r[11] = p.gte.read_data(9);
                p.r[12] = p.gte.read_data(10);
                p.r[13] = p.gte.read_data(11);
                p.gte.write_data(0, p.r[8]);
                p.gte.write_data(1, p.r[10]);
                                p.gte.execute(0x4A486012);
                p.r[8] = p.r16(p.r[5].wrapping_add(0x00000004)) as u32;
                p.r[9] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[10] = p.r32(p.r[5].wrapping_add(0x00000010));
                p.r[1] = 0xFFFF0000;
                p.r[9] = p.r[9] & p.r[1];
                p.r[8] = p.r[8] | p.r[9];
                p.r[14] = p.gte.read_data(9);
                p.r[15] = p.gte.read_data(10);
                p.r[24] = p.gte.read_data(11);
                p.gte.write_data(0, p.r[8]);
                p.gte.write_data(1, p.r[10]);
                                p.gte.execute(0x4A486012);
                p.r[11] = p.r[11] & 0xFFFF;
                p.r[14] = p.r[14] << 16;
                p.r[14] = p.r[14] | p.r[11];
                p.pc = 0x801497C4;
            }
            0x801497C4 => {
                p.cycles += 40;
                p.w32(p.r[6].wrapping_add(0x00000000), p.r[14]);
                p.r[13] = p.r[13] & 0xFFFF;
                p.r[24] = p.r[24] << 16;
                p.r[24] = p.r[24] | p.r[13];
                p.w32(p.r[6].wrapping_add(0x0000000C), p.r[24]);
                p.r[8] = p.gte.read_data(9);
                p.r[9] = p.gte.read_data(10);
                let v_c2 = p.gte.read_data(11); p.w32(p.r[6].wrapping_add(0x00000010), v_c2);
                p.r[13] = p.r16(p.r[5].wrapping_add(0x00000014)) as u32;
                p.r[14] = p.r32(p.r[5].wrapping_add(0x00000018));
                p.r[10] = p.r32(p.r[5].wrapping_add(0x0000001C));
                p.r[14] = p.r[14] << 16;
                p.r[13] = p.r[13] | p.r[14];
                p.gte.write_data(0, p.r[13]);
                p.gte.write_data(1, p.r[10]);
                                p.gte.execute(0x4A486012);
                p.r[12] = p.r[12] << 16;
                p.r[8] = p.r[8] & 0xFFFF;
                p.r[8] = p.r[8] | p.r[12];
                p.w32(p.r[6].wrapping_add(0x00000004), p.r[8]);
                p.r[15] = p.r[15] & 0xFFFF;
                p.r[9] = p.r[9] << 16;
                p.r[9] = p.r[9] | p.r[15];
                p.w32(p.r[6].wrapping_add(0x00000008), p.r[9]);
                p.r[8] = p.gte.read_data(25);
                p.r[9] = p.gte.read_data(26);
                p.r[10] = p.gte.read_data(27);
                p.r[11] = p.r32(p.r[4].wrapping_add(0x00000014));
                p.r[12] = p.r32(p.r[4].wrapping_add(0x00000018));
                p.r[13] = p.r32(p.r[4].wrapping_add(0x0000001C));
                p.r[8] = p.r[8].wrapping_add(p.r[11]);
                p.r[9] = p.r[9].wrapping_add(p.r[12]);
                p.r[10] = p.r[10].wrapping_add(p.r[13]);
                p.w32(p.r[6].wrapping_add(0x00000014), p.r[8]);
                p.w32(p.r[6].wrapping_add(0x00000018), p.r[9]);
                p.w32(p.r[6].wrapping_add(0x0000001C), p.r[10]);
                p.r[2] = p.r[6].wrapping_add(0u32);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80149864(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80149864 => {
                p.cycles += 48;
                p.r[8] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[9] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[10] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[11] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[12] = p.r32(p.r[4].wrapping_add(0x00000010));
                p.gte.write_ctrl(0, p.r[8]);
                p.gte.write_ctrl(1, p.r[9]);
                p.gte.write_ctrl(2, p.r[10]);
                p.gte.write_ctrl(3, p.r[11]);
                p.gte.write_ctrl(4, p.r[12]);
                p.r[8] = p.r16(p.r[5].wrapping_add(0x00000000)) as u32;
                p.r[9] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[10] = p.r32(p.r[5].wrapping_add(0x0000000C));
                p.r[1] = 0xFFFF0000;
                p.r[9] = p.r[9] & p.r[1];
                p.r[8] = p.r[8] | p.r[9];
                p.gte.write_data(0, p.r[8]);
                p.gte.write_data(1, p.r[10]);
                                p.gte.execute(0x4A486012);
                p.r[8] = p.r16(p.r[5].wrapping_add(0x00000002)) as u32;
                p.r[9] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[10] = (p.r16(p.r[5].wrapping_add(0x0000000E)) as i16 as i32) as u32;
                p.r[9] = p.r[9] << 16;
                p.r[8] = p.r[8] | p.r[9];
                p.r[11] = p.gte.read_data(9);
                p.r[12] = p.gte.read_data(10);
                p.r[13] = p.gte.read_data(11);
                p.gte.write_data(0, p.r[8]);
                p.gte.write_data(1, p.r[10]);
                                p.gte.execute(0x4A486012);
                p.r[8] = p.r16(p.r[5].wrapping_add(0x00000004)) as u32;
                p.r[9] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[10] = p.r32(p.r[5].wrapping_add(0x00000010));
                p.r[1] = 0xFFFF0000;
                p.r[9] = p.r[9] & p.r[1];
                p.r[8] = p.r[8] | p.r[9];
                p.r[14] = p.gte.read_data(9);
                p.r[15] = p.gte.read_data(10);
                p.r[24] = p.gte.read_data(11);
                p.gte.write_data(0, p.r[8]);
                p.gte.write_data(1, p.r[10]);
                                p.gte.execute(0x4A486012);
                p.r[11] = p.r[11] & 0xFFFF;
                p.r[14] = p.r[14] << 16;
                p.r[14] = p.r[14] | p.r[11];
                p.pc = 0x80149924;
            }
            0x80149924 => {
                p.cycles += 19;
                p.w32(p.r[6].wrapping_add(0x00000000), p.r[14]);
                p.r[13] = p.r[13] & 0xFFFF;
                p.r[24] = p.r[24] << 16;
                p.r[24] = p.r[24] | p.r[13];
                p.w32(p.r[6].wrapping_add(0x0000000C), p.r[24]);
                p.r[8] = p.gte.read_data(9);
                p.r[9] = p.gte.read_data(10);
                p.r[8] = p.r[8] & 0xFFFF;
                p.r[12] = p.r[12] << 16;
                p.r[8] = p.r[8] | p.r[12];
                p.w32(p.r[6].wrapping_add(0x00000004), p.r[8]);
                p.r[15] = p.r[15] & 0xFFFF;
                p.r[9] = p.r[9] << 16;
                p.r[9] = p.r[9] | p.r[15];
                p.w32(p.r[6].wrapping_add(0x00000008), p.r[9]);
                let v_c2 = p.gte.read_data(11); p.w32(p.r[6].wrapping_add(0x00000010), v_c2);
                p.r[2] = p.r[6].wrapping_add(0u32);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80149970 => {
                p.cycles += 48;
                p.r[8] = p.r16(p.r[4].wrapping_add(0x00000000)) as u32;
                p.r[9] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[10] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[1] = 0xFFFF0000;
                p.r[9] = p.r[9] & p.r[1];
                p.r[8] = p.r[8] | p.r[9];
                p.gte.write_data(0, p.r[8]);
                p.gte.write_data(1, p.r[10]);
                                p.gte.execute(0x4A486012);
                p.r[8] = p.r16(p.r[4].wrapping_add(0x00000002)) as u32;
                p.r[9] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[10] = (p.r16(p.r[4].wrapping_add(0x0000000E)) as i16 as i32) as u32;
                p.r[9] = p.r[9] << 16;
                p.r[8] = p.r[8] | p.r[9];
                p.r[11] = p.gte.read_data(9);
                p.r[12] = p.gte.read_data(10);
                p.r[13] = p.gte.read_data(11);
                p.gte.write_data(0, p.r[8]);
                p.gte.write_data(1, p.r[10]);
                                p.gte.execute(0x4A486012);
                p.r[8] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                p.r[9] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[10] = p.r32(p.r[4].wrapping_add(0x00000010));
                p.r[1] = 0xFFFF0000;
                p.r[9] = p.r[9] & p.r[1];
                p.r[8] = p.r[8] | p.r[9];
                p.r[14] = p.gte.read_data(9);
                p.r[15] = p.gte.read_data(10);
                p.r[24] = p.gte.read_data(11);
                p.gte.write_data(0, p.r[8]);
                p.gte.write_data(1, p.r[10]);
                                p.gte.execute(0x4A486012);
                p.r[11] = p.r[11] & 0xFFFF;
                p.r[14] = p.r[14] << 16;
                p.r[14] = p.r[14] | p.r[11];
                p.w32(p.r[5].wrapping_add(0x00000000), p.r[14]);
                p.r[13] = p.r[13] & 0xFFFF;
                p.r[24] = p.r[24] << 16;
                p.r[24] = p.r[24] | p.r[13];
                p.w32(p.r[5].wrapping_add(0x0000000C), p.r[24]);
                p.r[8] = p.gte.read_data(9);
                p.r[9] = p.gte.read_data(10);
                p.r[8] = p.r[8] & 0xFFFF;
                p.r[12] = p.r[12] << 16;
                p.r[8] = p.r[8] | p.r[12];
                p.pc = 0x80149A30;
            }
            0x80149A30 => {
                p.cycles += 9;
                p.w32(p.r[5].wrapping_add(0x00000004), p.r[8]);
                p.r[15] = p.r[15] & 0xFFFF;
                p.r[9] = p.r[9] << 16;
                p.r[9] = p.r[9] | p.r[15];
                p.w32(p.r[5].wrapping_add(0x00000008), p.r[9]);
                let v_c2 = p.gte.read_data(11); p.w32(p.r[5].wrapping_add(0x00000010), v_c2);
                p.r[2] = p.r[5].wrapping_add(0u32);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80149A54 => {
                p.cycles += 48;
                p.r[8] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[9] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[10] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[8] = p.r[8] & 0xFFFF;
                p.r[1] = 0xFFFF0000;
                p.r[9] = p.r[9] & p.r[1];
                p.r[8] = p.r[8] | p.r[9];
                p.gte.write_data(0, p.r[8]);
                p.gte.write_data(1, p.r[10]);
                                p.gte.execute(0x4A486012);
                p.r[8] = p.r16(p.r[4].wrapping_add(0x00000002)) as u32;
                p.r[9] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[10] = (p.r16(p.r[4].wrapping_add(0x0000000E)) as i16 as i32) as u32;
                p.r[9] = p.r[9] << 16;
                p.r[8] = p.r[8] | p.r[9];
                p.r[11] = p.gte.read_data(9);
                p.r[12] = p.gte.read_data(10);
                p.r[13] = p.gte.read_data(11);
                p.gte.write_data(0, p.r[8]);
                p.gte.write_data(1, p.r[10]);
                                p.gte.execute(0x4A486012);
                p.r[8] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                p.r[9] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[10] = p.r32(p.r[4].wrapping_add(0x00000010));
                p.r[1] = 0xFFFF0000;
                p.r[9] = p.r[9] & p.r[1];
                p.r[8] = p.r[8] | p.r[9];
                p.r[14] = p.gte.read_data(9);
                p.r[15] = p.gte.read_data(10);
                p.r[24] = p.gte.read_data(11);
                p.gte.write_data(0, p.r[8]);
                p.gte.write_data(1, p.r[10]);
                                p.gte.execute(0x4A486012);
                p.r[11] = p.r[11] & 0xFFFF;
                p.r[14] = p.r[14] << 16;
                p.r[14] = p.r[14] | p.r[11];
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[14]);
                p.r[13] = p.r[13] & 0xFFFF;
                p.r[24] = p.r[24] << 16;
                p.r[24] = p.r[24] | p.r[13];
                p.w32(p.r[4].wrapping_add(0x0000000C), p.r[24]);
                p.r[8] = p.gte.read_data(9);
                p.r[9] = p.gte.read_data(10);
                p.r[8] = p.r[8] & 0xFFFF;
                p.r[12] = p.r[12] << 16;
                p.pc = 0x80149B14;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80149b14(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80149B14 => {
                p.cycles += 10;
                p.r[8] = p.r[8] | p.r[12];
                p.w32(p.r[4].wrapping_add(0x00000004), p.r[8]);
                p.r[15] = p.r[15] & 0xFFFF;
                p.r[9] = p.r[9] << 16;
                p.r[9] = p.r[9] | p.r[15];
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[9]);
                let v_c2 = p.gte.read_data(11); p.w32(p.r[4].wrapping_add(0x00000010), v_c2);
                p.r[2] = p.r[4].wrapping_add(0u32);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80149B3C => {
                p.cycles += 48;
                p.r[8] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[9] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[10] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[11] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[12] = p.r32(p.r[4].wrapping_add(0x00000010));
                p.gte.write_ctrl(0, p.r[8]);
                p.gte.write_ctrl(1, p.r[9]);
                p.gte.write_ctrl(2, p.r[10]);
                p.gte.write_ctrl(3, p.r[11]);
                p.gte.write_ctrl(4, p.r[12]);
                p.r[8] = p.r16(p.r[5].wrapping_add(0x00000000)) as u32;
                p.r[9] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[10] = p.r32(p.r[5].wrapping_add(0x0000000C));
                p.r[1] = 0xFFFF0000;
                p.r[9] = p.r[9] & p.r[1];
                p.r[8] = p.r[8] | p.r[9];
                p.gte.write_data(0, p.r[8]);
                p.gte.write_data(1, p.r[10]);
                                p.gte.execute(0x4A486012);
                p.r[8] = p.r16(p.r[5].wrapping_add(0x00000002)) as u32;
                p.r[9] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[10] = (p.r16(p.r[5].wrapping_add(0x0000000E)) as i16 as i32) as u32;
                p.r[9] = p.r[9] << 16;
                p.r[8] = p.r[8] | p.r[9];
                p.r[11] = p.gte.read_data(9);
                p.r[12] = p.gte.read_data(10);
                p.r[13] = p.gte.read_data(11);
                p.gte.write_data(0, p.r[8]);
                p.gte.write_data(1, p.r[10]);
                                p.gte.execute(0x4A486012);
                p.r[8] = p.r16(p.r[5].wrapping_add(0x00000004)) as u32;
                p.r[9] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[10] = p.r32(p.r[5].wrapping_add(0x00000010));
                p.r[1] = 0xFFFF0000;
                p.r[9] = p.r[9] & p.r[1];
                p.r[8] = p.r[8] | p.r[9];
                p.r[14] = p.gte.read_data(9);
                p.r[15] = p.gte.read_data(10);
                p.r[24] = p.gte.read_data(11);
                p.gte.write_data(0, p.r[8]);
                p.gte.write_data(1, p.r[10]);
                                p.gte.execute(0x4A486012);
                p.r[11] = p.r[11] & 0xFFFF;
                p.r[14] = p.r[14] << 16;
                p.r[14] = p.r[14] | p.r[11];
                p.pc = 0x80149BFC;
            }
            0x80149BFC => {
                p.cycles += 20;
                p.r[13] = p.r[13] & 0xFFFF;
                p.r[24] = p.r[24] << 16;
                p.r[24] = p.r[24] | p.r[13];
                p.r[8] = p.gte.read_data(9);
                p.r[9] = p.gte.read_data(10);
                p.r[10] = p.gte.read_data(11);
                p.r[8] = p.r[8] & 0xFFFF;
                p.r[12] = p.r[12] << 16;
                p.r[8] = p.r[8] | p.r[12];
                p.r[15] = p.r[15] & 0xFFFF;
                p.r[9] = p.r[9] << 16;
                p.r[9] = p.r[9] | p.r[15];
                p.gte.write_ctrl(0, p.r[14]);
                p.gte.write_ctrl(1, p.r[8]);
                p.gte.write_ctrl(2, p.r[9]);
                p.gte.write_ctrl(3, p.r[24]);
                p.gte.write_ctrl(4, p.r[10]);
                p.r[2] = p.r[4].wrapping_add(0u32);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80149C4C => {
                p.cycles += 15;
                p.r[8] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[9] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[10] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[11] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[12] = p.r32(p.r[4].wrapping_add(0x00000010));
                p.gte.write_ctrl(0, p.r[8]);
                p.gte.write_ctrl(1, p.r[9]);
                p.gte.write_ctrl(2, p.r[10]);
                p.gte.write_ctrl(3, p.r[11]);
                p.gte.write_ctrl(4, p.r[12]);
                p.r[8] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[9] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[10] = p.r32(p.r[5].wrapping_add(0x00000008));
                let b_taken = (p.r[8] as i32) >= 0;
                p.r[11] = ((p.r[8] as i32) >> 15) as u32;
                p.pc = if b_taken { 0x80149CA4 } else { 0x80149C88 };
            }
            0x80149C88 => {
                p.cycles += 6;
                p.r[8] = 0u32.wrapping_sub(p.r[8]);
                p.r[11] = ((p.r[8] as i32) >> 15) as u32;
                p.r[8] = p.r[8] & 0x7FFF;
                p.r[11] = 0u32.wrapping_sub(p.r[11]);
                let b_taken = 0u32 == 0u32;
                p.r[8] = 0u32.wrapping_sub(p.r[8]);
                p.pc = if b_taken { 0x80149CA8 } else { 0x80149CA0 };
            }
            0x80149CA0 => {
                p.cycles += 1;
                p.r[11] = ((p.r[8] as i32) >> 15) as u32;
                p.pc = 0x80149CA4;
            }
            0x80149CA4 => {
                p.cycles += 1;
                p.r[8] = p.r[8] & 0x7FFF;
                p.pc = 0x80149CA8;
            }
            0x80149CA8 => {
                p.cycles += 2;
                let b_taken = (p.r[9] as i32) >= 0;
                p.r[12] = ((p.r[9] as i32) >> 15) as u32;
                p.pc = if b_taken { 0x80149CCC } else { 0x80149CB0 };
            }
            0x80149CB0 => {
                p.cycles += 6;
                p.r[9] = 0u32.wrapping_sub(p.r[9]);
                p.r[12] = ((p.r[9] as i32) >> 15) as u32;
                p.r[9] = p.r[9] & 0x7FFF;
                p.r[12] = 0u32.wrapping_sub(p.r[12]);
                let b_taken = 0u32 == 0u32;
                p.r[9] = 0u32.wrapping_sub(p.r[9]);
                p.pc = if b_taken { 0x80149CD0 } else { 0x80149CC8 };
            }
            0x80149CC8 => {
                p.cycles += 1;
                p.r[12] = ((p.r[9] as i32) >> 15) as u32;
                p.pc = 0x80149CCC;
            }
            0x80149CCC => {
                p.cycles += 1;
                p.r[9] = p.r[9] & 0x7FFF;
                p.pc = 0x80149CD0;
            }
            0x80149CD0 => {
                p.cycles += 2;
                let b_taken = (p.r[10] as i32) >= 0;
                p.r[13] = ((p.r[10] as i32) >> 15) as u32;
                p.pc = if b_taken { 0x80149CF4 } else { 0x80149CD8 };
            }
            0x80149CD8 => {
                p.cycles += 6;
                p.r[10] = 0u32.wrapping_sub(p.r[10]);
                p.r[13] = ((p.r[10] as i32) >> 15) as u32;
                p.r[10] = p.r[10] & 0x7FFF;
                p.r[13] = 0u32.wrapping_sub(p.r[13]);
                let b_taken = 0u32 == 0u32;
                p.r[10] = 0u32.wrapping_sub(p.r[10]);
                p.pc = if b_taken { 0x80149CF8 } else { 0x80149CF0 };
            }
            0x80149CF0 => {
                p.cycles += 1;
                p.r[13] = ((p.r[10] as i32) >> 15) as u32;
                p.pc = 0x80149CF4;
            }
            0x80149CF4 => {
                p.cycles += 1;
                p.r[10] = p.r[10] & 0x7FFF;
                p.pc = 0x80149CF8;
            }
            0x80149CF8 => {
                p.cycles += 15;
                p.gte.write_data(9, p.r[11]);
                p.gte.write_data(10, p.r[12]);
                p.gte.write_data(11, p.r[13]);
                                p.gte.execute(0x4A41E012);
                p.r[11] = p.gte.read_data(25);
                p.r[12] = p.gte.read_data(26);
                p.r[13] = p.gte.read_data(27);
                p.gte.write_data(9, p.r[8]);
                p.gte.write_data(10, p.r[9]);
                p.gte.write_data(11, p.r[10]);
                                p.gte.execute(0x4A49E012);
                let b_taken = (p.r[11] as i32) >= 0;
                p.pc = if b_taken { 0x80149D44 } else { 0x80149D34 };
            }
            0x80149D34 => {
                p.cycles += 4;
                p.r[11] = 0u32.wrapping_sub(p.r[11]);
                p.r[11] = p.r[11] << 3;
                let b_taken = 0u32 == 0u32;
                p.r[11] = 0u32.wrapping_sub(p.r[11]);
                p.pc = if b_taken { 0x80149D48 } else { 0x80149D44 };
            }
            0x80149D44 => {
                p.cycles += 1;
                p.r[11] = p.r[11] << 3;
                p.pc = 0x80149D48;
            }
            0x80149D48 => {
                p.cycles += 2;
                let b_taken = (p.r[12] as i32) >= 0;
                p.pc = if b_taken { 0x80149D60 } else { 0x80149D50 };
                if b_taken { return; }
            }
            0x80149D50 => {
                p.cycles += 4;
                p.r[12] = 0u32.wrapping_sub(p.r[12]);
                p.r[12] = p.r[12] << 3;
                let b_taken = 0u32 == 0u32;
                p.r[12] = 0u32.wrapping_sub(p.r[12]);
                p.pc = if b_taken { 0x80149D64 } else { 0x80149D60 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80149d60(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80149D60 => {
                p.cycles += 1;
                p.r[12] = p.r[12] << 3;
                p.pc = 0x80149D64;
            }
            0x80149D64 => {
                p.cycles += 2;
                let b_taken = (p.r[13] as i32) >= 0;
                p.pc = if b_taken { 0x80149D7C } else { 0x80149D6C };
            }
            0x80149D6C => {
                p.cycles += 4;
                p.r[13] = 0u32.wrapping_sub(p.r[13]);
                p.r[13] = p.r[13] << 3;
                let b_taken = 0u32 == 0u32;
                p.r[13] = 0u32.wrapping_sub(p.r[13]);
                p.pc = if b_taken { 0x80149D80 } else { 0x80149D7C };
            }
            0x80149D7C => {
                p.cycles += 1;
                p.r[13] = p.r[13] << 3;
                p.pc = 0x80149D80;
            }
            0x80149D80 => {
                p.cycles += 11;
                p.r[8] = p.gte.read_data(25);
                p.r[9] = p.gte.read_data(26);
                p.r[10] = p.gte.read_data(27);
                p.r[8] = p.r[8].wrapping_add(p.r[11]);
                p.r[9] = p.r[9].wrapping_add(p.r[12]);
                p.r[10] = p.r[10].wrapping_add(p.r[13]);
                p.w32(p.r[6].wrapping_add(0x00000000), p.r[8]);
                p.w32(p.r[6].wrapping_add(0x00000004), p.r[9]);
                p.w32(p.r[6].wrapping_add(0x00000008), p.r[10]);
                let j_tgt = p.r[31];
                p.r[2] = p.r[6].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x80149DAC => {
                p.cycles += 12;
                p.r[8] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[9] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.gte.write_data(0, p.r[8]);
                p.gte.write_data(1, p.r[9]);
                                p.gte.execute(0x4A486012);
                let v_c2 = p.gte.read_data(9); p.w32(p.r[5].wrapping_add(0x00000000), v_c2);
                let v_c2 = p.gte.read_data(10); p.w32(p.r[5].wrapping_add(0x00000004), v_c2);
                let v_c2 = p.gte.read_data(11); p.w32(p.r[5].wrapping_add(0x00000008), v_c2);
                p.r[2] = p.r[6].wrapping_add(0u32);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80149DDC => {
                p.cycles += 48;
                p.r[8] = p.r32(p.r[4].wrapping_add(0x00000000));
                p.r[11] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[9] = p.r[8] & 0xFFFF;
                p.r[9] = p.r[9] << 16;
                p.r[9] = ((p.r[9] as i32) >> 16) as u32;
                p.op_multu(p.r[9], p.r[11]);
                p.r[10] = ((p.r[8] as i32) >> 16) as u32;
                p.r[12] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[13] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[8] = p.r32(p.r[4].wrapping_add(0x00000004));
                p.r[2] = p.r[4].wrapping_add(0u32);
                p.r[9] = p.lo;
                p.r[9] = ((p.r[9] as i32) >> 12) as u32;
                p.r[9] = p.r[9] & 0xFFFF;
                p.op_multu(p.r[10], p.r[11]);
                p.r[10] = p.lo;
                p.r[10] = ((p.r[10] as i32) >> 12) as u32;
                p.r[10] = p.r[10] << 16;
                p.r[9] = p.r[9] | p.r[10];
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[9]);
                p.r[9] = p.r[8] & 0xFFFF;
                p.r[9] = p.r[9] << 16;
                p.r[9] = ((p.r[9] as i32) >> 16) as u32;
                p.op_multu(p.r[9], p.r[11]);
                p.r[10] = ((p.r[8] as i32) >> 16) as u32;
                p.r[8] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[9] = p.lo;
                p.r[9] = ((p.r[9] as i32) >> 12) as u32;
                p.r[9] = p.r[9] & 0xFFFF;
                p.op_multu(p.r[10], p.r[12]);
                p.r[10] = p.lo;
                p.r[10] = ((p.r[10] as i32) >> 12) as u32;
                p.r[10] = p.r[10] << 16;
                p.r[9] = p.r[9] | p.r[10];
                p.w32(p.r[4].wrapping_add(0x00000004), p.r[9]);
                p.r[9] = p.r[8] & 0xFFFF;
                p.r[9] = p.r[9] << 16;
                p.r[9] = ((p.r[9] as i32) >> 16) as u32;
                p.op_multu(p.r[9], p.r[12]);
                p.r[10] = ((p.r[8] as i32) >> 16) as u32;
                p.r[8] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[9] = p.lo;
                p.r[9] = ((p.r[9] as i32) >> 12) as u32;
                p.r[9] = p.r[9] & 0xFFFF;
                p.op_multu(p.r[10], p.r[12]);
                p.r[10] = p.lo;
                p.r[10] = ((p.r[10] as i32) >> 12) as u32;
                p.r[10] = p.r[10] << 16;
                p.pc = 0x80149E9C;
            }
            0x80149E9C => {
                p.cycles += 25;
                p.r[9] = p.r[9] | p.r[10];
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[9]);
                p.r[9] = p.r[8] & 0xFFFF;
                p.r[9] = p.r[9] << 16;
                p.r[9] = ((p.r[9] as i32) >> 16) as u32;
                p.op_multu(p.r[9], p.r[13]);
                p.r[10] = ((p.r[8] as i32) >> 16) as u32;
                p.r[8] = p.r32(p.r[4].wrapping_add(0x00000010));
                p.r[9] = p.lo;
                p.r[9] = ((p.r[9] as i32) >> 12) as u32;
                p.r[9] = p.r[9] & 0xFFFF;
                p.op_multu(p.r[10], p.r[13]);
                p.r[10] = p.lo;
                p.r[10] = ((p.r[10] as i32) >> 12) as u32;
                p.r[10] = p.r[10] << 16;
                p.r[9] = p.r[9] | p.r[10];
                p.w32(p.r[4].wrapping_add(0x0000000C), p.r[9]);
                p.r[9] = p.r[8] & 0xFFFF;
                p.r[9] = p.r[9] << 16;
                p.r[9] = ((p.r[9] as i32) >> 16) as u32;
                p.op_multu(p.r[9], p.r[13]);
                p.r[9] = p.lo;
                p.r[9] = ((p.r[9] as i32) >> 12) as u32;
                let j_tgt = p.r[31];
                p.w32(p.r[4].wrapping_add(0x00000010), p.r[9]);
                p.pc = j_tgt;
                return;
            }
            0x80149F00 => {
                p.cycles += 6;
                p.r[14] = 0x80180000;
                p.r[14] = p.r32(p.r[14].wrapping_add(0xFFFFE8C8));
                                p.r[1] = if (p.r[14] as i32) < 640 { 1 } else { 0 };
                let b_taken = p.r[1] != 0u32;
                p.r[1] = 0x80180000;
                p.pc = if b_taken { 0x80149F3C } else { 0x80149F18 };
            }
            0x80149F18 => {
                p.cycles += 4;
                p.w32(p.r[1].wrapping_add(0xFFFFE8BC), p.r[31]);
                p.r[4] = 0x80180000;
                p.r[31] = 0x80149F28;
                p.r[4] = p.r[4].wrapping_add(0xFFFFEB4C);
                p.pc = 0x801388A8;
                return;
            }
            0x80149F28 => {
                p.cycles += 5;
                p.r[31] = 0x80180000;
                p.r[31] = p.r32(p.r[31].wrapping_add(0xFFFFE8BC));
                                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80149F3C => {
                p.cycles += 25;
                p.r[15] = 0x80180000;
                p.r[15] = p.r[15].wrapping_add(p.r[14]);
                p.r[15] = p.r[15].wrapping_add(0xFFFFE8CC);
                p.r[8] = p.gte.read_ctrl(0);
                p.r[9] = p.gte.read_ctrl(1);
                p.w32(p.r[15].wrapping_add(0x00000000), p.r[8]);
                p.w32(p.r[15].wrapping_add(0x00000004), p.r[9]);
                p.r[8] = p.gte.read_ctrl(2);
                p.r[9] = p.gte.read_ctrl(3);
                p.w32(p.r[15].wrapping_add(0x00000008), p.r[8]);
                p.w32(p.r[15].wrapping_add(0x0000000C), p.r[9]);
                p.r[8] = p.gte.read_ctrl(4);
                                p.w32(p.r[15].wrapping_add(0x00000010), p.r[8]);
                p.r[8] = p.gte.read_ctrl(5);
                p.r[9] = p.gte.read_ctrl(6);
                p.r[10] = p.gte.read_ctrl(7);
                p.w32(p.r[15].wrapping_add(0x00000014), p.r[8]);
                p.w32(p.r[15].wrapping_add(0x00000018), p.r[9]);
                p.w32(p.r[15].wrapping_add(0x0000001C), p.r[10]);
                p.r[14] = p.r[14].wrapping_add(0x00000020);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE8C8), p.r[14]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80149FA0 => {
                p.cycles += 5;
                p.r[14] = 0x80180000;
                p.r[14] = p.r32(p.r[14].wrapping_add(0xFFFFE8C8));
                                let b_taken = (p.r[14] as i32) > 0;
                p.r[1] = 0x80180000;
                p.pc = if b_taken { 0x80149FD8 } else { 0x80149FB4 };
                if b_taken { return; }
            }
            0x80149FB4 => {
                p.cycles += 4;
                p.w32(p.r[1].wrapping_add(0xFFFFE8BC), p.r[31]);
                p.r[4] = 0x80180000;
                p.r[31] = 0x80149FC4;
                p.r[4] = p.r[4].wrapping_add(0xFFFFEB7D);
                p.pc = 0x801388A8;
                return;
            }
            0x80149FC4 => {
                p.cycles += 5;
                p.r[31] = 0x80180000;
                p.r[31] = p.r32(p.r[31].wrapping_add(0xFFFFE8BC));
                                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80149fd8(p: &mut Psx) {
    match p.pc {
            0x80149FD8 => {
                p.cycles += 26;
                p.r[14] = p.r[14].wrapping_add(0xFFFFFFE0);
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0xFFFFE8C8), p.r[14]);
                p.r[15] = 0x80180000;
                p.r[15] = p.r[15].wrapping_add(p.r[14]);
                p.r[15] = p.r[15].wrapping_add(0xFFFFE8CC);
                p.r[8] = p.r32(p.r[15].wrapping_add(0x00000000));
                p.r[9] = p.r32(p.r[15].wrapping_add(0x00000004));
                p.gte.write_ctrl(0, p.r[8]);
                p.gte.write_ctrl(1, p.r[9]);
                p.r[8] = p.r32(p.r[15].wrapping_add(0x00000008));
                p.r[9] = p.r32(p.r[15].wrapping_add(0x0000000C));
                p.gte.write_ctrl(2, p.r[8]);
                p.gte.write_ctrl(3, p.r[9]);
                p.r[8] = p.r32(p.r[15].wrapping_add(0x00000010));
                                p.gte.write_ctrl(4, p.r[8]);
                                p.r[8] = p.r32(p.r[15].wrapping_add(0x00000014));
                p.r[9] = p.r32(p.r[15].wrapping_add(0x00000018));
                p.r[10] = p.r32(p.r[15].wrapping_add(0x0000001C));
                p.gte.write_ctrl(5, p.r[8]);
                p.gte.write_ctrl(6, p.r[9]);
                p.gte.write_ctrl(7, p.r[10]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014A040 => {
                p.cycles += 18;
                p.r[8] = p.gte.read_ctrl(0);
                p.r[9] = p.gte.read_ctrl(1);
                p.r[10] = p.gte.read_ctrl(2);
                p.r[11] = p.gte.read_ctrl(3);
                p.r[12] = p.gte.read_ctrl(4);
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[8]);
                p.w32(p.r[4].wrapping_add(0x00000004), p.r[9]);
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[10]);
                p.w32(p.r[4].wrapping_add(0x0000000C), p.r[11]);
                p.w32(p.r[4].wrapping_add(0x00000010), p.r[12]);
                p.r[8] = p.gte.read_ctrl(5);
                p.r[9] = p.gte.read_ctrl(6);
                p.r[10] = p.gte.read_ctrl(7);
                p.w32(p.r[4].wrapping_add(0x00000014), p.r[8]);
                p.w32(p.r[4].wrapping_add(0x00000018), p.r[9]);
                p.w32(p.r[4].wrapping_add(0x0000001C), p.r[10]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014A088 => {
                p.cycles += 18;
                p.r[8] = p.gte.read_ctrl(8);
                p.r[9] = p.gte.read_ctrl(9);
                p.r[10] = p.gte.read_ctrl(10);
                p.r[11] = p.gte.read_ctrl(11);
                p.r[12] = p.gte.read_ctrl(12);
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[8]);
                p.w32(p.r[4].wrapping_add(0x00000004), p.r[9]);
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[10]);
                p.w32(p.r[4].wrapping_add(0x0000000C), p.r[11]);
                p.w32(p.r[4].wrapping_add(0x00000010), p.r[12]);
                p.r[8] = p.gte.read_ctrl(13);
                p.r[9] = p.gte.read_ctrl(14);
                p.r[10] = p.gte.read_ctrl(15);
                p.w32(p.r[4].wrapping_add(0x00000014), p.r[8]);
                p.w32(p.r[4].wrapping_add(0x00000018), p.r[9]);
                p.w32(p.r[4].wrapping_add(0x0000001C), p.r[10]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014A0D0 => {
                p.cycles += 18;
                p.r[8] = p.gte.read_ctrl(16);
                p.r[9] = p.gte.read_ctrl(17);
                p.r[10] = p.gte.read_ctrl(18);
                p.r[11] = p.gte.read_ctrl(19);
                p.r[12] = p.gte.read_ctrl(20);
                p.w32(p.r[4].wrapping_add(0x00000000), p.r[8]);
                p.w32(p.r[4].wrapping_add(0x00000004), p.r[9]);
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[10]);
                p.w32(p.r[4].wrapping_add(0x0000000C), p.r[11]);
                p.w32(p.r[4].wrapping_add(0x00000010), p.r[12]);
                p.r[8] = p.gte.read_ctrl(21);
                p.r[9] = p.gte.read_ctrl(22);
                p.r[10] = p.gte.read_ctrl(23);
                p.w32(p.r[4].wrapping_add(0x00000014), p.r[8]);
                p.w32(p.r[4].wrapping_add(0x00000018), p.r[9]);
                p.w32(p.r[4].wrapping_add(0x0000001C), p.r[10]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014A124 => {
                p.cycles += 4;
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000000)); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000004)); p.gte.write_data(1, v_c2);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014A134 => {
                p.cycles += 4;
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000000)); p.gte.write_data(2, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000004)); p.gte.write_data(3, v_c2);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014A144 => {
                p.cycles += 4;
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000000)); p.gte.write_data(4, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000004)); p.gte.write_data(5, v_c2);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014A154 => {
                p.cycles += 8;
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000000)); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000004)); p.gte.write_data(1, v_c2);
                let v_c2 = p.r32(p.r[5].wrapping_add(0x00000000)); p.gte.write_data(2, v_c2);
                let v_c2 = p.r32(p.r[5].wrapping_add(0x00000004)); p.gte.write_data(3, v_c2);
                let v_c2 = p.r32(p.r[6].wrapping_add(0x00000000)); p.gte.write_data(4, v_c2);
                let v_c2 = p.r32(p.r[6].wrapping_add(0x00000004)); p.gte.write_data(5, v_c2);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014A174 => {
                p.cycles += 5;
                let v_c2 = p.r32(p.r[4].wrapping_add(0x00000000)); p.gte.write_data(20, v_c2);
                let v_c2 = p.r32(p.r[5].wrapping_add(0x00000000)); p.gte.write_data(21, v_c2);
                let v_c2 = p.r32(p.r[6].wrapping_add(0x00000000)); p.gte.write_data(22, v_c2);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014A188 => {
                p.cycles += 5;
                p.gte.write_data(9, p.r[4]);
                p.gte.write_data(10, p.r[5]);
                p.gte.write_data(11, p.r[6]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014A19C => {
                p.cycles += 3;
                p.gte.write_data(8, p.r[4]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014A1A8 => {
                p.cycles += 8;
                p.r[4] = p.r[4] << 4;
                p.r[5] = p.r[5] << 4;
                p.r[6] = p.r[6] << 4;
                p.gte.write_ctrl(13, p.r[4]);
                p.gte.write_ctrl(14, p.r[5]);
                p.gte.write_ctrl(15, p.r[6]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014A1C8 => {
                p.cycles += 8;
                p.r[4] = p.r[4] << 4;
                p.r[5] = p.r[5] << 4;
                p.r[6] = p.r[6] << 4;
                p.gte.write_ctrl(21, p.r[4]);
                p.gte.write_ctrl(22, p.r[5]);
                p.gte.write_ctrl(23, p.r[6]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014A1E8 => {
                p.cycles += 5;
                p.gte.write_data(17, p.r[4]);
                p.gte.write_data(18, p.r[5]);
                p.gte.write_data(19, p.r[6]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014A1FC => {
                p.cycles += 6;
                p.gte.write_data(16, p.r[4]);
                p.gte.write_data(17, p.r[5]);
                p.gte.write_data(18, p.r[6]);
                p.gte.write_data(19, p.r[7]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014A214 => {
                p.cycles += 5;
                p.gte.write_data(12, p.r[4]);
                p.gte.write_data(13, p.r[5]);
                p.gte.write_data(14, p.r[6]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014A228 => {
                p.cycles += 5;
                p.gte.write_ctrl(0, p.r[4]);
                p.gte.write_ctrl(2, p.r[5]);
                p.gte.write_ctrl(4, p.r[6]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014A23C => {
                p.cycles += 5;
                p.gte.write_data(25, p.r[4]);
                p.gte.write_data(26, p.r[5]);
                p.gte.write_data(27, p.r[6]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014A250 => {
                p.cycles += 3;
                p.gte.write_data(30, p.r[4]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014A25C => {
                p.cycles += 6;
                p.r[4] = p.r[4] << 16;
                p.r[5] = p.r[5] << 16;
                p.gte.write_ctrl(24, p.r[4]);
                p.gte.write_ctrl(25, p.r[5]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_8014a274(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014A274 => {
                p.cycles += 3;
                p.gte.write_ctrl(26, p.r[4]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014A280 => {
                p.cycles += 3;
                p.gte.write_ctrl(27, p.r[4]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014A28C => {
                p.cycles += 3;
                p.gte.write_ctrl(28, p.r[4]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014A2A4 => {
                p.cycles += 10;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x00000368));
                p.r[7] = p.r32(p.r[28].wrapping_add(0x0000036C));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[4] = 0x801B0000;
                p.r[4] = p.r[4].wrapping_add(0x00002D80);
                p.r[6] = 0x801B0000;
                p.r[6] = p.r[6].wrapping_add(0x00002DA4);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8014A2CC;
                p.pc = 0x8014AA70;
                return;
            }
            0x8014A2CC => {
                p.cycles += 2;
                p.r[31] = 0x8014A2D4;
                p.pc = 0x8014AA80;
                return;
            }
            0x8014A2D4 => {
                p.cycles += 2;
                p.r[31] = 0x8014A2DC;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x80145EA0;
                return;
            }
            0x8014A2DC => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014A2EC => {
                p.cycles += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8014A2FC;
                p.pc = 0x8014AA90;
                return;
            }
            0x8014A2FC => {
                p.cycles += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014A30C => {
                p.cycles += 4;
                p.w32(p.r[28].wrapping_add(0x00000360), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000364), 0u32);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014A31C => {
                p.cycles += 12;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00002D83)) as u32;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r8(p.r[3].wrapping_add(0x00002D81)) as u32;
                p.r[4] = 0x801B0000;
                p.r[4] = p.r8(p.r[4].wrapping_add(0x00002DA7)) as u32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                p.r[3] = p.r[3] >> 4;
                p.w32(p.r[29].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = 0u32 | 0x4;
                let b_taken = p.r[3] == p.r[2];
                p.w32(p.r[29].wrapping_add(0x00000004), p.r[4]);
                p.pc = if b_taken { 0x8014A358 } else { 0x8014A34C };
            }
            0x8014A34C => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x00000364), 0u32);
                p.pc = 0x8014A37C;
            }
            0x8014A358 => {
                p.cycles += 9;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00002D82)) as u32;
                                p.w8(p.r[29].wrapping_add(0x00000001), p.r[2] as u8);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000000));
                                p.r[2] = p.r[2] ^ 0xFFFF;
                p.w32(p.r[29].wrapping_add(0x00000000), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x00000364), p.r[2]);
                p.pc = 0x8014A37C;
            }
            0x8014A37C => {
                p.cycles += 6;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00002DA5)) as u32;
                p.r[3] = 0u32 | 0x4;
                p.r[2] = p.r[2] >> 4;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8014A3C0 } else { 0x8014A394 };
            }
            0x8014A394 => {
                p.cycles += 11;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00002DA6)) as u32;
                                p.w8(p.r[29].wrapping_add(0x00000005), p.r[2] as u8);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000000));
                p.r[2] = p.r[2] ^ 0xFFFF;
                p.w32(p.r[29].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r[2] << 16;
                p.r[3] = p.r[3] | p.r[2];
                p.w32(p.r[28].wrapping_add(0x00000364), p.r[3]);
                p.pc = 0x8014A3C0;
            }
            0x8014A3C0 => {
                p.cycles += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014A3CC => {
                p.cycles += 5;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[4] != p.r[2];
                p.pc = if b_taken { 0x8014A400 } else { 0x8014A3E0 };
            }
            0x8014A3E0 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000364));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000360));
                p.r[4] = 0xFFFF0000;
                p.r[2] = p.r[2] & p.r[4];
                p.r[3] = p.r[3] | p.r[2];
                p.w32(p.r[28].wrapping_add(0x00000360), p.r[3]);
                p.pc = 0x8014A424;
                return;
            }
            0x8014A400 => {
                p.cycles += 2;
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x8014A418 } else { 0x8014A408 };
                if b_taken { return; }
            }
            0x8014A408 => {
                p.cycles += 4;
                p.r[3] = p.r16(p.r[28].wrapping_add(0x00000364)) as u32;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000360));
                p.r[2] = p.r[2] | p.r[3];
                p.pc = 0x8014A41C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014a418(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014A418 => {
                p.cycles += 1;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000364));
                p.pc = 0x8014A41C;
            }
            0x8014A41C => {
                p.cycles += 2;
                                p.w32(p.r[28].wrapping_add(0x00000360), p.r[2]);
                p.pc = 0x8014A424;
            }
            0x8014A424 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014A42C => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000364));
                                p.w32(p.r[28].wrapping_add(0x00000360), p.r[2]);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014A440 => {
                p.cycles += 12;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00002D83)) as u32;
                p.r[3] = 0x801B0000;
                p.r[3] = p.r8(p.r[3].wrapping_add(0x00002D81)) as u32;
                p.r[4] = 0x801B0000;
                p.r[4] = p.r8(p.r[4].wrapping_add(0x00002DA7)) as u32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                p.r[3] = p.r[3] >> 4;
                p.w32(p.r[29].wrapping_add(0x00000000), p.r[2]);
                p.r[2] = 0u32 | 0x4;
                let b_taken = p.r[3] == p.r[2];
                p.w32(p.r[29].wrapping_add(0x00000004), p.r[4]);
                p.pc = if b_taken { 0x8014A47C } else { 0x8014A470 };
            }
            0x8014A470 => {
                p.cycles += 3;
                p.w32(p.r[28].wrapping_add(0x00000364), 0u32);
                p.pc = 0x8014A4A0;
            }
            0x8014A47C => {
                p.cycles += 9;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00002D82)) as u32;
                                p.w8(p.r[29].wrapping_add(0x00000001), p.r[2] as u8);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000000));
                                p.r[2] = p.r[2] ^ 0xFFFF;
                p.w32(p.r[29].wrapping_add(0x00000000), p.r[2]);
                p.w32(p.r[28].wrapping_add(0x00000364), p.r[2]);
                p.pc = 0x8014A4A0;
            }
            0x8014A4A0 => {
                p.cycles += 6;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00002DA5)) as u32;
                p.r[3] = 0u32 | 0x4;
                p.r[2] = p.r[2] >> 4;
                let b_taken = p.r[2] != p.r[3];
                p.pc = if b_taken { 0x8014A4E4 } else { 0x8014A4B8 };
            }
            0x8014A4B8 => {
                p.cycles += 11;
                p.r[2] = 0x801B0000;
                p.r[2] = p.r8(p.r[2].wrapping_add(0x00002DA6)) as u32;
                                p.w8(p.r[29].wrapping_add(0x00000005), p.r[2] as u8);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000000));
                p.r[2] = p.r[2] ^ 0xFFFF;
                p.w32(p.r[29].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r[2] << 16;
                p.r[3] = p.r[3] | p.r[2];
                p.w32(p.r[28].wrapping_add(0x00000364), p.r[3]);
                p.pc = 0x8014A4E4;
            }
            0x8014A4E4 => {
                p.cycles += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014A4F0 => {
                p.cycles += 5;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[4] != p.r[2];
                p.r[2] = 0xFFFF0000;
                p.pc = if b_taken { 0x8014A510 } else { 0x8014A504 };
            }
            0x8014A504 => {
                p.cycles += 3;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000360));
                p.r[2] = p.r[3] & p.r[2];
                p.pc = 0x8014A528;
            }
            0x8014A510 => {
                p.cycles += 2;
                let b_taken = p.r[4] == 0u32;
                p.pc = if b_taken { 0x8014A524 } else { 0x8014A518 };
            }
            0x8014A518 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000360));
                p.pc = 0x8014A528;
            }
            0x8014A524 => {
                p.cycles += 1;
                p.r[2] = p.r16(p.r[28].wrapping_add(0x00000360)) as u32;
                p.pc = 0x8014A528;
            }
            0x8014A528 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014A530 => {
                p.cycles += 5;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[4] != p.r[2];
                p.r[3] = 0xFFFF0000;
                p.pc = if b_taken { 0x8014A550 } else { 0x8014A544 };
            }
            0x8014A544 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000360));
                p.r[2] = p.r[2] & p.r[3];
                p.pc = 0x8014A55C;
                return;
            }
            0x8014A550 => {
                p.cycles += 2;
                let b_taken = p.r[4] != 0u32;
                p.pc = if b_taken { 0x8014A570 } else { 0x8014A558 };
                if b_taken { return; }
            }
            0x8014A558 => {
                p.cycles += 1;
                p.r[2] = p.r16(p.r[28].wrapping_add(0x00000360)) as u32;
                p.pc = 0x8014A55C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014a55c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014A55C => {
                p.cycles += 5;
                                p.r[2] = p.r[5] | p.r[2];
                p.w32(p.r[28].wrapping_add(0x00000360), p.r[2]);
                p.pc = 0x8014A574;
            }
            0x8014A570 => {
                p.cycles += 1;
                p.w32(p.r[28].wrapping_add(0x00000360), p.r[5]);
                p.pc = 0x8014A574;
            }
            0x8014A574 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014A57C => {
                p.cycles += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0u32.wrapping_add(0u32);
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[2] = 0u32 | 0x2;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                let b_taken = p.r[5] != p.r[2];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.pc = if b_taken { 0x8014A5DC } else { 0x8014A5A0 };
            }
            0x8014A5A0 => {
                p.cycles += 5;
                p.r[2] = p.r[4] << 16;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[31] = 0x8014A5B4;
                p.r[5] = 0u32 | 0x1;
                p.pc = 0x8014A57C;
                return;
            }
            0x8014A5B4 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x8014A5D4 } else { 0x8014A5C0 };
            }
            0x8014A5C0 => {
                p.cycles += 2;
                p.r[31] = 0x8014A5C8;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x8014A57C;
                return;
            }
            0x8014A5C8 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.pc = if b_taken { 0x8014A690 } else { 0x8014A5D4 };
                if b_taken { return; }
            }
            0x8014A5D4 => {
                p.cycles += 2;
                p.r[16] = 0u32 | 0x1;
                p.pc = 0x8014A68C;
                return;
            }
            0x8014A5DC => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000360));
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[5] != p.r[2];
                p.r[2] = p.r[4].wrapping_add(0xFFFFFFFF);
                p.pc = if b_taken { 0x8014A5F0 } else { 0x8014A5EC };
            }
            0x8014A5EC => {
                p.cycles += 1;
                p.r[3] = p.r[3] >> 16;
                p.pc = 0x8014A5F0;
            }
            0x8014A5F0 => {
                p.cycles += 5;
                p.r[2] = p.r[2] << 16;
                p.r[4] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if p.r[4] < 0x0000000E { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] << 2;
                p.pc = if b_taken { 0x8014A68C } else { 0x8014A604 };
                if b_taken { return; }
            }
            0x8014A604 => {
                p.cycles += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00000E80));
                                let j_tgt = p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x8014A61C => {
                p.cycles += 2;
                p.r[2] = p.r[3] >> 11;
                p.pc = 0x8014A688;
                return;
            }
            0x8014A624 => {
                p.cycles += 2;
                p.r[2] = p.r[3] >> 8;
                p.pc = 0x8014A688;
                return;
            }
            0x8014A62C => {
                p.cycles += 2;
                p.r[2] = p.r[3] >> 2;
                p.pc = 0x8014A688;
                return;
            }
            0x8014A634 => {
                p.cycles += 2;
                p.r[16] = p.r[3] & 0x1;
                p.pc = 0x8014A68C;
                return;
            }
            0x8014A63C => {
                p.cycles += 2;
                p.r[2] = p.r[3] >> 12;
                p.pc = 0x8014A688;
                return;
            }
            0x8014A644 => {
                p.cycles += 2;
                p.r[2] = p.r[3] >> 14;
                p.pc = 0x8014A688;
                return;
            }
            0x8014A64C => {
                p.cycles += 2;
                p.r[2] = p.r[3] >> 15;
                p.pc = 0x8014A688;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014a654(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014A654 => {
                p.cycles += 2;
                p.r[2] = p.r[3] >> 13;
                p.pc = 0x8014A688;
            }
            0x8014A65C => {
                p.cycles += 2;
                p.r[2] = p.r[3] >> 3;
                p.pc = 0x8014A688;
            }
            0x8014A664 => {
                p.cycles += 2;
                p.r[2] = p.r[3] >> 1;
                p.pc = 0x8014A688;
            }
            0x8014A66C => {
                p.cycles += 2;
                p.r[2] = p.r[3] >> 4;
                p.pc = 0x8014A688;
            }
            0x8014A674 => {
                p.cycles += 2;
                p.r[2] = p.r[3] >> 6;
                p.pc = 0x8014A688;
            }
            0x8014A67C => {
                p.cycles += 2;
                p.r[2] = p.r[3] >> 7;
                p.pc = 0x8014A688;
            }
            0x8014A684 => {
                p.cycles += 1;
                p.r[2] = p.r[3] >> 5;
                p.pc = 0x8014A688;
            }
            0x8014A688 => {
                p.cycles += 1;
                p.r[16] = p.r[2] & 0x1;
                p.pc = 0x8014A68C;
            }
            0x8014A68C => {
                p.cycles += 1;
                p.r[2] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8014A690;
            }
            0x8014A690 => {
                p.cycles += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8014A6A8 => {
                p.cycles += 3;
                p.r[5] = p.r[5] << 16;
                let b_taken = p.r[5] != 0u32;
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8014A6C0 } else { 0x8014A6B4 };
            }
            0x8014A6B4 => {
                p.cycles += 3;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000360));
                p.r[2] = p.r[4].wrapping_add(0xFFFFFFFF);
                p.pc = 0x8014A6C8;
            }
            0x8014A6C0 => {
                p.cycles += 2;
                p.r[3] = p.r16(p.r[28].wrapping_add(0x00000362)) as u32;
                p.r[2] = p.r[4].wrapping_add(0xFFFFFFFF);
                p.pc = 0x8014A6C8;
            }
            0x8014A6C8 => {
                p.cycles += 5;
                p.r[2] = p.r[2] << 16;
                p.r[4] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if p.r[4] < 0x00000009 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8014A748 } else { 0x8014A6DC };
                if b_taken { return; }
            }
            0x8014A6DC => {
                p.cycles += 7;
                p.r[2] = p.r[4] << 2;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x00000EB8));
                                let j_tgt = p.r[2];
                p.pc = j_tgt;
                return;
            }
            0x8014A6F8 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x180B;
                p.pc = 0x8014A73C;
                return;
            }
            0x8014A700 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x30C9;
                p.pc = 0x8014A73C;
                return;
            }
            0x8014A708 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0xC036;
                p.pc = 0x8014A73C;
                return;
            }
            0x8014A710 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0xC035;
                p.pc = 0x8014A73C;
                return;
            }
            0x8014A718 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x30CA;
                p.pc = 0x8014A73C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8014a720(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8014A720 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x3000;
                p.pc = 0x8014A73C;
            }
            0x8014A728 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0xC0;
                p.pc = 0x8014A73C;
            }
            0x8014A730 => {
                p.cycles += 2;
                p.r[2] = 0u32 | 0x30C0;
                p.pc = 0x8014A73C;
            }
            0x8014A738 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0xC030;
                p.pc = 0x8014A73C;
            }
            0x8014A73C => {
                p.cycles += 2;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x8014A748 } else { 0x8014A744 };
            }
            0x8014A744 => {
                p.cycles += 1;
                p.r[6] = 0u32 | 0x1;
                p.pc = 0x8014A748;
            }
            0x8014A748 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[6].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            0x8014A750 => {
                p.cycles += 2;
                let b_taken = p.r[4] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8014A764 } else { 0x8014A758 };
            }
            0x8014A758 => {
                p.cycles += 3;
                p.r[2] = p.r16(p.r[28].wrapping_add(0x00000360)) as u32;
                p.pc = 0x8014A77C;
            }
            0x8014A764 => {
                p.cycles += 2;
                let b_taken = p.r[4] != p.r[2];
                p.pc = if b_taken { 0x8014A778 } else { 0x8014A76C };
            }
            0x8014A76C => {
                p.cycles += 3;
                p.r[2] = p.r16(p.r[28].wrapping_add(0x00000362)) as u32;
                p.pc = 0x8014A77C;
            }
            0x8014A778 => {
                p.cycles += 1;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000360));
                p.pc = 0x8014A77C;
            }
            0x8014A77C => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.r[2] = if 0u32 < p.r[2] { 1 } else { 0 };
                p.pc = j_tgt;
                return;
            }
            0x8014A784 => {
                p.cycles += 2;
                let b_taken = p.r[4] != 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x8014A798 } else { 0x8014A78C };
            }
            0x8014A78C => {
                p.cycles += 3;
                p.r[2] = p.r16(p.r[28].wrapping_add(0x00000364)) as u32;
                p.pc = 0x8014A7B0;
            }
            0x8014A798 => {
                p.cycles += 2;
                let b_taken = p.r[4] != p.r[2];
                p.pc = if b_taken { 0x8014A7AC } else { 0x8014A7A0 };
            }
            0x8014A7A0 => {
                p.cycles += 3;
                p.r[2] = p.r16(p.r[28].wrapping_add(0x00000366)) as u32;
                p.pc = 0x8014A7B0;
            }
            0x8014A7AC => {
                p.cycles += 1;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000364));
                p.pc = 0x8014A7B0;
            }
            0x8014A7B0 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.r[2] = if 0u32 < p.r[2] { 1 } else { 0 };
                p.pc = j_tgt;
                return;
            }
            0x8014A7B8 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0u32 | 0x2;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                let b_taken = p.r[4] != p.r[2];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = if b_taken { 0x8014A800 } else { 0x8014A7CC };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

