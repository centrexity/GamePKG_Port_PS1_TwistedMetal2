// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x8010C4C8 {
        if v_pc >= 0x8010BC18 && v_pc <= 0x8010BD2C { f_8010bc18(p); return; }
        if v_pc >= 0x8010BD3C && v_pc <= 0x8010BE4C { f_8010bd3c(p); return; }
        if v_pc >= 0x8010BE54 && v_pc <= 0x8010BEFC { f_8010be54(p); return; }
        if v_pc >= 0x8010BF0C && v_pc <= 0x8010BFB8 { f_8010bf0c(p); return; }
        if v_pc >= 0x8010BFC4 && v_pc <= 0x8010C158 { f_8010bfc4(p); return; }
        if v_pc >= 0x8010C160 && v_pc <= 0x8010C2B4 { f_8010c160(p); return; }
        if v_pc >= 0x8010C2C0 && v_pc <= 0x8010C3A0 { f_8010c2c0(p); return; }
        if v_pc >= 0x8010C3A8 && v_pc <= 0x8010C4C4 { f_8010c3a8(p); return; }
    } else {
        if v_pc >= 0x8010C4C8 && v_pc <= 0x8010C5A8 { f_8010c4c8(p); return; }
        if v_pc >= 0x8010C5B0 && v_pc <= 0x8010C6D4 { f_8010c5b0(p); return; }
        if v_pc >= 0x8010C6D8 && v_pc <= 0x8010C7B8 { f_8010c6d8(p); return; }
        if v_pc >= 0x8010C7C8 && v_pc <= 0x8010C8A0 { f_8010c7c8(p); return; }
        if v_pc >= 0x8010C8B8 && v_pc <= 0x8010C98C { f_8010c8b8(p); return; }
        if v_pc >= 0x8010C990 && v_pc <= 0x8010CA60 { f_8010c990(p); return; }
        if v_pc >= 0x8010CA6C && v_pc <= 0x8010CB7C { f_8010ca6c(p); return; }
        if v_pc >= 0x8010CB84 && v_pc <= 0x8010CDA4 { f_8010cb84(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_8010bc18(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010BC18 => {
                p.cycles += 19;
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFF0FC);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[4]);
                p.r[7] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000A8));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000004));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x000000B0));
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x8010BC68 } else { 0x8010BC64 };
            }
            0x8010BC64 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x8010BC68;
            }
            0x8010BC68 => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010BC78 } else { 0x8010BC74 };
            }
            0x8010BC74 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010BC78;
            }
            0x8010BC78 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010BC88 } else { 0x8010BC84 };
            }
            0x8010BC84 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010BC88;
            }
            0x8010BC88 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010BCC4 } else { 0x8010BC94 };
            }
            0x8010BC94 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010BCB0 } else { 0x8010BCAC };
            }
            0x8010BCAC => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010BCB0;
            }
            0x8010BCB0 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010BD70 } else { 0x8010BCBC };
                if b_taken { return; }
            }
            0x8010BCBC => {
                p.cycles += 2;
                p.pc = 0x8010BCEC;
            }
            0x8010BCC4 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010BCE0 } else { 0x8010BCDC };
            }
            0x8010BCDC => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010BCE0;
            }
            0x8010BCE0 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010BD70 } else { 0x8010BCEC };
                if b_taken { return; }
            }
            0x8010BCEC => {
                p.cycles += 8;
                p.r[6] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010BD10 } else { 0x8010BD0C };
            }
            0x8010BD0C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010BD10;
            }
            0x8010BD10 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010BD20 } else { 0x8010BD1C };
            }
            0x8010BD1C => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010BD20;
            }
            0x8010BD20 => {
                p.cycles += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010BD3C } else { 0x8010BD2C };
                if b_taken { return; }
            }
            0x8010BD2C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x8010BD4C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010bd3c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010BD3C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x8010BD4C;
            }
            0x8010BD4C => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010BD58 } else { 0x8010BD54 };
            }
            0x8010BD54 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010BD58;
            }
            0x8010BD58 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 50 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = if b_taken { 0x8010BDA0 } else { 0x8010BD68 };
            }
            0x8010BD68 => {
                p.cycles += 2;
                p.r[19] = p.r[19].wrapping_add(0x00000001);
                p.pc = 0x8010BDAC;
            }
            0x8010BD70 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010BD90 } else { 0x8010BD8C };
            }
            0x8010BD8C => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010BD90;
            }
            0x8010BD90 => {
                p.cycles += 4;
                p.r[3] = ((p.r[3] as i32) >> 3) as u32;
                p.r[3] = if (p.r[3] as i32) < 50 { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = if b_taken { 0x8010BDA8 } else { 0x8010BDA0 };
            }
            0x8010BDA0 => {
                p.cycles += 2;
                p.r[31] = 0x8010BDA8;
                p.r[5] = p.r[29].wrapping_add(0x00000028);
                p.pc = 0x80127228;
                return;
            }
            0x8010BDA8 => {
                p.cycles += 1;
                p.r[19] = p.r[19].wrapping_add(0x00000001);
                p.pc = 0x8010BDAC;
            }
            0x8010BDAC => {
                p.cycles += 3;
                p.r[2] = if (p.r[19] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x0000003C);
                p.pc = if b_taken { 0x8010BC00 } else { 0x8010BDB8 };
                if b_taken { return; }
            }
            0x8010BDB8 => {
                p.cycles += 12;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000068));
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
                p.pc = j_tgt;
                return;
            }
            0x8010BDE8 => {
                p.cycles += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[6].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[7].wrapping_add(0u32);
                let b_taken = p.r[16] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.pc = if b_taken { 0x8010BEB0 } else { 0x8010BE14 };
                if b_taken { return; }
            }
            0x8010BE14 => {
                p.cycles += 2;
                p.r[31] = 0x8010BE1C;
                p.pc = 0x80138888;
                return;
            }
            0x8010BE1C => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010BE68 } else { 0x8010BE28 };
                if b_taken { return; }
            }
            0x8010BE28 => {
                p.cycles += 2;
                p.r[31] = 0x8010BE30;
                p.pc = 0x80138888;
                return;
            }
            0x8010BE30 => {
                p.cycles += 3;
                p.op_div(p.r[2], p.r[16]);
                let b_taken = p.r[16] != 0u32;
                p.pc = if b_taken { 0x8010BE40 } else { 0x8010BE3C };
            }
            0x8010BE3C => {
                p.cycles += 1;
                p.on_break(0x8010BE3C);
                return;
            }
            0x8010BE40 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[16] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x8010BE58 } else { 0x8010BE4C };
                if b_taken { return; }
            }
            0x8010BE4C => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x8010BE58 } else { 0x8010BE54 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010be54(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010BE54 => {
                p.cycles += 1;
                p.on_break(0x8010BE54);
                return;
            }
            0x8010BE58 => {
                p.cycles += 4;
                p.r[2] = p.lo;
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000000));
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.pc = 0x8010BEA8;
            }
            0x8010BE68 => {
                p.cycles += 2;
                p.r[31] = 0x8010BE70;
                p.pc = 0x80138888;
                return;
            }
            0x8010BE70 => {
                p.cycles += 3;
                p.op_div(p.r[2], p.r[16]);
                let b_taken = p.r[16] != 0u32;
                p.pc = if b_taken { 0x8010BE80 } else { 0x8010BE7C };
            }
            0x8010BE7C => {
                p.cycles += 1;
                p.on_break(0x8010BE7C);
                return;
            }
            0x8010BE80 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[16] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x8010BE98 } else { 0x8010BE8C };
            }
            0x8010BE8C => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x8010BE98 } else { 0x8010BE94 };
            }
            0x8010BE94 => {
                p.cycles += 1;
                p.on_break(0x8010BE94);
                return;
            }
            0x8010BE98 => {
                p.cycles += 4;
                p.r[2] = p.lo;
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000000));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.pc = 0x8010BEA8;
            }
            0x8010BEA8 => {
                p.cycles += 2;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00003F2C), p.r[3]);
                p.pc = 0x8010BEB0;
            }
            0x8010BEB0 => {
                p.cycles += 2;
                let b_taken = p.r[17] == 0u32;
                p.pc = if b_taken { 0x8010BF54 } else { 0x8010BEB8 };
                if b_taken { return; }
            }
            0x8010BEB8 => {
                p.cycles += 2;
                p.r[31] = 0x8010BEC0;
                p.pc = 0x80138888;
                return;
            }
            0x8010BEC0 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010BF0C } else { 0x8010BECC };
                if b_taken { return; }
            }
            0x8010BECC => {
                p.cycles += 2;
                p.r[31] = 0x8010BED4;
                p.pc = 0x80138888;
                return;
            }
            0x8010BED4 => {
                p.cycles += 3;
                p.op_div(p.r[2], p.r[17]);
                let b_taken = p.r[17] != 0u32;
                p.pc = if b_taken { 0x8010BEE4 } else { 0x8010BEE0 };
            }
            0x8010BEE0 => {
                p.cycles += 1;
                p.on_break(0x8010BEE0);
                return;
            }
            0x8010BEE4 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[17] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x8010BEFC } else { 0x8010BEF0 };
            }
            0x8010BEF0 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x8010BEFC } else { 0x8010BEF8 };
            }
            0x8010BEF8 => {
                p.cycles += 1;
                p.on_break(0x8010BEF8);
                return;
            }
            0x8010BEFC => {
                p.cycles += 4;
                p.r[2] = p.lo;
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000004));
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.pc = 0x8010BF4C;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010bf0c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010BF0C => {
                p.cycles += 2;
                p.r[31] = 0x8010BF14;
                p.pc = 0x80138888;
                return;
            }
            0x8010BF14 => {
                p.cycles += 3;
                p.op_div(p.r[2], p.r[17]);
                let b_taken = p.r[17] != 0u32;
                p.pc = if b_taken { 0x8010BF24 } else { 0x8010BF20 };
            }
            0x8010BF20 => {
                p.cycles += 1;
                p.on_break(0x8010BF20);
                return;
            }
            0x8010BF24 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[17] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x8010BF3C } else { 0x8010BF30 };
            }
            0x8010BF30 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x8010BF3C } else { 0x8010BF38 };
            }
            0x8010BF38 => {
                p.cycles += 1;
                p.on_break(0x8010BF38);
                return;
            }
            0x8010BF3C => {
                p.cycles += 4;
                p.r[2] = p.lo;
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000004));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.pc = 0x8010BF4C;
            }
            0x8010BF4C => {
                p.cycles += 2;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00003F30), p.r[3]);
                p.pc = 0x8010BF54;
            }
            0x8010BF54 => {
                p.cycles += 2;
                let b_taken = p.r[19] == 0u32;
                p.pc = if b_taken { 0x8010BFF8 } else { 0x8010BF5C };
                if b_taken { return; }
            }
            0x8010BF5C => {
                p.cycles += 2;
                p.r[31] = 0x8010BF64;
                p.pc = 0x80138888;
                return;
            }
            0x8010BF64 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010BFB0 } else { 0x8010BF70 };
            }
            0x8010BF70 => {
                p.cycles += 2;
                p.r[31] = 0x8010BF78;
                p.pc = 0x80138888;
                return;
            }
            0x8010BF78 => {
                p.cycles += 3;
                p.op_div(p.r[2], p.r[19]);
                let b_taken = p.r[19] != 0u32;
                p.pc = if b_taken { 0x8010BF88 } else { 0x8010BF84 };
            }
            0x8010BF84 => {
                p.cycles += 1;
                p.on_break(0x8010BF84);
                return;
            }
            0x8010BF88 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[19] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x8010BFA0 } else { 0x8010BF94 };
            }
            0x8010BF94 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x8010BFA0 } else { 0x8010BF9C };
            }
            0x8010BF9C => {
                p.cycles += 1;
                p.on_break(0x8010BF9C);
                return;
            }
            0x8010BFA0 => {
                p.cycles += 4;
                p.r[2] = p.lo;
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000008));
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.pc = 0x8010BFF0;
                return;
            }
            0x8010BFB0 => {
                p.cycles += 2;
                p.r[31] = 0x8010BFB8;
                p.pc = 0x80138888;
                return;
            }
            0x8010BFB8 => {
                p.cycles += 3;
                p.op_div(p.r[2], p.r[19]);
                let b_taken = p.r[19] != 0u32;
                p.pc = if b_taken { 0x8010BFC8 } else { 0x8010BFC4 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010bfc4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010BFC4 => {
                p.cycles += 1;
                p.on_break(0x8010BFC4);
                return;
            }
            0x8010BFC8 => {
                p.cycles += 3;
                p.r[1] = 0u32.wrapping_add(0xFFFFFFFF);
                let b_taken = p.r[19] != p.r[1];
                p.r[1] = 0x80000000;
                p.pc = if b_taken { 0x8010BFE0 } else { 0x8010BFD4 };
            }
            0x8010BFD4 => {
                p.cycles += 2;
                let b_taken = p.r[2] != p.r[1];
                p.pc = if b_taken { 0x8010BFE0 } else { 0x8010BFDC };
            }
            0x8010BFDC => {
                p.cycles += 1;
                p.on_break(0x8010BFDC);
                return;
            }
            0x8010BFE0 => {
                p.cycles += 4;
                p.r[2] = p.lo;
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000008));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.pc = 0x8010BFF0;
            }
            0x8010BFF0 => {
                p.cycles += 2;
                p.r[1] = 0x80180000;
                p.w32(p.r[1].wrapping_add(0x00003F34), p.r[3]);
                p.pc = 0x8010BFF8;
            }
            0x8010BFF8 => {
                p.cycles += 10;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00003F2C);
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
            0x8010C020 => {
                p.cycles += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[31] = 0x8010C040;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.pc = 0x8010C118;
                return;
            }
            0x8010C040 => {
                p.cycles += 4;
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.r[2] = if (p.r[3] as i32) < 30 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 2;
                p.pc = if b_taken { 0x8010C0F8 } else { 0x8010C050 };
            }
            0x8010C050 => {
                p.cycles += 25;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 3;
                p.r[3] = 0u32 | 0x1;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w8(p.r[1].wrapping_add(0x000042C4), p.r[3] as u8);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w16(p.r[1].wrapping_add(0x000042C8), 0u32 as u16);
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x000042CC), p.r[3]);
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000004));
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x000042D0), p.r[3]);
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000008));
                p.r[18] = 0u32.wrapping_add(0u32);
                p.r[3] = 0x80180000;
                p.r[3] = p.r[3].wrapping_add(0x000042D8);
                p.r[17] = p.r[2].wrapping_add(p.r[3]);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x000042D4), p.r[4]);
                p.pc = 0x8010C0B4;
            }
            0x8010C0B4 => {
                p.cycles += 5;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[5] = 0u32 | 0xCC;
                p.r[6] = 0u32 | 0xCC;
                p.r[31] = 0x8010C0C8;
                p.r[7] = 0u32 | 0x555;
                p.pc = 0x8010BDE8;
                return;
            }
            0x8010C0C8 => {
                p.cycles += 4;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8010C0D8;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80111F48;
                return;
            }
            0x8010C0D8 => {
                p.cycles += 4;
                p.w32(p.r[17].wrapping_add(0x00000000), p.r[2]);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x8010C0E8;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801121D4;
                return;
            }
            0x8010C0E8 => {
                p.cycles += 4;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[2] = if (p.r[18] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8010C0B4 } else { 0x8010C0F8 };
                if p.cycles >= p.next_event { return; }
            }
            0x8010C0F8 => {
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
            0x8010C118 => {
                p.cycles += 5;
                p.r[2] = 0x80180000;
                p.r[2] = (p.r8(p.r[2].wrapping_add(0x000042C4)) as i8 as i32) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8010C158 } else { 0x8010C12C };
            }
            0x8010C12C => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_add(0u32);
                p.pc = 0x8010C130;
            }
            0x8010C130 => {
                p.cycles += 3;
                p.r[2] = if (p.r[3] as i32) < 30 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010C158 } else { 0x8010C13C };
            }
            0x8010C13C => {
                p.cycles += 7;
                p.r[4] = p.r[4].wrapping_add(0x00000028);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x000042C4)) as i8 as i32) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.pc = if b_taken { 0x8010C130 } else { 0x8010C158 };
                if p.cycles >= p.next_event { return; }
            }
            0x8010C158 => {
                p.cycles += 2;
                let j_tgt = p.r[31];
                p.r[2] = p.r[3].wrapping_add(0u32);
                p.pc = j_tgt;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010c160(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010C160 => {
                p.cycles += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF98);
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[17]);
                p.r[31] = 0x8010C190;
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[16]);
                p.pc = 0x8011CEDC;
                return;
            }
            0x8010C190 => {
                p.cycles += 2;
                p.r[31] = 0x8010C198;
                p.r[22] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8011D0E0;
                return;
            }
            0x8010C198 => {
                p.cycles += 5;
                p.r[23] = p.r[2].wrapping_add(0u32);
                p.r[30] = 0u32.wrapping_add(0u32);
                p.r[21] = 0x80180000;
                p.r[21] = p.r[21].wrapping_add(0x000042CC);
                p.r[20] = 0u32.wrapping_add(0u32);
                p.pc = 0x8010C1AC;
            }
            0x8010C1AC => {
                p.cycles += 6;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[20]);
                p.r[2] = (p.r8(p.r[1].wrapping_add(0x000042C4)) as i8 as i32) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010CA6C } else { 0x8010C1C4 };
                if b_taken { return; }
            }
            0x8010C1C4 => {
                p.cycles += 13;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[20]);
                p.r[2] = p.r16(p.r[1].wrapping_add(0x000042C8)) as u32;
                                p.r[3] = p.r[2].wrapping_add(0x00000001);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 100 { 1 } else { 0 };
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[20]);
                p.w16(p.r[1].wrapping_add(0x000042C8), p.r[3] as u16);
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[3] << 16;
                p.pc = if b_taken { 0x8010C248 } else { 0x8010C1F8 };
            }
            0x8010C1F8 => {
                p.cycles += 7;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[20]);
                p.w8(p.r[1].wrapping_add(0x000042C4), 0u32 as u8);
                p.r[18] = 0u32.wrapping_add(0u32);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x000042D8);
                p.r[3] = p.r[20].wrapping_add(p.r[2]);
                p.pc = 0x8010C214;
            }
            0x8010C214 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010C230 } else { 0x8010C224 };
            }
            0x8010C224 => {
                p.cycles += 3;
                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000000));
                                p.w16(p.r[2].wrapping_add(0x0000000C), 0u32 as u16);
                p.pc = 0x8010C230;
            }
            0x8010C230 => {
                p.cycles += 4;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[2] = if (p.r[18] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                p.pc = if b_taken { 0x8010C214 } else { 0x8010C240 };
                if p.cycles >= p.next_event { return; }
            }
            0x8010C240 => {
                p.cycles += 2;
                p.r[21] = p.r[21].wrapping_add(0x00000028);
                p.pc = 0x8010CA70;
                return;
            }
            0x8010C248 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 21 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010CA6C } else { 0x8010C258 };
                if b_taken { return; }
            }
            0x8010C258 => {
                p.cycles += 2;
                let b_taken = (p.r[22] as i32) <= 0;
                p.r[18] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8010C47C } else { 0x8010C260 };
                if b_taken { return; }
            }
            0x8010C260 => {
                p.cycles += 1;
                p.r[19] = p.r[21].wrapping_add(0u32);
                p.pc = 0x8010C264;
            }
            0x8010C264 => {
                p.cycles += 2;
                p.r[31] = 0x8010C26C;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8011CB50;
                return;
            }
            0x8010C26C => {
                p.cycles += 3;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x8010C278;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8011CEE8;
                return;
            }
            0x8010C278 => {
                p.cycles += 10;
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000A8));
                p.r[17] = p.r[2].wrapping_add(0u32);
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000004));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x000000AC));
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[16].wrapping_add(0x000000B0));
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x8010C2A4 } else { 0x8010C2A0 };
            }
            0x8010C2A0 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x8010C2A4;
            }
            0x8010C2A4 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010C2B4 } else { 0x8010C2B0 };
            }
            0x8010C2B0 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010C2B4;
            }
            0x8010C2B4 => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010C2C4 } else { 0x8010C2C0 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010c2c0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010C2C0 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010C2C4;
            }
            0x8010C2C4 => {
                p.cycles += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x8010C300 } else { 0x8010C2D0 };
            }
            0x8010C2D0 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010C2EC } else { 0x8010C2E8 };
            }
            0x8010C2E8 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010C2EC;
            }
            0x8010C2EC => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010C3A8 } else { 0x8010C2F8 };
                if b_taken { return; }
            }
            0x8010C2F8 => {
                p.cycles += 2;
                p.pc = 0x8010C328;
            }
            0x8010C300 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010C31C } else { 0x8010C318 };
            }
            0x8010C318 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010C31C;
            }
            0x8010C31C => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010C3A8 } else { 0x8010C328 };
                if b_taken { return; }
            }
            0x8010C328 => {
                p.cycles += 7;
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x000000AC));
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x000000B0));
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010C348 } else { 0x8010C344 };
            }
            0x8010C344 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010C348;
            }
            0x8010C348 => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010C358 } else { 0x8010C354 };
            }
            0x8010C354 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010C358;
            }
            0x8010C358 => {
                p.cycles += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x8010C374 } else { 0x8010C364 };
            }
            0x8010C364 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x8010C384;
            }
            0x8010C374 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x8010C384;
            }
            0x8010C384 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010C390 } else { 0x8010C38C };
            }
            0x8010C38C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010C390;
            }
            0x8010C390 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 25 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010C3D4 } else { 0x8010C3A0 };
                if b_taken { return; }
            }
            0x8010C3A0 => {
                p.cycles += 2;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.pc = 0x8010C470;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010c3a8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010C3A8 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010C3C4 } else { 0x8010C3C0 };
            }
            0x8010C3C0 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010C3C4;
            }
            0x8010C3C4 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 25 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010C46C } else { 0x8010C3D4 };
            }
            0x8010C3D4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000B6)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010C46C } else { 0x8010C3E4 };
            }
            0x8010C3E4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000AA)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010C46C } else { 0x8010C3F4 };
            }
            0x8010C3F4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000D3)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010C430 } else { 0x8010C404 };
            }
            0x8010C404 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000D3)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010C46C } else { 0x8010C414 };
            }
            0x8010C414 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x000007FA)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 50 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010C46C } else { 0x8010C430 };
            }
            0x8010C430 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000BD)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010C46C } else { 0x8010C440 };
            }
            0x8010C440 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000BF)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0x000006FC);
                p.pc = if b_taken { 0x8010C46C } else { 0x8010C450 };
            }
            0x8010C450 => {
                p.cycles += 6;
                p.r[5] = 0u32 | 0x1;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[17].wrapping_add(0x000000B6), p.r[2] as u8);
                p.w16(p.r[17].wrapping_add(0x0000016E), 0u32 as u16);
                p.r[31] = 0x8010C468;
                p.pc = 0x80111D84;
                return;
            }
            0x8010C468 => {
                p.cycles += 1;
                p.w32(p.r[17].wrapping_add(0x0000080C), p.r[2]);
                p.pc = 0x8010C46C;
            }
            0x8010C46C => {
                p.cycles += 1;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.pc = 0x8010C470;
            }
            0x8010C470 => {
                p.cycles += 3;
                p.r[2] = if (p.r[18] as i32) < (p.r[22] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010C264 } else { 0x8010C47C };
                if b_taken { return; }
            }
            0x8010C47C => {
                p.cycles += 2;
                let b_taken = (p.r[23] as i32) <= 0;
                p.r[18] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8010C654 } else { 0x8010C484 };
                if b_taken { return; }
            }
            0x8010C484 => {
                p.cycles += 1;
                p.r[19] = p.r[21].wrapping_add(0u32);
                p.pc = 0x8010C488;
            }
            0x8010C488 => {
                p.cycles += 2;
                p.r[31] = 0x8010C490;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8011CB70;
                return;
            }
            0x8010C490 => {
                p.cycles += 3;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x8010C49C;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8011D0EC;
                return;
            }
            0x8010C49C => {
                p.cycles += 10;
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000A8));
                p.r[17] = p.r[2].wrapping_add(0u32);
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000004));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x000000AC));
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[16].wrapping_add(0x000000B0));
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x8010C4C8 } else { 0x8010C4C4 };
                if b_taken { return; }
            }
            0x8010C4C4 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x8010C4C8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010c4c8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010C4C8 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010C4D8 } else { 0x8010C4D4 };
            }
            0x8010C4D4 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010C4D8;
            }
            0x8010C4D8 => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010C4E8 } else { 0x8010C4E4 };
            }
            0x8010C4E4 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010C4E8;
            }
            0x8010C4E8 => {
                p.cycles += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x8010C524 } else { 0x8010C4F4 };
            }
            0x8010C4F4 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010C510 } else { 0x8010C50C };
            }
            0x8010C50C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010C510;
            }
            0x8010C510 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010C5CC } else { 0x8010C51C };
                if b_taken { return; }
            }
            0x8010C51C => {
                p.cycles += 2;
                p.pc = 0x8010C54C;
            }
            0x8010C524 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010C540 } else { 0x8010C53C };
            }
            0x8010C53C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010C540;
            }
            0x8010C540 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010C5CC } else { 0x8010C54C };
                if b_taken { return; }
            }
            0x8010C54C => {
                p.cycles += 7;
                p.r[3] = p.r32(p.r[19].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x000000AC));
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x000000B0));
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010C56C } else { 0x8010C568 };
            }
            0x8010C568 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010C56C;
            }
            0x8010C56C => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010C57C } else { 0x8010C578 };
            }
            0x8010C578 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010C57C;
            }
            0x8010C57C => {
                p.cycles += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x8010C598 } else { 0x8010C588 };
            }
            0x8010C588 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x8010C5A8;
            }
            0x8010C598 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x8010C5A8;
            }
            0x8010C5A8 => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010C5B4 } else { 0x8010C5B0 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010c5b0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010C5B0 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010C5B4;
            }
            0x8010C5B4 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 35 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010C5F8 } else { 0x8010C5C4 };
            }
            0x8010C5C4 => {
                p.cycles += 2;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.pc = 0x8010C648;
            }
            0x8010C5CC => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x000000A8));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010C5E8 } else { 0x8010C5E4 };
            }
            0x8010C5E4 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010C5E8;
            }
            0x8010C5E8 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 35 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010C644 } else { 0x8010C5F8 };
            }
            0x8010C5F8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000086)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010C644 } else { 0x8010C608 };
            }
            0x8010C608 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000008D)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010C644 } else { 0x8010C618 };
            }
            0x8010C618 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000008F)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0x0000073C);
                p.pc = if b_taken { 0x8010C644 } else { 0x8010C628 };
            }
            0x8010C628 => {
                p.cycles += 6;
                p.r[5] = 0u32 | 0x1;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[17].wrapping_add(0x00000086), p.r[2] as u8);
                p.w16(p.r[17].wrapping_add(0x0000051E), 0u32 as u16);
                p.r[31] = 0x8010C640;
                p.pc = 0x80111D84;
                return;
            }
            0x8010C640 => {
                p.cycles += 1;
                p.w32(p.r[17].wrapping_add(0x0000084C), p.r[2]);
                p.pc = 0x8010C644;
            }
            0x8010C644 => {
                p.cycles += 1;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.pc = 0x8010C648;
            }
            0x8010C648 => {
                p.cycles += 3;
                p.r[2] = if (p.r[18] as i32) < (p.r[23] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010C488 } else { 0x8010C654 };
                if b_taken { return; }
            }
            0x8010C654 => {
                p.cycles += 2;
                p.r[31] = 0x8010C65C;
                p.r[18] = 0u32.wrapping_add(0u32);
                p.pc = 0x80126454;
                return;
            }
            0x8010C65C => {
                p.cycles += 2;
                p.r[16] = p.r[21].wrapping_add(0u32);
                p.r[17] = p.r[2].wrapping_add(0u32);
                p.pc = 0x8010C664;
            }
            0x8010C664 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0u32.wrapping_add(0xFFFFFFFF);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                p.pc = if b_taken { 0x8010C808 } else { 0x8010C67C };
                if b_taken { return; }
            }
            0x8010C67C => {
                p.cycles += 18;
                p.r[5] = 0x800D0000;
                p.r[5] = p.r[5].wrapping_add(0xFFFFF0FC);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000000));
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[4]);
                p.r[7] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000A8));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x000000B0));
                let b_taken = (p.r[4] as i32) >= 0;
                p.pc = if b_taken { 0x8010C6C8 } else { 0x8010C6C4 };
            }
            0x8010C6C4 => {
                p.cycles += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.pc = 0x8010C6C8;
            }
            0x8010C6C8 => {
                p.cycles += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010C6D8 } else { 0x8010C6D4 };
                if b_taken { return; }
            }
            0x8010C6D4 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010C6D8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010c6d8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010C6D8 => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[6]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010C6E8 } else { 0x8010C6E4 };
            }
            0x8010C6E4 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010C6E8;
            }
            0x8010C6E8 => {
                p.cycles += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x8010C724 } else { 0x8010C6F4 };
            }
            0x8010C6F4 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010C710 } else { 0x8010C70C };
            }
            0x8010C70C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010C710;
            }
            0x8010C710 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010C7D0 } else { 0x8010C71C };
                if b_taken { return; }
            }
            0x8010C71C => {
                p.cycles += 2;
                p.pc = 0x8010C74C;
            }
            0x8010C724 => {
                p.cycles += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010C740 } else { 0x8010C73C };
            }
            0x8010C73C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010C740;
            }
            0x8010C740 => {
                p.cycles += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010C7D0 } else { 0x8010C74C };
                if b_taken { return; }
            }
            0x8010C74C => {
                p.cycles += 8;
                p.r[6] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010C770 } else { 0x8010C76C };
            }
            0x8010C76C => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010C770;
            }
            0x8010C770 => {
                p.cycles += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010C780 } else { 0x8010C77C };
            }
            0x8010C77C => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010C780;
            }
            0x8010C780 => {
                p.cycles += 3;
                p.r[3] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x8010C79C } else { 0x8010C78C };
            }
            0x8010C78C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x8010C7AC;
            }
            0x8010C79C => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.pc = 0x8010C7AC;
            }
            0x8010C7AC => {
                p.cycles += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.pc = if b_taken { 0x8010C7B8 } else { 0x8010C7B4 };
            }
            0x8010C7B4 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x8010C7B8;
            }
            0x8010C7B8 => {
                p.cycles += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 35 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = if b_taken { 0x8010C800 } else { 0x8010C7C8 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010c7c8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010C7C8 => {
                p.cycles += 2;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.pc = 0x8010C80C;
            }
            0x8010C7D0 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010C7F0 } else { 0x8010C7EC };
            }
            0x8010C7EC => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010C7F0;
            }
            0x8010C7F0 => {
                p.cycles += 4;
                p.r[3] = ((p.r[3] as i32) >> 3) as u32;
                p.r[3] = if (p.r[3] as i32) < 35 { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = if b_taken { 0x8010C808 } else { 0x8010C800 };
            }
            0x8010C800 => {
                p.cycles += 2;
                p.r[31] = 0x8010C808;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.pc = 0x80127228;
                return;
            }
            0x8010C808 => {
                p.cycles += 1;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.pc = 0x8010C80C;
            }
            0x8010C80C => {
                p.cycles += 3;
                p.r[2] = if (p.r[18] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x0000003C);
                p.pc = if b_taken { 0x8010C664 } else { 0x8010C818 };
                if b_taken { return; }
            }
            0x8010C818 => {
                p.cycles += 2;
                p.r[18] = 0u32 | 0x1;
                p.r[17] = p.r[21].wrapping_add(0u32);
                p.pc = 0x8010C820;
            }
            0x8010C820 => {
                p.cycles += 2;
                p.r[31] = 0x8010C828;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x800D667C;
                return;
            }
            0x8010C828 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[19] = p.r[3].wrapping_add(0u32);
                p.pc = if b_taken { 0x8010C844 } else { 0x8010C840 };
            }
            0x8010C840 => {
                p.cycles += 1;
                p.r[19] = 0u32.wrapping_sub(p.r[19]);
                p.pc = 0x8010C844;
            }
            0x8010C844 => {
                p.cycles += 2;
                p.r[31] = 0x8010C84C;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x800D667C;
                return;
            }
            0x8010C84C => {
                p.cycles += 6;
                p.r[16] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000000C));
                                p.r[16] = p.r[16].wrapping_sub(p.r[2]);
                let b_taken = (p.r[16] as i32) >= 0;
                p.pc = if b_taken { 0x8010C868 } else { 0x8010C864 };
            }
            0x8010C864 => {
                p.cycles += 1;
                p.r[16] = 0u32.wrapping_sub(p.r[16]);
                p.pc = 0x8010C868;
            }
            0x8010C868 => {
                p.cycles += 2;
                p.r[31] = 0x8010C870;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x800D667C;
                return;
            }
            0x8010C870 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000010));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010C88C } else { 0x8010C888 };
            }
            0x8010C888 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010C88C;
            }
            0x8010C88C => {
                p.cycles += 3;
                p.r[16] = if (p.r[16] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[16] == 0u32;
                p.pc = if b_taken { 0x8010C8D0 } else { 0x8010C898 };
                if b_taken { return; }
            }
            0x8010C898 => {
                p.cycles += 2;
                p.r[31] = 0x8010C8A0;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x800D667C;
                return;
            }
            0x8010C8A0 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000010));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010C8BC } else { 0x8010C8B8 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010c8b8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010C8B8 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010C8BC;
            }
            0x8010C8BC => {
                p.cycles += 3;
                p.r[3] = if (p.r[19] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x8010C9A8 } else { 0x8010C8C8 };
                if b_taken { return; }
            }
            0x8010C8C8 => {
                p.cycles += 2;
                p.pc = 0x8010C900;
            }
            0x8010C8D0 => {
                p.cycles += 2;
                p.r[31] = 0x8010C8D8;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x800D667C;
                return;
            }
            0x8010C8D8 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000000C));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010C8F4 } else { 0x8010C8F0 };
            }
            0x8010C8F0 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010C8F4;
            }
            0x8010C8F4 => {
                p.cycles += 3;
                p.r[3] = if (p.r[19] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x8010C9A8 } else { 0x8010C900 };
                if b_taken { return; }
            }
            0x8010C900 => {
                p.cycles += 2;
                p.r[31] = 0x8010C908;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x800D667C;
                return;
            }
            0x8010C908 => {
                p.cycles += 6;
                p.r[16] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000000C));
                                p.r[16] = p.r[16].wrapping_sub(p.r[2]);
                let b_taken = (p.r[16] as i32) >= 0;
                p.pc = if b_taken { 0x8010C924 } else { 0x8010C920 };
            }
            0x8010C920 => {
                p.cycles += 1;
                p.r[16] = 0u32.wrapping_sub(p.r[16]);
                p.pc = 0x8010C924;
            }
            0x8010C924 => {
                p.cycles += 2;
                p.r[31] = 0x8010C92C;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x800D667C;
                return;
            }
            0x8010C92C => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000010));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010C948 } else { 0x8010C944 };
            }
            0x8010C944 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010C948;
            }
            0x8010C948 => {
                p.cycles += 3;
                p.r[16] = if (p.r[16] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[16] == 0u32;
                p.pc = if b_taken { 0x8010C96C } else { 0x8010C954 };
            }
            0x8010C954 => {
                p.cycles += 2;
                p.r[31] = 0x8010C95C;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x800D667C;
                return;
            }
            0x8010C95C => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000010));
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.pc = 0x8010C984;
            }
            0x8010C96C => {
                p.cycles += 2;
                p.r[31] = 0x8010C974;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x800D667C;
                return;
            }
            0x8010C974 => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x0000000C));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.pc = 0x8010C984;
            }
            0x8010C984 => {
                p.cycles += 2;
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010C990 } else { 0x8010C98C };
                if b_taken { return; }
            }
            0x8010C98C => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010C990;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010c990(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010C990 => {
                p.cycles += 4;
                p.r[3] = ((p.r[3] as i32) >> 3) as u32;
                p.r[3] = if (p.r[3] as i32) < 35 { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.pc = if b_taken { 0x8010C9DC } else { 0x8010C9A0 };
            }
            0x8010C9A0 => {
                p.cycles += 2;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.pc = 0x8010CA60;
            }
            0x8010C9A8 => {
                p.cycles += 2;
                p.r[31] = 0x8010C9B0;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x800D667C;
                return;
            }
            0x8010C9B0 => {
                p.cycles += 6;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000000));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.pc = if b_taken { 0x8010C9CC } else { 0x8010C9C8 };
            }
            0x8010C9C8 => {
                p.cycles += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.pc = 0x8010C9CC;
            }
            0x8010C9CC => {
                p.cycles += 4;
                p.r[3] = ((p.r[3] as i32) >> 3) as u32;
                p.r[3] = if (p.r[3] as i32) < 35 { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                p.pc = if b_taken { 0x8010CA5C } else { 0x8010C9DC };
            }
            0x8010C9DC => {
                p.cycles += 2;
                p.r[31] = 0x8010C9E4;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x800D667C;
                return;
            }
            0x8010C9E4 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000000));
                                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010CA5C } else { 0x8010C9F4 };
            }
            0x8010C9F4 => {
                p.cycles += 2;
                p.r[31] = 0x8010C9FC;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x800D667C;
                return;
            }
            0x8010C9FC => {
                p.cycles += 4;
                p.r[3] = 0u32 | 0x1;
                p.w32(p.r[2].wrapping_add(0x00000000), p.r[3]);
                p.r[31] = 0x8010CA0C;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x800D667C;
                return;
            }
            0x8010CA0C => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0x00000008);
                p.r[31] = 0x8010CA18;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x80111E54;
                return;
            }
            0x8010CA18 => {
                p.cycles += 2;
                p.r[31] = 0x8010CA20;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x800D667C;
                return;
            }
            0x8010CA20 => {
                p.cycles += 3;
                p.r[4] = p.r[2].wrapping_add(0x00000008);
                p.r[31] = 0x8010CA2C;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801116E0;
                return;
            }
            0x8010CA2C => {
                p.cycles += 2;
                p.r[31] = 0x8010CA34;
                p.pc = 0x80129AF8;
                return;
            }
            0x8010CA34 => {
                p.cycles += 3;
                p.r[3] = 0u32 | 0x3;
                let b_taken = p.r[2] != p.r[3];
                p.r[4] = 0u32 | 0x13EC;
                p.pc = if b_taken { 0x8010CA4C } else { 0x8010CA40 };
            }
            0x8010CA40 => {
                p.cycles += 3;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x8010CA54;
            }
            0x8010CA4C => {
                p.cycles += 2;
                p.r[5] = p.r[18].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x2;
                p.pc = 0x8010CA54;
            }
            0x8010CA54 => {
                p.cycles += 2;
                p.r[31] = 0x8010CA5C;
                p.pc = 0x8014868C;
                return;
            }
            0x8010CA5C => {
                p.cycles += 1;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.pc = 0x8010CA60;
            }
            0x8010CA60 => {
                p.cycles += 3;
                p.r[2] = if (p.r[18] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010C820 } else { 0x8010CA6C };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010ca6c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010CA6C => {
                p.cycles += 1;
                p.r[21] = p.r[21].wrapping_add(0x00000028);
                p.pc = 0x8010CA70;
            }
            0x8010CA70 => {
                p.cycles += 4;
                p.r[30] = p.r[30].wrapping_add(0x00000001);
                p.r[2] = if (p.r[30] as i32) < 30 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[20] = p.r[20].wrapping_add(0x00000028);
                p.pc = if b_taken { 0x8010C1AC } else { 0x8010CA80 };
                if b_taken { return; }
            }
            0x8010CA80 => {
                p.cycles += 2;
                let b_taken = (p.r[22] as i32) <= 0;
                p.r[18] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8010CB50 } else { 0x8010CA88 };
            }
            0x8010CA88 => {
                p.cycles += 2;
                p.r[31] = 0x8010CA90;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8011CB50;
                return;
            }
            0x8010CA90 => {
                p.cycles += 2;
                p.r[31] = 0x8010CA98;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8011CEE8;
                return;
            }
            0x8010CA98 => {
                p.cycles += 5;
                p.r[17] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x000000B6)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010CB40 } else { 0x8010CAAC };
            }
            0x8010CAAC => {
                p.cycles += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x000001F4));
                p.r[2] = 0u32 | 0x1;
                let b_taken = p.r[3] != p.r[2];
                p.pc = if b_taken { 0x8010CAF8 } else { 0x8010CABC };
            }
            0x8010CABC => {
                p.cycles += 2;
                p.r[31] = 0x8010CAC4;
                p.pc = 0x80138888;
                return;
            }
            0x8010CAC4 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010CAF8 } else { 0x8010CAD0 };
            }
            0x8010CAD0 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000001F0));
                                p.r[2] = if (p.r[2] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010CAF8 } else { 0x8010CAE4 };
            }
            0x8010CAE4 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000001F0));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[17].wrapping_add(0x000001F0), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000001F0));
                p.pc = 0x8010CAF8;
            }
            0x8010CAF8 => {
                p.cycles += 12;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000016E)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[17].wrapping_add(0x0000016E), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000016E)) as u32;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000016E)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 100 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010CB40 } else { 0x8010CB28 };
            }
            0x8010CB28 => {
                p.cycles += 5;
                p.w8(p.r[17].wrapping_add(0x000000B6), 0u32 as u8);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000080C));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010CB40 } else { 0x8010CB3C };
            }
            0x8010CB3C => {
                p.cycles += 1;
                p.w16(p.r[2].wrapping_add(0x0000000C), 0u32 as u16);
                p.pc = 0x8010CB40;
            }
            0x8010CB40 => {
                p.cycles += 4;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[2] = if (p.r[18] as i32) < (p.r[22] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010CA88 } else { 0x8010CB50 };
                if p.cycles >= p.next_event { return; }
            }
            0x8010CB50 => {
                p.cycles += 2;
                let b_taken = (p.r[23] as i32) <= 0;
                p.r[18] = 0u32.wrapping_add(0u32);
                p.pc = if b_taken { 0x8010CC20 } else { 0x8010CB58 };
                if b_taken { return; }
            }
            0x8010CB58 => {
                p.cycles += 2;
                p.r[31] = 0x8010CB60;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8011CB70;
                return;
            }
            0x8010CB60 => {
                p.cycles += 2;
                p.r[31] = 0x8010CB68;
                p.r[4] = p.r[18].wrapping_add(0u32);
                p.pc = 0x8011D0EC;
                return;
            }
            0x8010CB68 => {
                p.cycles += 5;
                p.r[17] = p.r[2].wrapping_add(0u32);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000086)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010CC10 } else { 0x8010CB7C };
                if b_taken { return; }
            }
            0x8010CB7C => {
                p.cycles += 2;
                p.r[31] = 0x8010CB84;
                p.pc = 0x80138888;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010cb84(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010CB84 => {
                p.cycles += 3;
                p.r[2] = p.r[2] & 0x3;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010CBC8 } else { 0x8010CB90 };
            }
            0x8010CB90 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000005A0));
                                p.r[2] = if (p.r[2] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010CBC8 } else { 0x8010CBA4 };
            }
            0x8010CBA4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000034)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010CBC8 } else { 0x8010CBB4 };
            }
            0x8010CBB4 => {
                p.cycles += 5;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000005A0));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w32(p.r[17].wrapping_add(0x000005A0), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x000005A0));
                p.pc = 0x8010CBC8;
            }
            0x8010CBC8 => {
                p.cycles += 12;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000051E)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[17].wrapping_add(0x0000051E), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000051E)) as u32;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000051E)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 100 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010CC10 } else { 0x8010CBF8 };
            }
            0x8010CBF8 => {
                p.cycles += 5;
                p.w8(p.r[17].wrapping_add(0x00000086), 0u32 as u8);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000084C));
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010CC10 } else { 0x8010CC0C };
            }
            0x8010CC0C => {
                p.cycles += 1;
                p.w16(p.r[2].wrapping_add(0x0000000C), 0u32 as u16);
                p.pc = 0x8010CC10;
            }
            0x8010CC10 => {
                p.cycles += 4;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[2] = if (p.r[18] as i32) < (p.r[23] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010CB58 } else { 0x8010CC20 };
                if b_taken { return; }
            }
            0x8010CC20 => {
                p.cycles += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[29] = p.r[29].wrapping_add(0x00000068);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x8010CC54 => {
                p.cycles += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFDC0);
                p.r[9] = 0u32 | 0x1;
                p.w32(p.r[29].wrapping_add(0x0000023C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000238), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000234), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000230), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000022C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000228), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000224), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000220), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000021C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000218), p.r[16]);
                p.r[31] = 0x8010CC8C;
                p.w8(p.r[29].wrapping_add(0x000001E8), p.r[9] as u8);
                p.pc = 0x8011CEDC;
                return;
            }
            0x8010CC8C => {
                p.cycles += 2;
                p.r[31] = 0x8010CC94;
                p.w32(p.r[29].wrapping_add(0x000001D8), p.r[2]);
                p.pc = 0x8011D0E0;
                return;
            }
            0x8010CC94 => {
                p.cycles += 12;
                p.r[9] = p.r[29].wrapping_add(0x00000030);
                p.w32(p.r[29].wrapping_add(0x000001F8), p.r[9]);
                p.r[9] = 0x80180000;
                p.r[9] = p.r[9].wrapping_add(0x00004888);
                p.r[23] = p.r[9].wrapping_add(0x00000004);
                p.r[19] = 0u32.wrapping_add(0u32);
                p.r[22] = p.r[9].wrapping_add(0x00000014);
                p.r[30] = 0x80180000;
                p.r[30] = p.r[30].wrapping_add(0x000048A8);
                p.w32(p.r[29].wrapping_add(0x000001E0), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x000001D0), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000210), p.r[9]);
                p.pc = 0x8010CCC4;
            }
            0x8010CCC4 => {
                p.cycles += 4;
                p.r[2] = (p.r16(p.r[23].wrapping_add(0x00000000)) as i16 as i32) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x8010DB08 } else { 0x8010CCD4 };
                if b_taken { return; }
            }
            0x8010CCD4 => {
                p.cycles += 23;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000210));
                p.r[2] = p.r[3].wrapping_add(0xFFFFFFFF);
                p.w16(p.r[9].wrapping_add(0x00000004), p.r[2] as u16);
                p.r[2] = (p.r16(p.r[23].wrapping_add(0x00000000)) as i16 as i32) as u32;
                p.r[4] = 0x66660000;
                p.r[4] = p.r[4] | 0x6667;
                p.r[3] = 0u32 | 0x190;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.op_mult(p.r[3], p.r[4]);
                p.w8(p.r[29].wrapping_add(0x000001E8), 0u32 as u8);
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[9] = p.hi;
                p.r[2] = ((p.r[9] as i32) >> 3) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[3] = p.r[2].wrapping_add(0u32);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.w8(p.r[1].wrapping_add(0x00004888), p.r[2] as u8);
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if (p.r[2] as i32) < 7 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010CD34 } else { 0x8010CD30 };
            }
            0x8010CD30 => {
                p.cycles += 1;
                p.r[3] = 0u32 | 0x7;
                p.pc = 0x8010CD34;
            }
            0x8010CD34 => {
                p.cycles += 18;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.w8(p.r[1].wrapping_add(0x00004888), p.r[3] as u8);
                p.w16(p.r[29].wrapping_add(0x00000018), 0u32 as u16);
                p.w16(p.r[29].wrapping_add(0x0000001A), 0u32 as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0x000048B4));
                                p.r[2] = p.r16(p.r[2].wrapping_add(0x000000A4)) as u32;
                                p.w16(p.r[29].wrapping_add(0x0000001C), p.r[2] as u16);
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[31] = 0x8010CD7C;
                p.r[5] = p.r[5].wrapping_add(0x00000080);
                p.pc = 0x801409D4;
                return;
            }
            0x8010CD7C => {
                p.cycles += 10;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[4] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[9] = 0x80180000;
                p.r[9] = p.r[9].wrapping_add(0x00004888);
                p.r[5] = p.r[9].wrapping_add(0x00000008);
                p.r[5] = p.r[19].wrapping_add(p.r[5]);
                p.r[6] = p.r[22].wrapping_add(0u32);
                p.r[31] = 0x8010CDA4;
                p.r[4] = p.r[4].wrapping_add(0x00000080);
                p.pc = 0x80154118;
                return;
            }
            0x8010CDA4 => {
                p.cycles += 7;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x000048B4));
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[6] = 0u32 | 0xC;
                p.r[31] = 0x8010CDC0;
                p.r[5] = p.r[5].wrapping_add(0x000000A8);
                p.pc = 0x80138878;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

