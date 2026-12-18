// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800D4F7C {
        if v_pc < 0x800D47C4 {
            if v_pc >= 0x800D4000 && v_pc <= 0x800D4164 { f_800d4000(p); return; }
            if v_pc >= 0x800D417C && v_pc <= 0x800D42B0 { f_800d417c(p); return; }
            if v_pc >= 0x800D42BC && v_pc <= 0x800D453C { f_800d42bc(p); return; }
            if v_pc >= 0x800D4558 && v_pc <= 0x800D468C { f_800d4558(p); return; }
            if v_pc >= 0x800D4694 && v_pc <= 0x800D47B4 { f_800d4694(p); return; }
        } else {
            if v_pc >= 0x800D47C4 && v_pc <= 0x800D48DC { f_800d47c4(p); return; }
            if v_pc >= 0x800D48EC && v_pc <= 0x800D4A04 { f_800d48ec(p); return; }
            if v_pc >= 0x800D4A14 && v_pc <= 0x800D4B64 { f_800d4a14(p); return; }
            if v_pc >= 0x800D4B6C && v_pc <= 0x800D4D8C { f_800d4b6c(p); return; }
            if v_pc >= 0x800D4D94 && v_pc <= 0x800D4F74 { f_800d4d94(p); return; }
        }
    } else {
        if v_pc < 0x800D579C {
            if v_pc >= 0x800D4F7C && v_pc <= 0x800D50D4 { f_800d4f7c(p); return; }
            if v_pc >= 0x800D50F4 && v_pc <= 0x800D5280 { f_800d50f4(p); return; }
            if v_pc >= 0x800D528C && v_pc <= 0x800D5418 { f_800d528c(p); return; }
            if v_pc >= 0x800D543C && v_pc <= 0x800D5664 { f_800d543c(p); return; }
            if v_pc >= 0x800D5670 && v_pc <= 0x800D5798 { f_800d5670(p); return; }
        } else {
            if v_pc >= 0x800D579C && v_pc <= 0x800D58BC { f_800d579c(p); return; }
            if v_pc >= 0x800D58E4 && v_pc <= 0x800D5A14 { f_800d58e4(p); return; }
            if v_pc >= 0x800D5A1C && v_pc <= 0x800D5BC4 { f_800d5a1c(p); return; }
            if v_pc >= 0x800D5BC8 && v_pc <= 0x800D5D98 { f_800d5bc8(p); return; }
            if v_pc >= 0x800D5DA0 && v_pc <= 0x800D5F54 { f_800d5da0(p); return; }
            if v_pc >= 0x800D5F94 && v_pc <= 0x800D5FE8 { f_800d5f94(p); return; }
        }
    }
    p.on_uncompiled();
}

