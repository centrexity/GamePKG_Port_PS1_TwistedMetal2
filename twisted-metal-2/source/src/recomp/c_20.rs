// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x800F4E00 {
        if v_pc < 0x800F46DC {
            if v_pc >= 0x800F4004 && v_pc <= 0x800F4160 { f_800f4004(p); return; }
            if v_pc >= 0x800F4168 && v_pc <= 0x800F42C4 { f_800f4168(p); return; }
            if v_pc >= 0x800F42CC && v_pc <= 0x800F4428 { f_800f42cc(p); return; }
            if v_pc >= 0x800F4468 && v_pc <= 0x800F4590 { f_800f4468(p); return; }
            if v_pc >= 0x800F4598 && v_pc <= 0x800F46C4 { f_800f4598(p); return; }
        } else {
            if v_pc >= 0x800F46DC && v_pc <= 0x800F481C { f_800f46dc(p); return; }
            if v_pc >= 0x800F4824 && v_pc <= 0x800F498C { f_800f4824(p); return; }
            if v_pc >= 0x800F4998 && v_pc <= 0x800F4AD8 { f_800f4998(p); return; }
            if v_pc >= 0x800F4AE0 && v_pc <= 0x800F4CA4 { f_800f4ae0(p); return; }
            if v_pc >= 0x800F4CAC && v_pc <= 0x800F4DF8 { f_800f4cac(p); return; }
        }
    } else {
        if v_pc < 0x800F56A4 {
            if v_pc >= 0x800F4E00 && v_pc <= 0x800F4F6C { f_800f4e00(p); return; }
            if v_pc >= 0x800F4F80 && v_pc <= 0x800F5140 { f_800f4f80(p); return; }
            if v_pc >= 0x800F5158 && v_pc <= 0x800F52A0 { f_800f5158(p); return; }
            if v_pc >= 0x800F52AC && v_pc <= 0x800F5448 { f_800f52ac(p); return; }
            if v_pc >= 0x800F5454 && v_pc <= 0x800F56A0 { f_800f5454(p); return; }
        } else {
            if v_pc >= 0x800F56A4 && v_pc <= 0x800F57FC { f_800f56a4(p); return; }
            if v_pc >= 0x800F5800 && v_pc <= 0x800F594C { f_800f5800(p); return; }
            if v_pc >= 0x800F5958 && v_pc <= 0x800F5AE0 { f_800f5958(p); return; }
            if v_pc >= 0x800F5AEC && v_pc <= 0x800F5C5C { f_800f5aec(p); return; }
            if v_pc >= 0x800F5C88 && v_pc <= 0x800F5EBC { f_800f5c88(p); return; }
            if v_pc >= 0x800F5ECC && v_pc <= 0x800F5FDC { f_800f5ecc(p); return; }
        }
    }
    p.on_uncompiled();
}

