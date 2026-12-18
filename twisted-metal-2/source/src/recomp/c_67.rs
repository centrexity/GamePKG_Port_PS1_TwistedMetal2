// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x80152CE4 {
        if v_pc >= 0x80152004 && v_pc <= 0x80152144 { f_80152004(p); return; }
        if v_pc >= 0x80152148 && v_pc <= 0x801523A0 { f_80152148(p); return; }
        if v_pc >= 0x801523AC && v_pc <= 0x80152560 { f_801523ac(p); return; }
        if v_pc >= 0x8015257C && v_pc <= 0x801527B8 { f_8015257c(p); return; }
        if v_pc >= 0x801527DC && v_pc <= 0x8015299C { f_801527dc(p); return; }
        if v_pc >= 0x801529A4 && v_pc <= 0x80152B18 { f_801529a4(p); return; }
        if v_pc >= 0x80152B2C && v_pc <= 0x80152C24 { f_80152b2c(p); return; }
    } else {
        if v_pc >= 0x80152CE4 && v_pc <= 0x80152FBC { f_80152ce4(p); return; }
        if v_pc >= 0x80152FF4 && v_pc <= 0x80153278 { f_80152ff4(p); return; }
        if v_pc >= 0x80153288 && v_pc <= 0x80153458 { f_80153288(p); return; }
        if v_pc >= 0x80153460 && v_pc <= 0x80153728 { f_80153460(p); return; }
        if v_pc >= 0x80153734 && v_pc <= 0x801539D4 { f_80153734(p); return; }
        if v_pc >= 0x801539DC && v_pc <= 0x80153CB0 { f_801539dc(p); return; }
        if v_pc >= 0x80153CD8 && v_pc <= 0x80153F08 { f_80153cd8(p); return; }
        if v_pc >= 0x80153F38 && v_pc <= 0x80153FE4 { f_80153f38(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_80152004(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80152004 => {
                cyc += 2;
                p.r[2] = 0x00000001;
                cur_pc = 0x80152094;
            }
            0x8015200C => {
                cyc += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[16];
                cur_pc = if b_taken { 0x80152030 } else { 0x80152020 };
            }
            0x80152020 => {
                cyc += 2;
                p.r[31] = 0x80152028;
                p.cycles = cyc; p.pc = 0x80151ACC; return;
            }
            0x80152028 => {
                cyc += 2;
                p.r[2] = 0x00000001;
                cur_pc = 0x80152094;
            }
            0x80152030 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000A)) as u32;
                p.r[3] = 0x00000002;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x80152054 } else { 0x80152044 };
            }
            0x80152044 => {
                cyc += 2;
                p.r[31] = 0x8015204C;
                p.cycles = cyc; p.pc = 0x80151BC4; return;
            }
            0x8015204C => {
                cyc += 2;
                p.r[2] = 0x00000001;
                cur_pc = 0x80152094;
            }
            0x80152054 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000A)) as u32;
                                let b_taken = p.r[2] != p.r[5];
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x80152094 } else { 0x80152064 };
            }
            0x80152064 => {
                cyc += 2;
                p.r[31] = 0x8015206C;
                p.cycles = cyc; p.pc = 0x80151CB8; return;
            }
            0x8015206C => {
                cyc += 2;
                p.r[2] = 0x00000001;
                cur_pc = 0x80152094;
            }
            0x80152074 => {
                cyc += 2;
                let b_taken = p.r[16] != p.r[2];
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x80152094 } else { 0x8015207C };
            }
            0x8015207C => {
                cyc += 6;
                p.w16(p.r[4].wrapping_add(0x0000000E), 0u32 as u16);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000B)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[4].wrapping_add(0x0000000C), p.r[2] as u8);
                p.r[2] = 0x00000001;
                cur_pc = 0x80152094;
            }
            0x80152094 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x8015217C; return; }
                cur_pc = 0x8015209C;
            }
            0x8015209C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000001C));
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8015217C; return; }
                cur_pc = 0x801520AC;
            }
            0x801520AC => {
                cyc += 5;
                p.r[3] = p.r8(p.r[17].wrapping_add(0x0000000C)) as u32;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[3] != p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x8015217C; return; }
                cur_pc = 0x801520C0;
            }
            0x801520C0 => {
                cyc += 4;
                p.r[5] = p.r8(p.r[17].wrapping_add(0x00000013)) as u32;
                p.r[4] = p.r32(p.r[17].wrapping_add(0x0000001C));
                p.cycles = cyc; p.pc = 0x80152174; return;
            }
            0x801520D0 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[4]) as u32;
                p.r[3] = 0x00000009;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] != p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x8015217C; return; }
                cur_pc = 0x801520E4;
            }
            0x801520E4 => {
                cyc += 2;
                let b_taken = p.r[16] != 0u32;
                p.r[2] = 0x00000002;
                cur_pc = if b_taken { 0x801520F4 } else { 0x801520EC };
            }
            0x801520EC => {
                cyc += 2;
                p.w8(p.r[4].wrapping_add(0x00000007), 0u32 as u8);
                p.r[2] = 0x00000002;
                cur_pc = 0x801520F4;
            }
            0x801520F4 => {
                cyc += 2;
                let b_taken = p.r[16] != p.r[2];
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x80152110 } else { 0x801520FC };
            }
            0x801520FC => {
                cyc += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000006)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = 0x00000001;
                cur_pc = 0x80152110;
            }
            0x80152110 => {
                cyc += 2;
                let b_taken = p.r[16] != p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x80152148; return; }
                cur_pc = 0x80152118;
            }
            0x80152118 => {
                cyc += 11;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000007)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000007)) as u32;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000007)) as u32;
                p.r[3] = p.r8(p.r[4].wrapping_add(0x00000006)) as u32;
                                p.r[2] = if p.r[2] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80152148; return; }
                cur_pc = 0x80152144;
            }
            0x80152144 => {
                cyc += 1;
                p.w8(p.r[4].wrapping_add(0x00000007), 0u32 as u8);
                p.cycles = cyc; p.pc = 0x80152148; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80152148(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80152148 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000000C));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8015217C } else { 0x80152158 };
            }
            0x80152158 => {
                cyc += 5;
                p.r[3] = p.r8(p.r[4].wrapping_add(0x00000007)) as u32;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000009)) as u32;
                                let b_taken = p.r[3] != p.r[2];
                cur_pc = if b_taken { 0x8015217C } else { 0x8015216C };
            }
            0x8015216C => {
                cyc += 2;
                p.r[5] = p.r8(p.r[4].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r32(p.r[4].wrapping_add(0x0000000C));
                cur_pc = 0x80152174;
            }
            0x80152174 => {
                cyc += 2;
                p.r[31] = 0x8015217C;
                p.cycles = cyc; p.pc = 0x80151F90; return;
            }
            0x8015217C => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80152194 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003E4));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.w32(p.r[28].wrapping_add(0x000003E8), p.r[2]);
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.w32(p.r[28].wrapping_add(0x000003E4), p.r[2]);
                p.r[31] = 0x801521B4;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x801521B4 => {
                cyc += 7;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[28].wrapping_add(0x00000734), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801521D0 => {
                cyc += 45;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000003F8));
                p.r[2] = 0x801F0000;
                p.r[2] = 0x801F5A90;
                p.w32(p.r[3], p.r[2]);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003F8));
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000003D4));
                p.r[5] = p.r32(p.r[28].wrapping_add(0x000003F0));
                p.r[6] = p.r32(p.r[28].wrapping_add(0x000003EC));
                p.r[7] = p.r32(p.r[28].wrapping_add(0x000003E0));
                p.r[3] = 0x801B0000;
                p.r[3] = 0x801ABA50;
                p.w32(p.r[2].wrapping_add(0x00000004), p.r[3]);
                p.r[3] = 0x801A0000;
                p.r[3] = 0x801A4DEC;
                p.w32(p.r[2].wrapping_add(0x00000008), 0u32);
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[3]);
                p.r[3] = 0x801B0000;
                p.r[3] = 0x801AEB18;
                p.w32(p.r[2].wrapping_add(0x00000010), p.r[4]);
                p.w32(p.r[2].wrapping_add(0x00000014), 0u32);
                p.w32(p.r[2].wrapping_add(0x00000018), p.r[3]);
                p.r[3] = 0x80200000;
                p.r[3] = 0x801F8AB8;
                p.w32(p.r[2].wrapping_add(0x0000001C), p.r[3]);
                p.r[3] = 0x801B0000;
                p.r[3] = 0x801AC810;
                p.w32(p.r[2].wrapping_add(0x00000020), p.r[3]);
                p.r[3] = 0x801B0000;
                p.r[3] = 0x801B2CD0;
                p.w32(p.r[2].wrapping_add(0x00000024), p.r[5]);
                p.w32(p.r[2].wrapping_add(0x00000028), p.r[6]);
                p.w32(p.r[2].wrapping_add(0x0000002C), p.r[3]);
                p.r[3] = 0x801B0000;
                p.r[3] = 0x801B2E0C;
                p.w32(p.r[2].wrapping_add(0x00000030), 0u32);
                p.w32(p.r[2].wrapping_add(0x00000034), 0u32);
                p.w32(p.r[2].wrapping_add(0x00000038), p.r[7]);
                p.w32(p.r[2].wrapping_add(0x0000003C), 0u32);
                p.w32(p.r[2].wrapping_add(0x00000040), 0u32);
                p.w32(p.r[2].wrapping_add(0x00000044), p.r[3]);
                p.r[3] = 0x801B0000;
                p.r[3] = 0x801B470C;
                p.w32(p.r[2].wrapping_add(0x00000048), p.r[3]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80152284 => {
                cyc += 16;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003F8));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.r[20] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[22]);
                p.r[22] = p.r[5];
                p.r[4] = p.r[22];
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[18] = p.r[2].wrapping_add(0x00000008);
                p.r[31] = 0x801522C4;
                p.r[21] = p.r[2].wrapping_add(0x00000034);
                p.cycles = cyc; p.pc = 0x801562B8; return;
            }
            0x801522C4 => {
                cyc += 3;
                p.r[3] = 0x00000004;
                let b_taken = p.r[2] == p.r[3];
                p.r[2] = 0x000001F4;
                cur_pc = if b_taken { 0x801522D4 } else { 0x801522D0 };
            }
            0x801522D0 => {
                cyc += 1;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003D8));
                cur_pc = 0x801522D4;
            }
            0x801522D4 => {
                cyc += 4;
                                p.w32(p.r[28].wrapping_add(0x000003D4), p.r[2]);
                p.r[31] = 0x801522E4;
                p.cycles = cyc; p.pc = 0x801521D0; return;
            }
            0x801522E4 => {
                cyc += 2;
                p.r[31] = 0x801522EC;
                p.cycles = cyc; p.pc = 0x801495F8; return;
            }
            0x801522EC => {
                cyc += 5;
                p.r[16] = p.r[2];
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000011C));
                                let b_taken = p.r[2] == 0u32;
                p.r[19] = 0x00000000;
                cur_pc = if b_taken { 0x80152334 } else { 0x80152300 };
            }
            0x80152300 => {
                cyc += 9;
                p.r[4] = p.r32(p.r[18]);
                p.r[6] = 0x00000008;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[2] = 0x80200000;
                p.r[2] = 0x801F8AB8;
                p.r[4] = p.r[4] << 5;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[31] = 0x80152324;
                p.r[5] = p.r[5].wrapping_add(0x0000002C);
                p.cycles = cyc; p.pc = 0x80151628; return;
            }
            0x80152324 => {
                cyc += 3;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x0000011C));
                p.r[31] = 0x80152330;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x801526CC; return;
            }
            0x80152330 => {
                cyc += 1;
                p.r[19] = 0x00000000;
                cur_pc = 0x80152334;
            }
            0x80152334 => {
                cyc += 2;
                p.r[17] = 0x801A0000;
                p.r[17] = 0x801A4E1C;
                cur_pc = 0x8015233C;
            }
            0x8015233C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[17]);
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801523AC; return; }
                cur_pc = 0x8015234C;
            }
            0x8015234C => {
                cyc += 5;
                p.r[2] = p.r32(p.r[18]);
                                p.r[2] = if p.r[2] < 0x000000C8 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80152370 } else { 0x80152360 };
            }
            0x80152360 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[18]);
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[18], p.r[2]);
                cur_pc = 0x80152370;
            }
            0x80152370 => {
                cyc += 2;
                p.r[31] = 0x80152378;
                p.cycles = cyc; p.pc = 0x801495F8; return;
            }
            0x80152378 => {
                cyc += 10;
                p.r[4] = p.r32(p.r[18]);
                p.r[16] = p.r[2];
                p.r[6] = 0x00000008;
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000004));
                p.r[2] = 0x80200000;
                p.r[2] = 0x801F8AB8;
                p.r[4] = p.r[4] << 5;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[31] = 0x801523A0;
                p.r[5] = p.r[5].wrapping_add(0x0000002C);
                p.cycles = cyc; p.pc = 0x80151628; return;
            }
            0x801523A0 => {
                cyc += 3;
                p.r[5] = p.r32(p.r[17]);
                p.r[31] = 0x801523AC;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x801526CC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801523ac(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801523AC => {
                cyc += 4;
                p.r[19] = p.r[19].wrapping_add(0x00000001);
                p.r[2] = if (p.r[19] as i32) < 20 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000004);
                if b_taken { p.cycles = cyc; p.pc = 0x8015233C; return; }
                cur_pc = 0x801523BC;
            }
            0x801523BC => {
                cyc += 6;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003D8));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000003F8));
                p.w32(p.r[28].wrapping_add(0x000003D4), p.r[2]);
                p.w32(p.r[3].wrapping_add(0x00000010), p.r[2]);
                p.r[31] = 0x801523D4;
                p.r[4] = p.r[22];
                p.cycles = cyc; p.pc = 0x801563A0; return;
            }
            0x801523D4 => {
                cyc += 3;
                p.r[16] = p.r[2];
                let b_taken = p.r[16] == 0u32;
                cur_pc = if b_taken { 0x80152440 } else { 0x801523E0 };
            }
            0x801523E0 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[18]);
                                p.r[2] = if p.r[2] < 0x000000C8 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80152404 } else { 0x801523F4 };
            }
            0x801523F4 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[18]);
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[18], p.r[2]);
                cur_pc = 0x80152404;
            }
            0x80152404 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[18]);
                p.r[4] = p.r[16];
                p.r[6] = 0x00000001;
                p.r[5] = 0x80200000;
                p.r[5] = 0x801F8AB8;
                p.r[2] = p.r[2] << 5;
                p.r[31] = 0x80152424;
                p.r[5] = p.r[2].wrapping_add(p.r[5]);
                p.cycles = cyc; p.pc = 0x801491E8; return;
            }
            0x80152424 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[21]);
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[21], p.r[2]);
                p.r[5] = p.r32(p.r[16].wrapping_add(0x0000011C));
                p.r[31] = 0x80152440;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x801526CC; return;
            }
            0x80152440 => {
                cyc += 2;
                p.r[31] = 0x80152448;
                p.r[4] = p.r[22];
                p.cycles = cyc; p.pc = 0x801562B8; return;
            }
            0x80152448 => {
                cyc += 3;
                p.r[3] = 0x00000004;
                let b_taken = p.r[2] == p.r[3];
                p.r[2] = 0x000003E8;
                cur_pc = if b_taken { 0x80152458 } else { 0x80152454 };
            }
            0x80152454 => {
                cyc += 1;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003D8));
                cur_pc = 0x80152458;
            }
            0x80152458 => {
                cyc += 8;
                                p.w32(p.r[28].wrapping_add(0x000003D4), p.r[2]);
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000003F8));
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003D4));
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000003F4));
                p.w32(p.r[4].wrapping_add(0x00000010), p.r[2]);
                let b_taken = p.r[3] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x8015247C } else { 0x80152478 };
            }
            0x80152478 => {
                cyc += 1;
                p.w32(p.r[28].wrapping_add(0x000003EC), p.r[2]);
                cur_pc = 0x8015247C;
            }
            0x8015247C => {
                cyc += 5;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003EC));
                                p.w32(p.r[4].wrapping_add(0x00000028), p.r[2]);
                p.r[31] = 0x80152490;
                p.cycles = cyc; p.pc = 0x80149438; return;
            }
            0x80152490 => {
                cyc += 3;
                p.r[16] = p.r[2];
                let b_taken = p.r[16] == 0u32;
                cur_pc = if b_taken { 0x8015252C } else { 0x8015249C };
            }
            0x8015249C => {
                cyc += 2;
                p.r[17] = 0x80200000;
                p.r[17] = 0x801F8AB8;
                cur_pc = 0x801524A4;
            }
            0x801524A4 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8015251C } else { 0x801524B4 };
            }
            0x801524B4 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[18]);
                                p.r[2] = if p.r[2] < 0x000000C8 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x801524D8 } else { 0x801524C8 };
            }
            0x801524C8 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[18]);
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[18], p.r[2]);
                cur_pc = 0x801524D8;
            }
            0x801524D8 => {
                cyc += 6;
                p.r[5] = p.r32(p.r[18]);
                p.r[6] = p.r32(p.r[28].wrapping_add(0x000003F4));
                p.r[4] = p.r[16];
                p.r[5] = p.r[5] << 5;
                p.r[31] = 0x801524F0;
                p.r[5] = p.r[5].wrapping_add(p.r[17]);
                p.cycles = cyc; p.pc = 0x801491E8; return;
            }
            0x801524F0 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000124));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x8015251C } else { 0x80152500 };
            }
            0x80152500 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[21]);
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[21], p.r[2]);
                p.r[5] = p.r32(p.r[16].wrapping_add(0x0000011C));
                p.r[31] = 0x8015251C;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x801526CC; return;
            }
            0x8015251C => {
                cyc += 4;
                p.r[16] = p.r32(p.r[16].wrapping_add(0x00000120));
                                let b_taken = p.r[16] != 0u32;
                cur_pc = if b_taken { 0x801524A4 } else { 0x8015252C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8015252C => {
                cyc += 13;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000003F8));
                                p.w32(p.r[4].wrapping_add(0x00000028), 0u32);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000003C));
                p.w32(p.r[28].wrapping_add(0x000003EC), 0u32);
                p.w32(p.r[28].wrapping_add(0x00000730), p.r[2]);
                p.r[5] = p.r8(p.r[20].wrapping_add(0x00000027)) as u32;
                p.r[6] = p.r8(p.r[20].wrapping_add(0x00000026)) as u32;
                p.r[7] = p.r16(p.r[20].wrapping_add(0x00000024)) as u32;
                p.r[16] = p.r[20].wrapping_add(0x0000001C);
                p.r[4] = p.r[4].wrapping_add(0x00000060);
                p.r[31] = 0x80152560;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = 0x8014215C; return;
            }
            0x80152560 => {
                cyc += 7;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000003F8));
                p.r[5] = p.r8(p.r[20].wrapping_add(0x00000027)) as u32;
                p.r[7] = p.r16(p.r[20].wrapping_add(0x00000024)) as u32;
                p.r[6] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[31] = 0x8015257C;
                p.r[4] = p.r[4].wrapping_add(0x0000006C);
                p.cycles = cyc; p.pc = 0x8014215C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8015257c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8015257C => {
                cyc += 7;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000003F8));
                p.r[4] = p.r[22];
                p.r[2] = 0x801F0000;
                p.r[2] = 0x801F5A90;
                p.w32(p.r[3].wrapping_add(0x0000004C), p.r[2]);
                p.r[31] = 0x80152598;
                p.cycles = cyc; p.pc = 0x801562B8; return;
            }
            0x80152598 => {
                cyc += 3;
                p.r[3] = 0x00000004;
                let b_taken = p.r[2] != p.r[3];
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x801525B8 } else { 0x801525A4 };
            }
            0x801525A4 => {
                cyc += 5;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000003F8));
                                p.w32(p.r[3].wrapping_add(0x00000088), p.r[2]);
                cur_pc = 0x801525C4;
            }
            0x801525B8 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003F8));
                                p.w32(p.r[2].wrapping_add(0x00000088), 0u32);
                cur_pc = 0x801525C4;
            }
            0x801525C4 => {
                cyc += 2;
                p.r[31] = 0x801525CC;
                p.cycles = cyc; p.pc = 0x80156860; return;
            }
            0x801525CC => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000014;
                cur_pc = if b_taken { 0x801525E0 } else { 0x801525D4 };
            }
            0x801525D4 => {
                cyc += 3;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000003F8));
                cur_pc = 0x801525E8;
            }
            0x801525E0 => {
                cyc += 2;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x000003F8));
                p.r[2] = 0x00000046;
                cur_pc = 0x801525E8;
            }
            0x801525E8 => {
                cyc += 11;
                p.w32(p.r[3].wrapping_add(0x00000040), p.r[2]);
                p.r[4] = p.r[20];
                p.r[6] = p.r32(p.r[28].wrapping_add(0x00000730));
                p.r[5] = 0x801B0000;
                p.r[5] = 0x801AC810;
                p.r[7] = 0x801B0000;
                p.r[7] = 0x801AEB18;
                p.r[2] = 0x80200000;
                p.r[2] = 0x801F8AB8;
                p.r[31] = 0x80152614;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = 0x800CDC54; return;
            }
            0x80152614 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000003F8));
                                p.r[6] = p.r32(p.r[2].wrapping_add(0x00000038));
                p.r[5] = 0x801F0000;
                p.r[5] = 0x801F5A90;
                p.r[31] = 0x80152630;
                p.r[4] = p.r[20];
                p.cycles = cyc; p.pc = 0x80154690; return;
            }
            0x80152630 => {
                cyc += 2;
                p.r[31] = 0x80152638;
                p.cycles = cyc; p.pc = 0x80151700; return;
            }
            0x80152638 => {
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
            0x80152664 => {
                cyc += 3;
                p.r[3] = if p.r[15] < 0x00000020 { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x801526A4 } else { 0x80152670 };
            }
            0x80152670 => {
                cyc += 10;
                p.w32(p.r[25], p.r[4]);
                p.w32(p.r[25].wrapping_add(0x00000004), p.r[9]);
                p.w32(p.r[25].wrapping_add(0x00000008), p.r[11]);
                p.w32(p.r[25].wrapping_add(0x0000000C), p.r[12]);
                p.w32(p.r[25].wrapping_add(0x00000010), p.r[13]);
                p.w32(p.r[25].wrapping_add(0x00000014), p.r[10]);
                p.w32(p.r[25].wrapping_add(0x00000018), p.r[14]);
                p.r[3] = if p.r[15] < 0x000000C8 { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.r[25] = p.r[25].wrapping_add(0x0000001C);
                cur_pc = if b_taken { 0x801526C4 } else { 0x80152698 };
            }
            0x80152698 => {
                cyc += 3;
                p.r[25] = p.r[25].wrapping_add(0xFFFFFFE4);
                p.r[15] = p.r[15].wrapping_add(0xFFFFFFFF);
                cur_pc = 0x801526C4;
            }
            0x801526A4 => {
                cyc += 8;
                p.w32(p.r[24], p.r[4]);
                p.w32(p.r[24].wrapping_add(0x00000004), p.r[9]);
                p.w32(p.r[24].wrapping_add(0x00000008), p.r[11]);
                p.w32(p.r[24].wrapping_add(0x0000000C), p.r[12]);
                p.w32(p.r[24].wrapping_add(0x00000010), p.r[13]);
                p.w32(p.r[24].wrapping_add(0x00000014), p.r[10]);
                p.w32(p.r[24].wrapping_add(0x00000018), p.r[14]);
                p.r[24] = p.r[24].wrapping_add(0x0000001C);
                cur_pc = 0x801526C4;
            }
            0x801526C4 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.r[15] = p.r[15].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801526CC => {
                cyc += 27;
                p.r[8] = 0x1F800000;
                p.w32(0x1F80004C, p.r[16]);
                p.w32(0x1F800050, p.r[17]);
                p.w32(0x1F800054, p.r[18]);
                p.w32(0x1F800058, p.r[19]);
                p.w32(0x1F80005C, p.r[20]);
                p.w32(0x1F800060, p.r[21]);
                p.w32(0x1F800064, p.r[22]);
                p.w32(0x1F800068, p.r[23]);
                p.w32(0x1F80006C, p.r[29]);
                p.w32(0x1F800070, p.r[28]);
                p.w32(0x1F800074, p.r[6]);
                p.w32(0x1F800078, p.r[7]);
                p.r[17] = 0x1F800000;
                p.r[24] = 0x1F80007C;
                p.r[25] = p.r32(0x1F800000);
                p.r[16] = p.r32(0x1F800020);
                p.w32(0x1F800040, p.r[31]);
                p.w32(0x1F800030, p.r[4]);
                p.r[18] = p.r32(0x1F800018);
                p.r[23] = p.r32(0x1F800008);
                p.r[20] = p.r[4].wrapping_add(0x00000020);
                p.r[19] = p.r[23] << 5;
                p.r[18] = p.r[18].wrapping_add(p.r[19]);
                p.r[21] = 0x00000008;
                p.r[6] = p.r[18];
                p.r[7] = p.r[20];
                cur_pc = 0x80152738;
            }
            0x80152738 => {
                cyc += 2;
                let b_taken = (p.r[21] as i32) <= 0;
                p.r[22] = p.r32(p.r[7]);
                cur_pc = if b_taken { 0x80152754 } else { 0x80152740 };
            }
            0x80152740 => {
                cyc += 5;
                p.r[7] = p.r[7].wrapping_add(0x00000004);
                p.w32(p.r[6], p.r[22]);
                p.r[21] = p.r[21].wrapping_add(0xFFFFFFFF);
                p.r[6] = p.r[6].wrapping_add(0x00000004);
                cur_pc = 0x80152738;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80152754 => {
                cyc += 20;
                p.r[18] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[21] = p.r32(p.r[17].wrapping_add(0x0000001C));
                p.r[2] = p.r[23] << 4;
                p.r[22] = p.r[18].wrapping_add(p.r[2]);
                p.r[21] = p.r[21].wrapping_add(p.r[19]);
                p.w32(p.r[22], p.r[20]);
                p.w32(p.r[22].wrapping_add(0x00000004), p.r[21]);
                p.r[20] = p.r[4].wrapping_add(0x00000040);
                p.r[21] = p.r[4].wrapping_add(0x00000060);
                p.w32(p.r[22].wrapping_add(0x00000008), p.r[20]);
                p.w32(p.r[22].wrapping_add(0x0000000C), p.r[21]);
                p.r[8] = p.r[5];
                p.r[9] = p.r[23];
                p.r[10] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[11] = p.r32(p.r[4].wrapping_add(0x00000014));
                p.r[12] = p.r32(p.r[4].wrapping_add(0x00000018));
                p.r[13] = p.r32(p.r[4].wrapping_add(0x0000001C));
                p.r[14] = p.r32(p.r[17].wrapping_add(0x00000038));
                p.r[15] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80152804; return;
            }
            0x801527A4 => {
                cyc += 3;
                p.r[15] = p.r[15].wrapping_add(0xFFFFFFFF);
                let b_taken = (p.r[15] as i32) < 0;
                p.r[18] = if p.r[15] < 0x00000020 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x801527FC; return; }
                cur_pc = 0x801527B0;
            }
            0x801527B0 => {
                cyc += 2;
                let b_taken = p.r[18] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801527DC; return; }
                cur_pc = 0x801527B8;
            }
            0x801527B8 => {
                cyc += 9;
                p.r[24] = p.r[24].wrapping_add(0xFFFFFFE4);
                p.r[8] = p.r32(p.r[24]);
                p.r[9] = p.r32(p.r[24].wrapping_add(0x00000004));
                p.r[11] = p.r32(p.r[24].wrapping_add(0x00000008));
                p.r[12] = p.r32(p.r[24].wrapping_add(0x0000000C));
                p.r[13] = p.r32(p.r[24].wrapping_add(0x00000010));
                p.r[10] = p.r32(p.r[24].wrapping_add(0x00000014));
                p.r[14] = p.r32(p.r[24].wrapping_add(0x00000018));
                p.cycles = cyc; p.pc = 0x801527FC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801527dc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801527DC => {
                cyc += 8;
                p.r[25] = p.r[25].wrapping_add(0xFFFFFFE4);
                p.r[8] = p.r32(p.r[25]);
                p.r[9] = p.r32(p.r[25].wrapping_add(0x00000004));
                p.r[11] = p.r32(p.r[25].wrapping_add(0x00000008));
                p.r[12] = p.r32(p.r[25].wrapping_add(0x0000000C));
                p.r[13] = p.r32(p.r[25].wrapping_add(0x00000010));
                p.r[10] = p.r32(p.r[25].wrapping_add(0x00000014));
                p.r[14] = p.r32(p.r[25].wrapping_add(0x00000018));
                cur_pc = 0x801527FC;
            }
            0x801527FC => {
                cyc += 2;
                let b_taken = (p.r[15] as i32) < 0;
                if b_taken { p.cycles = cyc; p.pc = 0x80153348; return; }
                cur_pc = 0x80152804;
            }
            0x80152804 => {
                cyc += 5;
                p.r[18] = p.r8(p.r[8]) as u32;
                p.r[19] = p.r32(p.r[17].wrapping_add(0x0000002C));
                p.r[20] = if p.r[18] < 0x0000000D { 1 } else { 0 };
                let b_taken = p.r[20] == 0u32;
                p.r[18] = p.r[18] << 2;
                if b_taken { p.cycles = cyc; p.pc = 0x801527A4; return; }
                cur_pc = 0x80152818;
            }
            0x80152818 => {
                cyc += 5;
                p.r[18] = p.r[19].wrapping_add(p.r[18]);
                p.r[18] = p.r32(p.r[18]);
                                let j_tgt = p.r[18];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015282C => {
                cyc += 5;
                p.r[18] = (p.r16(p.r[8].wrapping_add(0x00000018)) as i16 as i32) as u32;
                                p.r[18] = p.r[18] & 0x2000;
                let b_taken = p.r[18] != 0u32;
                p.r[18] = 0x00000001;
                cur_pc = if b_taken { 0x801528E4 } else { 0x80152840 };
            }
            0x80152840 => {
                cyc += 7;
                p.r[19] = p.r32(p.r[8].wrapping_add(0x00000028));
                p.r[20] = p.r[8].wrapping_add(0x0000001C);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000028));
                p.r[21] = p.r32(p.r[20]);
                p.r[18] = 0x00000001;
                let b_taken = p.r[4] != 0u32;
                p.r[22] = p.r32(p.r[20].wrapping_add(0x00000004));
                cur_pc = if b_taken { 0x801528E4 } else { 0x8015285C };
            }
            0x8015285C => {
                cyc += 11;
                p.r[23] = p.r32(p.r[20].wrapping_add(0x00000008));
                p.r[21] = p.r[11].wrapping_add(p.r[21]);
                p.r[22] = p.r[12].wrapping_add(p.r[22]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[23] = p.r[13].wrapping_add(p.r[23]);
                p.r[5] = p.r[9] << 4;
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                p.r[5] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[19] = 0u32.wrapping_sub(p.r[19]);
                p.r[31] = 0x80152888;
                p.cycles = cyc; p.pc = 0x8015338C; return;
            }
            0x80152888 => {
                cyc += 3;
                p.r[6] = if (p.r[6] as i32) < (p.r[19] as i32) { 1 } else { 0 };
                let b_taken = p.r[6] != 0u32;
                p.r[7] = if (p.r[7] as i32) < (p.r[19] as i32) { 1 } else { 0 };
                cur_pc = if b_taken { 0x801528E0 } else { 0x80152894 };
            }
            0x80152894 => {
                cyc += 2;
                let b_taken = p.r[7] != 0u32;
                p.r[20] = if (p.r[20] as i32) < (p.r[19] as i32) { 1 } else { 0 };
                cur_pc = if b_taken { 0x801528E0 } else { 0x8015289C };
            }
            0x8015289C => {
                cyc += 2;
                let b_taken = p.r[20] != 0u32;
                p.r[5] = p.r32(p.r[4].wrapping_add(0x0000000C));
                cur_pc = if b_taken { 0x801528E0 } else { 0x801528A4 };
            }
            0x801528A4 => {
                cyc += 3;
                                p.r[31] = 0x801528B0;
                p.cycles = cyc; p.pc = 0x8015338C; return;
            }
            0x801528B0 => {
                cyc += 3;
                p.r[6] = if (p.r[6] as i32) < (p.r[19] as i32) { 1 } else { 0 };
                let b_taken = p.r[6] != 0u32;
                p.r[7] = if (p.r[7] as i32) < (p.r[19] as i32) { 1 } else { 0 };
                cur_pc = if b_taken { 0x801528E0 } else { 0x801528BC };
            }
            0x801528BC => {
                cyc += 2;
                let b_taken = p.r[7] != 0u32;
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000010));
                cur_pc = if b_taken { 0x801528E0 } else { 0x801528C4 };
            }
            0x801528C4 => {
                cyc += 7;
                                p.r[5] = p.r[5] << (p.r[14] & 31);
                p.r[5] = 0u32.wrapping_sub(p.r[5]);
                p.r[5] = p.r[5].wrapping_add(p.r[19]);
                p.r[5] = if (p.r[20] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[5] == 0u32;
                cur_pc = if b_taken { 0x801528E4 } else { 0x801528E0 };
            }
            0x801528E0 => {
                cyc += 1;
                p.r[18] = 0x00000000;
                cur_pc = 0x801528E4;
            }
            0x801528E4 => {
                cyc += 3;
                p.r[19] = p.r32(p.r[17].wrapping_add(0x0000003C));
                let b_taken = p.r[18] == 0u32;
                p.r[20] = if (p.r[19] as i32) < 280 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x801527A4; return; }
                cur_pc = 0x801528F0;
            }
            0x801528F0 => {
                cyc += 2;
                let b_taken = p.r[20] == 0u32;
                p.r[18] = p.r32(p.r[17].wrapping_add(0x00000030));
                if b_taken { p.cycles = cyc; p.pc = 0x801527A4; return; }
                cur_pc = 0x801528F8;
            }
            0x801528F8 => {
                cyc += 12;
                p.w32(p.r[16], p.r[8]);
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[11]);
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[12]);
                p.w32(p.r[16].wrapping_add(0x0000000C), p.r[13]);
                p.w32(p.r[16].wrapping_add(0x00000010), p.r[14]);
                p.w32(p.r[16].wrapping_add(0x00000014), p.r[18]);
                p.w32(p.r[16].wrapping_add(0x00000018), p.r[9]);
                p.w32(p.r[16].wrapping_add(0x0000001C), p.r[10]);
                p.r[19] = p.r[19].wrapping_add(0x00000001);
                p.w32(p.r[17].wrapping_add(0x0000003C), p.r[19]);
                p.r[16] = p.r[16].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x801527A4; return;
            }
            0x80152928 => {
                cyc += 5;
                p.r[18] = p.r8(p.r[8].wrapping_add(0x00000015)) as u32;
                                p.r[19] = p.r[18] & 0x2;
                let b_taken = p.r[19] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801527A4; return; }
                cur_pc = 0x8015293C;
            }
            0x8015293C => {
                cyc += 3;
                p.r[19] = p.r[18] & 0x4;
                let b_taken = p.r[19] != 0u32;
                p.r[18] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x801529EC; return; }
                cur_pc = 0x80152948;
            }
            0x80152948 => {
                cyc += 7;
                p.r[19] = p.r32(p.r[8].wrapping_add(0x00000010));
                p.r[20] = p.r[8].wrapping_add(0x00000004);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000028));
                p.r[21] = p.r32(p.r[20]);
                p.r[18] = 0x00000001;
                let b_taken = p.r[4] != 0u32;
                p.r[22] = p.r32(p.r[20].wrapping_add(0x00000004));
                if b_taken { p.cycles = cyc; p.pc = 0x801529EC; return; }
                cur_pc = 0x80152964;
            }
            0x80152964 => {
                cyc += 11;
                p.r[23] = p.r32(p.r[20].wrapping_add(0x00000008));
                p.r[21] = p.r[11].wrapping_add(p.r[21]);
                p.r[22] = p.r[12].wrapping_add(p.r[22]);
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[23] = p.r[13].wrapping_add(p.r[23]);
                p.r[5] = p.r[9] << 4;
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                p.r[5] = p.r32(p.r[4].wrapping_add(0x00000008));
                p.r[19] = 0u32.wrapping_sub(p.r[19]);
                p.r[31] = 0x80152990;
                p.cycles = cyc; p.pc = 0x8015338C; return;
            }
            0x80152990 => {
                cyc += 3;
                p.r[6] = if (p.r[6] as i32) < (p.r[19] as i32) { 1 } else { 0 };
                let b_taken = p.r[6] != 0u32;
                p.r[7] = if (p.r[7] as i32) < (p.r[19] as i32) { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x801529E8; return; }
                cur_pc = 0x8015299C;
            }
            0x8015299C => {
                cyc += 2;
                let b_taken = p.r[7] != 0u32;
                p.r[20] = if (p.r[20] as i32) < (p.r[19] as i32) { 1 } else { 0 };
                p.cycles = cyc; p.pc = if b_taken { 0x801529E8 } else { 0x801529A4 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801529a4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801529A4 => {
                cyc += 2;
                let b_taken = p.r[20] != 0u32;
                p.r[5] = p.r32(p.r[4].wrapping_add(0x0000000C));
                cur_pc = if b_taken { 0x801529E8 } else { 0x801529AC };
            }
            0x801529AC => {
                cyc += 3;
                                p.r[31] = 0x801529B8;
                p.cycles = cyc; p.pc = 0x8015338C; return;
            }
            0x801529B8 => {
                cyc += 3;
                p.r[6] = if (p.r[6] as i32) < (p.r[19] as i32) { 1 } else { 0 };
                let b_taken = p.r[6] != 0u32;
                p.r[7] = if (p.r[7] as i32) < (p.r[19] as i32) { 1 } else { 0 };
                cur_pc = if b_taken { 0x801529E8 } else { 0x801529C4 };
            }
            0x801529C4 => {
                cyc += 2;
                let b_taken = p.r[7] != 0u32;
                p.r[5] = p.r32(p.r[17].wrapping_add(0x00000010));
                cur_pc = if b_taken { 0x801529E8 } else { 0x801529CC };
            }
            0x801529CC => {
                cyc += 7;
                                p.r[5] = p.r[5] << (p.r[14] & 31);
                p.r[5] = 0u32.wrapping_sub(p.r[5]);
                p.r[5] = p.r[5].wrapping_add(p.r[19]);
                p.r[5] = if (p.r[20] as i32) < (p.r[5] as i32) { 1 } else { 0 };
                let b_taken = p.r[5] == 0u32;
                cur_pc = if b_taken { 0x801529EC } else { 0x801529E8 };
            }
            0x801529E8 => {
                cyc += 1;
                p.r[18] = 0x00000000;
                cur_pc = 0x801529EC;
            }
            0x801529EC => {
                cyc += 2;
                let b_taken = p.r[18] == 0u32;
                p.r[18] = p.r8(p.r[8].wrapping_add(0x00000014)) as u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801527A4; return; }
                cur_pc = 0x801529F4;
            }
            0x801529F4 => {
                cyc += 1;
                p.r[19] = p.r[8].wrapping_add(0x00000018);
                cur_pc = 0x801529F8;
            }
            0x801529F8 => {
                cyc += 2;
                let b_taken = (p.r[18] as i32) <= 0;
                p.r[4] = p.r32(p.r[19]);
                if b_taken { p.cycles = cyc; p.pc = 0x801527A4; return; }
                cur_pc = 0x80152A00;
            }
            0x80152A00 => {
                cyc += 3;
                p.r[18] = p.r[18].wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x80152A0C;
                p.cycles = cyc; p.pc = 0x80152664; return;
            }
            0x80152A0C => {
                cyc += 2;
                p.r[19] = p.r[19].wrapping_add(0x00000004);
                cur_pc = 0x801529F8;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80152A14 => {
                cyc += 23;
                p.r[18] = p.r32(p.r[8].wrapping_add(0x00000004));
                p.r[19] = p.r32(p.r[8].wrapping_add(0x00000008));
                p.r[20] = p.r32(p.r[8].wrapping_add(0x0000000C));
                p.r[18] = p.r[18].wrapping_add(p.r[11]);
                p.r[19] = p.r[19].wrapping_add(p.r[12]);
                p.r[20] = p.r[20].wrapping_add(p.r[13]);
                p.r[18] = ((p.r[18] as i32) >> (p.r[14] & 31)) as u32;
                p.r[19] = ((p.r[19] as i32) >> (p.r[14] & 31)) as u32;
                p.r[20] = ((p.r[20] as i32) >> (p.r[14] & 31)) as u32;
                p.gte.write_data(9, p.r[18]);
                p.gte.write_data(10, p.r[19]);
                p.gte.write_data(11, p.r[20]);
                p.gte.execute(0x4AA00428);
                p.r[19] = p.r32(p.r[8].wrapping_add(0x00000010));
                p.r[22] = p.r32(p.r[17].wrapping_add(0x00000024));
                p.r[19] = p.r[19].wrapping_add(0x00000001);
                p.r[18] = p.gte.read_data(25);
                p.r[21] = p.gte.read_data(26);
                p.r[20] = p.gte.read_data(27);
                p.r[18] = p.r[18].wrapping_add(p.r[21]);
                p.r[18] = p.r[18].wrapping_add(p.r[20]);
                let b_taken = 0u32 == p.r[22];
                p.r[20] = p.r[8].wrapping_add(0x00000014);
                cur_pc = if b_taken { 0x80152A74 } else { 0x80152A70 };
            }
            0x80152A70 => {
                cyc += 1;
                p.r[18] = 0x00000064;
                cur_pc = 0x80152A74;
            }
            0x80152A74 => {
                cyc += 3;
                p.r[19] = p.r[19].wrapping_add(0xFFFFFFFF);
                let b_taken = (p.r[19] as i32) <= 0;
                cur_pc = if b_taken { 0x80152AB4 } else { 0x80152A80 };
            }
            0x80152A80 => {
                cyc += 7;
                p.r[23] = p.r32(p.r[20]);
                                p.r[21] = p.r32(p.r[23].wrapping_add(0x00000004));
                p.r[22] = p.r32(p.r[23]);
                p.r[21] = if p.r[18] < p.r[21] { 1 } else { 0 };
                let b_taken = p.r[21] != 0u32;
                p.r[20] = p.r[20].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x80152A74 } else { 0x80152A9C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80152A9C => {
                cyc += 3;
                p.r[22] = if p.r[18] < p.r[22] { 1 } else { 0 };
                let b_taken = p.r[22] == 0u32;
                cur_pc = if b_taken { 0x80152A74 } else { 0x80152AA8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80152AA8 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[23].wrapping_add(0x00000008));
                p.r[31] = 0x80152AB4;
                p.cycles = cyc; p.pc = 0x80152664; return;
            }
            0x80152AB4 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x801527A4; return;
            }
            0x80152ABC => {
                cyc += 5;
                p.r[18] = p.r8(p.r[8].wrapping_add(0x00000013)) as u32;
                                p.r[18] = p.r[18] & 0x2;
                let b_taken = p.r[18] != 0u32;
                p.r[18] = p.r32(p.r[8].wrapping_add(0x00000004));
                if b_taken { p.cycles = cyc; p.pc = 0x801527A4; return; }
                cur_pc = 0x80152AD0;
            }
            0x80152AD0 => {
                cyc += 11;
                p.r[19] = p.r32(p.r[8].wrapping_add(0x00000008));
                p.r[20] = p.r32(p.r[8].wrapping_add(0x0000000C));
                p.r[21] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[11] = p.r[11].wrapping_add(p.r[18]);
                p.r[12] = p.r[12].wrapping_add(p.r[19]);
                p.r[13] = p.r[13].wrapping_add(p.r[20]);
                p.r[19] = p.r[8].wrapping_add(0x00000014);
                p.r[20] = p.r8(p.r[8].wrapping_add(0x00000012)) as u32;
                p.r[21] = p.r[21].wrapping_add(0x00000001);
                p.w32(p.r[17].wrapping_add(0x00000034), p.r[21]);
                p.r[10] = p.r[21];
                cur_pc = 0x80152AFC;
            }
            0x80152AFC => {
                cyc += 2;
                let b_taken = (p.r[20] as i32) <= 0;
                p.r[4] = p.r32(p.r[19]);
                if b_taken { p.cycles = cyc; p.pc = 0x801527A4; return; }
                cur_pc = 0x80152B04;
            }
            0x80152B04 => {
                cyc += 3;
                p.r[20] = p.r[20].wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x80152B10;
                p.cycles = cyc; p.pc = 0x80152664; return;
            }
            0x80152B10 => {
                cyc += 2;
                p.r[19] = p.r[19].wrapping_add(0x00000004);
                cur_pc = 0x80152AFC;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80152B18 => {
                cyc += 5;
                p.r[18] = p.r8(p.r[8].wrapping_add(0x00000027)) as u32;
                                p.r[18] = p.r[18] & 0x2;
                let b_taken = p.r[18] != 0u32;
                p.r[18] = p.r32(p.r[8].wrapping_add(0x00000018));
                p.cycles = cyc; p.pc = if b_taken { 0x801527A4 } else { 0x80152B2C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80152b2c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80152B2C => {
                cyc += 23;
                p.r[19] = p.r32(p.r[8].wrapping_add(0x0000001C));
                p.r[20] = p.r32(p.r[8].wrapping_add(0x00000020));
                p.r[18] = p.r[11].wrapping_add(p.r[18]);
                p.r[19] = p.r[12].wrapping_add(p.r[19]);
                p.r[20] = p.r[13].wrapping_add(p.r[20]);
                p.r[21] = p.r[8].wrapping_add(0x00000004);
                p.r[23] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[11] = (p.r16(p.r[21]) as i16 as i32) as u32;
                                p.op_mult(p.r[11], p.r[18]);
                p.r[11] = p.lo;
                p.r[22] = (p.r16(p.r[21].wrapping_add(0x00000002)) as i16 as i32) as u32;
                                p.op_mult(p.r[22], p.r[19]);
                p.r[22] = p.lo;
                p.r[11] = p.r[22].wrapping_add(p.r[11]);
                p.r[22] = (p.r16(p.r[21].wrapping_add(0x00000004)) as i16 as i32) as u32;
                                p.op_mult(p.r[22], p.r[20]);
                p.r[22] = p.lo;
                p.r[11] = p.r[11].wrapping_add(p.r[22]);
                let b_taken = (p.r[11] as i32) >= 0;
                cur_pc = if b_taken { 0x80152B8C } else { 0x80152B88 };
            }
            0x80152B88 => {
                cyc += 1;
                p.r[11] = p.r[11].wrapping_add(0x00000FFF);
                cur_pc = 0x80152B8C;
            }
            0x80152B8C => {
                cyc += 16;
                p.r[12] = (p.r16(p.r[21].wrapping_add(0x00000006)) as i16 as i32) as u32;
                p.r[11] = ((p.r[11] as i32) >> 12) as u32;
                p.op_mult(p.r[12], p.r[18]);
                p.r[12] = p.lo;
                p.r[22] = (p.r16(p.r[21].wrapping_add(0x00000008)) as i16 as i32) as u32;
                                p.op_mult(p.r[22], p.r[19]);
                p.r[22] = p.lo;
                p.r[12] = p.r[22].wrapping_add(p.r[12]);
                p.r[22] = (p.r16(p.r[21].wrapping_add(0x0000000A)) as i16 as i32) as u32;
                                p.op_mult(p.r[22], p.r[20]);
                p.r[22] = p.lo;
                p.r[12] = p.r[12].wrapping_add(p.r[22]);
                let b_taken = (p.r[12] as i32) >= 0;
                cur_pc = if b_taken { 0x80152BD0 } else { 0x80152BCC };
            }
            0x80152BCC => {
                cyc += 1;
                p.r[12] = p.r[12].wrapping_add(0x00000FFF);
                cur_pc = 0x80152BD0;
            }
            0x80152BD0 => {
                cyc += 16;
                p.r[13] = (p.r16(p.r[21].wrapping_add(0x0000000C)) as i16 as i32) as u32;
                p.r[12] = ((p.r[12] as i32) >> 12) as u32;
                p.op_mult(p.r[13], p.r[18]);
                p.r[13] = p.lo;
                p.r[22] = (p.r16(p.r[21].wrapping_add(0x0000000E)) as i16 as i32) as u32;
                                p.op_mult(p.r[22], p.r[19]);
                p.r[22] = p.lo;
                p.r[13] = p.r[22].wrapping_add(p.r[13]);
                p.r[22] = (p.r16(p.r[21].wrapping_add(0x00000010)) as i16 as i32) as u32;
                                p.op_mult(p.r[22], p.r[20]);
                p.r[22] = p.lo;
                p.r[13] = p.r[13].wrapping_add(p.r[22]);
                let b_taken = (p.r[13] as i32) >= 0;
                cur_pc = if b_taken { 0x80152C14 } else { 0x80152C10 };
            }
            0x80152C10 => {
                cyc += 1;
                p.r[13] = p.r[13].wrapping_add(0x00000FFF);
                cur_pc = 0x80152C14;
            }
            0x80152C14 => {
                cyc += 4;
                p.r[13] = ((p.r[13] as i32) >> 12) as u32;
                p.r[18] = if (p.r[23] as i32) < 198 { 1 } else { 0 };
                let b_taken = p.r[18] == 0u32;
                p.r[6] = p.r32(p.r[17].wrapping_add(0x00000018));
                if b_taken { p.cycles = cyc; p.pc = 0x80152F48; return; }
                cur_pc = 0x80152C24;
            }
            0x80152C24 => {
                cyc += 48;
                p.r[23] = p.r[23].wrapping_add(0x00000001);
                p.w32(p.r[17].wrapping_add(0x00000008), p.r[23]);
                p.r[7] = p.r[23] << 4;
                p.r[23] = p.r[23] << 5;
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000004));
                p.r[19] = p.r[9] << 4;
                p.r[18] = p.r[3].wrapping_add(p.r[19]);
                p.r[19] = p.r32(p.r[18]);
                p.r[3] = p.r[3].wrapping_add(p.r[7]);
                p.r[20] = p.r32(p.r[19]);
                p.r[22] = p.r32(p.r[19].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[19].wrapping_add(0x0000000C));
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000010));
                p.gte.write_ctrl(0, p.r[20]);
                p.gte.write_ctrl(1, p.r[22]);
                p.gte.write_ctrl(2, p.r[4]);
                p.gte.write_ctrl(3, p.r[5]);
                p.gte.write_ctrl(4, p.r[2]);
                p.r[6] = p.r[6].wrapping_add(p.r[23]);
                let v_c2 = p.r32(p.r[21]); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[21].wrapping_add(0x00000004)); p.gte.write_data(1, v_c2);
                p.r[4] = p.r16(p.r[21].wrapping_add(0x00000006)) as u32;
                p.gte.execute(0x4A486012);
                p.r[5] = p.r16(p.r[21].wrapping_add(0x00000008)) as u32;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x0000000A)) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[4] = p.r[4] | p.r[5];
                p.r[19] = p.gte.read_data(9);
                p.r[20] = p.gte.read_data(10);
                p.r[22] = p.gte.read_data(11);
                p.w16(p.r[6], p.r[19] as u16);
                p.w16(p.r[6].wrapping_add(0x00000006), p.r[20] as u16);
                p.w16(p.r[6].wrapping_add(0x0000000C), p.r[22] as u16);
                p.gte.write_data(0, p.r[4]);
                p.gte.write_data(1, p.r[2]);
                                p.gte.execute(0x4A486012);
                p.r[19] = p.gte.read_data(9);
                p.r[20] = p.gte.read_data(10);
                p.r[22] = p.gte.read_data(11);
                p.w16(p.r[6].wrapping_add(0x00000002), p.r[19] as u16);
                p.w16(p.r[6].wrapping_add(0x00000008), p.r[20] as u16);
                p.w16(p.r[6].wrapping_add(0x0000000E), p.r[22] as u16);
                let v_c2 = p.r32(p.r[21].wrapping_add(0x0000000C)); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[21].wrapping_add(0x00000010)); p.gte.write_data(1, v_c2);
                                p.gte.execute(0x4A486012);
                p.cycles = cyc; p.pc = 0x80152CE4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80152ce4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80152CE4 => {
                cyc += 153;
                p.r[19] = p.gte.read_data(9);
                p.r[20] = p.gte.read_data(10);
                p.w16(p.r[6].wrapping_add(0x00000004), p.r[19] as u16);
                p.w16(p.r[6].wrapping_add(0x0000000A), p.r[20] as u16);
                let v_c2 = p.gte.read_data(11); p.w32(p.r[6].wrapping_add(0x00000010), v_c2);
                p.w32(p.r[3], p.r[6]);
                p.r[19] = p.r32(p.r[18].wrapping_add(0x00000004));
                p.r[6] = p.r32(p.r[17].wrapping_add(0x0000001C));
                p.r[20] = p.r32(p.r[19]);
                p.r[22] = p.r32(p.r[19].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[19].wrapping_add(0x0000000C));
                p.r[2] = p.r32(p.r[19].wrapping_add(0x00000010));
                p.gte.write_ctrl(0, p.r[20]);
                p.gte.write_ctrl(1, p.r[22]);
                p.gte.write_ctrl(2, p.r[4]);
                p.gte.write_ctrl(3, p.r[5]);
                p.gte.write_ctrl(4, p.r[2]);
                p.r[6] = p.r[6].wrapping_add(p.r[23]);
                let v_c2 = p.r32(p.r[21]); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[21].wrapping_add(0x00000004)); p.gte.write_data(1, v_c2);
                p.r[4] = p.r16(p.r[21].wrapping_add(0x00000006)) as u32;
                p.gte.execute(0x4A486012);
                p.r[5] = p.r16(p.r[21].wrapping_add(0x00000008)) as u32;
                p.r[2] = p.r16(p.r[21].wrapping_add(0x0000000A)) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[4] = p.r[4] | p.r[5];
                p.r[19] = p.gte.read_data(9);
                p.r[20] = p.gte.read_data(10);
                p.r[22] = p.gte.read_data(11);
                p.w16(p.r[6], p.r[19] as u16);
                p.w16(p.r[6].wrapping_add(0x00000006), p.r[20] as u16);
                p.w16(p.r[6].wrapping_add(0x0000000C), p.r[22] as u16);
                p.gte.write_data(0, p.r[4]);
                p.gte.write_data(1, p.r[2]);
                                p.gte.execute(0x4A486012);
                p.r[19] = p.gte.read_data(9);
                p.r[20] = p.gte.read_data(10);
                p.r[22] = p.gte.read_data(11);
                p.w16(p.r[6].wrapping_add(0x00000002), p.r[19] as u16);
                p.w16(p.r[6].wrapping_add(0x00000008), p.r[20] as u16);
                p.w16(p.r[6].wrapping_add(0x0000000E), p.r[22] as u16);
                let v_c2 = p.r32(p.r[21].wrapping_add(0x0000000C)); p.gte.write_data(0, v_c2);
                let v_c2 = p.r32(p.r[21].wrapping_add(0x00000010)); p.gte.write_data(1, v_c2);
                                p.gte.execute(0x4A486012);
                p.r[19] = p.gte.read_data(9);
                p.r[20] = p.gte.read_data(10);
                p.w16(p.r[6].wrapping_add(0x00000004), p.r[19] as u16);
                p.w16(p.r[6].wrapping_add(0x0000000A), p.r[20] as u16);
                let v_c2 = p.gte.read_data(11); p.w32(p.r[6].wrapping_add(0x00000010), v_c2);
                p.w32(p.r[3].wrapping_add(0x00000004), p.r[6]);
                p.r[20] = p.r32(p.r[21]);
                p.r[22] = p.r32(p.r[21].wrapping_add(0x00000004));
                p.r[4] = p.r32(p.r[21].wrapping_add(0x00000008));
                p.r[5] = p.r32(p.r[21].wrapping_add(0x0000000C));
                p.r[2] = p.r32(p.r[21].wrapping_add(0x00000010));
                p.gte.write_ctrl(0, p.r[20]);
                p.gte.write_ctrl(1, p.r[22]);
                p.gte.write_ctrl(2, p.r[4]);
                p.gte.write_ctrl(3, p.r[5]);
                p.gte.write_ctrl(4, p.r[2]);
                p.r[6] = p.r32(p.r[17].wrapping_add(0x00000044));
                p.r[19] = p.r32(p.r[18].wrapping_add(0x00000008));
                p.r[6] = p.r[6].wrapping_add(p.r[23]);
                p.r[20] = p.r16(p.r[19]) as u32;
                p.r[22] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                p.r[4] = p.r32(p.r[19].wrapping_add(0x0000000C));
                p.r[22] = p.r[22] << 16;
                p.r[20] = p.r[20] | p.r[22];
                p.gte.write_data(0, p.r[20]);
                p.gte.write_data(1, p.r[4]);
                p.r[20] = p.r16(p.r[19].wrapping_add(0x00000002)) as u32;
                p.gte.execute(0x4A486012);
                p.r[22] = p.r16(p.r[19].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r16(p.r[19].wrapping_add(0x0000000E)) as u32;
                p.r[22] = p.r[22] << 16;
                p.r[20] = p.r[20] | p.r[22];
                p.r[5] = p.gte.read_data(9);
                p.r[2] = p.gte.read_data(10);
                p.r[21] = p.gte.read_data(11);
                p.w16(p.r[6], p.r[5] as u16);
                p.w16(p.r[6].wrapping_add(0x00000006), p.r[2] as u16);
                p.gte.write_data(0, p.r[20]);
                p.gte.write_data(1, p.r[4]);
                p.w16(p.r[6].wrapping_add(0x0000000C), p.r[21] as u16);
                p.gte.execute(0x4A486012);
                p.r[20] = p.r16(p.r[19].wrapping_add(0x00000004)) as u32;
                p.r[22] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000010));
                p.r[22] = p.r[22] << 16;
                p.r[20] = p.r[20] | p.r[22];
                p.r[5] = p.gte.read_data(9);
                p.r[2] = p.gte.read_data(10);
                p.r[21] = p.gte.read_data(11);
                p.w16(p.r[6].wrapping_add(0x00000002), p.r[5] as u16);
                p.w16(p.r[6].wrapping_add(0x00000008), p.r[2] as u16);
                p.gte.write_data(0, p.r[20]);
                p.gte.write_data(1, p.r[4]);
                p.w16(p.r[6].wrapping_add(0x0000000E), p.r[21] as u16);
                p.gte.execute(0x4A486012);
                p.r[5] = p.gte.read_data(9);
                p.r[2] = p.gte.read_data(10);
                p.w16(p.r[6].wrapping_add(0x00000004), p.r[5] as u16);
                p.w16(p.r[6].wrapping_add(0x0000000A), p.r[2] as u16);
                let v_c2 = p.gte.read_data(11); p.w32(p.r[6].wrapping_add(0x00000010), v_c2);
                p.w32(p.r[3].wrapping_add(0x00000008), p.r[6]);
                p.r[6] = p.r32(p.r[17].wrapping_add(0x00000048));
                p.r[19] = p.r32(p.r[18].wrapping_add(0x0000000C));
                p.r[6] = p.r[6].wrapping_add(p.r[23]);
                p.r[20] = p.r16(p.r[19]) as u32;
                p.r[22] = p.r16(p.r[19].wrapping_add(0x00000006)) as u32;
                p.r[4] = p.r32(p.r[19].wrapping_add(0x0000000C));
                p.r[22] = p.r[22] << 16;
                p.r[20] = p.r[20] | p.r[22];
                p.gte.write_data(0, p.r[20]);
                p.gte.write_data(1, p.r[4]);
                p.r[20] = p.r16(p.r[19].wrapping_add(0x00000002)) as u32;
                p.gte.execute(0x4A486012);
                p.r[22] = p.r16(p.r[19].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r16(p.r[19].wrapping_add(0x0000000E)) as u32;
                p.r[22] = p.r[22] << 16;
                p.r[20] = p.r[20] | p.r[22];
                p.r[5] = p.gte.read_data(9);
                p.r[2] = p.gte.read_data(10);
                p.r[21] = p.gte.read_data(11);
                p.w16(p.r[6], p.r[5] as u16);
                p.w16(p.r[6].wrapping_add(0x00000006), p.r[2] as u16);
                p.gte.write_data(0, p.r[20]);
                p.gte.write_data(1, p.r[4]);
                p.w16(p.r[6].wrapping_add(0x0000000C), p.r[21] as u16);
                p.gte.execute(0x4A486012);
                p.r[20] = p.r16(p.r[19].wrapping_add(0x00000004)) as u32;
                p.r[22] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                p.r[4] = p.r32(p.r[19].wrapping_add(0x00000010));
                p.r[22] = p.r[22] << 16;
                p.r[20] = p.r[20] | p.r[22];
                p.r[5] = p.gte.read_data(9);
                p.r[2] = p.gte.read_data(10);
                p.r[21] = p.gte.read_data(11);
                p.w16(p.r[6].wrapping_add(0x00000002), p.r[5] as u16);
                p.w16(p.r[6].wrapping_add(0x00000008), p.r[2] as u16);
                p.gte.write_data(0, p.r[20]);
                p.gte.write_data(1, p.r[4]);
                p.w16(p.r[6].wrapping_add(0x0000000E), p.r[21] as u16);
                p.gte.execute(0x4A486012);
                p.r[5] = p.gte.read_data(9);
                p.r[2] = p.gte.read_data(10);
                p.w16(p.r[6].wrapping_add(0x00000004), p.r[5] as u16);
                p.w16(p.r[6].wrapping_add(0x0000000A), p.r[2] as u16);
                let v_c2 = p.gte.read_data(11); p.w32(p.r[6].wrapping_add(0x00000010), v_c2);
                p.w32(p.r[3].wrapping_add(0x0000000C), p.r[6]);
                cur_pc = 0x80152F48;
            }
            0x80152F48 => {
                cyc += 8;
                p.r[21] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[20] = p.r8(p.r[8].wrapping_add(0x00000026)) as u32;
                p.r[19] = p.r[8].wrapping_add(0x00000028);
                p.r[21] = p.r[21].wrapping_add(0x00000001);
                p.w32(p.r[17].wrapping_add(0x00000034), p.r[21]);
                p.r[23] = p.r32(p.r[17].wrapping_add(0x00000008));
                p.r[10] = p.r[21];
                p.r[9] = p.r[23];
                cur_pc = 0x80152F68;
            }
            0x80152F68 => {
                cyc += 2;
                let b_taken = (p.r[20] as i32) <= 0;
                p.r[4] = p.r32(p.r[19]);
                if b_taken { p.cycles = cyc; p.pc = 0x801527A4; return; }
                cur_pc = 0x80152F70;
            }
            0x80152F70 => {
                cyc += 3;
                p.r[20] = p.r[20].wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x80152F7C;
                p.cycles = cyc; p.pc = 0x80152664; return;
            }
            0x80152F7C => {
                cyc += 2;
                p.r[19] = p.r[19].wrapping_add(0x00000004);
                cur_pc = 0x80152F68;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80152F84 => {
                cyc += 8;
                p.r[18] = p.r8(p.r[8].wrapping_add(0x00000007)) as u32;
                p.r[19] = p.r[8].wrapping_add(0x00000010);
                p.r[18] = p.r[18] << 2;
                p.r[19] = p.r[19].wrapping_add(p.r[18]);
                p.r[4] = p.r32(p.r[19]);
                                p.r[31] = 0x80152FA4;
                p.cycles = cyc; p.pc = 0x80152664; return;
            }
            0x80152FA4 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x801527A4; return;
            }
            0x80152FAC => {
                cyc += 4;
                p.r[18] = p.r8(p.r[8].wrapping_add(0x00000012)) as u32;
                                let b_taken = p.r[18] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80153024; return; }
                cur_pc = 0x80152FBC;
            }
            0x80152FBC => {
                cyc += 14;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000000C));
                p.r[4] = p.r[8];
                p.w32(p.r[2], p.r[8]);
                p.w32(p.r[2].wrapping_add(0x00000004), p.r[9]);
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[10]);
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[11]);
                p.w32(p.r[2].wrapping_add(0x00000010), p.r[12]);
                p.w32(p.r[2].wrapping_add(0x00000014), p.r[13]);
                p.w32(p.r[2].wrapping_add(0x00000018), p.r[14]);
                p.w32(p.r[2].wrapping_add(0x0000001C), p.r[15]);
                p.w32(p.r[2].wrapping_add(0x00000020), p.r[24]);
                p.w32(p.r[2].wrapping_add(0x00000024), p.r[25]);
                p.r[31] = 0x80152FF4;
                p.cycles = cyc; p.pc = 0x801518E8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80152ff4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80152FF4 => {
                cyc += 12;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000000C));
                                p.r[8] = p.r32(p.r[2]);
                p.r[9] = p.r32(p.r[2].wrapping_add(0x00000004));
                p.r[10] = p.r32(p.r[2].wrapping_add(0x00000008));
                p.r[11] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[12] = p.r32(p.r[2].wrapping_add(0x00000010));
                p.r[13] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[14] = p.r32(p.r[2].wrapping_add(0x00000018));
                p.r[15] = p.r32(p.r[2].wrapping_add(0x0000001C));
                p.r[24] = p.r32(p.r[2].wrapping_add(0x00000020));
                p.r[25] = p.r32(p.r[2].wrapping_add(0x00000024));
                cur_pc = 0x80153024;
            }
            0x80153024 => {
                cyc += 7;
                p.r[18] = p.r8(p.r[8].wrapping_add(0x0000000C)) as u32;
                p.r[19] = p.r[8].wrapping_add(0x00000020);
                p.r[18] = p.r[18] << 2;
                p.r[19] = p.r[19].wrapping_add(p.r[18]);
                p.r[4] = p.r32(p.r[19]);
                p.r[31] = 0x80153040;
                p.cycles = cyc; p.pc = 0x80152664; return;
            }
            0x80153040 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x801527A4; return;
            }
            0x80153048 => {
                cyc += 6;
                p.r[18] = p.r8(p.r[8].wrapping_add(0x00000004)) as u32;
                p.r[19] = p.r8(p.r[8].wrapping_add(0x00000006)) as u32;
                p.r[4] = p.r32(p.r[8].wrapping_add(0x0000000C));
                p.r[18] = p.r[18] & 0x2;
                let b_taken = p.r[18] != 0u32;
                p.r[20] = p.r[8].wrapping_add(0x00000010);
                if b_taken { p.cycles = cyc; p.pc = 0x801527A4; return; }
                cur_pc = 0x80153060;
            }
            0x80153060 => {
                cyc += 1;
                p.r[18] = p.r32(p.r[20]);
                cur_pc = 0x80153064;
            }
            0x80153064 => {
                cyc += 20;
                p.r[21] = 0u32.wrapping_sub(p.r[11]);
                p.r[22] = 0u32.wrapping_sub(p.r[12]);
                p.r[18] = p.r[18].wrapping_add(0x00000004);
                p.r[23] = 0u32.wrapping_sub(p.r[13]);
                p.r[3] = (p.r16(p.r[18]) as i16 as i32) as u32;
                                p.op_mult(p.r[3], p.r[21]);
                p.r[3] = p.lo;
                p.r[7] = (p.r16(p.r[18].wrapping_add(0x00000002)) as i16 as i32) as u32;
                                p.op_mult(p.r[7], p.r[22]);
                p.r[7] = p.lo;
                p.r[3] = p.r[7].wrapping_add(p.r[3]);
                p.r[7] = (p.r16(p.r[18].wrapping_add(0x00000004)) as i16 as i32) as u32;
                                p.op_mult(p.r[7], p.r[23]);
                p.r[7] = p.lo;
                p.r[3] = p.r[3].wrapping_add(p.r[7]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x801530B8 } else { 0x801530B4 };
            }
            0x801530B4 => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                cur_pc = 0x801530B8;
            }
            0x801530B8 => {
                cyc += 16;
                p.r[5] = (p.r16(p.r[18].wrapping_add(0x00000006)) as i16 as i32) as u32;
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.op_mult(p.r[5], p.r[21]);
                p.r[5] = p.lo;
                p.r[7] = (p.r16(p.r[18].wrapping_add(0x00000008)) as i16 as i32) as u32;
                                p.op_mult(p.r[7], p.r[22]);
                p.r[7] = p.lo;
                p.r[5] = p.r[7].wrapping_add(p.r[5]);
                p.r[7] = (p.r16(p.r[18].wrapping_add(0x0000000A)) as i16 as i32) as u32;
                                p.op_mult(p.r[7], p.r[23]);
                p.r[7] = p.lo;
                p.r[5] = p.r[5].wrapping_add(p.r[7]);
                let b_taken = (p.r[5] as i32) >= 0;
                cur_pc = if b_taken { 0x801530FC } else { 0x801530F8 };
            }
            0x801530F8 => {
                cyc += 1;
                p.r[5] = p.r[5].wrapping_add(0x00000FFF);
                cur_pc = 0x801530FC;
            }
            0x801530FC => {
                cyc += 16;
                p.r[6] = (p.r16(p.r[18].wrapping_add(0x0000000C)) as i16 as i32) as u32;
                p.r[5] = ((p.r[5] as i32) >> 12) as u32;
                p.op_mult(p.r[6], p.r[21]);
                p.r[6] = p.lo;
                p.r[7] = (p.r16(p.r[18].wrapping_add(0x0000000E)) as i16 as i32) as u32;
                                p.op_mult(p.r[7], p.r[22]);
                p.r[7] = p.lo;
                p.r[6] = p.r[7].wrapping_add(p.r[6]);
                p.r[7] = (p.r16(p.r[18].wrapping_add(0x00000010)) as i16 as i32) as u32;
                                p.op_mult(p.r[7], p.r[23]);
                p.r[7] = p.lo;
                p.r[6] = p.r[6].wrapping_add(p.r[7]);
                let b_taken = (p.r[6] as i32) >= 0;
                cur_pc = if b_taken { 0x80153140 } else { 0x8015313C };
            }
            0x8015313C => {
                cyc += 1;
                p.r[6] = p.r[6].wrapping_add(0x00000FFF);
                cur_pc = 0x80153140;
            }
            0x80153140 => {
                cyc += 7;
                p.r[6] = ((p.r[6] as i32) >> 12) as u32;
                p.r[21] = p.r32(p.r[18].wrapping_add(0x00000014));
                p.r[22] = p.r32(p.r[18].wrapping_add(0x00000018));
                p.r[23] = p.r32(p.r[18].wrapping_add(0x0000001C));
                p.r[21] = p.r[3].wrapping_add(p.r[21]);
                let b_taken = (p.r[21] as i32) <= 0;
                p.r[22] = p.r[5].wrapping_add(p.r[22]);
                if b_taken { p.cycles = cyc; p.pc = 0x801532A8; return; }
                cur_pc = 0x8015315C;
            }
            0x8015315C => {
                cyc += 2;
                let b_taken = (p.r[22] as i32) <= 0;
                p.r[23] = p.r[6].wrapping_add(p.r[23]);
                if b_taken { p.cycles = cyc; p.pc = 0x801532A8; return; }
                cur_pc = 0x80153164;
            }
            0x80153164 => {
                cyc += 2;
                let b_taken = (p.r[23] as i32) <= 0;
                p.r[18] = p.r[18].wrapping_add(0xFFFFFFFC);
                if b_taken { p.cycles = cyc; p.pc = 0x801532A8; return; }
                cur_pc = 0x8015316C;
            }
            0x8015316C => {
                cyc += 5;
                p.r[2] = p.r8(p.r[18]) as u32;
                p.r[18] = p.r[18].wrapping_add(0x00000024);
                p.r[21] = if p.r[2] < 0x00000004 { 1 } else { 0 };
                let b_taken = p.r[21] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801532C0; return; }
                cur_pc = 0x80153180;
            }
            0x80153180 => {
                cyc += 19;
                p.r[21] = 0u32.wrapping_sub(p.r[11]);
                p.r[22] = 0u32.wrapping_sub(p.r[12]);
                p.r[23] = 0u32.wrapping_sub(p.r[13]);
                p.r[3] = (p.r16(p.r[18]) as i16 as i32) as u32;
                                p.op_mult(p.r[3], p.r[21]);
                p.r[3] = p.lo;
                p.r[7] = (p.r16(p.r[18].wrapping_add(0x00000002)) as i16 as i32) as u32;
                                p.op_mult(p.r[7], p.r[22]);
                p.r[7] = p.lo;
                p.r[3] = p.r[7].wrapping_add(p.r[3]);
                p.r[7] = (p.r16(p.r[18].wrapping_add(0x00000004)) as i16 as i32) as u32;
                                p.op_mult(p.r[7], p.r[23]);
                p.r[7] = p.lo;
                p.r[3] = p.r[3].wrapping_add(p.r[7]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x801531D0 } else { 0x801531CC };
            }
            0x801531CC => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                cur_pc = 0x801531D0;
            }
            0x801531D0 => {
                cyc += 16;
                p.r[5] = (p.r16(p.r[18].wrapping_add(0x00000006)) as i16 as i32) as u32;
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.op_mult(p.r[5], p.r[21]);
                p.r[5] = p.lo;
                p.r[7] = (p.r16(p.r[18].wrapping_add(0x00000008)) as i16 as i32) as u32;
                                p.op_mult(p.r[7], p.r[22]);
                p.r[7] = p.lo;
                p.r[5] = p.r[7].wrapping_add(p.r[5]);
                p.r[7] = (p.r16(p.r[18].wrapping_add(0x0000000A)) as i16 as i32) as u32;
                                p.op_mult(p.r[7], p.r[23]);
                p.r[7] = p.lo;
                p.r[5] = p.r[5].wrapping_add(p.r[7]);
                let b_taken = (p.r[5] as i32) >= 0;
                cur_pc = if b_taken { 0x80153214 } else { 0x80153210 };
            }
            0x80153210 => {
                cyc += 1;
                p.r[5] = p.r[5].wrapping_add(0x00000FFF);
                cur_pc = 0x80153214;
            }
            0x80153214 => {
                cyc += 16;
                p.r[6] = (p.r16(p.r[18].wrapping_add(0x0000000C)) as i16 as i32) as u32;
                p.r[5] = ((p.r[5] as i32) >> 12) as u32;
                p.op_mult(p.r[6], p.r[21]);
                p.r[6] = p.lo;
                p.r[7] = (p.r16(p.r[18].wrapping_add(0x0000000E)) as i16 as i32) as u32;
                                p.op_mult(p.r[7], p.r[22]);
                p.r[7] = p.lo;
                p.r[6] = p.r[7].wrapping_add(p.r[6]);
                p.r[7] = (p.r16(p.r[18].wrapping_add(0x00000010)) as i16 as i32) as u32;
                                p.op_mult(p.r[7], p.r[23]);
                p.r[7] = p.lo;
                p.r[6] = p.r[6].wrapping_add(p.r[7]);
                let b_taken = (p.r[6] as i32) >= 0;
                cur_pc = if b_taken { 0x80153258 } else { 0x80153254 };
            }
            0x80153254 => {
                cyc += 1;
                p.r[6] = p.r[6].wrapping_add(0x00000FFF);
                cur_pc = 0x80153258;
            }
            0x80153258 => {
                cyc += 6;
                p.r[6] = ((p.r[6] as i32) >> 12) as u32;
                p.r[21] = p.r32(p.r[18].wrapping_add(0x00000014));
                                p.r[21] = p.r[3].wrapping_add(p.r[21]);
                let b_taken = (p.r[21] as i32) <= 0;
                p.r[21] = if p.r[2] < 0x00000005 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x801532A8; return; }
                cur_pc = 0x80153270;
            }
            0x80153270 => {
                cyc += 2;
                let b_taken = p.r[21] != 0u32;
                p.r[21] = p.r32(p.r[18].wrapping_add(0x00000018));
                if b_taken { p.cycles = cyc; p.pc = 0x801532C0; return; }
                cur_pc = 0x80153278;
            }
            0x80153278 => {
                cyc += 4;
                                p.r[21] = p.r[5].wrapping_add(p.r[21]);
                let b_taken = (p.r[21] as i32) <= 0;
                p.r[21] = if p.r[2] < 0x00000006 { 1 } else { 0 };
                p.cycles = cyc; p.pc = if b_taken { 0x801532A8 } else { 0x80153288 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80153288(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80153288 => {
                cyc += 2;
                let b_taken = p.r[21] != 0u32;
                p.r[21] = p.r32(p.r[18].wrapping_add(0x0000001C));
                cur_pc = if b_taken { 0x801532C0 } else { 0x80153290 };
            }
            0x80153290 => {
                cyc += 4;
                                p.r[21] = p.r[6].wrapping_add(p.r[21]);
                let b_taken = (p.r[21] as i32) <= 0;
                cur_pc = if b_taken { 0x801532A8 } else { 0x801532A0 };
            }
            0x801532A0 => {
                cyc += 2;
                cur_pc = 0x801532C0;
            }
            0x801532A8 => {
                cyc += 4;
                p.r[19] = p.r[19].wrapping_add(0xFFFFFFFF);
                p.r[20] = p.r[20].wrapping_add(0x00000004);
                let b_taken = (p.r[19] as i32) > 0;
                p.r[18] = p.r32(p.r[20]);
                if b_taken { p.cycles = cyc; p.pc = 0x80153064; return; }
                cur_pc = 0x801532B8;
            }
            0x801532B8 => {
                cyc += 2;
                p.r[4] = p.r32(p.r[8].wrapping_add(0x00000008));
                                cur_pc = 0x801532C0;
            }
            0x801532C0 => {
                cyc += 2;
                let b_taken = p.r[4] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801527A4; return; }
                cur_pc = 0x801532C8;
            }
            0x801532C8 => {
                cyc += 2;
                p.r[31] = 0x801532D0;
                p.cycles = cyc; p.pc = 0x80152664; return;
            }
            0x801532D0 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x801527A4; return;
            }
            0x801532D8 => {
                cyc += 5;
                p.r[18] = p.r16(p.r[8].wrapping_add(0x00000004)) as u32;
                p.r[23] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[20] = p.r[14].wrapping_sub(p.r[18]);
                let b_taken = (p.r[20] as i32) >= 0;
                p.r[23] = p.r[23].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x80153304 } else { 0x801532EC };
            }
            0x801532EC => {
                cyc += 6;
                p.r[20] = 0u32.wrapping_sub(p.r[20]);
                p.r[11] = p.r[11] << (p.r[20] & 31);
                p.r[12] = p.r[12] << (p.r[20] & 31);
                p.r[13] = p.r[13] << (p.r[20] & 31);
                cur_pc = 0x80153318;
            }
            0x80153304 => {
                cyc += 2;
                let b_taken = (p.r[20] as i32) <= 0;
                cur_pc = if b_taken { 0x80153318 } else { 0x8015330C };
            }
            0x8015330C => {
                cyc += 3;
                p.r[11] = ((p.r[11] as i32) >> (p.r[20] & 31)) as u32;
                p.r[12] = ((p.r[12] as i32) >> (p.r[20] & 31)) as u32;
                p.r[13] = ((p.r[13] as i32) >> (p.r[20] & 31)) as u32;
                cur_pc = 0x80153318;
            }
            0x80153318 => {
                cyc += 5;
                p.r[14] = p.r[18];
                p.r[18] = p.r16(p.r[8].wrapping_add(0x00000006)) as u32;
                p.r[19] = p.r[8].wrapping_add(0x00000008);
                p.w32(p.r[17].wrapping_add(0x00000034), p.r[23]);
                p.r[10] = p.r[23];
                cur_pc = 0x8015332C;
            }
            0x8015332C => {
                cyc += 2;
                let b_taken = (p.r[18] as i32) <= 0;
                p.r[4] = p.r32(p.r[19]);
                if b_taken { p.cycles = cyc; p.pc = 0x801527A4; return; }
                cur_pc = 0x80153334;
            }
            0x80153334 => {
                cyc += 3;
                p.r[18] = p.r[18].wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x80153340;
                p.cycles = cyc; p.pc = 0x80152664; return;
            }
            0x80153340 => {
                cyc += 2;
                p.r[19] = p.r[19].wrapping_add(0x00000004);
                cur_pc = 0x8015332C;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80153348 => {
                cyc += 17;
                p.r[31] = p.r32(p.r[17].wrapping_add(0x00000040));
                p.r[4] = p.r32(p.r[17].wrapping_add(0x00000030));
                p.w32(p.r[17].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = p.r32(p.r[17].wrapping_add(0x0000004C));
                p.r[18] = p.r32(p.r[17].wrapping_add(0x00000054));
                p.r[19] = p.r32(p.r[17].wrapping_add(0x00000058));
                p.r[20] = p.r32(p.r[17].wrapping_add(0x0000005C));
                p.r[21] = p.r32(p.r[17].wrapping_add(0x00000060));
                p.r[22] = p.r32(p.r[17].wrapping_add(0x00000064));
                p.r[23] = p.r32(p.r[17].wrapping_add(0x00000068));
                p.r[29] = p.r32(p.r[17].wrapping_add(0x0000006C));
                p.r[28] = p.r32(p.r[17].wrapping_add(0x00000070));
                p.r[6] = p.r32(p.r[17].wrapping_add(0x00000074));
                p.r[7] = p.r32(p.r[17].wrapping_add(0x00000078));
                p.r[17] = p.r32(p.r[17].wrapping_add(0x00000050));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8015338C => {
                cyc += 16;
                p.r[6] = (p.r16(p.r[5]) as i16 as i32) as u32;
                                p.op_mult(p.r[6], p.r[21]);
                p.r[6] = p.lo;
                p.r[2] = (p.r16(p.r[5].wrapping_add(0x00000006)) as i16 as i32) as u32;
                                p.op_mult(p.r[2], p.r[22]);
                p.r[2] = p.lo;
                p.r[6] = p.r[2].wrapping_add(p.r[6]);
                p.r[2] = (p.r16(p.r[5].wrapping_add(0x0000000C)) as i16 as i32) as u32;
                                p.op_mult(p.r[2], p.r[23]);
                p.r[2] = p.lo;
                p.r[6] = p.r[6].wrapping_add(p.r[2]);
                let b_taken = (p.r[6] as i32) >= 0;
                cur_pc = if b_taken { 0x801533D0 } else { 0x801533CC };
            }
            0x801533CC => {
                cyc += 1;
                p.r[6] = p.r[6].wrapping_add(0x00000FFF);
                cur_pc = 0x801533D0;
            }
            0x801533D0 => {
                cyc += 16;
                p.r[7] = (p.r16(p.r[5].wrapping_add(0x00000002)) as i16 as i32) as u32;
                p.r[6] = ((p.r[6] as i32) >> 12) as u32;
                p.op_mult(p.r[7], p.r[21]);
                p.r[7] = p.lo;
                p.r[2] = (p.r16(p.r[5].wrapping_add(0x00000008)) as i16 as i32) as u32;
                                p.op_mult(p.r[2], p.r[22]);
                p.r[2] = p.lo;
                p.r[7] = p.r[2].wrapping_add(p.r[7]);
                p.r[2] = (p.r16(p.r[5].wrapping_add(0x0000000E)) as i16 as i32) as u32;
                                p.op_mult(p.r[2], p.r[23]);
                p.r[2] = p.lo;
                p.r[7] = p.r[7].wrapping_add(p.r[2]);
                let b_taken = (p.r[7] as i32) >= 0;
                cur_pc = if b_taken { 0x80153414 } else { 0x80153410 };
            }
            0x80153410 => {
                cyc += 1;
                p.r[7] = p.r[7].wrapping_add(0x00000FFF);
                cur_pc = 0x80153414;
            }
            0x80153414 => {
                cyc += 16;
                p.r[20] = (p.r16(p.r[5].wrapping_add(0x00000004)) as i16 as i32) as u32;
                p.r[7] = ((p.r[7] as i32) >> 12) as u32;
                p.op_mult(p.r[20], p.r[21]);
                p.r[20] = p.lo;
                p.r[2] = (p.r16(p.r[5].wrapping_add(0x0000000A)) as i16 as i32) as u32;
                                p.op_mult(p.r[2], p.r[22]);
                p.r[2] = p.lo;
                p.r[20] = p.r[2].wrapping_add(p.r[20]);
                p.r[2] = (p.r16(p.r[5].wrapping_add(0x00000010)) as i16 as i32) as u32;
                                p.op_mult(p.r[2], p.r[23]);
                p.r[2] = p.lo;
                p.r[20] = p.r[20].wrapping_add(p.r[2]);
                let b_taken = (p.r[20] as i32) >= 0;
                cur_pc = if b_taken { 0x80153458 } else { 0x80153454 };
            }
            0x80153454 => {
                cyc += 1;
                p.r[20] = p.r[20].wrapping_add(0x00000FFF);
                cur_pc = 0x80153458;
            }
            0x80153458 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.r[20] = ((p.r[20] as i32) >> 12) as u32;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80153460(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80153460 => {
                cyc += 44;
                p.r[2] = 0x80150000;
                p.r[2] = 0x8015282C;
                p.w32(p.r[4], p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = 0x80152928;
                p.w32(p.r[4].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = 0x80152A14;
                p.w32(p.r[4].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = 0x80152FAC;
                p.w32(p.r[4].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = 0x80152ABC;
                p.w32(p.r[4].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = 0x80152B18;
                p.w32(p.r[4].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = 0x801527A4;
                p.w32(p.r[4].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = 0x801527A4;
                p.w32(p.r[4].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = 0x801527A4;
                p.w32(p.r[4].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = 0x80152F84;
                p.w32(p.r[4].wrapping_add(0x00000024), p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = 0x801527A4;
                p.w32(p.r[4].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = 0x80153048;
                p.w32(p.r[4].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = 0x801532D8;
                p.w32(p.r[4].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = 0x80150000;
                p.r[2] = 0x801527A4;
                p.w32(p.r[4].wrapping_add(0x00000034), p.r[2]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80153510 => {
                cyc += 20;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[23]);
                p.r[23] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[30]);
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.r[19] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.r[21] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[22]);
                p.r[22] = p.r[7];
                p.r[2] = if (p.r[19] as i32) < 5 { 1 } else { 0 };
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                cur_pc = if b_taken { 0x801536C0 } else { 0x80153560 };
            }
            0x80153560 => {
                cyc += 3;
                p.r[2] = if (p.r[21] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[18] = 0xB60B0000;
                cur_pc = if b_taken { 0x801536C0 } else { 0x8015356C };
            }
            0x8015356C => {
                cyc += 10;
                p.r[18] = p.r[18] | 0x60B7;
                p.r[3] = p.r[6] << 12;
                p.op_mult(p.r[3], p.r[18]);
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_add(p.r[3]);
                p.r[2] = ((p.r[2] as i32) >> 8) as u32;
                p.r[3] = ((p.r[3] as i32) >> 31) as u32;
                p.r[20] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x80153594;
                p.r[4] = p.r[20];
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x80153594 => {
                cyc += 10;
                p.r[4] = p.r[22] << 12;
                p.op_mult(p.r[4], p.r[18]);
                p.r[16] = p.r[2];
                p.r[8] = p.hi;
                p.r[3] = p.r[8].wrapping_add(p.r[4]);
                p.r[3] = ((p.r[3] as i32) >> 8) as u32;
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[17] = p.r[3].wrapping_sub(p.r[4]);
                p.r[31] = 0x801535BC;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8013F33C; return;
            }
            0x801535BC => {
                cyc += 5;
                p.op_mult(p.r[16], p.r[2]);
                p.r[8] = p.lo;
                p.r[3] = 0u32.wrapping_sub(p.r[8]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[4] = p.r[20];
                cur_pc = if b_taken { 0x801535D4 } else { 0x801535D0 };
            }
            0x801535D0 => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                cur_pc = 0x801535D4;
            }
            0x801535D4 => {
                cyc += 2;
                p.r[31] = 0x801535DC;
                p.r[20] = ((p.r[3] as i32) >> 12) as u32;
                p.cycles = cyc; p.pc = 0x8013F33C; return;
            }
            0x801535DC => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x801535E8;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x8013F33C; return;
            }
            0x801535E8 => {
                cyc += 5;
                p.op_mult(p.r[16], p.r[2]);
                p.r[8] = p.lo;
                p.r[16] = 0u32.wrapping_sub(p.r[8]);
                let b_taken = (p.r[16] as i32) >= 0;
                cur_pc = if b_taken { 0x80153600 } else { 0x801535FC };
            }
            0x801535FC => {
                cyc += 1;
                p.r[16] = p.r[16].wrapping_add(0x00000FFF);
                cur_pc = 0x80153600;
            }
            0x80153600 => {
                cyc += 10;
                p.r[4] = 0u32.wrapping_sub(p.r[22]);
                p.r[4] = p.r[4] << 12;
                p.op_mult(p.r[4], p.r[18]);
                p.r[16] = ((p.r[16] as i32) >> 12) as u32;
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_add(p.r[4]);
                p.r[2] = ((p.r[2] as i32) >> 8) as u32;
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[31] = 0x80153628;
                p.r[4] = p.r[2].wrapping_sub(p.r[4]);
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x80153628 => {
                cyc += 38;
                p.r[6] = p.r[21] << 1;
                p.r[5] = p.r[6].wrapping_add(p.r[21]);
                p.r[5] = p.r[5] << 1;
                p.r[4] = p.r[19] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[19]);
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_sub(p.r[19]);
                p.r[4] = p.r[4] << 2;
                p.r[5] = p.r[5].wrapping_add(p.r[4]);
                p.r[3] = 0u32.wrapping_sub(p.r[20]);
                p.r[16] = 0u32.wrapping_sub(p.r[16]);
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.w16(p.r[1].wrapping_add(0x0000507C), p.r[3] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.w16(p.r[1].wrapping_add(0x0000507E), p.r[16] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[5]);
                p.w16(p.r[1].wrapping_add(0x00005080), p.r[2] as u16);
                p.r[5] = 0x801A0000;
                p.r[5] = 0x801A505C;
                p.r[2] = p.r[4].wrapping_add(p.r[5]);
                p.r[2] = p.r[6].wrapping_add(p.r[2]);
                p.r[3] = p.r[23] << 4;
                p.w16(p.r[2], p.r[3] as u16);
                p.r[2] = 0x801A5062;
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r[6].wrapping_add(p.r[2]);
                p.r[3] = p.r[30] << 4;
                p.w16(p.r[2], p.r[3] as u16);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[5] = 0x801A5068;
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                p.r[6] = p.r[6].wrapping_add(p.r[4]);
                p.r[2] = p.r[8] << 4;
                p.w16(p.r[6], p.r[2] as u16);
                cur_pc = 0x801536C0;
            }
            0x801536C0 => {
                cyc += 13;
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
            0x801536F4 => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.r[21] = p.r[4];
                p.r[3] = p.r[5];
                p.r[2] = if (p.r[21] as i32) < 5 { 1 } else { 0 };
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                if b_taken { p.cycles = cyc; p.pc = 0x8015387C; return; }
                cur_pc = 0x80153728;
            }
            0x80153728 => {
                cyc += 3;
                p.r[2] = if (p.r[3] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[20] = 0xB60B0000;
                p.cycles = cyc; p.pc = if b_taken { 0x8015387C } else { 0x80153734 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80153734(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80153734 => {
                cyc += 26;
                p.r[20] = p.r[20] | 0x60B7;
                p.r[5] = p.r[6] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[4] = p.r[5] << 12;
                p.op_mult(p.r[4], p.r[20]);
                p.r[2] = p.r[3] << 1;
                p.r[22] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r[22] << 2;
                p.r[2] = p.r[7] << 16;
                p.r[18] = ((p.r[2] as i32) >> 16) as u32;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x00005008), p.r[18]);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x0000500C), 0u32);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x00005010), p.r[5]);
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_add(p.r[4]);
                p.r[2] = ((p.r[2] as i32) >> 8) as u32;
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[19] = p.r[2].wrapping_sub(p.r[4]);
                p.r[31] = 0x8015379C;
                p.r[4] = p.r[19];
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x8015379C => {
                cyc += 10;
                p.r[4] = p.r[18] << 12;
                p.op_mult(p.r[4], p.r[20]);
                p.r[16] = p.r[2];
                p.r[8] = p.hi;
                p.r[3] = p.r[8].wrapping_add(p.r[4]);
                p.r[3] = ((p.r[3] as i32) >> 8) as u32;
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[17] = p.r[3].wrapping_sub(p.r[4]);
                p.r[31] = 0x801537C4;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8013F33C; return;
            }
            0x801537C4 => {
                cyc += 5;
                p.op_mult(p.r[16], p.r[2]);
                p.r[8] = p.lo;
                p.r[3] = 0u32.wrapping_sub(p.r[8]);
                let b_taken = (p.r[3] as i32) >= 0;
                p.r[4] = p.r[19];
                cur_pc = if b_taken { 0x801537DC } else { 0x801537D8 };
            }
            0x801537D8 => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                cur_pc = 0x801537DC;
            }
            0x801537DC => {
                cyc += 2;
                p.r[31] = 0x801537E4;
                p.r[19] = ((p.r[3] as i32) >> 12) as u32;
                p.cycles = cyc; p.pc = 0x8013F33C; return;
            }
            0x801537E4 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x801537F0;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x8013F33C; return;
            }
            0x801537F0 => {
                cyc += 5;
                p.op_mult(p.r[16], p.r[2]);
                p.r[8] = p.lo;
                p.r[16] = 0u32.wrapping_sub(p.r[8]);
                let b_taken = (p.r[16] as i32) >= 0;
                cur_pc = if b_taken { 0x80153808 } else { 0x80153804 };
            }
            0x80153804 => {
                cyc += 1;
                p.r[16] = p.r[16].wrapping_add(0x00000FFF);
                cur_pc = 0x80153808;
            }
            0x80153808 => {
                cyc += 10;
                p.r[4] = 0u32.wrapping_sub(p.r[18]);
                p.r[4] = p.r[4] << 12;
                p.op_mult(p.r[4], p.r[20]);
                p.r[16] = ((p.r[16] as i32) >> 12) as u32;
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_add(p.r[4]);
                p.r[2] = ((p.r[2] as i32) >> 8) as u32;
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[31] = 0x80153830;
                p.r[4] = p.r[2].wrapping_sub(p.r[4]);
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x80153830 => {
                cyc += 19;
                p.r[4] = p.r[22] << 1;
                p.r[3] = p.r[21] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[21]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[21]);
                p.r[3] = p.r[3] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[3] = 0u32.wrapping_sub(p.r[19]);
                p.r[16] = 0u32.wrapping_sub(p.r[16]);
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w16(p.r[1].wrapping_add(0x0000507C), p.r[3] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w16(p.r[1].wrapping_add(0x0000507E), p.r[16] as u16);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w16(p.r[1].wrapping_add(0x00005080), p.r[2] as u16);
                cur_pc = 0x8015387C;
            }
            0x8015387C => {
                cyc += 11;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000028));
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
            0x801538A8 => {
                cyc += 4;
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[2] = if (p.r[4] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[8] = p.r[6];
                cur_pc = if b_taken { 0x8015395C } else { 0x801538B8 };
            }
            0x801538B8 => {
                cyc += 3;
                p.r[2] = if (p.r[5] as i32) < 3 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[6] = p.r[5] << 1;
                cur_pc = if b_taken { 0x8015395C } else { 0x801538C4 };
            }
            0x801538C4 => {
                cyc += 38;
                p.r[3] = p.r[6].wrapping_add(p.r[5]);
                p.r[3] = p.r[3] << 2;
                p.r[2] = p.r[8] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x0000502C), p.r[2]);
                p.r[2] = p.r[7] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x00005030), p.r[2]);
                p.r[2] = p.r[9] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.w32(p.r[1].wrapping_add(0x00005034), p.r[2]);
                p.r[3] = p.r[4] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_sub(p.r[4]);
                p.r[3] = p.r[3] << 2;
                p.r[5] = 0x801A0000;
                p.r[5] = 0x801A505C;
                p.r[2] = p.r[3].wrapping_add(p.r[5]);
                p.r[2] = p.r[6].wrapping_add(p.r[2]);
                p.r[4] = p.r[8] << 4;
                p.w16(p.r[2], p.r[4] as u16);
                p.r[2] = 0x801A5062;
                p.r[2] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r[6].wrapping_add(p.r[2]);
                p.r[4] = p.r[7] << 4;
                p.r[5] = 0x801A5068;
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[6] = p.r[6].wrapping_add(p.r[3]);
                p.w16(p.r[2], p.r[4] as u16);
                p.r[2] = p.r[9] << 4;
                p.w16(p.r[6], p.r[2] as u16);
                cur_pc = 0x8015395C;
            }
            0x8015395C => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80153964 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[4] << 2;
                cur_pc = if b_taken { 0x801539D4 } else { 0x80153970 };
            }
            0x80153970 => {
                cyc += 25;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[4] = p.r[6] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[3] = p.r[7] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x00005050), p.r[5]);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x00005054), p.r[4]);
                p.r[1] = 0x801A0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.w32(p.r[1].wrapping_add(0x00005058), p.r[3]);
                p.r[1] = 0x801A0000;
                p.w32_ram(0x693FF, p.r[5]);
                p.r[1] = 0x801A0000;
                p.w32_ram(0x69400, p.r[4]);
                p.r[1] = 0x801A0000;
                p.w32_ram(0x69401, p.r[3]);
                cur_pc = 0x801539D4;
            }
            0x801539D4 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801539dc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801539DC => {
                cyc += 48;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = 0x00000020;
                p.r[1] = 0x801A0000;
                p.w32_ram(0x693FF, p.r[2]);
                p.r[1] = 0x801A0000;
                p.w32_ram(0x69400, p.r[2]);
                p.r[1] = 0x801A0000;
                p.w32_ram(0x69401, p.r[2]);
                p.r[2] = 0x000000AA;
                p.r[1] = 0x801A0000;
                p.w32_ram(0x69404, p.r[2]);
                p.r[2] = 0x0000001E;
                p.r[1] = 0x801A0000;
                p.w32_ram(0x69402, p.r[2]);
                p.r[2] = 0xFFFFFFC4;
                p.r[1] = 0x801A0000;
                p.w32_ram(0x69407, p.r[2]);
                p.r[2] = 0x0000000F;
                p.r[3] = 0x0000003C;
                p.r[1] = 0x801A0000;
                p.w32_ram(0x69405, p.r[2]);
                p.r[2] = 0x00000014;
                p.r[1] = 0x801A0000;
                p.w32_ram(0x69408, p.r[2]);
                p.r[2] = 0x000000C8;
                p.r[4] = 0x00000080;
                p.r[1] = 0x801A0000;
                p.w32_ram(0x6940B, p.r[2]);
                p.r[1] = 0x801A0000;
                p.w32_ram(0x6940C, p.r[2]);
                p.r[1] = 0x801A0000;
                p.w32_ram(0x6940D, p.r[2]);
                p.r[2] = 0x0000004B;
                p.r[1] = 0x801A0000;
                p.w32_ram(0x6940E, p.r[4]);
                p.r[1] = 0x801A0000;
                p.w32_ram(0x69412, p.r[4]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[1] = 0x801A0000;
                p.w32_ram(0x69403, 0u32);
                p.r[1] = 0x801A0000;
                p.w32_ram(0x69406, 0u32);
                p.r[1] = 0x801A0000;
                p.w32_ram(0x6940A, p.r[3]);
                p.r[1] = 0x801A0000;
                p.w32_ram(0x69409, 0u32);
                p.r[1] = 0x801A0000;
                p.w32_ram(0x6940F, p.r[2]);
                cur_pc = 0x80153A9C;
            }
            0x80153A9C => {
                cyc += 8;
                p.r[1] = 0x801A0000;
                p.w32_ram(0x69410, p.r[2]);
                p.r[1] = 0x801A0000;
                p.w32_ram(0x69411, p.r[3]);
                p.r[1] = 0x801A0000;
                p.w32_ram(0x69413, p.r[3]);
                p.r[31] = 0x80153ABC;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80153D10; return;
            }
            0x80153ABC => {
                cyc += 2;
                p.r[31] = 0x80153AC4;
                p.cycles = cyc; p.pc = 0x80153AE4; return;
            }
            0x80153AC4 => {
                cyc += 2;
                p.r[31] = 0x80153ACC;
                p.cycles = cyc; p.pc = 0x80153BA0; return;
            }
            0x80153ACC => {
                cyc += 2;
                p.r[31] = 0x80153AD4;
                p.cycles = cyc; p.pc = 0x80153C68; return;
            }
            0x80153AD4 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80153AE4 => {
                cyc += 11;
                p.r[5] = 0x801A0000;
                p.r[5] = (p.ram[0x693FF] as i16 as i32) as u32;
                p.r[6] = 0x801A0000;
                p.r[6] = (p.ram[0x69400] as i16 as i32) as u32;
                p.r[7] = 0x801A0000;
                p.r[7] = (p.ram[0x69401] as i16 as i32) as u32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[4] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.r[31] = 0x80153B10;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.cycles = cyc; p.pc = 0x80153964; return;
            }
            0x80153B10 => {
                cyc += 11;
                p.r[6] = 0x801A0000;
                p.r[6] = p.ram[0x69404];
                p.r[7] = 0x801A0000;
                p.r[7] = p.ram[0x69402];
                p.r[4] = 0x00000001;
                p.r[5] = 0x00000000;
                p.r[16] = 0x000000FF;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.r[31] = 0x80153B3C;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.cycles = cyc; p.pc = 0x80153510; return;
            }
            0x80153B3C => {
                cyc += 10;
                p.r[6] = 0x801A0000;
                p.r[6] = p.ram[0x69407];
                p.r[7] = 0x801A0000;
                p.r[7] = p.ram[0x69405];
                p.r[4] = 0x00000001;
                p.r[5] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.r[31] = 0x80153B64;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.cycles = cyc; p.pc = 0x80153510; return;
            }
            0x80153B64 => {
                cyc += 10;
                p.r[6] = 0x801A0000;
                p.r[6] = p.ram[0x6940A];
                p.r[7] = 0x801A0000;
                p.r[7] = p.ram[0x69408];
                p.r[4] = 0x00000001;
                p.r[5] = 0x00000002;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.r[31] = 0x80153B8C;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.cycles = cyc; p.pc = 0x80153510; return;
            }
            0x80153B8C => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80153BA0 => {
                cyc += 12;
                p.r[5] = 0x801A0000;
                p.r[5] = (p.ram[0x693FF] as i16 as i32) as u32;
                p.r[6] = 0x801A0000;
                p.r[6] = (p.ram[0x69400] as i16 as i32) as u32;
                p.r[7] = 0x801A0000;
                p.r[7] = (p.ram[0x69401] as i16 as i32) as u32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.r[4] = 0x00000002;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[31] = 0x80153BD0;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.cycles = cyc; p.pc = 0x80153964; return;
            }
            0x80153BD0 => {
                cyc += 12;
                p.r[6] = 0x801A0000;
                p.r[6] = p.ram[0x69404];
                p.r[7] = 0x801A0000;
                p.r[7] = p.ram[0x69402];
                p.r[4] = 0x00000002;
                p.r[5] = 0x00000000;
                p.r[17] = 0x00000064;
                p.r[16] = 0x000000FF;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.r[31] = 0x80153C00;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.cycles = cyc; p.pc = 0x80153510; return;
            }
            0x80153C00 => {
                cyc += 10;
                p.r[6] = 0x801A0000;
                p.r[6] = p.ram[0x69407];
                p.r[7] = 0x801A0000;
                p.r[7] = p.ram[0x69405];
                p.r[4] = 0x00000002;
                p.r[5] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.r[31] = 0x80153C28;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.cycles = cyc; p.pc = 0x80153510; return;
            }
            0x80153C28 => {
                cyc += 10;
                p.r[6] = 0x801A0000;
                p.r[6] = p.ram[0x6940A];
                p.r[7] = 0x801A0000;
                p.r[7] = p.ram[0x69408];
                p.r[4] = 0x00000002;
                p.r[5] = 0x00000002;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[16]);
                p.r[31] = 0x80153C50;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.cycles = cyc; p.pc = 0x80153510; return;
            }
            0x80153C50 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80153C68 => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.r[4] = 0x00000003;
                p.r[5] = 0x00000100;
                p.r[6] = 0x00000100;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x80153C84;
                p.r[7] = 0x00000100;
                p.cycles = cyc; p.pc = 0x80153964; return;
            }
            0x80153C84 => {
                cyc += 11;
                p.r[6] = 0x801A0000;
                p.r[6] = p.ram[0x69404];
                p.r[7] = 0x801A0000;
                p.r[7] = p.ram[0x69402];
                p.r[4] = 0x00000003;
                p.r[5] = 0x00000000;
                p.r[2] = 0x00000100;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[31] = 0x80153CB0;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.cycles = cyc; p.pc = 0x80153510; return;
            }
            0x80153CB0 => {
                cyc += 10;
                p.r[6] = 0x801A0000;
                p.r[6] = p.ram[0x69407];
                p.r[7] = 0x801A0000;
                p.r[7] = p.ram[0x69405];
                p.r[4] = 0x00000003;
                p.r[5] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.r[31] = 0x80153CD8;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.cycles = cyc; p.pc = 0x80153510; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80153cd8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80153CD8 => {
                cyc += 10;
                p.r[6] = 0x801A0000;
                p.r[6] = p.ram[0x6940A];
                p.r[7] = 0x801A0000;
                p.r[7] = p.ram[0x69408];
                p.r[4] = 0x00000003;
                p.r[5] = 0x00000002;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.r[31] = 0x80153D00;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.cycles = cyc; p.pc = 0x80153510; return;
            }
            0x80153D00 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80153D10 => {
                cyc += 11;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000404));
                p.r[5] = 0x801A0000;
                p.r[5] = (p.ram[0x693FF] as i16 as i32) as u32;
                p.r[6] = 0x801A0000;
                p.r[6] = (p.ram[0x69400] as i16 as i32) as u32;
                p.r[7] = 0x801A0000;
                p.r[7] = (p.ram[0x69401] as i16 as i32) as u32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x80153D3C;
                p.cycles = cyc; p.pc = 0x80153964; return;
            }
            0x80153D3C => {
                cyc += 16;
                p.r[6] = 0x801A0000;
                p.r[6] = p.ram[0x69404];
                p.r[7] = 0x801A0000;
                p.r[7] = p.ram[0x69402];
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000404));
                p.r[2] = 0x801A0000;
                p.r[2] = (p.ram[0x6940B] as i16 as i32) as u32;
                p.r[3] = 0x801A0000;
                p.r[3] = (p.ram[0x6940C] as i16 as i32) as u32;
                p.r[8] = 0x801A0000;
                p.r[8] = (p.ram[0x6940D] as i16 as i32) as u32;
                p.r[5] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[3]);
                p.r[31] = 0x80153D7C;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[8]);
                p.cycles = cyc; p.pc = 0x80153510; return;
            }
            0x80153D7C => {
                cyc += 16;
                p.r[6] = 0x801A0000;
                p.r[6] = p.ram[0x69407];
                p.r[7] = 0x801A0000;
                p.r[7] = p.ram[0x69405];
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000404));
                p.r[2] = 0x801A0000;
                p.r[2] = (p.ram[0x6940E] as i16 as i32) as u32;
                p.r[3] = 0x801A0000;
                p.r[3] = (p.ram[0x6940F] as i16 as i32) as u32;
                p.r[8] = 0x801A0000;
                p.r[8] = (p.ram[0x69410] as i16 as i32) as u32;
                p.r[5] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[3]);
                p.r[31] = 0x80153DBC;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[8]);
                p.cycles = cyc; p.pc = 0x80153510; return;
            }
            0x80153DBC => {
                cyc += 16;
                p.r[6] = 0x801A0000;
                p.r[6] = p.ram[0x6940A];
                p.r[7] = 0x801A0000;
                p.r[7] = p.ram[0x69408];
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000404));
                p.r[2] = 0x801A0000;
                p.r[2] = (p.ram[0x69411] as i16 as i32) as u32;
                p.r[3] = 0x801A0000;
                p.r[3] = (p.ram[0x69412] as i16 as i32) as u32;
                p.r[8] = 0x801A0000;
                p.r[8] = (p.ram[0x69413] as i16 as i32) as u32;
                p.r[5] = 0x00000002;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[3]);
                p.r[31] = 0x80153DFC;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[8]);
                p.cycles = cyc; p.pc = 0x80153510; return;
            }
            0x80153DFC => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80153E0C => {
                cyc += 4;
                p.r[2] = 0x801A0000;
                p.r[2] = 0x801A4FFC;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80153E1C => {
                cyc += 4;
                p.r[2] = 0x801A0000;
                p.r[2] = 0x801A5008;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80153E2C => {
                cyc += 4;
                p.r[2] = 0x801A0000;
                p.r[2] = 0x801A502C;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80153E3C => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[4] << 2;
                cur_pc = if b_taken { 0x80153E58 } else { 0x80153E48 };
            }
            0x80153E48 => {
                cyc += 4;
                p.r[2] = 0x801A0000;
                p.r[2] = 0x801A5050;
                cur_pc = 0x80153E74;
            }
            0x80153E58 => {
                cyc += 7;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[3] = 0x801A0000;
                p.r[3] = 0x801A5050;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                cur_pc = 0x80153E74;
            }
            0x80153E74 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80153E7C => {
                cyc += 2;
                p.r[4] = 0x00000000;
                p.r[6] = 0x00000007;
                cur_pc = 0x80153E84;
            }
            0x80153E84 => {
                cyc += 2;
                let b_taken = p.r[4] != 0u32;
                p.r[5] = p.r[4] & 0x80;
                cur_pc = if b_taken { 0x80153E9C } else { 0x80153E8C };
            }
            0x80153E8C => {
                cyc += 4;
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6CAF4, 0, p.r[6] as u8);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                cur_pc = 0x80153EF4;
            }
            0x80153E9C => {
                cyc += 6;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w8(p.r[1].wrapping_add(0x00002BD0), 0u32 as u8);
                p.r[3] = p.r[4] << 1;
                let b_taken = p.r[3] == 0u32;
                p.r[2] = p.r[3] & 0x80;
                cur_pc = if b_taken { 0x80153EF0 } else { 0x80153EB4 };
            }
            0x80153EB4 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[5];
                cur_pc = if b_taken { 0x80153EF0 } else { 0x80153EBC };
            }
            0x80153EBC => {
                cyc += 13;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00002BD0)) as u32;
                p.r[3] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w8(p.r[1].wrapping_add(0x00002BD0), p.r[2] as u8);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00002BD0)) as u32;
                let b_taken = p.r[3] != 0u32;
                p.r[2] = p.r[3] & 0x80;
                cur_pc = if b_taken { 0x80153EB4 } else { 0x80153EF0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80153EF0 => {
                cyc += 1;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                cur_pc = 0x80153EF4;
            }
            0x80153EF4 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < 256 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80153E84 } else { 0x80153F00 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80153F00 => {
                cyc += 2;
                p.r[4] = 0x00000000;
                p.r[5] = 0x00000008;
                cur_pc = 0x80153F08;
            }
            0x80153F08 => {
                cyc += 12;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w8(p.r[1].wrapping_add(0x00001CC0), 0u32 as u8);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00001CC0)) as u32;
                p.r[3] = p.r[4];
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w8(p.r[1].wrapping_add(0xFFFFB950), p.r[2] as u8);
                let b_taken = p.r[4] != 0u32;
                p.r[2] = p.r[3] & 0x80;
                p.cycles = cyc; p.pc = if b_taken { 0x80153F48 } else { 0x80153F38 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80153f38(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80153F38 => {
                cyc += 4;
                p.r[1] = 0x801B0000;
                p.w8_ram(0x6C730, 0, p.r[5] as u8);
                cur_pc = 0x80153F84;
            }
            0x80153F48 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80153F84 } else { 0x80153F50 };
            }
            0x80153F50 => {
                cyc += 13;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00001CC0)) as u32;
                p.r[3] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w8(p.r[1].wrapping_add(0x00001CC0), p.r[2] as u8);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00001CC0)) as u32;
                let b_taken = p.r[3] != 0u32;
                p.r[2] = p.r[3] & 0x80;
                cur_pc = if b_taken { 0x80153F48 } else { 0x80153F84 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80153F84 => {
                cyc += 2;
                let b_taken = p.r[4] == 0u32;
                p.r[3] = p.r[4];
                cur_pc = if b_taken { 0x80153FCC } else { 0x80153F8C };
            }
            0x80153F8C => {
                cyc += 1;
                p.r[2] = p.r[3] & 0x80;
                cur_pc = 0x80153F90;
            }
            0x80153F90 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80153FCC } else { 0x80153F98 };
            }
            0x80153F98 => {
                cyc += 13;
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFB950)) as u32;
                p.r[3] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.w8(p.r[1].wrapping_add(0xFFFFB950), p.r[2] as u8);
                p.r[1] = 0x801B0000;
                p.r[1] = p.r[1].wrapping_add(p.r[4]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0xFFFFB950)) as u32;
                let b_taken = p.r[3] != 0u32;
                p.r[2] = p.r[3] & 0x80;
                cur_pc = if b_taken { 0x80153F90 } else { 0x80153FCC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80153FCC => {
                cyc += 4;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 256 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80153F08; return; }
                cur_pc = 0x80153FDC;
            }
            0x80153FDC => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80153FE4 => {
                cyc += 22;
                p.r[2] = p.r16(p.r[4]) as u32;
                p.r[3] = p.r32(p.r[5]);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000002)) as u32;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[8] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[7] = p.lo;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.op_mult(p.r[3], p.r[2]);
                p.r[2] = p.r[8].wrapping_add(p.r[7]);
                p.r[3] = p.lo;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.cycles = cyc; p.pc = if b_taken { 0x80154040 } else { 0x8015403C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