pub fn f_800d4000(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D4000 => {
                cyc += 5;
                p.r[3] = p.r[3].wrapping_add(p.r[17]);
                p.w32(p.r[16].wrapping_add(0x00000844), p.r[2]);
                p.r[2] = p.r[4] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2].wrapping_add(0x0000001E);
                cur_pc = 0x800D4014;
            }
            0x800D4014 => {
                cyc += 4;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w8(p.r[16].wrapping_add(0x00000812), p.r[3] as u8);
                cur_pc = 0x800D4060;
            }
            0x800D4024 => {
                cyc += 7;
                p.r[2] = 0x80160000;
                p.r[2] = 0x80162740;
                p.w32(p.r[16].wrapping_add(0x00000840), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = 0x8016274C;
                cur_pc = 0x800D4054;
            }
            0x800D4040 => {
                cyc += 5;
                p.r[2] = 0x80160000;
                p.r[2] = 0x80162758;
                p.w32(p.r[16].wrapping_add(0x00000840), p.r[2]);
                p.r[2] = 0x80160000;
                p.r[2] = 0x80162764;
                cur_pc = 0x800D4054;
            }
            0x800D4054 => {
                cyc += 3;
                p.w32(p.r[16].wrapping_add(0x00000844), p.r[2]);
                p.r[2] = 0x00000064;
                p.w8(p.r[16].wrapping_add(0x00000812), p.r[2] as u8);
                cur_pc = 0x800D4060;
            }
            0x800D4060 => {
                cyc += 2;
                p.r[31] = 0x800D4068;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x800D4068 => {
                cyc += 3;
                p.r[3] = 0x00000006;
                let b_taken = p.r[2] == p.r[3];
                cur_pc = if b_taken { 0x800D4088 } else { 0x800D4074 };
            }
            0x800D4074 => {
                cyc += 2;
                p.r[31] = 0x800D407C;
                p.cycles = cyc; p.pc = 0x80129AF8; return;
            }
            0x800D407C => {
                cyc += 3;
                p.r[3] = 0x00000005;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x800D4098 } else { 0x800D4088 };
            }
            0x800D4088 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x0000002D);
                p.w8(p.r[18].wrapping_add(0x0000000A), p.r[2] as u8);
                cur_pc = 0x800D4098;
            }
            0x800D4098 => {
                cyc += 2;
                p.r[31] = 0x800D40A0;
                p.cycles = cyc; p.pc = 0x8011EDAC; return;
            }
            0x800D40A0 => {
                cyc += 3;
                p.r[3] = 0x00000002;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x800D40BC } else { 0x800D40AC };
            }
            0x800D40AC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x0000000F);
                p.w8(p.r[18].wrapping_add(0x0000000A), p.r[2] as u8);
                cur_pc = 0x800D40BC;
            }
            0x800D40BC => {
                cyc += 2;
                p.r[31] = 0x800D40C4;
                p.cycles = cyc; p.pc = 0x8011EDAC; return;
            }
            0x800D40C4 => {
                cyc += 3;
                p.r[3] = 0x00000003;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x800D40E8 } else { 0x800D40D0 };
            }
            0x800D40D0 => {
                cyc += 2;
                p.r[31] = 0x800D40D8;
                p.cycles = cyc; p.pc = 0x8011D0E0; return;
            }
            0x800D40D8 => {
                cyc += 3;
                p.r[3] = 0x00000001;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0x00000064;
                cur_pc = if b_taken { 0x800D40E8 } else { 0x800D40E4 };
            }
            0x800D40E4 => {
                cyc += 1;
                p.w8(p.r[18].wrapping_add(0x0000000A), p.r[2] as u8);
                cur_pc = 0x800D40E8;
            }
            0x800D40E8 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = if p.r[2] < 0x00000064 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0x00000064;
                cur_pc = if b_taken { 0x800D4100 } else { 0x800D40FC };
            }
            0x800D40FC => {
                cyc += 1;
                p.r[3] = p.r8(p.r[18].wrapping_add(0x0000000A)) as u32;
                cur_pc = 0x800D4100;
            }
            0x800D4100 => {
                cyc += 9;
                                p.w8(p.r[18].wrapping_add(0x0000000A), p.r[3] as u8);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D4124 => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x800D413C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800D413C => {
                cyc += 10;
                p.r[3] = 0x63E70000;
                p.r[3] = 0x63E7063F;
                p.op_mult(p.r[2], p.r[3]);
                p.r[16] = 0x00000000;
                p.r[4] = 0x00000000;
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000840));
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[3] = ((p.r[6] as i32) >> 7) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                cur_pc = 0x800D4164;
            }
            0x800D4164 => {
                cyc += 6;
                p.r[2] = p.r8(p.r[5]) as u32;
                                p.r[16] = p.r[2].wrapping_add(p.r[16]);
                p.r[2] = if (p.r[3] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[4] as i32) < 8 { 1 } else { 0 };
                p.cycles = cyc; p.pc = if b_taken { 0x800D4190 } else { 0x800D417C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d417c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D417C => {
                cyc += 4;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 9 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                if b_taken { p.cycles = cyc; p.pc = 0x800D4164; return; }
                cur_pc = 0x800D418C;
            }
            0x800D418C => {
                cyc += 1;
                p.r[2] = if (p.r[4] as i32) < 8 { 1 } else { 0 };
                cur_pc = 0x800D4190;
            }
            0x800D4190 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000008;
                cur_pc = if b_taken { 0x800D41D4 } else { 0x800D4198 };
            }
            0x800D4198 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.r[2] = 0x000000A0;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x800D41C4 } else { 0x800D41A8 };
            }
            0x800D41A8 => {
                cyc += 2;
                let b_taken = p.r[4] != 0u32;
                p.r[2] = 0x0000006B;
                cur_pc = if b_taken { 0x800D41C8 } else { 0x800D41B0 };
            }
            0x800D41B0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000815)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x0000006B;
                cur_pc = if b_taken { 0x800D41C8 } else { 0x800D41C0 };
            }
            0x800D41C0 => {
                cyc += 1;
                p.r[4] = 0x00000001;
                cur_pc = 0x800D41C4;
            }
            0x800D41C4 => {
                cyc += 1;
                p.r[2] = 0x0000006B;
                cur_pc = 0x800D41C8;
            }
            0x800D41C8 => {
                cyc += 3;
                p.w8(p.r[17].wrapping_add(0x00000815), p.r[4] as u8);
                cur_pc = 0x800D41F0;
            }
            0x800D41D4 => {
                cyc += 2;
                let b_taken = p.r[4] != p.r[2];
                p.r[2] = 0x00000008;
                cur_pc = if b_taken { 0x800D41E8 } else { 0x800D41DC };
            }
            0x800D41DC => {
                cyc += 3;
                p.w8(p.r[17].wrapping_add(0x00000815), p.r[2] as u8);
                p.r[2] = 0x00000064;
                cur_pc = 0x800D41F0;
            }
            0x800D41E8 => {
                cyc += 2;
                p.w8(p.r[17].wrapping_add(0x00000815), p.r[2] as u8);
                p.r[2] = 0x0000006B;
                cur_pc = 0x800D41F0;
            }
            0x800D41F0 => {
                cyc += 7;
                p.w8(p.r[17].wrapping_add(0x00000814), p.r[2] as u8);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D420C => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x800D4224;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800D4224 => {
                cyc += 10;
                p.r[3] = 0x63E70000;
                p.r[3] = 0x63E7063F;
                p.op_mult(p.r[2], p.r[3]);
                p.r[16] = 0x00000000;
                p.r[4] = 0x00000000;
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000844));
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[6] = p.hi;
                p.r[3] = ((p.r[6] as i32) >> 7) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                cur_pc = 0x800D424C;
            }
            0x800D424C => {
                cyc += 6;
                p.r[2] = p.r8(p.r[5]) as u32;
                                p.r[16] = p.r[2].wrapping_add(p.r[16]);
                p.r[2] = if (p.r[3] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[4] as i32) < 8 { 1 } else { 0 };
                cur_pc = if b_taken { 0x800D4278 } else { 0x800D4264 };
            }
            0x800D4264 => {
                cyc += 4;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 10 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x800D424C } else { 0x800D4274 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800D4274 => {
                cyc += 1;
                p.r[2] = if (p.r[4] as i32) < 8 { 1 } else { 0 };
                cur_pc = 0x800D4278;
            }
            0x800D4278 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x0000006B;
                cur_pc = if b_taken { 0x800D428C } else { 0x800D4280 };
            }
            0x800D4280 => {
                cyc += 3;
                p.w8(p.r[17].wrapping_add(0x00000815), p.r[4] as u8);
                p.cycles = cyc; p.pc = 0x800D42C4; return;
            }
            0x800D428C => {
                cyc += 3;
                p.r[2] = 0x00000009;
                let b_taken = p.r[4] != p.r[2];
                p.r[2] = 0x00000008;
                cur_pc = if b_taken { 0x800D42A4 } else { 0x800D4298 };
            }
            0x800D4298 => {
                cyc += 3;
                p.w8(p.r[17].wrapping_add(0x00000815), p.r[2] as u8);
                p.r[2] = 0x00000065;
                p.cycles = cyc; p.pc = 0x800D42C4; return;
            }
            0x800D42A4 => {
                cyc += 3;
                p.r[2] = 0x00000008;
                let b_taken = p.r[4] != p.r[2];
                p.r[2] = 0x00000008;
                if b_taken { p.cycles = cyc; p.pc = 0x800D42BC; return; }
                cur_pc = 0x800D42B0;
            }
            0x800D42B0 => {
                cyc += 3;
                p.w8(p.r[17].wrapping_add(0x00000815), p.r[2] as u8);
                p.r[2] = 0x00000064;
                p.cycles = cyc; p.pc = 0x800D42C4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d42bc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D42BC => {
                cyc += 2;
                p.w8(p.r[17].wrapping_add(0x00000815), p.r[2] as u8);
                p.r[2] = 0x0000006B;
                cur_pc = 0x800D42C4;
            }
            0x800D42C4 => {
                cyc += 7;
                p.w8(p.r[17].wrapping_add(0x00000814), p.r[2] as u8);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D42E0 => {
                cyc += 4;
                p.r[5] = 0x00000000;
                p.r[6] = 0xFFFFFFFF;
                p.r[4] = 0x801B0000;
                p.r[4] = 0x801AB064;
                cur_pc = 0x800D42F0;
            }
            0x800D42F0 => {
                cyc += 6;
                p.r[3] = 0x00000000;
                p.w8(p.r[4], 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000001), 0u32 as u8);
                p.w16(p.r[4].wrapping_add(0x0000000C), p.r[6] as u16);
                p.w8(p.r[4].wrapping_add(0x00000004), 0u32 as u8);
                p.r[2] = p.r[4];
                cur_pc = 0x800D4308;
            }
            0x800D4308 => {
                cyc += 5;
                p.w8(p.r[2].wrapping_add(0x00000005), 0u32 as u8);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[4].wrapping_add(p.r[3]);
                cur_pc = if b_taken { 0x800D4308 } else { 0x800D431C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800D431C => {
                cyc += 4;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x000000C4);
                cur_pc = if b_taken { 0x800D42F0 } else { 0x800D432C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800D432C => {
                cyc += 4;
                p.r[5] = 0x00000000;
                p.r[6] = 0xFFFFFFFF;
                p.r[4] = 0x801B0000;
                p.r[4] = 0x801AB438;
                cur_pc = 0x800D433C;
            }
            0x800D433C => {
                cyc += 6;
                p.r[3] = 0x00000000;
                p.w8(p.r[4], 0u32 as u8);
                p.w8(p.r[4].wrapping_add(0x00000001), 0u32 as u8);
                p.w16(p.r[4].wrapping_add(0x0000000C), p.r[6] as u16);
                p.w8(p.r[4].wrapping_add(0x00000004), 0u32 as u8);
                p.r[2] = p.r[4];
                cur_pc = 0x800D4354;
            }
            0x800D4354 => {
                cyc += 5;
                p.w8(p.r[2].wrapping_add(0x00000005), 0u32 as u8);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[4].wrapping_add(p.r[3]);
                cur_pc = if b_taken { 0x800D4354 } else { 0x800D4368 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800D4368 => {
                cyc += 4;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x000000C4);
                cur_pc = if b_taken { 0x800D433C } else { 0x800D4378 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800D4378 => {
                cyc += 9;
                p.r[5] = 0x00000000;
                p.r[3] = 0x00000000;
                p.r[4] = 0x00000000;
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB73, 0, 0u32 as u8);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6CB76, 0u32);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB74, 8, 0u32 as u8);
                cur_pc = 0x800D439C;
            }
            0x800D439C => {
                cyc += 14;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w32(p.r[1].wrapping_add(0x00002B58), 0u32);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0xFFFFAFDC), 0u32);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0xFFFFAFE0), 0u32);
                p.r[3] = p.r[3].wrapping_add(0x00000014);
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[2] = if (p.r[5] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x800D439C } else { 0x800D43D4 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800D43D4 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D43DC => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x801B0000;
                p.r[16] = 0x801AB064;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                cur_pc = 0x800D43F8;
            }
            0x800D43F8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16]) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D4420 } else { 0x800D4408 };
            }
            0x800D4408 => {
                cyc += 5;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000044));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000048));
                p.r[6] = p.r32(p.r[16].wrapping_add(0x0000004C));
                p.r[31] = 0x800D441C;
                p.cycles = cyc; p.pc = 0x800EFF34; return;
            }
            0x800D441C => {
                cyc += 1;
                p.w16(p.r[16].wrapping_add(0x0000000C), p.r[2] as u16);
                cur_pc = 0x800D4420;
            }
            0x800D4420 => {
                cyc += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x000000C4);
                cur_pc = if b_taken { 0x800D43F8 } else { 0x800D4430 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800D4430 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D4448 => {
                cyc += 38;
                p.r[3] = p.r[6] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[6]);
                p.r[3] = p.r[3] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[6]);
                p.r[3] = p.r[3] << 2;
                p.r[2] = 0x801B0000;
                p.r[2] = 0x801AB064;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = 0x00000001;
                p.w8(p.r[3], p.r[2] as u8);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000010)) as u32;
                                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[2].wrapping_add(0x00000024), p.r[4]);
                p.r[6] = p.r16(p.r[4].wrapping_add(0x00000010)) as u32;
                p.r[7] = p.r32(p.r[5]);
                p.r[2] = p.r[6] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[2].wrapping_add(0x00000038), p.r[7]);
                p.r[6] = p.r16(p.r[4].wrapping_add(0x00000010)) as u32;
                p.r[7] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[2] = p.r[6] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[2].wrapping_add(0x0000003C), p.r[7]);
                p.r[4] = p.r16(p.r[4].wrapping_add(0x00000010)) as u32;
                p.r[5] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[3].wrapping_add(0x00000040), p.r[5]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D44E0 => {
                cyc += 9;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 4;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x801B0000;
                p.r[3] = 0x801AB064;
                let j_tgt = p.r[31];
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D4504 => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[4] = p.r32(p.r[16]);
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[6] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[17] = 0x00000001;
                p.r[31] = 0x800D4538;
                p.r[18] = 0x000000C4;
                p.cycles = cyc; p.pc = 0x800EFF34; return;
            }
            0x800D4538 => {
                cyc += 1;
                p.r[19] = p.r[2];
                cur_pc = 0x800D453C;
            }
            0x800D453C => {
                cyc += 7;
                p.r[2] = 0x801B0000;
                p.r[2] = 0x801AB064;
                p.r[7] = p.r[18].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[7]) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800D4A7C } else { 0x800D4558 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d4558(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D4558 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[7].wrapping_add(0x0000000C)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[19] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800D4A74; return; }
                cur_pc = 0x800D4570;
            }
            0x800D4570 => {
                cyc += 10;
                p.r[4] = p.r32(p.r[16]);
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000044));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x00000048));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x0000004C));
                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x800D459C } else { 0x800D4598 };
            }
            0x800D4598 => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x800D459C;
            }
            0x800D459C => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D45AC } else { 0x800D45A8 };
            }
            0x800D45A8 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D45AC;
            }
            0x800D45AC => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800D45BC } else { 0x800D45B8 };
            }
            0x800D45B8 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800D45BC;
            }
            0x800D45BC => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D45F8 } else { 0x800D45C8 };
            }
            0x800D45C8 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x0000004C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D45E4 } else { 0x800D45E0 };
            }
            0x800D45E0 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D45E4;
            }
            0x800D45E4 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D467C } else { 0x800D45F0 };
            }
            0x800D45F0 => {
                cyc += 2;
                cur_pc = 0x800D4620;
            }
            0x800D45F8 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000048));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D4614 } else { 0x800D4610 };
            }
            0x800D4610 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D4614;
            }
            0x800D4614 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D467C } else { 0x800D4620 };
            }
            0x800D4620 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[7].wrapping_add(0x00000048));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x0000004C));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D4640 } else { 0x800D463C };
            }
            0x800D463C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D4640;
            }
            0x800D4640 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800D4650 } else { 0x800D464C };
            }
            0x800D464C => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800D4650;
            }
            0x800D4650 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D466C } else { 0x800D465C };
            }
            0x800D465C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x0000004C));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x800D468C;
            }
            0x800D466C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000048));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x800D468C;
            }
            0x800D467C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16]);
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000044));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x800D468C;
            }
            0x800D468C => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.cycles = cyc; p.pc = if b_taken { 0x800D4698 } else { 0x800D4694 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d4694(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D4694 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D4698;
            }
            0x800D4698 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 100 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D4A74; return; }
                cur_pc = 0x800D46A8;
            }
            0x800D46A8 => {
                cyc += 10;
                p.r[4] = p.r32(p.r[16]);
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000050));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x00000054));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x00000058));
                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x800D46D4 } else { 0x800D46D0 };
            }
            0x800D46D0 => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x800D46D4;
            }
            0x800D46D4 => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D46E4 } else { 0x800D46E0 };
            }
            0x800D46E0 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D46E4;
            }
            0x800D46E4 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800D46F4 } else { 0x800D46F0 };
            }
            0x800D46F0 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800D46F4;
            }
            0x800D46F4 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D4730 } else { 0x800D4700 };
            }
            0x800D4700 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000058));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D471C } else { 0x800D4718 };
            }
            0x800D4718 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D471C;
            }
            0x800D471C => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D47B4 } else { 0x800D4728 };
            }
            0x800D4728 => {
                cyc += 2;
                cur_pc = 0x800D4758;
            }
            0x800D4730 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000054));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D474C } else { 0x800D4748 };
            }
            0x800D4748 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D474C;
            }
            0x800D474C => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D47B4 } else { 0x800D4758 };
            }
            0x800D4758 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[7].wrapping_add(0x00000054));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x00000058));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D4778 } else { 0x800D4774 };
            }
            0x800D4774 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D4778;
            }
            0x800D4778 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800D4788 } else { 0x800D4784 };
            }
            0x800D4784 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800D4788;
            }
            0x800D4788 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D47A4 } else { 0x800D4794 };
            }
            0x800D4794 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000058));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.cycles = cyc; p.pc = 0x800D47C4; return;
            }
            0x800D47A4 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000054));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.cycles = cyc; p.pc = 0x800D47C4; return;
            }
            0x800D47B4 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16]);
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000050));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.cycles = cyc; p.pc = 0x800D47C4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d47c4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D47C4 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D47D0 } else { 0x800D47CC };
            }
            0x800D47CC => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D47D0;
            }
            0x800D47D0 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 100 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D4A74; return; }
                cur_pc = 0x800D47E0;
            }
            0x800D47E0 => {
                cyc += 10;
                p.r[4] = p.r32(p.r[16]);
                p.r[2] = p.r32(p.r[7].wrapping_add(0x0000005C));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x00000060));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x00000064));
                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x800D480C } else { 0x800D4808 };
            }
            0x800D4808 => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x800D480C;
            }
            0x800D480C => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D481C } else { 0x800D4818 };
            }
            0x800D4818 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D481C;
            }
            0x800D481C => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800D482C } else { 0x800D4828 };
            }
            0x800D4828 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800D482C;
            }
            0x800D482C => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D4868 } else { 0x800D4838 };
            }
            0x800D4838 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000064));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D4854 } else { 0x800D4850 };
            }
            0x800D4850 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D4854;
            }
            0x800D4854 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D48EC; return; }
                cur_pc = 0x800D4860;
            }
            0x800D4860 => {
                cyc += 2;
                cur_pc = 0x800D4890;
            }
            0x800D4868 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000060));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D4884 } else { 0x800D4880 };
            }
            0x800D4880 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D4884;
            }
            0x800D4884 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D48EC; return; }
                cur_pc = 0x800D4890;
            }
            0x800D4890 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[7].wrapping_add(0x00000060));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x00000064));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D48B0 } else { 0x800D48AC };
            }
            0x800D48AC => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D48B0;
            }
            0x800D48B0 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800D48C0 } else { 0x800D48BC };
            }
            0x800D48BC => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800D48C0;
            }
            0x800D48C0 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D48DC } else { 0x800D48CC };
            }
            0x800D48CC => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000064));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.cycles = cyc; p.pc = 0x800D48FC; return;
            }
            0x800D48DC => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000060));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.cycles = cyc; p.pc = 0x800D48FC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d48ec(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D48EC => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16]);
                p.r[3] = p.r32(p.r[7].wrapping_add(0x0000005C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x800D48FC;
            }
            0x800D48FC => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D4908 } else { 0x800D4904 };
            }
            0x800D4904 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D4908;
            }
            0x800D4908 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 100 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D4A74; return; }
                cur_pc = 0x800D4918;
            }
            0x800D4918 => {
                cyc += 10;
                p.r[4] = p.r32(p.r[16]);
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000068));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x0000006C));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x00000070));
                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x800D4944 } else { 0x800D4940 };
            }
            0x800D4940 => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x800D4944;
            }
            0x800D4944 => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D4954 } else { 0x800D4950 };
            }
            0x800D4950 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D4954;
            }
            0x800D4954 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800D4964 } else { 0x800D4960 };
            }
            0x800D4960 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800D4964;
            }
            0x800D4964 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D49A0 } else { 0x800D4970 };
            }
            0x800D4970 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000070));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D498C } else { 0x800D4988 };
            }
            0x800D4988 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D498C;
            }
            0x800D498C => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D4A48; return; }
                cur_pc = 0x800D4998;
            }
            0x800D4998 => {
                cyc += 2;
                cur_pc = 0x800D49C8;
            }
            0x800D49A0 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x0000006C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D49BC } else { 0x800D49B8 };
            }
            0x800D49B8 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D49BC;
            }
            0x800D49BC => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D4A48; return; }
                cur_pc = 0x800D49C8;
            }
            0x800D49C8 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[7].wrapping_add(0x0000006C));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x00000070));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D49E8 } else { 0x800D49E4 };
            }
            0x800D49E4 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D49E8;
            }
            0x800D49E8 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800D49F8 } else { 0x800D49F4 };
            }
            0x800D49F4 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800D49F8;
            }
            0x800D49F8 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D4A14; return; }
                cur_pc = 0x800D4A04;
            }
            0x800D4A04 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000070));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.cycles = cyc; p.pc = 0x800D4A24; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d4a14(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D4A14 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x0000006C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x800D4A24;
            }
            0x800D4A24 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D4A30 } else { 0x800D4A2C };
            }
            0x800D4A2C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D4A30;
            }
            0x800D4A30 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 100 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800D4A74 } else { 0x800D4A40 };
            }
            0x800D4A40 => {
                cyc += 2;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                cur_pc = 0x800D4A80;
            }
            0x800D4A48 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16]);
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000068));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D4A64 } else { 0x800D4A60 };
            }
            0x800D4A60 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D4A64;
            }
            0x800D4A64 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 100 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D4A7C } else { 0x800D4A74 };
            }
            0x800D4A74 => {
                cyc += 2;
                p.r[31] = 0x800D4A7C;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D4AAC; return;
            }
            0x800D4A7C => {
                cyc += 1;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                cur_pc = 0x800D4A80;
            }
            0x800D4A80 => {
                cyc += 3;
                p.r[2] = if (p.r[17] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[18] = p.r[18].wrapping_add(0x000000C4);
                if b_taken { p.cycles = cyc; p.pc = 0x800D453C; return; }
                cur_pc = 0x800D4A8C;
            }
            0x800D4A8C => {
                cyc += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D4AAC => {
                cyc += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.r[21] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[31] = 0x800D4AD4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = 0x800D44E0; return;
            }
            0x800D4AD4 => {
                cyc += 5;
                p.r[16] = p.r[2];
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D4D30; return; }
                cur_pc = 0x800D4AE8;
            }
            0x800D4AE8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000004)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D4D30; return; }
                cur_pc = 0x800D4AF8;
            }
            0x800D4AF8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16]) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[20] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x800D4D30; return; }
                cur_pc = 0x800D4B08;
            }
            0x800D4B08 => {
                cyc += 9;
                p.r[19] = p.r[16].wrapping_add(0x00000002);
                p.r[18] = p.r[16].wrapping_add(0x00000008);
                p.r[2] = 0x00000001;
                p.w8(p.r[16].wrapping_add(0x00000001), p.r[2] as u8);
                p.r[2] = 0x0000001E;
                p.w16(p.r[16].wrapping_add(0x0000000A), 0u32 as u16);
                p.w8(p.r[16].wrapping_add(0x00000003), p.r[2] as u8);
                p.w8(p.r[16].wrapping_add(0x00000002), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000004), 0u32 as u8);
                cur_pc = 0x800D4B2C;
            }
            0x800D4B2C => {
                cyc += 2;
                p.r[31] = 0x800D4B34;
                p.r[17] = p.r[19].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800D4B34 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 9) as u32;
                p.r[2] = if (p.r[2] as i32) < 21 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800D4B54 } else { 0x800D4B44 };
            }
            0x800D4B44 => {
                cyc += 2;
                p.r[31] = 0x800D4B4C;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800D4B4C => {
                cyc += 2;
                p.r[2] = p.r[2] >> 9;
                cur_pc = 0x800D4B58;
            }
            0x800D4B54 => {
                cyc += 1;
                p.r[2] = 0x00000014;
                cur_pc = 0x800D4B58;
            }
            0x800D4B58 => {
                cyc += 3;
                p.w16(p.r[17], p.r[2] as u16);
                p.r[31] = 0x800D4B64;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800D4B64 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.cycles = cyc; p.pc = if b_taken { 0x800D4B70 } else { 0x800D4B6C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d4b6c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D4B6C => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000007);
                cur_pc = 0x800D4B70;
            }
            0x800D4B70 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.w16(p.r[18].wrapping_add(0x0000009C), p.r[2] as u16);
                p.r[31] = 0x800D4B80;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800D4B80 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D4B8C } else { 0x800D4B88 };
            }
            0x800D4B88 => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000007);
                cur_pc = 0x800D4B8C;
            }
            0x800D4B8C => {
                cyc += 6;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.w16(p.r[18].wrapping_add(0x0000009E), p.r[2] as u16);
                p.r[2] = 0x00000FFF;
                p.w16(p.r[18].wrapping_add(0x000000A0), p.r[2] as u16);
                p.r[31] = 0x800D4BA4;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800D4BA4 => {
                cyc += 11;
                p.r[2] = ((p.r[2] as i32) >> 9) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000028);
                p.w16(p.r[19].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[19] = p.r[19].wrapping_add(0x00000002);
                p.r[18] = p.r[18].wrapping_add(0x00000008);
                p.r[2] = p.r[16].wrapping_add(p.r[20]);
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                p.w8(p.r[2].wrapping_add(0x00000005), 0u32 as u8);
                p.r[2] = if (p.r[20] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D4B2C; return; }
                cur_pc = 0x800D4BD0;
            }
            0x800D4BD0 => {
                cyc += 2;
                p.r[31] = 0x800D4BD8;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800D4BD8 => {
                cyc += 6;
                p.r[2] = ((p.r[2] as i32) >> 9) as u32;
                p.r[2] = p.r[2].wrapping_add(0x0000003C);
                p.w16(p.r[16].wrapping_add(0x00000016), p.r[2] as u16);
                p.r[2] = 0x00000002;
                let b_taken = p.r[21] == p.r[2];
                p.r[17] = 0x00000004;
                cur_pc = if b_taken { 0x800D4C68 } else { 0x800D4BF0 };
            }
            0x800D4BF0 => {
                cyc += 3;
                p.r[2] = if (p.r[21] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800D4C0C } else { 0x800D4BFC };
            }
            0x800D4BFC => {
                cyc += 2;
                let b_taken = p.r[21] == p.r[2];
                p.r[2] = 0xFFFFFFF9;
                cur_pc = if b_taken { 0x800D4C28 } else { 0x800D4C04 };
            }
            0x800D4C04 => {
                cyc += 2;
                cur_pc = 0x800D4D1C;
            }
            0x800D4C0C => {
                cyc += 3;
                p.r[2] = 0x00000003;
                let b_taken = p.r[21] == p.r[2];
                cur_pc = if b_taken { 0x800D4C9C } else { 0x800D4C18 };
            }
            0x800D4C18 => {
                cyc += 2;
                let b_taken = p.r[21] == p.r[17];
                p.r[2] = 0xFFFFFFF9;
                cur_pc = if b_taken { 0x800D4CE0 } else { 0x800D4C20 };
            }
            0x800D4C20 => {
                cyc += 2;
                cur_pc = 0x800D4D1C;
            }
            0x800D4C28 => {
                cyc += 16;
                p.w16(p.r[16].wrapping_add(0x0000007C), p.r[2] as u16);
                p.r[2] = 0x00000007;
                p.w16(p.r[16].wrapping_add(0x0000007E), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000080), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000084), p.r[2] as u16);
                p.r[2] = 0xFFFFFFF1;
                p.w16(p.r[16].wrapping_add(0x00000086), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000088), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x0000008C), p.r[2] as u16);
                p.r[2] = 0xFFFFFFEC;
                p.w16(p.r[16].wrapping_add(0x0000008E), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000090), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000094), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x00000096), 0u32 as u16);
                cur_pc = 0x800D4D18;
            }
            0x800D4C68 => {
                cyc += 13;
                p.r[2] = 0x00000007;
                p.w16(p.r[16].wrapping_add(0x0000007C), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x0000007E), p.r[2] as u16);
                p.r[2] = 0xFFFFFFF9;
                p.w16(p.r[16].wrapping_add(0x00000080), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000084), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000086), p.r[2] as u16);
                p.r[2] = 0x0000000F;
                p.w16(p.r[16].wrapping_add(0x00000088), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x0000008C), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x0000008E), p.r[2] as u16);
                p.r[2] = 0x00000014;
                cur_pc = 0x800D4D0C;
            }
            0x800D4C9C => {
                cyc += 17;
                p.r[2] = 0x00000007;
                p.w16(p.r[16].wrapping_add(0x0000007C), p.r[2] as u16);
                p.r[2] = 0xFFFFFFF9;
                p.w16(p.r[16].wrapping_add(0x0000007E), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000080), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000084), p.r[2] as u16);
                p.r[2] = 0x0000000F;
                p.w16(p.r[16].wrapping_add(0x00000086), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000088), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x0000008C), p.r[2] as u16);
                p.r[2] = 0x00000014;
                p.w16(p.r[16].wrapping_add(0x0000008E), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000090), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000094), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x00000096), 0u32 as u16);
                cur_pc = 0x800D4D18;
            }
            0x800D4CE0 => {
                cyc += 11;
                p.w16(p.r[16].wrapping_add(0x0000007C), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x0000007E), p.r[2] as u16);
                p.r[2] = 0x00000007;
                p.w16(p.r[16].wrapping_add(0x00000080), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000084), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000086), p.r[2] as u16);
                p.r[2] = 0xFFFFFFF1;
                p.w16(p.r[16].wrapping_add(0x00000088), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x0000008C), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x0000008E), p.r[2] as u16);
                p.r[2] = 0xFFFFFFEC;
                cur_pc = 0x800D4D0C;
            }
            0x800D4D0C => {
                cyc += 3;
                p.w16(p.r[16].wrapping_add(0x00000090), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000094), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000096), p.r[2] as u16);
                cur_pc = 0x800D4D18;
            }
            0x800D4D18 => {
                cyc += 1;
                p.w16(p.r[16].wrapping_add(0x00000098), 0u32 as u16);
                cur_pc = 0x800D4D1C;
            }
            0x800D4D1C => {
                cyc += 5;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x0000000C)) as u32;
                                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800D4D30;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800F20C8; return;
            }
            0x800D4D30 => {
                cyc += 10;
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
            0x800D4D58 => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB0);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[23]);
                p.r[23] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[30]);
                p.r[30] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                cur_pc = 0x800D4D8C;
            }
            0x800D4D8C => {
                cyc += 2;
                p.r[31] = 0x800D4D94;
                p.r[4] = p.r[23];
                p.cycles = cyc; p.pc = 0x800D44E0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d4d94(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D4D94 => {
                cyc += 5;
                p.r[17] = p.r[2];
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D5440; return; }
                cur_pc = 0x800D4DA8;
            }
            0x800D4DA8 => {
                cyc += 14;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[17].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000003)) as u32;
                                p.r[3] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if (p.r[2] as i32) < 5 { 1 } else { 0 };
                p.w8(p.r[17].wrapping_add(0x00000003), p.r[3] as u8);
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000005;
                cur_pc = if b_taken { 0x800D4DE4 } else { 0x800D4DE0 };
            }
            0x800D4DE0 => {
                cyc += 1;
                p.w8(p.r[17].wrapping_add(0x00000003), p.r[2] as u8);
                cur_pc = 0x800D4DE4;
            }
            0x800D4DE4 => {
                cyc += 5;
                p.r[22] = 0x00000001;
                p.r[21] = p.r[17].wrapping_add(0x00000001);
                p.r[19] = 0x00000044;
                p.r[20] = p.r[17].wrapping_add(0x00000004);
                p.r[18] = p.r[17].wrapping_add(0x00000002);
                cur_pc = 0x800D4DF8;
            }
            0x800D4DF8 => {
                cyc += 2;
                p.r[31] = 0x800D4E00;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800D4E00 => {
                cyc += 7;
                p.r[3] = p.r8(p.r[17].wrapping_add(0x00000003)) as u32;
                                p.r[3] = p.r[3] << 24;
                p.r[3] = ((p.r[3] as i32) >> 24) as u32;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x800D4E20 } else { 0x800D4E1C };
            }
            0x800D4E1C => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800D4E1C); return;
            }
            0x800D4E20 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800D4E38 } else { 0x800D4E2C };
            }
            0x800D4E2C => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800D4E38 } else { 0x800D4E34 };
            }
            0x800D4E34 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800D4E34); return;
            }
            0x800D4E38 => {
                cyc += 4;
                p.r[3] = p.hi;
                                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x800D4E94 } else { 0x800D4E48 };
            }
            0x800D4E48 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(p.r[19]);
                cur_pc = if b_taken { 0x800D4E94 } else { 0x800D4E58 };
            }
            0x800D4E58 => {
                cyc += 4;
                p.r[5] = 0x00000037;
                p.r[6] = 0x00000037;
                p.r[31] = 0x800D4E68;
                p.r[7] = 0x00000147;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x800D4E68 => {
                cyc += 2;
                p.r[31] = 0x800D4E70;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800D4E70 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x800D4E8C } else { 0x800D4E7C };
            }
            0x800D4E7C => {
                cyc += 2;
                p.r[31] = 0x800D4E84;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011160C; return;
            }
            0x800D4E84 => {
                cyc += 2;
                cur_pc = 0x800D4E94;
            }
            0x800D4E8C => {
                cyc += 2;
                p.r[31] = 0x800D4E94;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801116E0; return;
            }
            0x800D4E94 => {
                cyc += 8;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000E)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x800D4F08 } else { 0x800D4EB4 };
            }
            0x800D4EB4 => {
                cyc += 18;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[3] = p.r16(p.r[18].wrapping_add(0x00000018)) as u32;
                p.r[5] = p.r[17].wrapping_add(p.r[19]);
                p.r[2] = 0x00000014;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0x000000C8;
                p.r[7] = p.r[22] << 3;
                p.r[6] = p.r[7].wrapping_add(0x0000009C);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[30]);
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[3]);
                p.r[4] = p.r32(p.r[20].wrapping_add(0x00000024));
                p.r[6] = p.r[17].wrapping_add(p.r[6]);
                p.r[7] = p.r[7].wrapping_add(0x00000074);
                p.r[31] = 0x800D4EFC;
                p.r[7] = p.r[17].wrapping_add(p.r[7]);
                p.cycles = cyc; p.pc = 0x8014B820; return;
            }
            0x800D4EFC => {
                cyc += 3;
                p.r[2] = p.r32(p.r[20].wrapping_add(0x00000024));
                                p.w8(p.r[2].wrapping_add(0x00000012), 0u32 as u8);
                cur_pc = 0x800D4F08;
            }
            0x800D4F08 => {
                cyc += 13;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r16(p.r[18].wrapping_add(0x0000000E)) as u32;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000018)) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[4] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[4] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D5034; return; }
                cur_pc = 0x800D4F3C;
            }
            0x800D4F3C => {
                cyc += 14;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r16(p.r[18].wrapping_add(0x0000000E)) as u32;
                p.r[4] = p.r16(p.r[18].wrapping_add(0x00000018)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3].wrapping_add(0x0000000A);
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D5034; return; }
                cur_pc = 0x800D4F74;
            }
            0x800D4F74 => {
                cyc += 2;
                p.r[31] = 0x800D4F7C;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d4f7c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D4F7C => {
                cyc += 10;
                p.r[3] = 0x55550000;
                p.r[3] = 0x55555556;
                p.op_mult(p.r[2], p.r[3]);
                p.r[4] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[4] = p.r[8].wrapping_sub(p.r[4]);
                p.r[3] = p.r[4] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                let b_taken = p.r[2] != p.r[3];
                p.r[4] = p.r[17].wrapping_add(p.r[19]);
                cur_pc = if b_taken { 0x800D4FC0 } else { 0x800D4FA4 };
            }
            0x800D4FA4 => {
                cyc += 4;
                p.r[5] = 0x00000037;
                p.r[6] = 0x00000037;
                p.r[31] = 0x800D4FB4;
                p.r[7] = 0x00000147;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x800D4FB4 => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[31] = 0x800D4FC0;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801117B4; return;
            }
            0x800D4FC0 => {
                cyc += 2;
                p.r[31] = 0x800D4FC8;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x800D4FC8 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(p.r[19]);
                cur_pc = if b_taken { 0x800D4FE0 } else { 0x800D4FD0 };
            }
            0x800D4FD0 => {
                cyc += 2;
                p.r[31] = 0x800D4FD8;
                p.r[4] = p.r[17].wrapping_add(p.r[19]);
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x800D4FD8 => {
                cyc += 2;
                cur_pc = 0x800D4FE8;
            }
            0x800D4FE0 => {
                cyc += 2;
                p.r[31] = 0x800D4FE8;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x800D4FE8 => {
                cyc += 2;
                p.r[31] = 0x800D4FF0;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x800D4FF0 => {
                cyc += 2;
                p.r[31] = 0x800D4FF8;
                p.r[16] = p.r[2] >> 1;
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x800D4FF8 => {
                cyc += 5;
                p.r[4] = 0x00000004;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                p.r[31] = 0x800D500C;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x800D500C => {
                cyc += 2;
                p.r[31] = 0x800D5014;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x800D5014 => {
                cyc += 2;
                p.r[31] = 0x800D501C;
                p.r[16] = p.r[2] >> 1;
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x800D501C => {
                cyc += 5;
                p.r[4] = 0x00000013;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                p.r[31] = 0x800D5030;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x800D5030 => {
                cyc += 1;
                p.w8(p.r[21].wrapping_add(0x00000005), p.r[30] as u8);
                cur_pc = 0x800D5034;
            }
            0x800D5034 => {
                cyc += 7;
                p.r[21] = p.r[21].wrapping_add(0x00000001);
                p.r[19] = p.r[19].wrapping_add(0x0000000C);
                p.r[20] = p.r[20].wrapping_add(0x00000004);
                p.r[22] = p.r[22].wrapping_add(0x00000001);
                p.r[2] = if (p.r[22] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[18] = p.r[18].wrapping_add(0x00000002);
                if b_taken { p.cycles = cyc; p.pc = 0x800D4DF8; return; }
                cur_pc = 0x800D5050;
            }
            0x800D5050 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000006)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D513C; return; }
                cur_pc = 0x800D5060;
            }
            0x800D5060 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D513C; return; }
                cur_pc = 0x800D5070;
            }
            0x800D5070 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000008)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D513C; return; }
                cur_pc = 0x800D5080;
            }
            0x800D5080 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000004)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0x00000044);
                if b_taken { p.cycles = cyc; p.pc = 0x800D513C; return; }
                cur_pc = 0x800D5090;
            }
            0x800D5090 => {
                cyc += 4;
                p.r[5] = 0x00000147;
                p.r[6] = 0x00000147;
                p.r[31] = 0x800D50A0;
                p.r[7] = 0x00000037;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x800D50A0 => {
                cyc += 8;
                p.r[16] = p.r[2];
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[4] = p.r[16];
                p.r[5] = 0x00000000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFE70);
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[2]);
                p.r[31] = 0x800D50C0;
                p.cycles = cyc; p.pc = 0x801117B4; return;
            }
            0x800D50C0 => {
                cyc += 5;
                p.r[4] = p.r[17].wrapping_add(0x00000050);
                p.r[5] = 0x00000147;
                p.r[6] = 0x00000147;
                p.r[31] = 0x800D50D4;
                p.r[7] = 0x00000037;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x800D50D4 => {
                cyc += 8;
                p.r[16] = p.r[2];
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[4] = p.r[16];
                p.r[5] = 0x00000000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFE70);
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[2]);
                p.r[31] = 0x800D50F4;
                p.cycles = cyc; p.pc = 0x801117B4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d50f4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D50F4 => {
                cyc += 5;
                p.r[4] = p.r[17].wrapping_add(0x00000068);
                p.r[5] = 0x00000147;
                p.r[6] = 0x00000147;
                p.r[31] = 0x800D5108;
                p.r[7] = 0x00000037;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x800D5108 => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[31] = 0x800D5114;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801117B4; return;
            }
            0x800D5114 => {
                cyc += 5;
                p.r[4] = 0x00000003;
                p.r[5] = 0x000000FF;
                p.r[6] = 0x000000C8;
                p.r[31] = 0x800D5128;
                p.r[7] = 0x000000C8;
                p.cycles = cyc; p.pc = 0x800DC45C; return;
            }
            0x800D5128 => {
                cyc += 4;
                p.r[4] = 0x00000FA0;
                p.r[5] = p.r[23];
                p.r[31] = 0x800D5138;
                p.r[6] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80124384; return;
            }
            0x800D5138 => {
                cyc += 1;
                p.w8(p.r[17].wrapping_add(0x00000004), p.r[30] as u8);
                cur_pc = 0x800D513C;
            }
            0x800D513C => {
                cyc += 2;
                p.r[31] = 0x800D5144;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800D5144 => {
                cyc += 7;
                p.r[3] = p.r8(p.r[17].wrapping_add(0x00000003)) as u32;
                                p.r[3] = p.r[3] << 24;
                p.r[3] = ((p.r[3] as i32) >> 24) as u32;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x800D5164 } else { 0x800D5160 };
            }
            0x800D5160 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800D5160); return;
            }
            0x800D5164 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x800D517C } else { 0x800D5170 };
            }
            0x800D5170 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x800D517C } else { 0x800D5178 };
            }
            0x800D5178 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800D5178); return;
            }
            0x800D517C => {
                cyc += 4;
                p.r[3] = p.hi;
                                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x800D51D8 } else { 0x800D518C };
            }
            0x800D518C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000009)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0x00000068);
                cur_pc = if b_taken { 0x800D51D8 } else { 0x800D519C };
            }
            0x800D519C => {
                cyc += 4;
                p.r[5] = 0x00000147;
                p.r[6] = 0x00000147;
                p.r[31] = 0x800D51AC;
                p.r[7] = 0x00000037;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x800D51AC => {
                cyc += 2;
                p.r[31] = 0x800D51B4;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800D51B4 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x800D51D0 } else { 0x800D51C0 };
            }
            0x800D51C0 => {
                cyc += 2;
                p.r[31] = 0x800D51C8;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011160C; return;
            }
            0x800D51C8 => {
                cyc += 2;
                cur_pc = 0x800D51D8;
            }
            0x800D51D0 => {
                cyc += 2;
                p.r[31] = 0x800D51D8;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801116E0; return;
            }
            0x800D51D8 => {
                cyc += 9;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000016)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D528C; return; }
                cur_pc = 0x800D51FC;
            }
            0x800D51FC => {
                cyc += 9;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000012)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D528C; return; }
                cur_pc = 0x800D5220;
            }
            0x800D5220 => {
                cyc += 9;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000014)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D528C; return; }
                cur_pc = 0x800D5244;
            }
            0x800D5244 => {
                cyc += 15;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000020)) as u32;
                p.r[2] = 0x00000014;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0x000000C8;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[3]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[5] = p.r[17].wrapping_add(0x00000068);
                p.r[6] = p.r[17].wrapping_add(0x000000BC);
                p.r[31] = 0x800D5280;
                p.r[7] = p.r[17].wrapping_add(0x00000094);
                p.cycles = cyc; p.pc = 0x8014B820; return;
            }
            0x800D5280 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000034));
                                p.w8(p.r[2].wrapping_add(0x00000012), 0u32 as u8);
                p.cycles = cyc; p.pc = 0x800D528C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d528c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D528C => {
                cyc += 13;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000016)) as u32;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000020)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800D53B8 } else { 0x800D52C0 };
            }
            0x800D52C0 => {
                cyc += 14;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000016)) as u32;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x00000020)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3].wrapping_add(0x0000000A);
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D53B8 } else { 0x800D52F8 };
            }
            0x800D52F8 => {
                cyc += 2;
                p.r[31] = 0x800D5300;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800D5300 => {
                cyc += 10;
                p.r[3] = 0x55550000;
                p.r[3] = 0x55555556;
                p.op_mult(p.r[2], p.r[3]);
                p.r[4] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[4] = p.r[8].wrapping_sub(p.r[4]);
                p.r[3] = p.r[4] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                let b_taken = p.r[2] != p.r[3];
                p.r[4] = p.r[17].wrapping_add(0x00000068);
                cur_pc = if b_taken { 0x800D5344 } else { 0x800D5328 };
            }
            0x800D5328 => {
                cyc += 4;
                p.r[5] = 0x00000147;
                p.r[6] = 0x00000147;
                p.r[31] = 0x800D5338;
                p.r[7] = 0x00000037;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x800D5338 => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[31] = 0x800D5344;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801117B4; return;
            }
            0x800D5344 => {
                cyc += 3;
                p.w8(p.r[17].wrapping_add(0x00000009), p.r[30] as u8);
                p.r[31] = 0x800D5350;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x800D5350 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(0x00000068);
                cur_pc = if b_taken { 0x800D5368 } else { 0x800D5358 };
            }
            0x800D5358 => {
                cyc += 2;
                p.r[31] = 0x800D5360;
                p.r[4] = p.r[17].wrapping_add(0x00000068);
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x800D5360 => {
                cyc += 2;
                cur_pc = 0x800D5370;
            }
            0x800D5368 => {
                cyc += 2;
                p.r[31] = 0x800D5370;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x800D5370 => {
                cyc += 2;
                p.r[31] = 0x800D5378;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x800D5378 => {
                cyc += 2;
                p.r[31] = 0x800D5380;
                p.r[16] = p.r[2] >> 1;
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x800D5380 => {
                cyc += 5;
                p.r[4] = 0x00000004;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                p.r[31] = 0x800D5394;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x800D5394 => {
                cyc += 2;
                p.r[31] = 0x800D539C;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x800D539C => {
                cyc += 2;
                p.r[31] = 0x800D53A4;
                p.r[16] = p.r[2] >> 1;
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x800D53A4 => {
                cyc += 5;
                p.r[4] = 0x00000013;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                p.r[31] = 0x800D53B8;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x800D53B8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000006)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D5440; return; }
                cur_pc = 0x800D53C8;
            }
            0x800D53C8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D5440; return; }
                cur_pc = 0x800D53D8;
            }
            0x800D53D8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000008)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D5440; return; }
                cur_pc = 0x800D53E8;
            }
            0x800D53E8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000009)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D5440; return; }
                cur_pc = 0x800D53F8;
            }
            0x800D53F8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000002)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800D5418 } else { 0x800D5408 };
            }
            0x800D5408 => {
                cyc += 4;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000014);
                p.w8(p.r[17].wrapping_add(0x00000002), p.r[2] as u8);
                cur_pc = 0x800D5418;
            }
            0x800D5418 => {
                cyc += 9;
                p.r[3] = p.r8(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r[3] << 24;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = ((p.r[3] as i32) >> 24) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800D5440 } else { 0x800D543C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d543c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D543C => {
                cyc += 1;
                p.w8(p.r[17].wrapping_add(0x00000001), 0u32 as u8);
                cur_pc = 0x800D5440;
            }
            0x800D5440 => {
                cyc += 4;
                p.r[23] = p.r[23].wrapping_add(0x00000001);
                p.r[2] = if (p.r[23] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D4D8C; return; }
                cur_pc = 0x800D5450;
            }
            0x800D5450 => {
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
            0x800D5484 => {
                cyc += 4;
                p.r[4] = 0x00000000;
                p.r[5] = 0x00000006;
                p.r[3] = 0x801B0000;
                p.r[3] = 0x801AB438;
                cur_pc = 0x800D5494;
            }
            0x800D5494 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[3]) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D54A8 } else { 0x800D54A4 };
            }
            0x800D54A4 => {
                cyc += 1;
                p.w16(p.r[3].wrapping_add(0x0000000C), p.r[5] as u16);
                cur_pc = 0x800D54A8;
            }
            0x800D54A8 => {
                cyc += 4;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x000000C4);
                cur_pc = if b_taken { 0x800D5494 } else { 0x800D54B8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800D54B8 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D54C0 => {
                cyc += 40;
                p.r[3] = p.r[6] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[6]);
                p.r[3] = p.r[3] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[6]);
                p.r[3] = p.r[3] << 2;
                p.r[2] = 0x801B0000;
                p.r[2] = 0x801AB438;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = 0x00000001;
                p.w8(p.r[3], p.r[2] as u8);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000010)) as u32;
                                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[2].wrapping_add(0x00000024), p.r[4]);
                p.r[5] = p.r16(p.r[4].wrapping_add(0x00000010)) as u32;
                                p.r[2] = p.r[5] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.w32(p.r[2].wrapping_add(0x00000038), 0u32);
                p.r[5] = p.r16(p.r[4].wrapping_add(0x00000010)) as u32;
                                p.r[2] = p.r[5] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.r[5] = 0xFFFFFFD6;
                p.w32(p.r[2].wrapping_add(0x0000003C), p.r[5]);
                p.r[4] = p.r16(p.r[4].wrapping_add(0x00000010)) as u32;
                                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = 0x000000F0;
                p.w32(p.r[3].wrapping_add(0x00000040), p.r[2]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D5560 => {
                cyc += 9;
                p.r[2] = p.r[4] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 4;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x801B0000;
                p.r[3] = 0x801AB438;
                let j_tgt = p.r[31];
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D5584 => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[4] = p.r32(p.r[16]);
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[6] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[17] = 0x00000001;
                p.r[31] = 0x800D55B8;
                p.r[18] = 0x000000C4;
                p.cycles = cyc; p.pc = 0x800EFF34; return;
            }
            0x800D55B8 => {
                cyc += 1;
                p.r[19] = p.r[2];
                cur_pc = 0x800D55BC;
            }
            0x800D55BC => {
                cyc += 7;
                p.r[2] = 0x801B0000;
                p.r[2] = 0x801AB438;
                p.r[7] = p.r[18].wrapping_add(p.r[2]);
                p.r[2] = p.r8(p.r[7]) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D588C; return; }
                cur_pc = 0x800D55D8;
            }
            0x800D55D8 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[7].wrapping_add(0x0000000C)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[19] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800D5884; return; }
                cur_pc = 0x800D55F0;
            }
            0x800D55F0 => {
                cyc += 10;
                p.r[4] = p.r32(p.r[16]);
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000044));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x00000048));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x0000004C));
                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x800D561C } else { 0x800D5618 };
            }
            0x800D5618 => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x800D561C;
            }
            0x800D561C => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D562C } else { 0x800D5628 };
            }
            0x800D5628 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D562C;
            }
            0x800D562C => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800D563C } else { 0x800D5638 };
            }
            0x800D5638 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800D563C;
            }
            0x800D563C => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D5678; return; }
                cur_pc = 0x800D5648;
            }
            0x800D5648 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x0000004C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D5664 } else { 0x800D5660 };
            }
            0x800D5660 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D5664;
            }
            0x800D5664 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800D56FC } else { 0x800D5670 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d5670(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D5670 => {
                cyc += 2;
                cur_pc = 0x800D56A0;
            }
            0x800D5678 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000048));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D5694 } else { 0x800D5690 };
            }
            0x800D5690 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D5694;
            }
            0x800D5694 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D56FC } else { 0x800D56A0 };
            }
            0x800D56A0 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[7].wrapping_add(0x00000048));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x0000004C));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D56C0 } else { 0x800D56BC };
            }
            0x800D56BC => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D56C0;
            }
            0x800D56C0 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800D56D0 } else { 0x800D56CC };
            }
            0x800D56CC => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800D56D0;
            }
            0x800D56D0 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D56EC } else { 0x800D56DC };
            }
            0x800D56DC => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x0000004C));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x800D570C;
            }
            0x800D56EC => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000048));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x800D570C;
            }
            0x800D56FC => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16]);
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000044));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x800D570C;
            }
            0x800D570C => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D5718 } else { 0x800D5714 };
            }
            0x800D5714 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D5718;
            }
            0x800D5718 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 100 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D5884; return; }
                cur_pc = 0x800D5728;
            }
            0x800D5728 => {
                cyc += 10;
                p.r[4] = p.r32(p.r[16]);
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000050));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x00000054));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x00000058));
                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x800D5754 } else { 0x800D5750 };
            }
            0x800D5750 => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x800D5754;
            }
            0x800D5754 => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D5764 } else { 0x800D5760 };
            }
            0x800D5760 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D5764;
            }
            0x800D5764 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800D5774 } else { 0x800D5770 };
            }
            0x800D5770 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800D5774;
            }
            0x800D5774 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D57B0; return; }
                cur_pc = 0x800D5780;
            }
            0x800D5780 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000058));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x800D579C; return; }
                cur_pc = 0x800D5798;
            }
            0x800D5798 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.cycles = cyc; p.pc = 0x800D579C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d579c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D579C => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D5858 } else { 0x800D57A8 };
            }
            0x800D57A8 => {
                cyc += 2;
                cur_pc = 0x800D57D8;
            }
            0x800D57B0 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000054));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D57CC } else { 0x800D57C8 };
            }
            0x800D57C8 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D57CC;
            }
            0x800D57CC => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D5858 } else { 0x800D57D8 };
            }
            0x800D57D8 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[7].wrapping_add(0x00000054));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x00000058));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D57F8 } else { 0x800D57F4 };
            }
            0x800D57F4 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D57F8;
            }
            0x800D57F8 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800D5808 } else { 0x800D5804 };
            }
            0x800D5804 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800D5808;
            }
            0x800D5808 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D5824 } else { 0x800D5814 };
            }
            0x800D5814 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000058));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x800D5834;
            }
            0x800D5824 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000054));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x800D5834;
            }
            0x800D5834 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D5840 } else { 0x800D583C };
            }
            0x800D583C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D5840;
            }
            0x800D5840 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 100 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800D5884 } else { 0x800D5850 };
            }
            0x800D5850 => {
                cyc += 2;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                cur_pc = 0x800D5890;
            }
            0x800D5858 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[16]);
                p.r[3] = p.r32(p.r[7].wrapping_add(0x00000050));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D5874 } else { 0x800D5870 };
            }
            0x800D5870 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800D5874;
            }
            0x800D5874 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 100 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D588C } else { 0x800D5884 };
            }
            0x800D5884 => {
                cyc += 2;
                p.r[31] = 0x800D588C;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800D58BC; return;
            }
            0x800D588C => {
                cyc += 1;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                cur_pc = 0x800D5890;
            }
            0x800D5890 => {
                cyc += 3;
                p.r[2] = if (p.r[17] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[18] = p.r[18].wrapping_add(0x000000C4);
                if b_taken { p.cycles = cyc; p.pc = 0x800D55BC; return; }
                cur_pc = 0x800D589C;
            }
            0x800D589C => {
                cyc += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800D58BC => {
                cyc += 10;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.r[21] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[31] = 0x800D58E4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = 0x800D5560; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d58e4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D58E4 => {
                cyc += 5;
                p.r[16] = p.r[2];
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D5AC8; return; }
                cur_pc = 0x800D58F8;
            }
            0x800D58F8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000004)) as u32;
                                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D5AC8; return; }
                cur_pc = 0x800D5908;
            }
            0x800D5908 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16]) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[20] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x800D5AC8; return; }
                cur_pc = 0x800D5918;
            }
            0x800D5918 => {
                cyc += 9;
                p.r[19] = p.r[16].wrapping_add(0x00000002);
                p.r[18] = p.r[16].wrapping_add(0x00000008);
                p.r[2] = 0x00000001;
                p.w8(p.r[16].wrapping_add(0x00000001), p.r[2] as u8);
                p.r[2] = 0x0000001E;
                p.w16(p.r[16].wrapping_add(0x0000000A), 0u32 as u16);
                p.w8(p.r[16].wrapping_add(0x00000003), p.r[2] as u8);
                p.w8(p.r[16].wrapping_add(0x00000002), 0u32 as u8);
                p.w8(p.r[16].wrapping_add(0x00000004), 0u32 as u8);
                cur_pc = 0x800D593C;
            }
            0x800D593C => {
                cyc += 2;
                p.r[31] = 0x800D5944;
                p.r[17] = p.r[19].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800D5944 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 9) as u32;
                p.r[2] = if (p.r[2] as i32) < 21 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800D5964 } else { 0x800D5954 };
            }
            0x800D5954 => {
                cyc += 2;
                p.r[31] = 0x800D595C;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800D595C => {
                cyc += 2;
                p.r[2] = p.r[2] >> 9;
                cur_pc = 0x800D5968;
            }
            0x800D5964 => {
                cyc += 1;
                p.r[2] = 0x00000014;
                cur_pc = 0x800D5968;
            }
            0x800D5968 => {
                cyc += 3;
                p.w16(p.r[17], p.r[2] as u16);
                p.r[31] = 0x800D5974;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800D5974 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D5980 } else { 0x800D597C };
            }
            0x800D597C => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000007);
                cur_pc = 0x800D5980;
            }
            0x800D5980 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.w16(p.r[18].wrapping_add(0x0000009C), p.r[2] as u16);
                p.r[31] = 0x800D5990;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800D5990 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800D599C } else { 0x800D5998 };
            }
            0x800D5998 => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000007);
                cur_pc = 0x800D599C;
            }
            0x800D599C => {
                cyc += 6;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.w16(p.r[18].wrapping_add(0x0000009E), p.r[2] as u16);
                p.r[2] = 0x00000FFF;
                p.w16(p.r[18].wrapping_add(0x000000A0), p.r[2] as u16);
                p.r[31] = 0x800D59B4;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800D59B4 => {
                cyc += 11;
                p.r[2] = ((p.r[2] as i32) >> 9) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000014);
                p.w16(p.r[19].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[19] = p.r[19].wrapping_add(0x00000002);
                p.r[18] = p.r[18].wrapping_add(0x00000008);
                p.r[2] = p.r[16].wrapping_add(p.r[20]);
                p.r[20] = p.r[20].wrapping_add(0x00000001);
                p.w8(p.r[2].wrapping_add(0x00000005), 0u32 as u8);
                p.r[2] = if (p.r[20] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000002;
                cur_pc = if b_taken { 0x800D593C } else { 0x800D59E0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x800D59E0 => {
                cyc += 2;
                let b_taken = p.r[21] == p.r[2];
                p.r[3] = 0x00000003;
                if b_taken { p.cycles = cyc; p.pc = 0x800D5A60; return; }
                cur_pc = 0x800D59E8;
            }
            0x800D59E8 => {
                cyc += 3;
                p.r[2] = if (p.r[21] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800D5A04 } else { 0x800D59F4 };
            }
            0x800D59F4 => {
                cyc += 2;
                let b_taken = p.r[21] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800D5A1C; return; }
                cur_pc = 0x800D59FC;
            }
            0x800D59FC => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D5AB4; return;
            }
            0x800D5A04 => {
                cyc += 2;
                let b_taken = p.r[21] == p.r[3];
                p.r[2] = 0x00000004;
                if b_taken { p.cycles = cyc; p.pc = 0x800D5A74; return; }
                cur_pc = 0x800D5A0C;
            }
            0x800D5A0C => {
                cyc += 2;
                let b_taken = p.r[21] == p.r[2];
                p.r[2] = 0xFFFFFFF9;
                if b_taken { p.cycles = cyc; p.pc = 0x800D5A98; return; }
                cur_pc = 0x800D5A14;
            }
            0x800D5A14 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800D5AB4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d5a1c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D5A1C => {
                cyc += 2;
                p.r[31] = 0x800D5A24;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800D5A24 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000007;
                cur_pc = if b_taken { 0x800D5A3C } else { 0x800D5A30 };
            }
            0x800D5A30 => {
                cyc += 3;
                p.w16(p.r[16].wrapping_add(0x0000007C), p.r[2] as u16);
                p.r[2] = 0xFFFFFFF9;
                cur_pc = 0x800D5A48;
            }
            0x800D5A3C => {
                cyc += 3;
                p.r[2] = 0xFFFFFFF9;
                p.w16(p.r[16].wrapping_add(0x0000007C), p.r[2] as u16);
                p.r[2] = 0x00000007;
                cur_pc = 0x800D5A48;
            }
            0x800D5A48 => {
                cyc += 6;
                p.w16(p.r[16].wrapping_add(0x00000084), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x0000007E), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000080), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000086), 0u32 as u16);
                cur_pc = 0x800D5AB0;
            }
            0x800D5A60 => {
                cyc += 5;
                p.r[2] = 0x00000007;
                p.w16(p.r[16].wrapping_add(0x0000007C), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x0000007E), p.r[2] as u16);
                p.r[2] = 0xFFFFFFF9;
                cur_pc = 0x800D5AA4;
            }
            0x800D5A74 => {
                cyc += 9;
                p.r[2] = 0x00000007;
                p.w16(p.r[16].wrapping_add(0x0000007C), p.r[2] as u16);
                p.r[2] = 0xFFFFFFF9;
                p.w16(p.r[16].wrapping_add(0x0000007E), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000080), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000084), p.r[2] as u16);
                p.w16(p.r[16].wrapping_add(0x00000086), 0u32 as u16);
                cur_pc = 0x800D5AB0;
            }
            0x800D5A98 => {
                cyc += 3;
                p.w16(p.r[16].wrapping_add(0x0000007C), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x0000007E), p.r[2] as u16);
                p.r[2] = 0x00000007;
                cur_pc = 0x800D5AA4;
            }
            0x800D5AA4 => {
                cyc += 3;
                p.w16(p.r[16].wrapping_add(0x00000080), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000084), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000086), p.r[2] as u16);
                cur_pc = 0x800D5AB0;
            }
            0x800D5AB0 => {
                cyc += 1;
                p.w16(p.r[16].wrapping_add(0x00000088), 0u32 as u16);
                cur_pc = 0x800D5AB4;
            }
            0x800D5AB4 => {
                cyc += 5;
                p.r[4] = p.r16(p.r[16].wrapping_add(0x0000000C)) as u32;
                                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800D5AC8;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800F20C8; return;
            }
            0x800D5AC8 => {
                cyc += 10;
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
            0x800D5AF0 => {
                cyc += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB0);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[23]);
                p.r[23] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                cur_pc = 0x800D5B1C;
            }
            0x800D5B1C => {
                cyc += 2;
                p.r[31] = 0x800D5B24;
                p.r[4] = p.r[23];
                p.cycles = cyc; p.pc = 0x800D5560; return;
            }
            0x800D5B24 => {
                cyc += 5;
                p.r[17] = p.r[2];
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D5F14; return; }
                cur_pc = 0x800D5B38;
            }
            0x800D5B38 => {
                cyc += 14;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[17].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000003)) as u32;
                                p.r[3] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[2] = if (p.r[2] as i32) < 5 { 1 } else { 0 };
                p.w8(p.r[17].wrapping_add(0x00000003), p.r[3] as u8);
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000005;
                cur_pc = if b_taken { 0x800D5B74 } else { 0x800D5B70 };
            }
            0x800D5B70 => {
                cyc += 1;
                p.w8(p.r[17].wrapping_add(0x00000003), p.r[2] as u8);
                cur_pc = 0x800D5B74;
            }
            0x800D5B74 => {
                cyc += 5;
                p.r[22] = 0x00000001;
                p.r[21] = p.r[17].wrapping_add(0x00000001);
                p.r[19] = 0x00000044;
                p.r[20] = p.r[17].wrapping_add(0x00000004);
                p.r[18] = p.r[17].wrapping_add(0x00000002);
                cur_pc = 0x800D5B88;
            }
            0x800D5B88 => {
                cyc += 2;
                p.r[31] = 0x800D5B90;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800D5B90 => {
                cyc += 7;
                p.r[3] = p.r8(p.r[17].wrapping_add(0x00000003)) as u32;
                                p.r[3] = p.r[3] << 24;
                p.r[3] = ((p.r[3] as i32) >> 24) as u32;
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x800D5BB0 } else { 0x800D5BAC };
            }
            0x800D5BAC => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800D5BAC); return;
            }
            0x800D5BB0 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                if b_taken { p.cycles = cyc; p.pc = 0x800D5BC8; return; }
                cur_pc = 0x800D5BBC;
            }
            0x800D5BBC => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                if b_taken { p.cycles = cyc; p.pc = 0x800D5BC8; return; }
                cur_pc = 0x800D5BC4;
            }
            0x800D5BC4 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x800D5BC4); return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d5bc8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D5BC8 => {
                cyc += 4;
                p.r[3] = p.hi;
                                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x800D5C38 } else { 0x800D5BD8 };
            }
            0x800D5BD8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[21].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(p.r[19]);
                cur_pc = if b_taken { 0x800D5C38 } else { 0x800D5BE8 };
            }
            0x800D5BE8 => {
                cyc += 4;
                p.r[5] = 0x00000051;
                p.r[6] = 0x00000051;
                p.r[31] = 0x800D5BF8;
                p.r[7] = 0x00000147;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x800D5BF8 => {
                cyc += 7;
                p.r[16] = p.r[2];
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_add(0x000000A0);
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.r[31] = 0x800D5C14;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800D5C14 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x800D5C30 } else { 0x800D5C20 };
            }
            0x800D5C20 => {
                cyc += 2;
                p.r[31] = 0x800D5C28;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011160C; return;
            }
            0x800D5C28 => {
                cyc += 2;
                cur_pc = 0x800D5C38;
            }
            0x800D5C30 => {
                cyc += 2;
                p.r[31] = 0x800D5C38;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801116E0; return;
            }
            0x800D5C38 => {
                cyc += 8;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x0000000E)) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x800D5CB0 } else { 0x800D5C58 };
            }
            0x800D5C58 => {
                cyc += 19;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[3] = p.r16(p.r[18].wrapping_add(0x00000018)) as u32;
                p.r[5] = p.r[17].wrapping_add(p.r[19]);
                p.r[2] = 0x00000014;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0x000000C8;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = 0x00000001;
                p.r[7] = p.r[22] << 3;
                p.r[6] = p.r[7].wrapping_add(0x0000009C);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[3]);
                p.r[4] = p.r32(p.r[20].wrapping_add(0x00000024));
                p.r[6] = p.r[17].wrapping_add(p.r[6]);
                p.r[7] = p.r[7].wrapping_add(0x00000074);
                p.r[31] = 0x800D5CA4;
                p.r[7] = p.r[17].wrapping_add(p.r[7]);
                p.cycles = cyc; p.pc = 0x8014B820; return;
            }
            0x800D5CA4 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[20].wrapping_add(0x00000024));
                                p.w8(p.r[2].wrapping_add(0x00000012), 0u32 as u8);
                cur_pc = 0x800D5CB0;
            }
            0x800D5CB0 => {
                cyc += 13;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r16(p.r[18].wrapping_add(0x0000000E)) as u32;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000018)) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[4] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[4] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D5DE0; return; }
                cur_pc = 0x800D5CE4;
            }
            0x800D5CE4 => {
                cyc += 14;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r16(p.r[18].wrapping_add(0x0000000E)) as u32;
                p.r[4] = p.r16(p.r[18].wrapping_add(0x00000018)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3].wrapping_add(0x0000000A);
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D5DE0; return; }
                cur_pc = 0x800D5D1C;
            }
            0x800D5D1C => {
                cyc += 2;
                p.r[31] = 0x800D5D24;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800D5D24 => {
                cyc += 10;
                p.r[3] = 0x55550000;
                p.r[3] = 0x55555556;
                p.op_mult(p.r[2], p.r[3]);
                p.r[4] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[4] = p.r[8].wrapping_sub(p.r[4]);
                p.r[3] = p.r[4] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                let b_taken = p.r[2] != p.r[3];
                p.r[4] = p.r[17].wrapping_add(p.r[19]);
                cur_pc = if b_taken { 0x800D5D68 } else { 0x800D5D4C };
            }
            0x800D5D4C => {
                cyc += 4;
                p.r[5] = 0x00000051;
                p.r[6] = 0x00000051;
                p.r[31] = 0x800D5D5C;
                p.r[7] = 0x00000147;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x800D5D5C => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[31] = 0x800D5D68;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801117B4; return;
            }
            0x800D5D68 => {
                cyc += 2;
                p.r[31] = 0x800D5D70;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x800D5D70 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17].wrapping_add(p.r[19]);
                cur_pc = if b_taken { 0x800D5D88 } else { 0x800D5D78 };
            }
            0x800D5D78 => {
                cyc += 2;
                p.r[31] = 0x800D5D80;
                p.r[4] = p.r[17].wrapping_add(p.r[19]);
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x800D5D80 => {
                cyc += 2;
                cur_pc = 0x800D5D90;
            }
            0x800D5D88 => {
                cyc += 2;
                p.r[31] = 0x800D5D90;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x800D5D90 => {
                cyc += 2;
                p.r[31] = 0x800D5D98;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x800D5D98 => {
                cyc += 2;
                p.r[31] = 0x800D5DA0;
                p.r[16] = p.r[2] >> 1;
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d5da0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D5DA0 => {
                cyc += 5;
                p.r[4] = 0x00000004;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                p.r[31] = 0x800D5DB4;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x800D5DB4 => {
                cyc += 2;
                p.r[31] = 0x800D5DBC;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x800D5DBC => {
                cyc += 2;
                p.r[31] = 0x800D5DC4;
                p.r[16] = p.r[2] >> 1;
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x800D5DC4 => {
                cyc += 5;
                p.r[4] = 0x00000013;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                p.r[31] = 0x800D5DD8;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x800D5DD8 => {
                cyc += 2;
                p.r[2] = 0x00000001;
                p.w8(p.r[21].wrapping_add(0x00000005), p.r[2] as u8);
                cur_pc = 0x800D5DE0;
            }
            0x800D5DE0 => {
                cyc += 7;
                p.r[21] = p.r[21].wrapping_add(0x00000001);
                p.r[19] = p.r[19].wrapping_add(0x0000000C);
                p.r[20] = p.r[20].wrapping_add(0x00000004);
                p.r[22] = p.r[22].wrapping_add(0x00000001);
                p.r[2] = if (p.r[22] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[18] = p.r[18].wrapping_add(0x00000002);
                if b_taken { p.cycles = cyc; p.pc = 0x800D5B88; return; }
                cur_pc = 0x800D5DFC;
            }
            0x800D5DFC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000006)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D5EAC } else { 0x800D5E0C };
            }
            0x800D5E0C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17].wrapping_add(0x00000044);
                cur_pc = if b_taken { 0x800D5EAC } else { 0x800D5E1C };
            }
            0x800D5E1C => {
                cyc += 4;
                p.r[5] = 0x00000147;
                p.r[6] = 0x00000147;
                p.r[31] = 0x800D5E2C;
                p.r[7] = 0x00000037;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x800D5E2C => {
                cyc += 8;
                p.r[16] = p.r[2];
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[4] = p.r[16];
                p.r[5] = 0x00000000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFE70);
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[2]);
                p.r[31] = 0x800D5E4C;
                p.cycles = cyc; p.pc = 0x801117B4; return;
            }
            0x800D5E4C => {
                cyc += 5;
                p.r[4] = p.r[17].wrapping_add(0x00000050);
                p.r[5] = 0x00000147;
                p.r[6] = 0x00000147;
                p.r[31] = 0x800D5E60;
                p.r[7] = 0x00000037;
                p.cycles = cyc; p.pc = 0x8010BDE8; return;
            }
            0x800D5E60 => {
                cyc += 8;
                p.r[16] = p.r[2];
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                p.r[4] = p.r[16];
                p.r[5] = 0x00000000;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFE70);
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[2]);
                p.r[31] = 0x800D5E80;
                p.cycles = cyc; p.pc = 0x801117B4; return;
            }
            0x800D5E80 => {
                cyc += 5;
                p.r[4] = 0x00000003;
                p.r[5] = 0x000000FF;
                p.r[6] = 0x000000C8;
                p.r[31] = 0x800D5E94;
                p.r[7] = 0x000000C8;
                p.cycles = cyc; p.pc = 0x800DC45C; return;
            }
            0x800D5E94 => {
                cyc += 4;
                p.r[4] = 0x00000FA5;
                p.r[5] = p.r[23];
                p.r[31] = 0x800D5EA4;
                p.r[6] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80124384; return;
            }
            0x800D5EA4 => {
                cyc += 2;
                p.r[2] = 0x00000001;
                p.w8(p.r[17].wrapping_add(0x00000004), p.r[2] as u8);
                cur_pc = 0x800D5EAC;
            }
            0x800D5EAC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000006)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D5F14 } else { 0x800D5EBC };
            }
            0x800D5EBC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800D5F14 } else { 0x800D5ECC };
            }
            0x800D5ECC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000002)) as u32;
                                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800D5EEC } else { 0x800D5EDC };
            }
            0x800D5EDC => {
                cyc += 4;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000014);
                p.w8(p.r[17].wrapping_add(0x00000002), p.r[2] as u8);
                cur_pc = 0x800D5EEC;
            }
            0x800D5EEC => {
                cyc += 9;
                p.r[3] = p.r8(p.r[17].wrapping_add(0x00000002)) as u32;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r[3] << 24;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = ((p.r[3] as i32) >> 24) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800D5F14 } else { 0x800D5F10 };
            }
            0x800D5F10 => {
                cyc += 1;
                p.w8(p.r[17].wrapping_add(0x00000001), 0u32 as u8);
                cur_pc = 0x800D5F14;
            }
            0x800D5F14 => {
                cyc += 4;
                p.r[23] = p.r[23].wrapping_add(0x00000001);
                p.r[2] = if (p.r[23] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800D5B1C; return; }
                cur_pc = 0x800D5F24;
            }
            0x800D5F24 => {
                cyc += 12;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000048));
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
            0x800D5F54 => {
                cyc += 16;
                p.r[2] = 0x00000001;
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB73, 8, p.r[2] as u8);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6CB76, p.r[4]);
                p.r[2] = p.r32(p.r[5]);
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6CB77, p.r[2]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6CB78, p.r[2]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[1] = 0x801B0000;
                p.w32_ram(0x6CB79, p.r[2]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800d5f94(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800D5F94 => {
                cyc += 8;
                p.r[2] = 0x801B0000;
                p.r[2] = p.ram[0x6CB76];
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x801B0000;
                p.r[16] = 0x801B2DCC;
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                if b_taken { p.cycles = cyc; p.pc = 0x800D612C; return; }
                cur_pc = 0x800D5FB4;
            }
            0x800D5FB4 => {
                cyc += 13;
                p.r[2] = 0x00000001;
                p.w8(p.r[16], p.r[2] as u8);
                p.r[2] = 0x0000001E;
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CB74, 16, 0u32 as u16);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB73, 24, p.r[2] as u8);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB73, 16, 0u32 as u8);
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CB74, 0, 0u32 as u8);
                p.r[31] = 0x800D5FE8;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800D5FE8 => {
                cyc += 6;
                p.r[2] = ((p.r[2] as i32) >> 9) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000014);
                p.r[1] = 0x801B0000;
                p.w16_ram(0x6CB75, 16, p.r[2] as u16);
                p.r[31] = 0x800D6000;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