pub fn f_800f4004(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F4004 => {
                cyc += 3;
                p.r[2] = if (p.r[3] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x800F4044 } else { 0x800F4010 };
            }
            0x800F4010 => {
                cyc += 2;
                cur_pc = 0x800F403C;
            }
            0x800F4018 => {
                cyc += 2;
                p.r[31] = 0x800F4020;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80112100; return;
            }
            0x800F4020 => {
                cyc += 2;
                cur_pc = 0x800F4044;
            }
            0x800F4028 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x800F4034;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80112528; return;
            }
            0x800F4034 => {
                cyc += 2;
                cur_pc = 0x800F4044;
            }
            0x800F403C => {
                cyc += 2;
                p.r[31] = 0x800F4044;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801124BC; return;
            }
            0x800F4044 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800F4058 => {
                cyc += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF90);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[20]);
                p.r[20] = p.r[5];
                p.r[2] = p.r[20] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[18]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[17]);
                cur_pc = if b_taken { 0x800F40A4 } else { 0x800F4088 };
            }
            0x800F4088 => {
                cyc += 7;
                p.r[17] = p.r32(p.r[16].wrapping_add(0x00000810));
                p.r[21] = p.r[16].wrapping_add(0x0000014C);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[18] = p.r[16].wrapping_add(0x000006DC);
                p.r[4] = p.r[16].wrapping_add(0x000000D0);
                p.r[3] = p.r[16].wrapping_add(0x0000009C);
                cur_pc = 0x800F40BC;
            }
            0x800F40A4 => {
                cyc += 6;
                p.r[17] = p.r32(p.r[16].wrapping_add(0x00000850));
                p.r[21] = p.r[16].wrapping_add(0x000004FC);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000006)) as u32;
                p.r[18] = p.r[16].wrapping_add(0x0000071C);
                p.r[4] = p.r[16].wrapping_add(0x00000044);
                p.r[3] = p.r[16].wrapping_add(0x0000006C);
                cur_pc = 0x800F40BC;
            }
            0x800F40BC => {
                cyc += 6;
                p.r[2] = p.r[2] << 16;
                p.r[19] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F4A30; return; }
                cur_pc = 0x800F40D4;
            }
            0x800F40D4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[3].wrapping_add(0x0000000D)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F411C } else { 0x800F40E4 };
            }
            0x800F40E4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F4A30; return; }
                cur_pc = 0x800F40F4;
            }
            0x800F40F4 => {
                cyc += 8;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000E)) as u32;
                p.r[5] = p.r[21];
                p.r[6] = p.r[18];
                p.r[7] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800F4114;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800F59A4; return;
            }
            0x800F4114 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800F4A30; return;
            }
            0x800F411C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000003)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[20] & 0xFF;
                if b_taken { p.cycles = cyc; p.pc = 0x800F4248; return; }
                cur_pc = 0x800F412C;
            }
            0x800F412C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000039;
                cur_pc = if b_taken { 0x800F4140 } else { 0x800F4134 };
            }
            0x800F4134 => {
                cyc += 3;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800F4184; return;
            }
            0x800F4140 => {
                cyc += 2;
                p.r[31] = 0x800F4148;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x800F4148 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                cur_pc = if b_taken { 0x800F4160 } else { 0x800F4150 };
            }
            0x800F4150 => {
                cyc += 2;
                p.r[31] = 0x800F4158;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x800F4158 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800F4168; return;
            }
            0x800F4160 => {
                cyc += 2;
                p.r[31] = 0x800F4168;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f4168(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F4168 => {
                cyc += 2;
                p.r[31] = 0x800F4170;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x800F4170 => {
                cyc += 2;
                p.r[31] = 0x800F4178;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x800F4178 => {
                cyc += 3;
                p.r[4] = 0x00000039;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                cur_pc = 0x800F4184;
            }
            0x800F4184 => {
                cyc += 2;
                p.r[31] = 0x800F418C;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x800F418C => {
                cyc += 2;
                p.r[31] = 0x800F4194;
                p.cycles = cyc; p.pc = 0x80115224; return;
            }
            0x800F4194 => {
                cyc += 4;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[2]);
                p.r[2] = if (p.r[2] as i32) < -681 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800F4238 } else { 0x800F41A4 };
            }
            0x800F41A4 => {
                cyc += 2;
                p.r[31] = 0x800F41AC;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800F41AC => {
                cyc += 11;
                p.r[16] = p.r[29].wrapping_add(0x00000038);
                p.r[4] = p.r[16];
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[3] = p.r[2] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 1;
                p.r[5] = p.r[5].wrapping_sub(p.r[3]);
                p.r[31] = 0x800F41D8;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[5]);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800F41D8 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000038));
                                p.r[2] = if (p.r[2] as i32) < -682 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0xFFFFFD56;
                cur_pc = if b_taken { 0x800F41F0 } else { 0x800F41EC };
            }
            0x800F41EC => {
                cyc += 1;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[2]);
                cur_pc = 0x800F41F0;
            }
            0x800F41F0 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[31] = 0x800F41FC;
                p.cycles = cyc; p.pc = 0x8011526C; return;
            }
            0x800F41FC => {
                cyc += 2;
                p.r[31] = 0x800F4204;
                p.cycles = cyc; p.pc = 0x80115218; return;
            }
            0x800F4204 => {
                cyc += 2;
                p.r[31] = 0x800F420C;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[2]);
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800F420C => {
                cyc += 9;
                p.r[4] = p.r[16];
                p.r[2] = p.r[2] << 16;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[5] = p.r[5].wrapping_sub(p.r[3]);
                p.r[31] = 0x800F4230;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[5]);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800F4230 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800F48C4; return;
            }
            0x800F4238 => {
                cyc += 4;
                p.w8(p.r[17].wrapping_add(0x00000003), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000005), p.r[2] as u8);
                p.cycles = cyc; p.pc = 0x800F4A30; return;
            }
            0x800F4248 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F42AC } else { 0x800F4258 };
            }
            0x800F4258 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000001E)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800F429C } else { 0x800F4268 };
            }
            0x800F4268 => {
                cyc += 2;
                p.r[31] = 0x800F4270;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800F4270 => {
                cyc += 11;
                p.r[3] = p.r16(p.r[17].wrapping_add(0x00000010)) as u32;
                                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.w16(p.r[17].wrapping_add(0x00000010), p.r[3] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000010)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < 601 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x800F4A30; return; }
                cur_pc = 0x800F429C;
            }
            0x800F429C => {
                cyc += 4;
                p.w8(p.r[17].wrapping_add(0x00000005), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000004), p.r[2] as u8);
                p.cycles = cyc; p.pc = 0x800F4A30; return;
            }
            0x800F42AC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000004)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F48D8; return; }
                cur_pc = 0x800F42BC;
            }
            0x800F42BC => {
                cyc += 2;
                p.r[31] = 0x800F42C4;
                p.cycles = cyc; p.pc = 0x80115218; return;
            }
            0x800F42C4 => {
                cyc += 2;
                p.r[31] = 0x800F42CC;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[2]);
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f42cc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F42CC => {
                cyc += 11;
                p.r[4] = p.r[29].wrapping_add(0x00000038);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 2;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 4;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[5] = p.r[5].wrapping_add(p.r[3]);
                p.r[31] = 0x800F42F8;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[5]);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800F42F8 => {
                cyc += 5;
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000038));
                                p.r[2] = if (p.r[3] as i32) < 911 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = if (p.r[3] as i32) < 569 { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x800F47E4; return; }
                cur_pc = 0x800F430C;
            }
            0x800F430C => {
                cyc += 7;
                p.r[2] = 0x0000038E;
                p.w8(p.r[17].wrapping_add(0x00000004), 0u32 as u8);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[2]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[20] & 0xFF;
                cur_pc = if b_taken { 0x800F4388 } else { 0x800F4328 };
            }
            0x800F4328 => {
                cyc += 6;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000E)) as u32;
                p.r[5] = 0x00000001;
                p.r[6] = 0x00000001;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800F4340;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800F4A58; return;
            }
            0x800F4340 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000000B)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F4360 } else { 0x800F4350 };
            }
            0x800F4350 => {
                cyc += 4;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000E)) as u32;
                p.r[5] = p.r[19];
                p.r[6] = 0x00000006;
                cur_pc = 0x800F436C;
            }
            0x800F4360 => {
                cyc += 3;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000E)) as u32;
                p.r[5] = p.r[19];
                p.r[6] = 0x0000000C;
                cur_pc = 0x800F436C;
            }
            0x800F436C => {
                cyc += 3;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800F4378;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800F4B74; return;
            }
            0x800F4378 => {
                cyc += 4;
                p.r[4] = 0x000000C0;
                p.r[5] = 0x00000001;
                p.r[6] = 0x00000001;
                cur_pc = 0x800F43F4;
            }
            0x800F4388 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000005;
                cur_pc = if b_taken { 0x800F439C } else { 0x800F4390 };
            }
            0x800F4390 => {
                cyc += 3;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                cur_pc = 0x800F43E0;
            }
            0x800F439C => {
                cyc += 2;
                p.r[31] = 0x800F43A4;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x800F43A4 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                cur_pc = if b_taken { 0x800F43BC } else { 0x800F43AC };
            }
            0x800F43AC => {
                cyc += 2;
                p.r[31] = 0x800F43B4;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x800F43B4 => {
                cyc += 2;
                cur_pc = 0x800F43C4;
            }
            0x800F43BC => {
                cyc += 2;
                p.r[31] = 0x800F43C4;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x800F43C4 => {
                cyc += 2;
                p.r[31] = 0x800F43CC;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x800F43CC => {
                cyc += 2;
                p.r[31] = 0x800F43D4;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x800F43D4 => {
                cyc += 3;
                p.r[4] = 0x00000005;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                cur_pc = 0x800F43E0;
            }
            0x800F43E0 => {
                cyc += 2;
                p.r[31] = 0x800F43E8;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x800F43E8 => {
                cyc += 3;
                p.r[4] = 0x000000C0;
                p.r[5] = 0x00000001;
                p.r[6] = 0x00000000;
                cur_pc = 0x800F43F4;
            }
            0x800F43F4 => {
                cyc += 2;
                p.r[31] = 0x800F43FC;
                p.cycles = cyc; p.pc = 0x800F4A58; return;
            }
            0x800F43FC => {
                cyc += 11;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.r[2] = p.r16(p.r[21].wrapping_add(0x0000004E)) as u32;
                p.r[4] = p.r[18].wrapping_add(0x00000050);
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.r[6] = p.r[29].wrapping_add(0x00000028);
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000078);
                p.r[31] = 0x800F4428;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x800F4428 => {
                cyc += 16;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[31] = 0x800F4468;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.cycles = cyc; p.pc = 0x801250CC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f4468(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F4468 => {
                cyc += 2;
                p.r[18] = p.r[2];
                p.r[16] = p.r[18];
                cur_pc = 0x800F4470;
            }
            0x800F4470 => {
                cyc += 5;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x800F4600; return; }
                cur_pc = 0x800F4484;
            }
            0x800F4484 => {
                cyc += 10;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[6] = p.r32(p.r[16].wrapping_add(0x00000010));
                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x800F44B0 } else { 0x800F44AC };
            }
            0x800F44AC => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x800F44B0;
            }
            0x800F44B0 => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800F44C0 } else { 0x800F44BC };
            }
            0x800F44BC => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800F44C0;
            }
            0x800F44C0 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800F44D0 } else { 0x800F44CC };
            }
            0x800F44CC => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800F44D0;
            }
            0x800F44D0 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F450C } else { 0x800F44DC };
            }
            0x800F44DC => {
                cyc += 6;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800F44F8 } else { 0x800F44F4 };
            }
            0x800F44F4 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800F44F8;
            }
            0x800F44F8 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F45B4; return; }
                cur_pc = 0x800F4504;
            }
            0x800F4504 => {
                cyc += 2;
                cur_pc = 0x800F4534;
            }
            0x800F450C => {
                cyc += 6;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000000C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800F4528 } else { 0x800F4524 };
            }
            0x800F4524 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800F4528;
            }
            0x800F4528 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F45B4; return; }
                cur_pc = 0x800F4534;
            }
            0x800F4534 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800F4554 } else { 0x800F4550 };
            }
            0x800F4550 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800F4554;
            }
            0x800F4554 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800F4564 } else { 0x800F4560 };
            }
            0x800F4560 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800F4564;
            }
            0x800F4564 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F4580 } else { 0x800F4570 };
            }
            0x800F4570 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x800F4590;
            }
            0x800F4580 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000000C));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x800F4590;
            }
            0x800F4590 => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                p.cycles = cyc; p.pc = if b_taken { 0x800F459C } else { 0x800F4598 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f4598(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F4598 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800F459C;
            }
            0x800F459C => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 15 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F45E0 } else { 0x800F45AC };
            }
            0x800F45AC => {
                cyc += 2;
                p.r[16] = p.r[16].wrapping_add(0x00000014);
                cur_pc = 0x800F4604;
            }
            0x800F45B4 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800F45D0 } else { 0x800F45CC };
            }
            0x800F45CC => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800F45D0;
            }
            0x800F45D0 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 15 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F4600 } else { 0x800F45E0 };
            }
            0x800F45E0 => {
                cyc += 8;
                p.r[4] = p.r16(p.r[16]) as u32;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x00000002)) as u32;
                p.r[6] = 0x00000019;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800F4600;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80125118; return;
            }
            0x800F4600 => {
                cyc += 1;
                p.r[16] = p.r[16].wrapping_add(0x00000014);
                cur_pc = 0x800F4604;
            }
            0x800F4604 => {
                cyc += 4;
                p.r[2] = p.r[18].wrapping_add(0x000003E8);
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F4470; return; }
                cur_pc = 0x800F4614;
            }
            0x800F4614 => {
                cyc += 2;
                p.r[31] = 0x800F461C;
                p.r[18] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80126454; return;
            }
            0x800F461C => {
                cyc += 1;
                p.r[16] = p.r[2];
                cur_pc = 0x800F4620;
            }
            0x800F4620 => {
                cyc += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000004)) as u32;
                p.r[3] = 0xFFFFFFFF;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                let b_taken = p.r[2] == p.r[3];
                if b_taken { p.cycles = cyc; p.pc = 0x800F47CC; return; }
                cur_pc = 0x800F4638;
            }
            0x800F4638 => {
                cyc += 11;
                p.r[7] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000000A8));
                                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x000000B0));
                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x800F4668 } else { 0x800F4664 };
            }
            0x800F4664 => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x800F4668;
            }
            0x800F4668 => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800F4678 } else { 0x800F4674 };
            }
            0x800F4674 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800F4678;
            }
            0x800F4678 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800F4688 } else { 0x800F4684 };
            }
            0x800F4684 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800F4688;
            }
            0x800F4688 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F46C4 } else { 0x800F4694 };
            }
            0x800F4694 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000B0));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800F46B0 } else { 0x800F46AC };
            }
            0x800F46AC => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800F46B0;
            }
            0x800F46B0 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F4770; return; }
                cur_pc = 0x800F46BC;
            }
            0x800F46BC => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800F46EC; return;
            }
            0x800F46C4 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                let b_taken = (p.r[2] as i32) >= 0;
                p.cycles = cyc; p.pc = if b_taken { 0x800F46E0 } else { 0x800F46DC }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f46dc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F46DC => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800F46E0;
            }
            0x800F46E0 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F4770 } else { 0x800F46EC };
            }
            0x800F46EC => {
                cyc += 8;
                p.r[6] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[4] = p.r32(p.r[6].wrapping_add(0x000000AC));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[5] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800F4710 } else { 0x800F470C };
            }
            0x800F470C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800F4710;
            }
            0x800F4710 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800F4720 } else { 0x800F471C };
            }
            0x800F471C => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800F4720;
            }
            0x800F4720 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F473C } else { 0x800F472C };
            }
            0x800F472C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000B0));
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x800F474C;
            }
            0x800F473C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x000000AC));
                                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x800F474C;
            }
            0x800F474C => {
                cyc += 2;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800F4758 } else { 0x800F4754 };
            }
            0x800F4754 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800F4758;
            }
            0x800F4758 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 3) as u32;
                p.r[2] = if (p.r[2] as i32) < 15 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F47A0 } else { 0x800F4768 };
            }
            0x800F4768 => {
                cyc += 2;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                cur_pc = 0x800F47D0;
            }
            0x800F4770 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800F4790 } else { 0x800F478C };
            }
            0x800F478C => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800F4790;
            }
            0x800F4790 => {
                cyc += 4;
                p.r[3] = ((p.r[3] as i32) >> 3) as u32;
                p.r[3] = if (p.r[3] as i32) < 15 { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x800F47CC } else { 0x800F47A0 };
            }
            0x800F47A0 => {
                cyc += 11;
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800CEBD0;
                p.r[2] = p.ram[0x33AF4];
                p.r[3] = p.ram[0x33AF5];
                p.r[4] = p.ram[0x33AF6];
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[4]);
                p.r[4] = p.r[18];
                p.r[31] = 0x800F47CC;
                p.r[5] = p.r[29].wrapping_add(0x00000040);
                p.cycles = cyc; p.pc = 0x80127228; return;
            }
            0x800F47CC => {
                cyc += 1;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                cur_pc = 0x800F47D0;
            }
            0x800F47D0 => {
                cyc += 3;
                p.r[2] = if (p.r[18] as i32) < 6 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x0000003C);
                if b_taken { p.cycles = cyc; p.pc = 0x800F4620; return; }
                cur_pc = 0x800F47DC;
            }
            0x800F47DC => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800F489C; return;
            }
            0x800F47E4 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F489C; return; }
                cur_pc = 0x800F47EC;
            }
            0x800F47EC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16];
                if b_taken { p.cycles = cyc; p.pc = 0x800F4824; return; }
                cur_pc = 0x800F47FC;
            }
            0x800F47FC => {
                cyc += 8;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000E)) as u32;
                p.r[5] = p.r[21];
                p.r[6] = p.r[18];
                p.r[7] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800F481C;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800F59A4; return;
            }
            0x800F481C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800F489C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f4824(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F4824 => {
                cyc += 2;
                p.r[31] = 0x800F482C;
                p.r[5] = p.r[20] & 0xFF;
                p.cycles = cyc; p.pc = 0x800F5498; return;
            }
            0x800F482C => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F489C } else { 0x800F4838 };
            }
            0x800F4838 => {
                cyc += 7;
                p.w8(p.r[17].wrapping_add(0x00000004), 0u32 as u8);
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000E)) as u32;
                p.r[5] = 0x00000001;
                p.r[6] = 0x00000001;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800F4854;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800F4A58; return;
            }
            0x800F4854 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000000B)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F4874 } else { 0x800F4864 };
            }
            0x800F4864 => {
                cyc += 4;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000E)) as u32;
                p.r[5] = p.r[19];
                p.r[6] = 0x0000000C;
                cur_pc = 0x800F4880;
            }
            0x800F4874 => {
                cyc += 3;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000E)) as u32;
                p.r[5] = p.r[19];
                p.r[6] = 0x00000019;
                cur_pc = 0x800F4880;
            }
            0x800F4880 => {
                cyc += 3;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800F488C;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800F4B74; return;
            }
            0x800F488C => {
                cyc += 4;
                p.r[4] = 0x000000C0;
                p.r[5] = 0x00000001;
                p.r[31] = 0x800F489C;
                p.r[6] = 0x00000001;
                p.cycles = cyc; p.pc = 0x800F4A58; return;
            }
            0x800F489C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F48C4 } else { 0x800F48AC };
            }
            0x800F48AC => {
                cyc += 6;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000E)) as u32;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000001;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800F48C4;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800F4A58; return;
            }
            0x800F48C4 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[31] = 0x800F48D0;
                p.cycles = cyc; p.pc = 0x80115230; return;
            }
            0x800F48D0 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800F4A30; return;
            }
            0x800F48D8 => {
                cyc += 2;
                p.r[31] = 0x800F48E0;
                p.cycles = cyc; p.pc = 0x80115224; return;
            }
            0x800F48E0 => {
                cyc += 4;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[2]);
                p.r[2] = if (p.r[2] as i32) < 739 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F4924 } else { 0x800F48F0 };
            }
            0x800F48F0 => {
                cyc += 2;
                p.r[31] = 0x800F48F8;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800F48F8 => {
                cyc += 11;
                p.r[4] = p.r[29].wrapping_add(0x00000038);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r[3] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[31] = 0x800F4924;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[5]);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800F4924 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[31] = 0x800F4930;
                p.cycles = cyc; p.pc = 0x8011526C; return;
            }
            0x800F4930 => {
                cyc += 2;
                p.r[31] = 0x800F4938;
                p.cycles = cyc; p.pc = 0x80115218; return;
            }
            0x800F4938 => {
                cyc += 4;
                p.r[3] = p.r[2];
                p.r[2] = if (p.r[3] as i32) < -112 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[3]);
                cur_pc = if b_taken { 0x800F4980 } else { 0x800F4948 };
            }
            0x800F4948 => {
                cyc += 2;
                p.r[31] = 0x800F4950;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800F4950 => {
                cyc += 10;
                p.r[4] = p.r[29].wrapping_add(0x00000038);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[3] = p.r[2] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 1;
                p.r[5] = p.r[5].wrapping_sub(p.r[3]);
                p.r[31] = 0x800F4978;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[5]);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800F4978 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800F49D4; return;
            }
            0x800F4980 => {
                cyc += 3;
                p.r[2] = if (p.r[3] as i32) < 569 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F4998; return; }
                cur_pc = 0x800F498C;
            }
            0x800F498C => {
                cyc += 3;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000007)) as u32;
                p.cycles = cyc; p.pc = 0x800F49B4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f4998(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F4998 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x800F49D4 } else { 0x800F49A8 };
            }
            0x800F49A8 => {
                cyc += 2;
                p.r[31] = 0x800F49B0;
                p.r[5] = p.r[20] & 0xFF;
                p.cycles = cyc; p.pc = 0x800F5498; return;
            }
            0x800F49B0 => {
                cyc += 1;
                p.r[2] = p.r[2] & 0xFF;
                cur_pc = 0x800F49B4;
            }
            0x800F49B4 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F49D4 } else { 0x800F49BC };
            }
            0x800F49BC => {
                cyc += 6;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000E)) as u32;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000001;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800F49D4;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800F4A58; return;
            }
            0x800F49D4 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[31] = 0x800F49E0;
                p.cycles = cyc; p.pc = 0x80115230; return;
            }
            0x800F49E0 => {
                cyc += 2;
                p.r[31] = 0x800F49E8;
                p.cycles = cyc; p.pc = 0x80115224; return;
            }
            0x800F49E8 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 739 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F4A30 } else { 0x800F49F4 };
            }
            0x800F49F4 => {
                cyc += 2;
                p.r[31] = 0x800F49FC;
                p.cycles = cyc; p.pc = 0x80115218; return;
            }
            0x800F49FC => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < -112 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x000002E3;
                cur_pc = if b_taken { 0x800F4A30 } else { 0x800F4A08 };
            }
            0x800F4A08 => {
                cyc += 3;
                p.r[2] = 0x000002E3;
                p.r[31] = 0x800F4A14;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[2]);
                p.cycles = cyc; p.pc = 0x8011526C; return;
            }
            0x800F4A14 => {
                cyc += 4;
                p.r[4] = 0xFFFFFF8F;
                p.r[2] = 0xFFFFFF8F;
                p.r[31] = 0x800F4A24;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[2]);
                p.cycles = cyc; p.pc = 0x80115230; return;
            }
            0x800F4A24 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x800F4A30;
                p.r[5] = p.r[20] & 0xFF;
                p.cycles = cyc; p.pc = 0x800F4C34; return;
            }
            0x800F4A30 => {
                cyc += 10;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[29] = p.r[29].wrapping_add(0x00000070);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800F4A58 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.r[18] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.r[19] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[31] = 0x800F4A7C;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.cycles = cyc; p.pc = 0x8011D15C; return;
            }
            0x800F4A7C => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800F4B54; return; }
                cur_pc = 0x800F4A84;
            }
            0x800F4A84 => {
                cyc += 3;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x800F4A90;
                p.r[6] = p.r[29].wrapping_add(0x00000014);
                p.cycles = cyc; p.pc = 0x8011D1CC; return;
            }
            0x800F4A90 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F4B54; return; }
                cur_pc = 0x800F4A9C;
            }
            0x800F4A9C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F4AC4 } else { 0x800F4AAC };
            }
            0x800F4AAC => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[31] = 0x800F4AB8;
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x800F4AB8 => {
                cyc += 3;
                p.r[17] = p.r[2];
                p.r[16] = p.r[17].wrapping_add(0x000005A4);
                cur_pc = 0x800F4AD8;
            }
            0x800F4AC4 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[31] = 0x800F4AD0;
                p.cycles = cyc; p.pc = 0x8011D0EC; return;
            }
            0x800F4AD0 => {
                cyc += 2;
                p.r[17] = p.r[2];
                p.r[16] = p.r[2].wrapping_add(0x000005E4);
                cur_pc = 0x800F4AD8;
            }
            0x800F4AD8 => {
                cyc += 2;
                let b_taken = p.r[18] == 0u32;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = if b_taken { 0x800F4B40 } else { 0x800F4AE0 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f4ae0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F4AE0 => {
                cyc += 4;
                p.r[5] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                p.r[6] = p.r[18];
                p.r[31] = 0x800F4AF0;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800E5FFC; return;
            }
            0x800F4AF0 => {
                cyc += 20;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x0000002E)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x00000032)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[16].wrapping_add(0x0000002E), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000076)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000007A)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[16].wrapping_add(0x00000076), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x000000BE)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x000000C2)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[16].wrapping_add(0x000000BE), p.r[2] as u16);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000106)) as u32;
                p.r[3] = p.r16(p.r[16].wrapping_add(0x0000010A)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w16(p.r[16].wrapping_add(0x00000106), p.r[2] as u16);
                cur_pc = 0x800F4B40;
            }
            0x800F4B40 => {
                cyc += 2;
                let b_taken = p.r[19] == 0u32;
                cur_pc = if b_taken { 0x800F4B54 } else { 0x800F4B48 };
            }
            0x800F4B48 => {
                cyc += 3;
                p.r[5] = p.r8(p.r[29].wrapping_add(0x00000010)) as u32;
                p.r[31] = 0x800F4B54;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x800F3F20; return;
            }
            0x800F4B54 => {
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
            0x800F4B74 => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.r[18] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.r[31] = 0x800F4B94;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.cycles = cyc; p.pc = 0x8011D15C; return;
            }
            0x800F4B94 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[2];
                cur_pc = if b_taken { 0x800F4C18 } else { 0x800F4B9C };
            }
            0x800F4B9C => {
                cyc += 3;
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.r[31] = 0x800F4BA8;
                p.r[6] = p.r[29].wrapping_add(0x0000001C);
                p.cycles = cyc; p.pc = 0x8011D1CC; return;
            }
            0x800F4BA8 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F4C18 } else { 0x800F4BB4 };
            }
            0x800F4BB4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000018)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F4BD8 } else { 0x800F4BC4 };
            }
            0x800F4BC4 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[31] = 0x800F4BD0;
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x800F4BD0 => {
                cyc += 2;
                p.r[16] = p.r[2].wrapping_add(0x000006DC);
                cur_pc = 0x800F4BE8;
            }
            0x800F4BD8 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[31] = 0x800F4BE4;
                p.cycles = cyc; p.pc = 0x8011D0EC; return;
            }
            0x800F4BE4 => {
                cyc += 1;
                p.r[16] = p.r[2].wrapping_add(0x0000071C);
                cur_pc = 0x800F4BE8;
            }
            0x800F4BE8 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[5] = p.r8(p.r[29].wrapping_add(0x00000018)) as u32;
                p.r[31] = 0x800F4BF8;
                p.cycles = cyc; p.pc = 0x8011D280; return;
            }
            0x800F4BF8 => {
                cyc += 8;
                p.r[4] = p.r[2];
                p.r[5] = p.r[17];
                p.r[6] = p.r[16].wrapping_add(0x00000038);
                p.r[2] = p.r[18] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[7] = 0x00000002;
                p.r[31] = 0x800F4C18;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = 0x800E5628; return;
            }
            0x800F4C18 => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800F4C34 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[5] = p.r[5] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                let b_taken = p.r[5] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                cur_pc = if b_taken { 0x800F4C54 } else { 0x800F4C48 };
            }
            0x800F4C48 => {
                cyc += 3;
                p.r[16] = p.r32(p.r[4].wrapping_add(0x00000810));
                p.r[3] = p.r[4].wrapping_add(0x000006DC);
                cur_pc = 0x800F4C5C;
            }
            0x800F4C54 => {
                cyc += 2;
                p.r[16] = p.r32(p.r[4].wrapping_add(0x00000850));
                p.r[3] = p.r[4].wrapping_add(0x0000071C);
                cur_pc = 0x800F4C5C;
            }
            0x800F4C5C => {
                cyc += 5;
                p.w8(p.r[16].wrapping_add(0x00000001), 0u32 as u8);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800F4C80 } else { 0x800F4C70 };
            }
            0x800F4C70 => {
                cyc += 4;
                p.w8(p.r[16].wrapping_add(0x00000002), p.r[2] as u8);
                p.w8(p.r[16].wrapping_add(0x00000006), p.r[2] as u8);
                p.cycles = cyc; p.pc = 0x800F4CAC; return;
            }
            0x800F4C80 => {
                cyc += 9;
                p.w8(p.r[16], 0u32 as u8);
                p.r[4] = p.r16(p.r[16].wrapping_add(0x0000000E)) as u32;
                p.r[5] = p.r32(p.r[3].wrapping_add(0x00000034));
                p.r[6] = 0x00000000;
                p.r[4] = p.r[4] << 16;
                p.r[5] = p.r[5] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[31] = 0x800F4CA4;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800F5D20; return;
            }
            0x800F4CA4 => {
                cyc += 2;
                p.r[2] = 0xFFFFFFFF;
                p.w16(p.r[16].wrapping_add(0x0000000E), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x800F4CAC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f4cac(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F4CAC => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800F4CC0 => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC0);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.r[18] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[21]);
                p.r[21] = p.r[5];
                p.r[2] = p.r[21] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                cur_pc = if b_taken { 0x800F4D08 } else { 0x800F4CF4 };
            }
            0x800F4CF4 => {
                cyc += 5;
                p.r[17] = p.r32(p.r[18].wrapping_add(0x00000810));
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000004)) as u32;
                p.r[22] = p.r[18].wrapping_add(0x0000014C);
                p.r[19] = p.r[18].wrapping_add(0x000006DC);
                cur_pc = 0x800F4D18;
            }
            0x800F4D08 => {
                cyc += 4;
                p.r[17] = p.r32(p.r[18].wrapping_add(0x00000850));
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000006)) as u32;
                p.r[22] = p.r[18].wrapping_add(0x000004FC);
                p.r[19] = p.r[18].wrapping_add(0x0000071C);
                cur_pc = 0x800F4D18;
            }
            0x800F4D18 => {
                cyc += 6;
                p.r[2] = p.r[2] << 16;
                p.r[20] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000002)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[21] & 0xFF;
                if b_taken { p.cycles = cyc; p.pc = 0x800F546C; return; }
                cur_pc = 0x800F4D30;
            }
            0x800F4D30 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000039;
                cur_pc = if b_taken { 0x800F4D44 } else { 0x800F4D38 };
            }
            0x800F4D38 => {
                cyc += 3;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                cur_pc = 0x800F4D88;
            }
            0x800F4D44 => {
                cyc += 2;
                p.r[31] = 0x800F4D4C;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x800F4D4C => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[19].wrapping_add(0x00000020);
                cur_pc = if b_taken { 0x800F4D64 } else { 0x800F4D54 };
            }
            0x800F4D54 => {
                cyc += 2;
                p.r[31] = 0x800F4D5C;
                p.r[4] = p.r[19].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x800F4D5C => {
                cyc += 2;
                cur_pc = 0x800F4D6C;
            }
            0x800F4D64 => {
                cyc += 2;
                p.r[31] = 0x800F4D6C;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x800F4D6C => {
                cyc += 2;
                p.r[31] = 0x800F4D74;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x800F4D74 => {
                cyc += 2;
                p.r[31] = 0x800F4D7C;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x800F4D7C => {
                cyc += 3;
                p.r[4] = 0x00000039;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                cur_pc = 0x800F4D88;
            }
            0x800F4D88 => {
                cyc += 2;
                p.r[31] = 0x800F4D90;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x800F4D90 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000006)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F4F0C; return; }
                cur_pc = 0x800F4DA0;
            }
            0x800F4DA0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[18];
                cur_pc = if b_taken { 0x800F4DD8 } else { 0x800F4DB0 };
            }
            0x800F4DB0 => {
                cyc += 8;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000E)) as u32;
                p.r[5] = p.r[22];
                p.r[6] = p.r[19];
                p.r[7] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800F4DD0;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800F59A4; return;
            }
            0x800F4DD0 => {
                cyc += 2;
                cur_pc = 0x800F4DE0;
            }
            0x800F4DD8 => {
                cyc += 2;
                p.r[31] = 0x800F4DE0;
                p.r[5] = p.r[21] & 0xFF;
                p.cycles = cyc; p.pc = 0x800F5498; return;
            }
            0x800F4DE0 => {
                cyc += 2;
                p.r[31] = 0x800F4DE8;
                p.cycles = cyc; p.pc = 0x80115224; return;
            }
            0x800F4DE8 => {
                cyc += 4;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = if (p.r[2] as i32) < -681 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x800F4E4C; return; }
                cur_pc = 0x800F4DF8;
            }
            0x800F4DF8 => {
                cyc += 2;
                p.r[31] = 0x800F4E00;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f4e00(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F4E00 => {
                cyc += 10;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r[2] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[5] = p.r[5].wrapping_sub(p.r[3]);
                p.r[31] = 0x800F4E28;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800F4E28 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[2] = if (p.r[2] as i32) < -682 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0xFFFFFD56;
                cur_pc = if b_taken { 0x800F4E40 } else { 0x800F4E3C };
            }
            0x800F4E3C => {
                cyc += 1;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                cur_pc = 0x800F4E40;
            }
            0x800F4E40 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[31] = 0x800F4E4C;
                p.r[16] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8011526C; return;
            }
            0x800F4E4C => {
                cyc += 2;
                p.r[31] = 0x800F4E54;
                p.cycles = cyc; p.pc = 0x80115218; return;
            }
            0x800F4E54 => {
                cyc += 4;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = if (p.r[2] as i32) < 910 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[3] = 0x00000001;
                cur_pc = if b_taken { 0x800F4EBC } else { 0x800F4E64 };
            }
            0x800F4E64 => {
                cyc += 2;
                p.r[31] = 0x800F4E6C;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800F4E6C => {
                cyc += 10;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r[2] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 3;
                p.r[5] = p.r[5].wrapping_add(p.r[3]);
                p.r[31] = 0x800F4E94;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800F4E94 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[2] = if (p.r[2] as i32) < 911 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x0000038E;
                cur_pc = if b_taken { 0x800F4EAC } else { 0x800F4EA8 };
            }
            0x800F4EA8 => {
                cyc += 1;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                cur_pc = 0x800F4EAC;
            }
            0x800F4EAC => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[31] = 0x800F4EB8;
                p.cycles = cyc; p.pc = 0x80115230; return;
            }
            0x800F4EB8 => {
                cyc += 1;
                p.r[3] = 0x00000000;
                cur_pc = 0x800F4EBC;
            }
            0x800F4EBC => {
                cyc += 3;
                p.r[2] = p.r[16] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] & 0xFF;
                if b_taken { p.cycles = cyc; p.pc = 0x800F546C; return; }
                cur_pc = 0x800F4EC8;
            }
            0x800F4EC8 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F546C; return; }
                cur_pc = 0x800F4ED0;
            }
            0x800F4ED0 => {
                cyc += 5;
                p.w8(p.r[17].wrapping_add(0x00000006), 0u32 as u8);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800F4EFC } else { 0x800F4EE4 };
            }
            0x800F4EE4 => {
                cyc += 6;
                p.w8(p.r[17].wrapping_add(0x00000008), p.r[2] as u8);
                p.w8(p.r[17].wrapping_add(0x00000003), p.r[2] as u8);
                p.w8(p.r[17].wrapping_add(0x00000009), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x0000000A), 0u32 as u8);
                p.cycles = cyc; p.pc = 0x800F546C; return;
            }
            0x800F4EFC => {
                cyc += 4;
                p.w8(p.r[17].wrapping_add(0x00000008), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000009), p.r[2] as u8);
                p.cycles = cyc; p.pc = 0x800F546C; return;
            }
            0x800F4F0C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000008)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F5338; return; }
                cur_pc = 0x800F4F1C;
            }
            0x800F4F1C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000003)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F500C; return; }
                cur_pc = 0x800F4F2C;
            }
            0x800F4F2C => {
                cyc += 2;
                p.r[31] = 0x800F4F34;
                p.cycles = cyc; p.pc = 0x80115218; return;
            }
            0x800F4F34 => {
                cyc += 4;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = if (p.r[2] as i32) < 569 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F4F6C } else { 0x800F4F44 };
            }
            0x800F4F44 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F4F6C } else { 0x800F4F54 };
            }
            0x800F4F54 => {
                cyc += 6;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000E)) as u32;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000001;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800F4F6C;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800F4A58; return;
            }
            0x800F4F6C => {
                cyc += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[2] = if (p.r[2] as i32) < 114 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.cycles = cyc; p.pc = if b_taken { 0x800F5000 } else { 0x800F4F80 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f4f80(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F4F80 => {
                cyc += 2;
                p.r[31] = 0x800F4F88;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800F4F88 => {
                cyc += 10;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r[2] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 1;
                p.r[5] = p.r[5].wrapping_sub(p.r[3]);
                p.r[31] = 0x800F4FB0;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800F4FB0 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[2] = if (p.r[2] as i32) < 113 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000071;
                cur_pc = if b_taken { 0x800F4FC8 } else { 0x800F4FC4 };
            }
            0x800F4FC4 => {
                cyc += 1;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                cur_pc = 0x800F4FC8;
            }
            0x800F4FC8 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[31] = 0x800F4FD4;
                p.cycles = cyc; p.pc = 0x80115230; return;
            }
            0x800F4FD4 => {
                cyc += 9;
                p.r[5] = p.r[22];
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000E)) as u32;
                p.r[6] = p.r[19];
                p.r[7] = 0x00000001;
                p.r[2] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800F4FF8;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800F59A4; return;
            }
            0x800F4FF8 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800F546C; return;
            }
            0x800F5000 => {
                cyc += 3;
                p.w8(p.r[17].wrapping_add(0x00000003), 0u32 as u8);
                p.cycles = cyc; p.pc = 0x800F546C; return;
            }
            0x800F500C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000000A)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F5118 } else { 0x800F501C };
            }
            0x800F501C => {
                cyc += 2;
                p.r[31] = 0x800F5024;
                p.cycles = cyc; p.pc = 0x80115218; return;
            }
            0x800F5024 => {
                cyc += 4;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = if (p.r[2] as i32) < 569 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F505C } else { 0x800F5034 };
            }
            0x800F5034 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F505C } else { 0x800F5044 };
            }
            0x800F5044 => {
                cyc += 6;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000E)) as u32;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000001;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800F505C;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800F4A58; return;
            }
            0x800F505C => {
                cyc += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[2] = if (p.r[2] as i32) < 114 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[22];
                if b_taken { p.cycles = cyc; p.pc = 0x800F546C; return; }
                cur_pc = 0x800F5070;
            }
            0x800F5070 => {
                cyc += 8;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000E)) as u32;
                p.r[6] = p.r[19];
                p.r[7] = 0x00000001;
                p.r[2] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800F5090;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800F59A4; return;
            }
            0x800F5090 => {
                cyc += 2;
                p.r[31] = 0x800F5098;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800F5098 => {
                cyc += 10;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r[2] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 1;
                p.r[5] = p.r[5].wrapping_sub(p.r[3]);
                p.r[31] = 0x800F50C0;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800F50C0 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[2] = if (p.r[2] as i32) < 113 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000071;
                if b_taken { p.cycles = cyc; p.pc = 0x800F5260; return; }
                cur_pc = 0x800F50D4;
            }
            0x800F50D4 => {
                cyc += 12;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0x00000001;
                p.w8(p.r[17].wrapping_add(0x00000008), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000009), p.r[2] as u8);
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000E)) as u32;
                p.r[5] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[6] = 0x00000001;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800F5104;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800F5D20; return;
            }
            0x800F5104 => {
                cyc += 5;
                p.r[2] = 0xFFFFFFFF;
                p.w16(p.r[17].wrapping_add(0x0000000E), p.r[2] as u16);
                p.w8(p.r[17].wrapping_add(0x00000007), 0u32 as u8);
                p.cycles = cyc; p.pc = 0x800F5260; return;
            }
            0x800F5118 => {
                cyc += 2;
                p.r[31] = 0x800F5120;
                p.cycles = cyc; p.pc = 0x80115218; return;
            }
            0x800F5120 => {
                cyc += 4;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = if (p.r[2] as i32) < 569 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F5158; return; }
                cur_pc = 0x800F5130;
            }
            0x800F5130 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F5158; return; }
                cur_pc = 0x800F5140;
            }
            0x800F5140 => {
                cyc += 6;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000E)) as u32;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000001;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800F5158;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800F4A58; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f5158(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F5158 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[2] = if (p.r[2] as i32) < 910 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F5274 } else { 0x800F516C };
            }
            0x800F516C => {
                cyc += 8;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000E)) as u32;
                p.r[5] = p.r[22];
                p.r[6] = p.r[19];
                p.r[7] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800F518C;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800F59A4; return;
            }
            0x800F518C => {
                cyc += 2;
                p.r[31] = 0x800F5194;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800F5194 => {
                cyc += 10;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r[2] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[5] = p.r[5].wrapping_add(p.r[3]);
                p.r[31] = 0x800F51BC;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800F51BC => {
                cyc += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[2] = if (p.r[2] as i32) < 911 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x0000038E;
                cur_pc = if b_taken { 0x800F5260 } else { 0x800F51D0 };
            }
            0x800F51D0 => {
                cyc += 4;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r[21] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x00000002;
                cur_pc = if b_taken { 0x800F51EC } else { 0x800F51E0 };
            }
            0x800F51E0 => {
                cyc += 3;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                cur_pc = 0x800F5230;
            }
            0x800F51EC => {
                cyc += 2;
                p.r[31] = 0x800F51F4;
                p.cycles = cyc; p.pc = 0x800D1C18; return;
            }
            0x800F51F4 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[19].wrapping_add(0x00000020);
                cur_pc = if b_taken { 0x800F520C } else { 0x800F51FC };
            }
            0x800F51FC => {
                cyc += 2;
                p.r[31] = 0x800F5204;
                p.r[4] = p.r[19].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x800D3550; return;
            }
            0x800F5204 => {
                cyc += 2;
                cur_pc = 0x800F5214;
            }
            0x800F520C => {
                cyc += 2;
                p.r[31] = 0x800F5214;
                p.r[5] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x800D3570; return;
            }
            0x800F5214 => {
                cyc += 2;
                p.r[31] = 0x800F521C;
                p.cycles = cyc; p.pc = 0x800D3590; return;
            }
            0x800F521C => {
                cyc += 2;
                p.r[31] = 0x800F5224;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x800D35A0; return;
            }
            0x800F5224 => {
                cyc += 3;
                p.r[4] = 0x00000002;
                p.r[5] = p.r[16];
                p.r[6] = p.r[2];
                cur_pc = 0x800F5230;
            }
            0x800F5230 => {
                cyc += 2;
                p.r[31] = 0x800F5238;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x800F5238 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F5260 } else { 0x800F5248 };
            }
            0x800F5248 => {
                cyc += 6;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000E)) as u32;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000001;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800F5260;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800F4A58; return;
            }
            0x800F5260 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[31] = 0x800F526C;
                p.cycles = cyc; p.pc = 0x80115230; return;
            }
            0x800F526C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800F546C; return;
            }
            0x800F5274 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x0000000B)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F5294 } else { 0x800F5284 };
            }
            0x800F5284 => {
                cyc += 4;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000E)) as u32;
                p.r[5] = p.r[20];
                p.r[6] = 0x00000005;
                cur_pc = 0x800F52A0;
            }
            0x800F5294 => {
                cyc += 3;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000E)) as u32;
                p.r[5] = p.r[20];
                p.r[6] = 0x0000000A;
                cur_pc = 0x800F52A0;
            }
            0x800F52A0 => {
                cyc += 3;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800F52AC;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800F4B74; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f52ac(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F52AC => {
                cyc += 10;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000C)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w16(p.r[17].wrapping_add(0x0000000C), p.r[2] as u16);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000C)) as u32;
                p.r[2] = p.r16(p.r[17].wrapping_add(0x0000000C)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800F532C } else { 0x800F52D4 };
            }
            0x800F52D4 => {
                cyc += 11;
                p.r[16] = 0x00000001;
                p.w8(p.r[17].wrapping_add(0x00000008), 0u32 as u8);
                p.w8(p.r[17].wrapping_add(0x00000009), p.r[16] as u8);
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000E)) as u32;
                p.r[5] = p.r32(p.r[19].wrapping_add(0x00000034));
                p.r[6] = 0x00000000;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = p.r[5] << 16;
                p.r[31] = 0x800F5300;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800F5D20; return;
            }
            0x800F5300 => {
                cyc += 5;
                p.r[2] = 0xFFFFFFFF;
                p.w16(p.r[17].wrapping_add(0x0000000E), p.r[2] as u16);
                p.w8(p.r[17].wrapping_add(0x00000007), 0u32 as u8);
                p.r[31] = 0x800F5314;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x800F5314 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F546C; return; }
                cur_pc = 0x800F5320;
            }
            0x800F5320 => {
                cyc += 3;
                p.w8(p.r[17].wrapping_add(0x0000000A), p.r[16] as u8);
                p.cycles = cyc; p.pc = 0x800F546C; return;
            }
            0x800F532C => {
                cyc += 3;
                p.w8(p.r[17].wrapping_add(0x00000003), p.r[2] as u8);
                p.cycles = cyc; p.pc = 0x800F546C; return;
            }
            0x800F5338 => {
                cyc += 2;
                p.r[31] = 0x800F5340;
                p.cycles = cyc; p.pc = 0x80115224; return;
            }
            0x800F5340 => {
                cyc += 4;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = if (p.r[2] as i32) < 739 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F5390 } else { 0x800F5350 };
            }
            0x800F5350 => {
                cyc += 2;
                p.r[31] = 0x800F5358;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800F5358 => {
                cyc += 11;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[2] = p.r[3] << 4;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[5] = p.r[5].wrapping_add(p.r[2]);
                p.r[31] = 0x800F5384;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800F5384 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[31] = 0x800F5390;
                p.cycles = cyc; p.pc = 0x8011526C; return;
            }
            0x800F5390 => {
                cyc += 2;
                p.r[31] = 0x800F5398;
                p.cycles = cyc; p.pc = 0x80115218; return;
            }
            0x800F5398 => {
                cyc += 4;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = if (p.r[2] as i32) < 569 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F53D0 } else { 0x800F53A8 };
            }
            0x800F53A8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F53D0 } else { 0x800F53B8 };
            }
            0x800F53B8 => {
                cyc += 6;
                p.r[4] = p.r16(p.r[17].wrapping_add(0x0000000E)) as u32;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000001;
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x800F53D0;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x800F4A58; return;
            }
            0x800F53D0 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[2] = if (p.r[2] as i32) < -112 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x800F5420 } else { 0x800F53E4 };
            }
            0x800F53E4 => {
                cyc += 2;
                p.r[31] = 0x800F53EC;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800F53EC => {
                cyc += 10;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r[2] << 4;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 1;
                p.r[5] = p.r[5].wrapping_sub(p.r[3]);
                p.r[31] = 0x800F5414;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[5]);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800F5414 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[31] = 0x800F5420;
                p.cycles = cyc; p.pc = 0x80115230; return;
            }
            0x800F5420 => {
                cyc += 2;
                p.r[31] = 0x800F5428;
                p.cycles = cyc; p.pc = 0x80115224; return;
            }
            0x800F5428 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 739 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F546C; return; }
                cur_pc = 0x800F5434;
            }
            0x800F5434 => {
                cyc += 2;
                p.r[31] = 0x800F543C;
                p.cycles = cyc; p.pc = 0x80115218; return;
            }
            0x800F543C => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < -112 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0x000002E3;
                if b_taken { p.cycles = cyc; p.pc = 0x800F546C; return; }
                cur_pc = 0x800F5448;
            }
            0x800F5448 => {
                cyc += 3;
                p.r[2] = 0x000002E3;
                p.r[31] = 0x800F5454;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.cycles = cyc; p.pc = 0x8011526C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f5454(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F5454 => {
                cyc += 4;
                p.r[4] = 0xFFFFFF8F;
                p.r[2] = 0xFFFFFF8F;
                p.r[31] = 0x800F5464;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.cycles = cyc; p.pc = 0x80115230; return;
            }
            0x800F5464 => {
                cyc += 2;
                p.w8(p.r[17].wrapping_add(0x00000002), 0u32 as u8);
                p.w8(p.r[17], 0u32 as u8);
                cur_pc = 0x800F546C;
            }
            0x800F546C => {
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
            0x800F5498 => {
                cyc += 17;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF78);
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[18]);
                p.r[18] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000074), p.r[21]);
                p.r[21] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x0000007C), p.r[23]);
                p.r[23] = p.r[5];
                p.r[2] = p.r[23] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000084), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000080), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000078), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000006C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[16]);
                let b_taken = p.r[2] == 0u32;
                p.w8(p.r[29].wrapping_add(0x00000040), 0u32 as u8);
                cur_pc = if b_taken { 0x800F54F0 } else { 0x800F54DC };
            }
            0x800F54DC => {
                cyc += 5;
                p.r[19] = p.r32(p.r[4].wrapping_add(0x00000810));
                p.r[2] = p.r16(p.r[4]) as u32;
                p.r[8] = p.r[4].wrapping_add(0x0000014C);
                p.r[17] = p.r[4].wrapping_add(0x000006DC);
                cur_pc = 0x800F5500;
            }
            0x800F54F0 => {
                cyc += 4;
                p.r[19] = p.r32(p.r[4].wrapping_add(0x00000850));
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000004)) as u32;
                p.r[8] = p.r[4].wrapping_add(0x000004FC);
                p.r[17] = p.r[4].wrapping_add(0x0000071C);
                cur_pc = 0x800F5500;
            }
            0x800F5500 => {
                cyc += 16;
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[8]);
                p.r[2] = p.r[2] << 16;
                p.r[22] = ((p.r[2] as i32) >> 16) as u32;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[16] = p.r[17].wrapping_add(0x00000050);
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[2] = p.r16(p.r[8].wrapping_add(0x0000004E)) as u32;
                p.r[4] = p.r[16];
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = p.r[29].wrapping_add(0x00000020);
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000078);
                p.r[31] = 0x800F5540;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x800F5540 => {
                cyc += 11;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000048));
                                p.r[2] = p.r16(p.r[8].wrapping_add(0x0000004E)) as u32;
                p.r[4] = p.r[16];
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = p.r[29].wrapping_add(0x00000030);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0x0000003C);
                p.r[31] = 0x800F556C;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x800F556C => {
                cyc += 32;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000028));
                p.r[16] = 0x00000000;
                p.r[17] = 0x00007FFF;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[31] = 0x800F55EC;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[2]);
                p.cycles = cyc; p.pc = 0x8011CEDC; return;
            }
            0x800F55EC => {
                cyc += 2;
                p.r[31] = 0x800F55F4;
                p.r[20] = p.r[2];
                p.cycles = cyc; p.pc = 0x8011D0E0; return;
            }
            0x800F55F4 => {
                cyc += 2;
                let b_taken = (p.r[20] as i32) <= 0;
                p.r[30] = p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800F56F0; return; }
                cur_pc = 0x800F55FC;
            }
            0x800F55FC => {
                cyc += 2;
                let b_taken = p.r[16] != p.r[22];
                p.r[2] = p.r[23] & 0xFF;
                cur_pc = if b_taken { 0x800F560C } else { 0x800F5604 };
            }
            0x800F5604 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F56E0; return; }
                cur_pc = 0x800F560C;
            }
            0x800F560C => {
                cyc += 2;
                p.r[31] = 0x800F5614;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x800F5614 => {
                cyc += 10;
                p.r[7] = p.r[2];
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000006FC));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x00000700));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x00000704));
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000024));
                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x800F5640 } else { 0x800F563C };
            }
            0x800F563C => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x800F5640;
            }
            0x800F5640 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800F5650 } else { 0x800F564C };
            }
            0x800F564C => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800F5650;
            }
            0x800F5650 => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800F5660 } else { 0x800F565C };
            }
            0x800F565C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800F5660;
            }
            0x800F5660 => {
                cyc += 5;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[2] = if (p.r[4] as i32) < (p.r[17] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F567C } else { 0x800F5674 };
            }
            0x800F5674 => {
                cyc += 2;
                p.r[21] = p.r[16];
                p.r[17] = p.r[4];
                cur_pc = 0x800F567C;
            }
            0x800F567C => {
                cyc += 9;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[2] = p.r32(p.r[7].wrapping_add(0x000006FC));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x00000700));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x00000704));
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000034));
                let b_taken = (p.r[4] as i32) >= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x800F56A4; return; }
                cur_pc = 0x800F56A0;
            }
            0x800F56A0 => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.cycles = cyc; p.pc = 0x800F56A4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f56a4(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F56A4 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800F56B4 } else { 0x800F56B0 };
            }
            0x800F56B0 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800F56B4;
            }
            0x800F56B4 => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800F56C4 } else { 0x800F56C0 };
            }
            0x800F56C0 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800F56C4;
            }
            0x800F56C4 => {
                cyc += 5;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[2] = if (p.r[4] as i32) < (p.r[17] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F56E0 } else { 0x800F56D8 };
            }
            0x800F56D8 => {
                cyc += 2;
                p.r[21] = p.r[16];
                p.r[17] = p.r[4];
                cur_pc = 0x800F56E0;
            }
            0x800F56E0 => {
                cyc += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[20] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F55FC; return; }
                cur_pc = 0x800F56F0;
            }
            0x800F56F0 => {
                cyc += 3;
                p.r[2] = if (p.r[17] as i32) < 160 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[18] & 0xFF;
                cur_pc = if b_taken { 0x800F57AC } else { 0x800F56FC };
            }
            0x800F56FC => {
                cyc += 3;
                p.r[18] = 0x00000001;
                p.r[31] = 0x800F5708;
                p.r[4] = p.r[21];
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x800F5708 => {
                cyc += 17;
                p.r[7] = p.r[2];
                p.r[2] = 0x0000003C;
                p.w8(p.r[7].wrapping_add(0x000000A9), p.r[18] as u8);
                p.w16(p.r[7].wrapping_add(0x00000166), p.r[2] as u16);
                p.w16(p.r[7].wrapping_add(0x000006E6), 0u32 as u16);
                p.w8(p.r[7].wrapping_add(0x000000B9), p.r[18] as u8);
                p.w8(p.r[7].wrapping_add(0x000000B1), p.r[18] as u8);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[2] = p.r16(p.r[7].wrapping_add(0x000001C6)) as u32;
                p.r[3] = p.r16(p.r[8].wrapping_add(0x0000007A)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F5790 } else { 0x800F574C };
            }
            0x800F574C => {
                cyc += 4;
                p.w8(p.r[19].wrapping_add(0x00000007), p.r[18] as u8);
                p.r[2] = if (p.r[17] as i32) < 64 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000003;
                cur_pc = if b_taken { 0x800F5768 } else { 0x800F575C };
            }
            0x800F575C => {
                cyc += 3;
                p.w16(p.r[19].wrapping_add(0x0000000C), p.r[2] as u16);
                cur_pc = 0x800F579C;
            }
            0x800F5768 => {
                cyc += 3;
                p.r[2] = if (p.r[17] as i32) < 136 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000002;
                cur_pc = if b_taken { 0x800F5780 } else { 0x800F5774 };
            }
            0x800F5774 => {
                cyc += 3;
                p.w16(p.r[19].wrapping_add(0x0000000C), p.r[2] as u16);
                cur_pc = 0x800F579C;
            }
            0x800F5780 => {
                cyc += 4;
                p.r[2] = 0x00000001;
                p.w16(p.r[19].wrapping_add(0x0000000C), p.r[2] as u16);
                cur_pc = 0x800F579C;
            }
            0x800F5790 => {
                cyc += 3;
                p.r[8] = 0x00000001;
                p.w8(p.r[29].wrapping_add(0x00000040), p.r[8] as u8);
                p.w16(p.r[19].wrapping_add(0x0000000C), 0u32 as u16);
                cur_pc = 0x800F579C;
            }
            0x800F579C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000090));
                                p.w16(p.r[19].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = p.r[18] & 0xFF;
                cur_pc = 0x800F57AC;
            }
            0x800F57AC => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F5964; return; }
                cur_pc = 0x800F57B4;
            }
            0x800F57B4 => {
                cyc += 2;
                let b_taken = (p.r[30] as i32) <= 0;
                p.r[16] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x800F58B0; return; }
                cur_pc = 0x800F57BC;
            }
            0x800F57BC => {
                cyc += 2;
                let b_taken = p.r[16] != p.r[22];
                p.r[2] = p.r[23] & 0xFF;
                cur_pc = if b_taken { 0x800F57CC } else { 0x800F57C4 };
            }
            0x800F57C4 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F58A0; return; }
                cur_pc = 0x800F57CC;
            }
            0x800F57CC => {
                cyc += 2;
                p.r[31] = 0x800F57D4;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x8011D0EC; return;
            }
            0x800F57D4 => {
                cyc += 10;
                p.r[7] = p.r[2];
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[2] = p.r32(p.r[7].wrapping_add(0x0000073C));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x00000740));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x00000744));
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000024));
                let b_taken = (p.r[4] as i32) >= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x800F5800; return; }
                cur_pc = 0x800F57FC;
            }
            0x800F57FC => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                p.cycles = cyc; p.pc = 0x800F5800; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f5800(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F5800 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800F5810 } else { 0x800F580C };
            }
            0x800F580C => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800F5810;
            }
            0x800F5810 => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800F5820 } else { 0x800F581C };
            }
            0x800F581C => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800F5820;
            }
            0x800F5820 => {
                cyc += 5;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[2] = if (p.r[4] as i32) < (p.r[17] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F583C } else { 0x800F5834 };
            }
            0x800F5834 => {
                cyc += 2;
                p.r[21] = p.r[16];
                p.r[17] = p.r[4];
                cur_pc = 0x800F583C;
            }
            0x800F583C => {
                cyc += 9;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[2] = p.r32(p.r[7].wrapping_add(0x0000073C));
                p.r[5] = p.r32(p.r[7].wrapping_add(0x00000740));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[6] = p.r32(p.r[7].wrapping_add(0x00000744));
                p.r[4] = p.r[4].wrapping_sub(p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000034));
                let b_taken = (p.r[4] as i32) >= 0;
                cur_pc = if b_taken { 0x800F5864 } else { 0x800F5860 };
            }
            0x800F5860 => {
                cyc += 1;
                p.r[4] = 0u32.wrapping_sub(p.r[4]);
                cur_pc = 0x800F5864;
            }
            0x800F5864 => {
                cyc += 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800F5874 } else { 0x800F5870 };
            }
            0x800F5870 => {
                cyc += 1;
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                cur_pc = 0x800F5874;
            }
            0x800F5874 => {
                cyc += 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[5]);
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800F5884 } else { 0x800F5880 };
            }
            0x800F5880 => {
                cyc += 1;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                cur_pc = 0x800F5884;
            }
            0x800F5884 => {
                cyc += 5;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[2] = if (p.r[4] as i32) < (p.r[17] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F58A0 } else { 0x800F5898 };
            }
            0x800F5898 => {
                cyc += 2;
                p.r[21] = p.r[16];
                p.r[17] = p.r[4];
                cur_pc = 0x800F58A0;
            }
            0x800F58A0 => {
                cyc += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[30] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F57BC; return; }
                cur_pc = 0x800F58B0;
            }
            0x800F58B0 => {
                cyc += 3;
                p.r[2] = if (p.r[17] as i32) < 160 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[18] = 0x00000001;
                if b_taken { p.cycles = cyc; p.pc = 0x800F5964; return; }
                cur_pc = 0x800F58BC;
            }
            0x800F58BC => {
                cyc += 2;
                p.r[31] = 0x800F58C4;
                p.r[4] = p.r[21];
                p.cycles = cyc; p.pc = 0x8011D0EC; return;
            }
            0x800F58C4 => {
                cyc += 17;
                p.r[7] = p.r[2];
                p.r[2] = 0x0000003C;
                p.w8(p.r[7].wrapping_add(0x00000079), p.r[18] as u8);
                p.w16(p.r[7].wrapping_add(0x00000516), p.r[2] as u16);
                p.w16(p.r[7].wrapping_add(0x00000726), 0u32 as u16);
                p.w8(p.r[7].wrapping_add(0x00000089), p.r[18] as u8);
                p.w8(p.r[7].wrapping_add(0x00000081), p.r[18] as u8);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[2] = p.r16(p.r[7].wrapping_add(0x00000576)) as u32;
                p.r[3] = p.r16(p.r[8].wrapping_add(0x0000007A)) as u32;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F594C } else { 0x800F5908 };
            }
            0x800F5908 => {
                cyc += 4;
                p.w8(p.r[19].wrapping_add(0x00000007), p.r[18] as u8);
                p.r[2] = if (p.r[17] as i32) < 64 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000003;
                cur_pc = if b_taken { 0x800F5924 } else { 0x800F5918 };
            }
            0x800F5918 => {
                cyc += 3;
                p.w16(p.r[19].wrapping_add(0x0000000C), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x800F5958; return;
            }
            0x800F5924 => {
                cyc += 3;
                p.r[2] = if (p.r[17] as i32) < 136 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000002;
                cur_pc = if b_taken { 0x800F593C } else { 0x800F5930 };
            }
            0x800F5930 => {
                cyc += 3;
                p.w16(p.r[19].wrapping_add(0x0000000C), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x800F5958; return;
            }
            0x800F593C => {
                cyc += 4;
                p.r[2] = 0x00000001;
                p.w16(p.r[19].wrapping_add(0x0000000C), p.r[2] as u16);
                p.cycles = cyc; p.pc = 0x800F5958; return;
            }
            0x800F594C => {
                cyc += 3;
                p.r[8] = 0x00000001;
                p.w8(p.r[29].wrapping_add(0x00000040), p.r[8] as u8);
                p.w16(p.r[19].wrapping_add(0x0000000C), 0u32 as u16);
                p.cycles = cyc; p.pc = 0x800F5958; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f5958(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F5958 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000030));
                                p.w16(p.r[19].wrapping_add(0x0000000E), p.r[2] as u16);
                cur_pc = 0x800F5964;
            }
            0x800F5964 => {
                cyc += 16;
                p.r[8] = p.r8(p.r[29].wrapping_add(0x00000040)) as u32;
                                p.r[2] = p.r[8];
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000084));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x00000080));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x0000007C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000078));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000074));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000070));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000006C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000064));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[29] = p.r[29].wrapping_add(0x00000088);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800F59A4 => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFA0);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[21]);
                p.r[21] = p.r8(p.r[29].wrapping_add(0x00000070)) as u32;
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[20]);
                p.r[20] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[17]);
                p.r[17] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[19]);
                p.r[19] = p.r[7];
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[18]);
                p.r[31] = 0x800F59D8;
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[16]);
                p.cycles = cyc; p.pc = 0x8011D15C; return;
            }
            0x800F59D8 => {
                cyc += 4;
                p.r[4] = p.r[2];
                p.r[5] = p.r[29].wrapping_add(0x00000030);
                p.r[31] = 0x800F59E8;
                p.r[6] = p.r[29].wrapping_add(0x00000034);
                p.cycles = cyc; p.pc = 0x8011D1CC; return;
            }
            0x800F59E8 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F5CF8; return; }
                cur_pc = 0x800F59F4;
            }
            0x800F59F4 => {
                cyc += 10;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[2] = p.r16(p.r[20].wrapping_add(0x0000004E)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000078);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r[19] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17].wrapping_add(0x00000050);
                cur_pc = if b_taken { 0x800F5A94 } else { 0x800F5A1C };
            }
            0x800F5A1C => {
                cyc += 2;
                p.r[31] = 0x800F5A24;
                p.cycles = cyc; p.pc = 0x80115218; return;
            }
            0x800F5A24 => {
                cyc += 3;
                p.r[3] = 0x0000038E;
                let b_taken = p.r[21] == 0u32;
                p.r[16] = p.r[3].wrapping_sub(p.r[2]);
                cur_pc = if b_taken { 0x800F5A60 } else { 0x800F5A30 };
            }
            0x800F5A30 => {
                cyc += 2;
                p.r[31] = 0x800F5A38;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x800F5A38 => {
                cyc += 5;
                p.r[3] = p.r[2] << 4;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 3;
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800F5A50 } else { 0x800F5A4C };
            }
            0x800F5A4C => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                cur_pc = 0x800F5A50;
            }
            0x800F5A50 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                cur_pc = 0x800F5A8C;
            }
            0x800F5A60 => {
                cyc += 2;
                p.r[31] = 0x800F5A68;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x800F5A68 => {
                cyc += 5;
                p.r[3] = p.r[2] << 4;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 3;
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800F5A80 } else { 0x800F5A7C };
            }
            0x800F5A7C => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                cur_pc = 0x800F5A80;
            }
            0x800F5A80 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[3] = ((p.r[3] as i32) >> 12) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                cur_pc = 0x800F5A8C;
            }
            0x800F5A8C => {
                cyc += 2;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[4] = p.r[17].wrapping_add(0x00000050);
                cur_pc = 0x800F5A94;
            }
            0x800F5A94 => {
                cyc += 4;
                p.r[5] = p.r[29].wrapping_add(0x00000010);
                p.r[6] = p.r[29].wrapping_add(0x00000020);
                p.r[31] = 0x800F5AA4;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.cycles = cyc; p.pc = 0x80154118; return;
            }
            0x800F5AA4 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000030)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F5AD4 } else { 0x800F5AB4 };
            }
            0x800F5AB4 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[31] = 0x800F5AC0;
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x800F5AC0 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[31] = 0x800F5ACC;
                p.r[16] = p.r[2].wrapping_add(0x000006DC);
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x800F5ACC => {
                cyc += 2;
                p.r[18] = p.r[2].wrapping_add(0x000005A4);
                p.cycles = cyc; p.pc = 0x800F5AF0; return;
            }
            0x800F5AD4 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[31] = 0x800F5AE0;
                p.cycles = cyc; p.pc = 0x8011D0EC; return;
            }
            0x800F5AE0 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000034));
                p.r[31] = 0x800F5AEC;
                p.r[16] = p.r[2].wrapping_add(0x0000071C);
                p.cycles = cyc; p.pc = 0x8011D0EC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f5aec(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F5AEC => {
                cyc += 1;
                p.r[18] = p.r[2].wrapping_add(0x000005E4);
                cur_pc = 0x800F5AF0;
            }
            0x800F5AF0 => {
                cyc += 3;
                p.r[2] = p.r[19] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F5B64 } else { 0x800F5AFC };
            }
            0x800F5AFC => {
                cyc += 2;
                let b_taken = p.r[21] == 0u32;
                cur_pc = if b_taken { 0x800F5B34 } else { 0x800F5B04 };
            }
            0x800F5B04 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000020));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.r[6] = 0x00000028;
                p.r[31] = 0x800F5B1C;
                p.r[5] = p.r[2].wrapping_add(p.r[5]);
                p.cycles = cyc; p.pc = 0x80156C70; return;
            }
            0x800F5B1C => {
                cyc += 6;
                p.w32(p.r[16].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000024));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[6] = 0x00000028;
                cur_pc = 0x800F5B90;
            }
            0x800F5B34 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000020));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.r[6] = 0x00000028;
                p.r[31] = 0x800F5B4C;
                p.r[5] = p.r[2].wrapping_add(p.r[5]);
                p.cycles = cyc; p.pc = 0x80156C70; return;
            }
            0x800F5B4C => {
                cyc += 6;
                p.w32(p.r[16].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000024));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[6] = 0x00000028;
                cur_pc = 0x800F5B90;
            }
            0x800F5B64 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000020));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000020));
                p.r[6] = 0x00000046;
                p.r[31] = 0x800F5B7C;
                p.r[5] = p.r[2].wrapping_add(p.r[5]);
                p.cycles = cyc; p.pc = 0x80156C70; return;
            }
            0x800F5B7C => {
                cyc += 5;
                p.w32(p.r[16].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000024));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000024));
                p.r[6] = 0x00000046;
                cur_pc = 0x800F5B90;
            }
            0x800F5B90 => {
                cyc += 2;
                p.r[31] = 0x800F5B98;
                p.r[5] = p.r[2].wrapping_add(p.r[5]);
                p.cycles = cyc; p.pc = 0x80156C70; return;
            }
            0x800F5B98 => {
                cyc += 7;
                p.w32(p.r[16].wrapping_add(0x00000024), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[4] = p.r[29].wrapping_add(0x00000038);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x800F5BB4;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[2]);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800F5BB4 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000038));
                                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800F5BD0 } else { 0x800F5BC4 };
            }
            0x800F5BC4 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[2] = p.r[2].wrapping_add(0xFFFFFC00);
                cur_pc = 0x800F5BDC;
            }
            0x800F5BD0 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000034));
                                p.r[2] = p.r[2].wrapping_add(0x00000400);
                cur_pc = 0x800F5BDC;
            }
            0x800F5BDC => {
                cyc += 3;
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[2]);
                p.r[31] = 0x800F5BE8;
                p.r[4] = p.r[29].wrapping_add(0x0000003C);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800F5BE8 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[31] = 0x800F5BF8;
                p.r[6] = 0x00000050;
                p.cycles = cyc; p.pc = 0x80156B8C; return;
            }
            0x800F5BF8 => {
                cyc += 4;
                p.w32(p.r[16].wrapping_add(0x00000034), p.r[2]);
                p.r[2] = p.r[19] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F5CF8; return; }
                cur_pc = 0x800F5C08;
            }
            0x800F5C08 => {
                cyc += 2;
                p.r[31] = 0x800F5C10;
                p.cycles = cyc; p.pc = 0x80115218; return;
            }
            0x800F5C10 => {
                cyc += 4;
                p.r[3] = 0x0000038E;
                p.r[16] = p.r[3].wrapping_sub(p.r[2]);
                p.r[31] = 0x800F5C20;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x800F5C20 => {
                cyc += 5;
                p.r[3] = p.r[2] << 4;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 3;
                let b_taken = (p.r[3] as i32) >= 0;
                cur_pc = if b_taken { 0x800F5C38 } else { 0x800F5C34 };
            }
            0x800F5C34 => {
                cyc += 1;
                p.r[3] = p.r[3].wrapping_add(0x00000FFF);
                cur_pc = 0x800F5C38;
            }
            0x800F5C38 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000038));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.r[17] = ((p.r[3] as i32) >> 12) as u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F5CA4; return; }
                cur_pc = 0x800F5C48;
            }
            0x800F5C48 => {
                cyc += 5;
                p.r[4] = p.r[16];
                p.w16(p.r[18].wrapping_add(0x00000032), p.r[17] as u16);
                p.w16(p.r[18].wrapping_add(0x000000C2), p.r[17] as u16);
                p.r[31] = 0x800F5C5C;
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x800F5C5C => {
                cyc += 11;
                p.r[3] = p.r16(p.r[20].wrapping_add(0x00000048)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[4] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = p.r[3] >> 31;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[4] = ((p.r[4] as i32) >> 1) as u32;
                p.op_mult(p.r[4], p.r[2]);
                p.r[2] = p.lo;
                let b_taken = (p.r[2] as i32) >= 0;
                p.cycles = cyc; p.pc = if b_taken { 0x800F5C8C } else { 0x800F5C88 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f5c88(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F5C88 => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                cur_pc = 0x800F5C8C;
            }
            0x800F5C8C => {
                cyc += 6;
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.r[17] = p.r[17].wrapping_add(p.r[2]);
                p.w16(p.r[18].wrapping_add(0x0000007A), p.r[17] as u16);
                p.w16(p.r[18].wrapping_add(0x0000010A), p.r[17] as u16);
                cur_pc = 0x800F5CF8;
            }
            0x800F5CA4 => {
                cyc += 5;
                p.r[4] = p.r[16];
                p.w16(p.r[18].wrapping_add(0x0000007A), p.r[17] as u16);
                p.w16(p.r[18].wrapping_add(0x0000010A), p.r[17] as u16);
                p.r[31] = 0x800F5CB8;
                p.cycles = cyc; p.pc = 0x8013F260; return;
            }
            0x800F5CB8 => {
                cyc += 11;
                p.r[3] = p.r16(p.r[20].wrapping_add(0x00000048)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[4] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = p.r[3] >> 31;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[4] = ((p.r[4] as i32) >> 1) as u32;
                p.op_mult(p.r[4], p.r[2]);
                p.r[2] = p.lo;
                let b_taken = (p.r[2] as i32) >= 0;
                cur_pc = if b_taken { 0x800F5CE8 } else { 0x800F5CE4 };
            }
            0x800F5CE4 => {
                cyc += 1;
                p.r[2] = p.r[2].wrapping_add(0x00000FFF);
                cur_pc = 0x800F5CE8;
            }
            0x800F5CE8 => {
                cyc += 4;
                p.r[2] = ((p.r[2] as i32) >> 12) as u32;
                p.r[17] = p.r[17].wrapping_add(p.r[2]);
                p.w16(p.r[18].wrapping_add(0x00000032), p.r[17] as u16);
                p.w16(p.r[18].wrapping_add(0x000000C2), p.r[17] as u16);
                cur_pc = 0x800F5CF8;
            }
            0x800F5CF8 => {
                cyc += 10;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000004C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[29] = p.r[29].wrapping_add(0x00000060);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x800F5D20 => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB0);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[23]);
                p.r[23] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[21]);
                p.r[21] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000034), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.r[31] = 0x800F5D54;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.cycles = cyc; p.pc = 0x8011D15C; return;
            }
            0x800F5D54 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[2];
                if b_taken { p.cycles = cyc; p.pc = 0x800F5FDC; return; }
                cur_pc = 0x800F5D5C;
            }
            0x800F5D5C => {
                cyc += 3;
                p.r[5] = p.r[29].wrapping_add(0x00000018);
                p.r[31] = 0x800F5D68;
                p.r[6] = p.r[29].wrapping_add(0x0000001C);
                p.cycles = cyc; p.pc = 0x8011D1CC; return;
            }
            0x800F5D68 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFF;
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x800F5FDC; return; }
                cur_pc = 0x800F5D74;
            }
            0x800F5D74 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000018)) as u32;
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x800F5DA8 } else { 0x800F5D84 };
            }
            0x800F5D84 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[31] = 0x800F5D90;
                p.cycles = cyc; p.pc = 0x8011CEE8; return;
            }
            0x800F5D90 => {
                cyc += 6;
                p.r[18] = p.r[2].wrapping_add(0x0000009C);
                p.r[20] = p.r[2].wrapping_add(0x000005A4);
                p.r[17] = p.r[2].wrapping_add(0x000006DC);
                p.r[16] = p.r[2].wrapping_add(0x00000234);
                p.r[22] = p.r[2].wrapping_add(0x0000014C);
                cur_pc = 0x800F5DC8;
            }
            0x800F5DA8 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[31] = 0x800F5DB4;
                p.cycles = cyc; p.pc = 0x8011D0EC; return;
            }
            0x800F5DB4 => {
                cyc += 5;
                p.r[18] = p.r[2].wrapping_add(0x0000006C);
                p.r[20] = p.r[2].wrapping_add(0x000005E4);
                p.r[17] = p.r[2].wrapping_add(0x0000071C);
                p.r[16] = p.r[2].wrapping_add(0x000000D8);
                p.r[22] = p.r[2].wrapping_add(0x000004FC);
                cur_pc = 0x800F5DC8;
            }
            0x800F5DC8 => {
                cyc += 6;
                p.r[19] = p.r[2];
                p.r[2] = p.r[21] & 0xFF;
                p.w8(p.r[18].wrapping_add(0x0000001D), 0u32 as u8);
                p.w8(p.r[18].wrapping_add(0x00000015), 0u32 as u8);
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[19];
                cur_pc = if b_taken { 0x800F5EBC } else { 0x800F5DE0 };
            }
            0x800F5DE0 => {
                cyc += 4;
                p.r[5] = p.r8(p.r[29].wrapping_add(0x00000018)) as u32;
                p.r[6] = 0x00000002;
                p.r[31] = 0x800F5DF0;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800E5FFC; return;
            }
            0x800F5DF0 => {
                cyc += 2;
                p.r[31] = 0x800F5DF8;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800F5DF8 => {
                cyc += 31;
                p.r[5] = 0x51EB0000;
                p.r[5] = 0x51EB851F;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[4] = p.r[3] << 3;
                p.r[4] = p.r[4].wrapping_sub(p.r[3]);
                p.r[4] = p.r[4] << 1;
                p.op_mult(p.r[4], p.r[5]);
                p.r[3] = 0x55550000;
                p.r[3] = 0x55555556;
                p.r[4] = ((p.r[4] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = ((p.r[8] as i32) >> 5) as u32;
                p.r[2] = p.r[2].wrapping_sub(p.r[4]);
                p.r[2] = p.r[2] << 5;
                p.op_mult(p.r[2], p.r[3]);
                p.r[4] = p.r[17].wrapping_add(0x00000040);
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[2] = p.r[8].wrapping_sub(p.r[2]);
                p.w16(p.r[17].wrapping_add(0x0000000A), p.r[2] as u16);
                p.r[2] = p.r[23] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000800);
                p.w32(p.r[17].wrapping_add(0x00000040), p.r[2]);
                p.r[31] = 0x800F5E74;
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800F5E74 => {
                cyc += 9;
                p.r[4] = p.r[17];
                p.r[2] = 0x000000B4;
                p.w16(p.r[16].wrapping_add(0x0000000A), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000006), p.r[2] as u16);
                p.r[2] = 0x00000001;
                p.w8(p.r[18].wrapping_add(0x00000019), 0u32 as u8);
                p.w8(p.r[18].wrapping_add(0x00000001), p.r[2] as u8);
                p.r[31] = 0x800F5E98;
                p.cycles = cyc; p.pc = 0x800DFDF0; return;
            }
            0x800F5E98 => {
                cyc += 7;
                p.r[4] = p.r[19];
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000018)) as u32;
                p.r[5] = 0x00000005;
                p.r[6] = 0x00000002;
                p.r[7] = 0x00000002;
                p.r[31] = 0x800F5EB4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = 0x800E4D8C; return;
            }
            0x800F5EB4 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x800F5FCC; return;
            }
            0x800F5EBC => {
                cyc += 4;
                p.r[5] = p.r8(p.r[29].wrapping_add(0x00000018)) as u32;
                p.r[6] = 0x00000001;
                p.r[31] = 0x800F5ECC;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x800E5FFC; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_800f5ecc(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x800F5ECC => {
                cyc += 2;
                p.r[31] = 0x800F5ED4;
                p.cycles = cyc; p.pc = 0x8015531C; return;
            }
            0x800F5ED4 => {
                cyc += 30;
                p.r[4] = 0x51EB0000;
                p.r[4] = 0x51EB851F;
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[2] = p.r[3] << 3;
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[2] = p.r[2] << 1;
                p.op_mult(p.r[2], p.r[4]);
                p.r[4] = p.r[17];
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[3] = ((p.r[8] as i32) >> 5) as u32;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = p.r[3] << 5;
                p.r[2] = p.r[23] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w16(p.r[17].wrapping_add(0x0000000A), p.r[3] as u16);
                p.w32(p.r[17].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = 0x000000B4;
                p.w16(p.r[16].wrapping_add(0x0000000A), 0u32 as u16);
                p.w16(p.r[16].wrapping_add(0x00000006), p.r[2] as u16);
                p.r[16] = 0x00000001;
                p.w8(p.r[18].wrapping_add(0x00000019), 0u32 as u8);
                p.w8(p.r[18].wrapping_add(0x00000001), p.r[16] as u8);
                p.r[31] = 0x800F5F4C;
                p.cycles = cyc; p.pc = 0x800DFDF0; return;
            }
            0x800F5F4C => {
                cyc += 7;
                p.r[4] = p.r[19];
                p.r[2] = p.r8(p.r[29].wrapping_add(0x00000018)) as u32;
                p.r[5] = 0x00000005;
                p.r[6] = 0x00000002;
                p.r[7] = 0x00000002;
                p.r[31] = 0x800F5F68;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = 0x800E4D8C; return;
            }
            0x800F5F68 => {
                cyc += 10;
                p.w8(p.r[18].wrapping_add(0x00000012), p.r[16] as u8);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000040));
                                p.w16(p.r[17].wrapping_add(0x00000002), p.r[2] as u16);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000040));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                p.r[2] = p.r[2].wrapping_sub(p.r[3]);
                p.r[31] = 0x800F5F90;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.cycles = cyc; p.pc = 0x80156ABC; return;
            }
            0x800F5F90 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                                let b_taken = (p.r[2] as i32) >= 0;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x800F5FB0 } else { 0x800F5FA0 };
            }
            0x800F5FA0 => {
                cyc += 4;
                p.w16(p.r[17].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000040));
                p.r[2] = p.r[2].wrapping_add(0x00000400);
                cur_pc = 0x800F5FC4;
            }
            0x800F5FB0 => {
                cyc += 5;
                p.r[2] = 0xFFFFFFFF;
                p.w16(p.r[17].wrapping_add(0x00000012), p.r[2] as u16);
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000040));
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFC00);
                cur_pc = 0x800F5FC4;
            }
            0x800F5FC4 => {
                cyc += 2;
                p.w16(p.r[17].wrapping_add(0x00000004), p.r[2] as u16);
                p.w16(p.r[22].wrapping_add(0x00000020), 0u32 as u16);
                cur_pc = 0x800F5FCC;
            }
            0x800F5FCC => {
                cyc += 4;
                p.w16(p.r[20].wrapping_add(0x00000032), 0u32 as u16);
                p.w16(p.r[20].wrapping_add(0x0000007A), 0u32 as u16);
                p.w16(p.r[20].wrapping_add(0x000000C2), 0u32 as u16);
                p.w16(p.r[20].wrapping_add(0x0000010A), 0u32 as u16);
                cur_pc = 0x800F5FDC;
            }
            0x800F5FDC => {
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
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

