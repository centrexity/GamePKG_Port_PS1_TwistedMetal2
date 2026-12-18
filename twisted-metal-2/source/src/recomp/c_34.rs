// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x801058B0 {
        if v_pc >= 0x80104C00 && v_pc <= 0x80104EBC { f_80104c00(p); return; }
        if v_pc >= 0x80104EC4 && v_pc <= 0x80105024 { f_80104ec4(p); return; }
        if v_pc >= 0x80105034 && v_pc <= 0x8010527C { f_80105034(p); return; }
        if v_pc >= 0x80105284 && v_pc <= 0x801053F0 { f_80105284(p); return; }
        if v_pc >= 0x80105400 && v_pc <= 0x8010552C { f_80105400(p); return; }
        if v_pc >= 0x80105534 && v_pc <= 0x80105680 { f_80105534(p); return; }
        if v_pc >= 0x80105688 && v_pc <= 0x80105794 { f_80105688(p); return; }
        if v_pc >= 0x8010579C && v_pc <= 0x801058A8 { f_8010579c(p); return; }
    } else {
        if v_pc >= 0x801058B0 && v_pc <= 0x801059D0 { f_801058b0(p); return; }
        if v_pc >= 0x801059D8 && v_pc <= 0x80105B70 { f_801059d8(p); return; }
        if v_pc >= 0x80105B78 && v_pc <= 0x80105CC8 { f_80105b78(p); return; }
        if v_pc >= 0x80105CD0 && v_pc <= 0x80105DA4 { f_80105cd0(p); return; }
        if v_pc >= 0x80105DB0 && v_pc <= 0x80105EC0 { f_80105db0(p); return; }
        if v_pc >= 0x80105ECC && v_pc <= 0x801060E0 { f_80105ecc(p); return; }
        if v_pc >= 0x801060EC && v_pc <= 0x80106264 { f_801060ec(p); return; }
        if v_pc >= 0x8010629C && v_pc <= 0x801063A8 { f_8010629c(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_80104c00(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80104C00 => {
                p.cycles += 23;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r16(p.r[20].wrapping_add(0x000000E0)) as u32;
                p.w32(p.r[29].wrapping_add(0x0000003C), 0u32);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[2]);
                p.r[2] = p.r16(p.r[20].wrapping_add(0x00000044)) as u32;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = p.r[23].wrapping_add(0u32);
                p.r[6] = p.r[19].wrapping_add(0u32);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000008);
                p.r[31] = 0x80104C5C;
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[2]);
                p.pc = 0x80154118;
                return;
            }
            0x80104C5C => {
                p.cycles += 28;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.r[8] = 0u32 | 0xA;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000078)) as u32;
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.r[7] = p.r[19].wrapping_add(0u32);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000B00);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[2] = p.r[8] << 16;
                p.r[21] = ((p.r[2] as i32) >> 16) as u32;
                p.r[31] = 0x80104CCC;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.pc = 0x800DA448;
                return;
            }
            0x80104CCC => {
                p.cycles += 18;
                p.r[2] = p.r16(p.r[20].wrapping_add(0x000000D8)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[2]);
                p.r[2] = p.r16(p.r[20].wrapping_add(0x000000DA)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[2]);
                p.r[2] = p.r16(p.r[20].wrapping_add(0x000000DC)) as u32;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = p.r[23].wrapping_add(0u32);
                p.r[6] = p.r[19].wrapping_add(0u32);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[31] = 0x80104D14;
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[2]);
                p.pc = 0x80154118;
                return;
            }
            0x80104D14 => {
                p.cycles += 25;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.r[8] = 0u32 | 0xA;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000B08);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.r[7] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x80104D78;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x800DA448;
                return;
            }
            0x80104D78 => {
                p.cycles += 3;
                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                p.pc = if b_taken { 0x80104D9C } else { 0x80104D84 };
            }
            0x80104D84 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[20].wrapping_add(0x000000D8)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[2]);
                p.pc = 0x80104D9C;
            }
            0x80104D9C => {
                p.cycles += 13;
                p.r[2] = p.r16(p.r[20].wrapping_add(0x000000DA)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[2]);
                p.r[2] = p.r16(p.r[20].wrapping_add(0x000000DC)) as u32;
                p.r[4] = p.r[30].wrapping_add(0u32);
                p.r[5] = p.r[23].wrapping_add(0u32);
                p.r[6] = p.r[19].wrapping_add(0u32);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[31] = 0x80104DD0;
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[2]);
                p.pc = 0x80154118;
                return;
            }
            0x80104DD0 => {
                p.cycles += 25;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.r[8] = 0u32 | 0xA;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000AF8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.r[7] = p.r[19].wrapping_add(0u32);
                p.r[31] = 0x80104E34;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.pc = 0x800DA448;
                return;
            }
            0x80104E34 => {
                p.cycles += 3;
                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                p.pc = if b_taken { 0x80104E50 } else { 0x80104E40 };
            }
            0x80104E40 => {
                p.cycles += 4;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000030));
                                p.r[2] = p.r[2].wrapping_add(0x000000C8);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.pc = 0x80104E50;
            }
            0x80104E50 => {
                p.cycles += 8;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[2] = 0u32 | 0x7;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[4] = p.r32(p.r[8].wrapping_add(0x00000118));
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.r[31] = 0x80104E70;
                p.r[7] = p.r[19].wrapping_add(0u32);
                p.pc = 0x800D9AE0;
                return;
            }
            0x80104E70 => {
                p.cycles += 4;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000080));
                                let b_taken = p.r[8] == 0u32;
                p.r[4] = 0u32 | 0xD;
                p.pc = if b_taken { 0x80104E8C } else { 0x80104E80 };
            }
            0x80104E80 => {
                p.cycles += 3;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x80104EE0;
                return;
            }
            0x80104E8C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000034)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80104F04 } else { 0x80104E9C };
                if b_taken { return; }
            }
            0x80104E9C => {
                p.cycles += 2;
                p.r[31] = 0x80104EA4;
                p.pc = 0x800D1C18;
                return;
            }
            0x80104EA4 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = if b_taken { 0x80104EBC } else { 0x80104EAC };
            }
            0x80104EAC => {
                p.cycles += 2;
                p.r[31] = 0x80104EB4;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x800D3550;
                return;
            }
            0x80104EB4 => {
                p.cycles += 2;
                p.pc = 0x80104EC4;
                return;
            }
            0x80104EBC => {
                p.cycles += 2;
                p.r[31] = 0x80104EC4;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80104ec4(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80104EC4 => {
                p.cycles += 2;
                p.r[31] = 0x80104ECC;
                p.pc = 0x800D3590;
                return;
            }
            0x80104ECC => {
                p.cycles += 2;
                p.r[31] = 0x80104ED4;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x80104ED4 => {
                p.cycles += 1;
                p.r[4] = 0u32 | 0xD;
                p.pc = 0x80104ED8;
            }
            0x80104ED8 => {
                p.cycles += 2;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.pc = 0x80104EE0;
            }
            0x80104EE0 => {
                p.cycles += 2;
                p.r[31] = 0x80104EE8;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x80104EE8 => {
                p.cycles += 2;
                p.pc = 0x80104F04;
            }
            0x80104EF0 => {
                p.cycles += 1;
                p.r[2] = p.r[22] & 0xFF;
                p.pc = 0x80104EF4;
            }
            0x80104EF4 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80104F04 } else { 0x80104EFC };
            }
            0x80104EFC => {
                p.cycles += 2;
                p.r[31] = 0x80104F04;
                p.r[4] = 0u32 | 0x1;
                p.pc = 0x800D392C;
                return;
            }
            0x80104F04 => {
                p.cycles += 5;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000068));
                p.r[2] = p.r[22] & 0xFF;
                p.w8(p.r[8].wrapping_add(0x0000001C), 0u32 as u8);
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80104F30 } else { 0x80104F18 };
            }
            0x80104F18 => {
                p.cycles += 6;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000070));
                                p.r[2] = ((p.r[8] as i32) >> 1) as u32;
                p.w16(p.r[18].wrapping_add(0x00000026), p.r[2] as u16);
                p.pc = 0x80104F3C;
            }
            0x80104F30 => {
                p.cycles += 3;
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000070)) as u32;
                                p.w16(p.r[18].wrapping_add(0x00000026), p.r[8] as u16);
                p.pc = 0x80104F3C;
            }
            0x80104F3C => {
                p.cycles += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x000000AC));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x000000A8));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x000000A4));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x000000A0));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x0000009C));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000098));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000094));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000090));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000008C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000088));
                p.r[29] = p.r[29].wrapping_add(0x000000B0);
                let j_tgt = p.r[31];
                p.pc = j_tgt;
                return;
            }
            0x80104F70 => {
                p.cycles += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF90);
                p.r[3] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[23]);
                p.r[23] = p.r[5].wrapping_add(0u32);
                p.r[2] = p.r[23] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[16]);
                p.pc = if b_taken { 0x80104FE0 } else { 0x80104FA8 };
            }
            0x80104FA8 => {
                p.cycles += 11;
                p.r[16] = p.r[3].wrapping_add(0x0000014C);
                p.r[17] = p.r[3].wrapping_add(0x000006DC);
                p.r[18] = p.r[3].wrapping_add(0x000007C8);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000000)) as u32;
                p.r[4] = p.r16(p.r[3].wrapping_add(0x00000000)) as u32;
                p.r[19] = p.r[3].wrapping_add(0x0000009C);
                p.r[20] = p.r[3].wrapping_add(0x00000114);
                p.r[21] = p.r[2].wrapping_add(0x00000001);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x80104FD4;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011CEE8;
                return;
            }
            0x80104FD4 => {
                p.cycles += 3;
                p.r[22] = p.r32(p.r[2].wrapping_add(0x00000090));
                p.pc = 0x80105010;
            }
            0x80104FE0 => {
                p.cycles += 11;
                p.r[16] = p.r[3].wrapping_add(0x000004FC);
                p.r[17] = p.r[3].wrapping_add(0x0000071C);
                p.r[18] = p.r[3].wrapping_add(0x00000808);
                p.r[2] = p.r16(p.r[3].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r16(p.r[3].wrapping_add(0x00000004)) as u32;
                p.r[19] = p.r[3].wrapping_add(0x0000006C);
                p.r[20] = p.r[3].wrapping_add(0x0000009C);
                p.r[21] = p.r[2].wrapping_add(0x00000032);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x8010500C;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011D0EC;
                return;
            }
            0x8010500C => {
                p.cycles += 1;
                p.r[22] = p.r32(p.r[2].wrapping_add(0x00000030));
                p.pc = 0x80105010;
            }
            0x80105010 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000028)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) > 0;
                p.pc = if b_taken { 0x80105034 } else { 0x80105024 };
                if b_taken { return; }
            }
            0x80105024 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x0000000D)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80105050 } else { 0x80105034 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80105034(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80105034 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000028)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.w16(p.r[18].wrapping_add(0x00000028), p.r[2] as u16);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000028)) as u32;
                p.pc = 0x8010528C;
                return;
            }
            0x80105050 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80105078 } else { 0x80105060 };
            }
            0x80105060 => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x000000D8)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.pc = 0x80105088;
            }
            0x80105078 => {
                p.cycles += 4;
                p.r[2] = p.r16(p.r[16].wrapping_add(0x000000D8)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = 0x80105088;
            }
            0x80105088 => {
                p.cycles += 21;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x000000DA)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[2]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x000000DC)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[2]);
                p.r[4] = p.r[17].wrapping_add(0x00000050);
                p.r[5] = p.r[29].wrapping_add(0x00000038);
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000007)) as u32;
                p.r[16] = p.r[29].wrapping_add(0x00000028);
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.r[19] = 0u32 | 0x1;
                p.r[2] = p.r[19].wrapping_sub(p.r[2]);
                p.w8(p.r[18].wrapping_add(0x00000007), p.r[2] as u8);
                p.r[31] = 0x801050DC;
                p.pc = 0x80154118;
                return;
            }
            0x801050DC => {
                p.cycles += 21;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.r[4] = p.r16(p.r[20].wrapping_add(0x00000034)) as u32;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[31] = 0x80105130;
                p.r[4] = p.r[2].wrapping_sub(p.r[4]);
                p.pc = 0x8013F260;
                return;
            }
            0x80105130 => {
                p.cycles += 7;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[4] = p.r16(p.r[20].wrapping_add(0x00000034)) as u32;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x00000034));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[31] = 0x8010514C;
                p.r[4] = p.r[2].wrapping_sub(p.r[4]);
                p.pc = 0x8013F33C;
                return;
            }
            0x8010514C => {
                p.cycles += 7;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[4] = p.r16(p.r[20].wrapping_add(0x00000030)) as u32;
                p.r[2] = p.r32(p.r[17].wrapping_add(0x0000002C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[31] = 0x80105168;
                p.r[4] = p.r[2].wrapping_sub(p.r[4]);
                p.pc = 0x8013F260;
                return;
            }
            0x80105168 => {
                p.cycles += 6;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000008)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x3;
                p.pc = if b_taken { 0x80105194 } else { 0x80105180 };
            }
            0x80105180 => {
                p.cycles += 5;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r[21] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = 0u32 | 0x4;
                p.pc = 0x801051A4;
            }
            0x80105194 => {
                p.cycles += 4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[19]);
                p.r[4] = p.r[21] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801051A4;
            }
            0x801051A4 => {
                p.cycles += 3;
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.r[31] = 0x801051B0;
                p.r[7] = p.r[16].wrapping_add(0u32);
                p.pc = 0x800D7A4C;
                return;
            }
            0x801051B0 => {
                p.cycles += 4;
                p.r[16] = p.r[29].wrapping_add(0x00000028);
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x801051C0;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801127E0;
                return;
            }
            0x801051C0 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xE0;
                let b_taken = p.r[22] != p.r[2];
                p.r[2] = p.r[23] & 0xFF;
                p.pc = if b_taken { 0x8010527C } else { 0x801051CC };
            }
            0x801051CC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[18].wrapping_add(0x00000007)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17].wrapping_add(0x00000050);
                p.pc = if b_taken { 0x80105278 } else { 0x801051DC };
            }
            0x801051DC => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[5] = p.r[29].wrapping_add(0x00000038);
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000038), 0u32);
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[31] = 0x801051F8;
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[2]);
                p.pc = 0x80154118;
                return;
            }
            0x801051F8 => {
                p.cycles += 29;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000020));
                p.r[9] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[4] = p.r[21] << 16;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[3] = p.r32(p.r[17].wrapping_add(0x00000024));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[5] = 0u32 | 0x4;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.r[10] = p.r32(p.r[17].wrapping_add(0x00000028));
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.r[7] = p.r[16].wrapping_add(0u32);
                p.r[8] = 0u32.wrapping_sub(p.r[8]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[8]);
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[3] = 0u32.wrapping_sub(p.r[3]);
                p.r[9] = p.r[9].wrapping_add(p.r[10]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = 0u32 | 0x3;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[9]);
                p.r[31] = 0x8010526C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x800D7A4C;
                return;
            }
            0x8010526C => {
                p.cycles += 3;
                p.r[4] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80105278;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.pc = 0x801127E0;
                return;
            }
            0x80105278 => {
                p.cycles += 1;
                p.r[2] = p.r[23] & 0xFF;
                p.pc = 0x8010527C;
            }
            0x8010527C => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0u32 | 0x2;
                p.pc = if b_taken { 0x80105288 } else { 0x80105284 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80105284(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80105284 => {
                p.cycles += 1;
                p.r[2] = 0u32 | 0x5;
                p.pc = 0x80105288;
            }
            0x80105288 => {
                p.cycles += 1;
                p.w16(p.r[18].wrapping_add(0x00000028), p.r[2] as u16);
                p.pc = 0x8010528C;
            }
            0x8010528C => {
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
            0x801052BC => {
                p.cycles += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF98);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[19]);
                p.r[19] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[18]);
                p.r[18] = p.r[5].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[20]);
                p.r[20] = p.r[6].wrapping_add(0u32);
                p.r[2] = p.r[20] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[16]);
                p.pc = if b_taken { 0x80105324 } else { 0x801052F8 };
            }
            0x801052F8 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000000)) as u32;
                p.r[4] = p.r16(p.r[19].wrapping_add(0x00000000)) as u32;
                p.r[22] = p.r[19].wrapping_add(0x0000014C);
                p.r[16] = p.r[19].wrapping_add(0x000006DC);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x80105314;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011CB50;
                return;
            }
            0x80105314 => {
                p.cycles += 4;
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000000)) as u32;
                p.r[17] = p.r[19].wrapping_add(0x000007C8);
                p.r[23] = p.r[19].wrapping_add(0x0000009C);
                p.pc = 0x8010534C;
            }
            0x80105324 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r16(p.r[19].wrapping_add(0x00000004)) as u32;
                p.r[22] = p.r[19].wrapping_add(0x000004FC);
                p.r[16] = p.r[19].wrapping_add(0x0000071C);
                p.r[4] = p.r[4] << 16;
                p.r[31] = 0x80105340;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x8011CB70;
                return;
            }
            0x80105340 => {
                p.cycles += 3;
                p.r[3] = p.r16(p.r[19].wrapping_add(0x00000004)) as u32;
                p.r[17] = p.r[19].wrapping_add(0x00000808);
                p.r[23] = p.r[19].wrapping_add(0x0000006C);
                p.pc = 0x8010534C;
            }
            0x8010534C => {
                p.cycles += 18;
                p.r[21] = p.r[2].wrapping_add(0u32);
                p.r[3] = p.r[3] << 16;
                p.r[4] = ((p.r[3] as i32) >> 16) as u32;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000020));
                                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000024));
                                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r16(p.r[22].wrapping_add(0x00000044)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000028));
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3].wrapping_add(0x00000008);
                p.r[2] = 0u32 | 0x4;
                let b_taken = p.r[18] == p.r[2];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[3]);
                p.pc = if b_taken { 0x801055E8 } else { 0x80105394 };
                if b_taken { return; }
            }
            0x80105394 => {
                p.cycles += 3;
                p.r[2] = if (p.r[18] as i32) < 5 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1;
                p.pc = if b_taken { 0x801053B8 } else { 0x801053A0 };
            }
            0x801053A0 => {
                p.cycles += 2;
                let b_taken = p.r[18] == p.r[2];
                p.r[2] = 0u32 | 0x2;
                p.pc = if b_taken { 0x801056C8 } else { 0x801053A8 };
                if b_taken { return; }
            }
            0x801053A8 => {
                p.cycles += 2;
                let b_taken = p.r[18] == p.r[2];
                p.pc = if b_taken { 0x801053F0 } else { 0x801053B0 };
            }
            0x801053B0 => {
                p.cycles += 2;
                p.r[17] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x80105A04;
                return;
            }
            0x801053B8 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x64;
                let b_taken = p.r[18] == p.r[2];
                p.r[2] = if (p.r[18] as i32) < 101 { 1 } else { 0 };
                p.pc = if b_taken { 0x801057C4 } else { 0x801053C4 };
                if b_taken { return; }
            }
            0x801053C4 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x5;
                p.pc = if b_taken { 0x801053DC } else { 0x801053CC };
            }
            0x801053CC => {
                p.cycles += 2;
                let b_taken = p.r[18] == p.r[2];
                p.pc = if b_taken { 0x801054EC } else { 0x801053D4 };
                if b_taken { return; }
            }
            0x801053D4 => {
                p.cycles += 2;
                p.r[17] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x80105A04;
                return;
            }
            0x801053DC => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x66;
                let b_taken = p.r[18] == p.r[2];
                p.pc = if b_taken { 0x801058CC } else { 0x801053E8 };
                if b_taken { return; }
            }
            0x801053E8 => {
                p.cycles += 2;
                p.r[17] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x80105A04;
                return;
            }
            0x801053F0 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[29].wrapping_add(0x00000038);
                p.pc = if b_taken { 0x80105430 } else { 0x80105400 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80105400(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80105400 => {
                p.cycles += 4;
                p.r[6] = p.r[20] & 0xFF;
                p.w8(p.r[17].wrapping_add(0x00000005), 0u32 as u8);
                p.r[31] = 0x80105410;
                p.pc = 0x8010A2AC;
                return;
            }
            0x80105410 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                p.w32(p.r[29].wrapping_add(0x0000002C), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                                p.r[2] = p.r[2].wrapping_add(0x00000800);
                p.r[2] = p.r[2] & 0xFFF;
                p.pc = 0x80105454;
            }
            0x80105430 => {
                p.cycles += 2;
                p.r[31] = 0x80105438;
                p.r[6] = p.r[20] & 0xFF;
                p.pc = 0x80109F94;
                return;
            }
            0x80105438 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.pc = 0x80105454;
            }
            0x80105454 => {
                p.cycles += 9;
                                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = 0u32 | 0xA;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r32(p.r[21].wrapping_add(0x00000118));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[6] = p.r[29].wrapping_add(0x00000028);
                p.r[31] = 0x80105478;
                p.r[7] = p.r[29].wrapping_add(0x00000018);
                p.pc = 0x800DA044;
                return;
            }
            0x80105478 => {
                p.cycles += 5;
                p.r[2] = p.r[2] << 16;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[20] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x8010549C } else { 0x8010548C };
            }
            0x8010548C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000034)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80105A04 } else { 0x8010549C };
                if b_taken { return; }
            }
            0x8010549C => {
                p.cycles += 2;
                let b_taken = (p.r[17] as i32) < 0;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x80105A4C } else { 0x801054A4 };
                if b_taken { return; }
            }
            0x801054A4 => {
                p.cycles += 2;
                p.r[31] = 0x801054AC;
                p.pc = 0x800D1C18;
                return;
            }
            0x801054AC => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.pc = if b_taken { 0x801054C4 } else { 0x801054B4 };
            }
            0x801054B4 => {
                p.cycles += 2;
                p.r[31] = 0x801054BC;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.pc = 0x800D3550;
                return;
            }
            0x801054BC => {
                p.cycles += 2;
                p.pc = 0x801054CC;
            }
            0x801054C4 => {
                p.cycles += 2;
                p.r[31] = 0x801054CC;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x801054CC => {
                p.cycles += 2;
                p.r[31] = 0x801054D4;
                p.pc = 0x800D3590;
                return;
            }
            0x801054D4 => {
                p.cycles += 2;
                p.r[31] = 0x801054DC;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x801054DC => {
                p.cycles += 4;
                p.r[3] = p.r[17].wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.r[4] = 0u32 | 0xB;
                p.pc = 0x801059F4;
                return;
            }
            0x801054EC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[29].wrapping_add(0x00000038);
                p.pc = if b_taken { 0x8010552C } else { 0x801054FC };
            }
            0x801054FC => {
                p.cycles += 4;
                p.r[6] = p.r[20] & 0xFF;
                p.w8(p.r[17].wrapping_add(0x00000005), 0u32 as u8);
                p.r[31] = 0x8010550C;
                p.pc = 0x8010A2AC;
                return;
            }
            0x8010550C => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                p.w32(p.r[29].wrapping_add(0x0000002C), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                                p.r[2] = p.r[2].wrapping_add(0x00000800);
                p.r[2] = p.r[2] & 0xFFF;
                p.pc = 0x80105550;
                return;
            }
            0x8010552C => {
                p.cycles += 2;
                p.r[31] = 0x80105534;
                p.r[6] = p.r[20] & 0xFF;
                p.pc = 0x80109F94;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80105534(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80105534 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.pc = 0x80105550;
            }
            0x80105550 => {
                p.cycles += 6;
                                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000009)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1E;
                p.pc = if b_taken { 0x80105588 } else { 0x80105568 };
            }
            0x80105568 => {
                p.cycles += 6;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r32(p.r[21].wrapping_add(0x00000118));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[6] = p.r[29].wrapping_add(0x00000028);
                p.r[31] = 0x80105580;
                p.r[7] = p.r[29].wrapping_add(0x00000018);
                p.pc = 0x800DA2EC;
                return;
            }
            0x80105580 => {
                p.cycles += 2;
                p.r[2] = p.r[2] << 16;
                p.pc = 0x801055A8;
            }
            0x80105588 => {
                p.cycles += 7;
                p.r[2] = 0u32 | 0xA;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r32(p.r[21].wrapping_add(0x00000118));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[6] = p.r[29].wrapping_add(0x00000028);
                p.r[31] = 0x801055A4;
                p.r[7] = p.r[29].wrapping_add(0x00000018);
                p.pc = 0x800DA190;
                return;
            }
            0x801055A4 => {
                p.cycles += 1;
                p.r[2] = p.r[2] << 16;
                p.pc = 0x801055A8;
            }
            0x801055A8 => {
                p.cycles += 4;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[20] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801055C8 } else { 0x801055B8 };
            }
            0x801055B8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000034)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80105A04 } else { 0x801055C8 };
                if b_taken { return; }
            }
            0x801055C8 => {
                p.cycles += 2;
                let b_taken = (p.r[17] as i32) < 0;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x80105A4C } else { 0x801055D0 };
                if b_taken { return; }
            }
            0x801055D0 => {
                p.cycles += 2;
                p.r[31] = 0x801055D8;
                p.pc = 0x800D1C18;
                return;
            }
            0x801055D8 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.pc = if b_taken { 0x801059C0 } else { 0x801055E0 };
                if b_taken { return; }
            }
            0x801055E0 => {
                p.cycles += 2;
                p.pc = 0x801059D0;
                return;
            }
            0x801055E8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x8010561C } else { 0x801055F8 };
            }
            0x801055F8 => {
                p.cycles += 9;
                p.w8(p.r[17].wrapping_add(0x00000005), 0u32 as u8);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                p.w32(p.r[29].wrapping_add(0x0000002C), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                                p.r[2] = p.r[2].wrapping_add(0x00000800);
                p.r[2] = p.r[2] & 0xFFF;
                p.pc = 0x80105638;
            }
            0x8010561C => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.pc = 0x80105638;
            }
            0x80105638 => {
                p.cycles += 7;
                                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.r[4] = p.r32(p.r[21].wrapping_add(0x00000118));
                p.r[5] = p.r[29].wrapping_add(0x00000028);
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.r[31] = 0x80105654;
                p.r[7] = 0u32 | 0xF;
                p.pc = 0x800D9BE8;
                return;
            }
            0x80105654 => {
                p.cycles += 5;
                p.r[2] = p.r[2] << 16;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[20] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80105678 } else { 0x80105668 };
            }
            0x80105668 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000034)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80105A04 } else { 0x80105678 };
                if b_taken { return; }
            }
            0x80105678 => {
                p.cycles += 2;
                let b_taken = (p.r[17] as i32) < 0;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x80105A4C } else { 0x80105680 };
                if b_taken { return; }
            }
            0x80105680 => {
                p.cycles += 2;
                p.r[31] = 0x80105688;
                p.pc = 0x800D1C18;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80105688(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80105688 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.pc = if b_taken { 0x801056A0 } else { 0x80105690 };
            }
            0x80105690 => {
                p.cycles += 2;
                p.r[31] = 0x80105698;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.pc = 0x800D3550;
                return;
            }
            0x80105698 => {
                p.cycles += 2;
                p.pc = 0x801056A8;
            }
            0x801056A0 => {
                p.cycles += 2;
                p.r[31] = 0x801056A8;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x801056A8 => {
                p.cycles += 2;
                p.r[31] = 0x801056B0;
                p.pc = 0x800D3590;
                return;
            }
            0x801056B0 => {
                p.cycles += 2;
                p.r[31] = 0x801056B8;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x801056B8 => {
                p.cycles += 4;
                p.r[3] = p.r[17].wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.r[4] = 0u32 | 0xC;
                p.pc = 0x801059F4;
                return;
            }
            0x801056C8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[29].wrapping_add(0x00000038);
                p.pc = if b_taken { 0x80105708 } else { 0x801056D8 };
            }
            0x801056D8 => {
                p.cycles += 4;
                p.r[6] = p.r[20] & 0xFF;
                p.w8(p.r[17].wrapping_add(0x00000005), 0u32 as u8);
                p.r[31] = 0x801056E8;
                p.pc = 0x8010A2AC;
                return;
            }
            0x801056E8 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                p.w32(p.r[29].wrapping_add(0x0000002C), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                                p.r[2] = p.r[2].wrapping_add(0x00000800);
                p.r[2] = p.r[2] & 0xFFF;
                p.pc = 0x8010572C;
            }
            0x80105708 => {
                p.cycles += 2;
                p.r[31] = 0x80105710;
                p.r[6] = p.r[20] & 0xFF;
                p.pc = 0x80109F94;
                return;
            }
            0x80105710 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.pc = 0x8010572C;
            }
            0x8010572C => {
                p.cycles += 9;
                                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = 0u32 | 0x7;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r32(p.r[21].wrapping_add(0x00000118));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[6] = p.r[29].wrapping_add(0x00000028);
                p.r[31] = 0x80105750;
                p.r[7] = p.r[29].wrapping_add(0x00000018);
                p.pc = 0x800D9840;
                return;
            }
            0x80105750 => {
                p.cycles += 5;
                p.r[2] = p.r[2] << 16;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[20] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80105774 } else { 0x80105764 };
            }
            0x80105764 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000034)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80105A04 } else { 0x80105774 };
                if b_taken { return; }
            }
            0x80105774 => {
                p.cycles += 2;
                let b_taken = (p.r[17] as i32) < 0;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x80105A4C } else { 0x8010577C };
                if b_taken { return; }
            }
            0x8010577C => {
                p.cycles += 2;
                p.r[31] = 0x80105784;
                p.pc = 0x800D1C18;
                return;
            }
            0x80105784 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.pc = if b_taken { 0x8010579C } else { 0x8010578C };
                if b_taken { return; }
            }
            0x8010578C => {
                p.cycles += 2;
                p.r[31] = 0x80105794;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.pc = 0x800D3550;
                return;
            }
            0x80105794 => {
                p.cycles += 2;
                p.pc = 0x801057A4;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010579c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010579C => {
                p.cycles += 2;
                p.r[31] = 0x801057A4;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x801057A4 => {
                p.cycles += 2;
                p.r[31] = 0x801057AC;
                p.pc = 0x800D3590;
                return;
            }
            0x801057AC => {
                p.cycles += 2;
                p.r[31] = 0x801057B4;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x801057B4 => {
                p.cycles += 4;
                p.r[3] = p.r[17].wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.r[4] = 0u32 | 0xA;
                p.pc = 0x801059F4;
                return;
            }
            0x801057C4 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[29].wrapping_add(0x00000038);
                p.pc = if b_taken { 0x80105804 } else { 0x801057D4 };
            }
            0x801057D4 => {
                p.cycles += 4;
                p.r[6] = p.r[20] & 0xFF;
                p.w8(p.r[17].wrapping_add(0x00000005), 0u32 as u8);
                p.r[31] = 0x801057E4;
                p.pc = 0x8010A2AC;
                return;
            }
            0x801057E4 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                p.w32(p.r[29].wrapping_add(0x0000002C), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                                p.r[2] = p.r[2].wrapping_add(0x00000800);
                p.r[2] = p.r[2] & 0xFFF;
                p.pc = 0x80105828;
            }
            0x80105804 => {
                p.cycles += 2;
                p.r[31] = 0x8010580C;
                p.r[6] = p.r[20] & 0xFF;
                p.pc = 0x80109F94;
                return;
            }
            0x8010580C => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.pc = 0x80105828;
            }
            0x80105828 => {
                p.cycles += 9;
                                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = 0u32 | 0x7;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r32(p.r[21].wrapping_add(0x00000118));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[6] = p.r[29].wrapping_add(0x00000028);
                p.r[31] = 0x8010584C;
                p.r[7] = p.r[29].wrapping_add(0x00000018);
                p.pc = 0x800D9AE0;
                return;
            }
            0x8010584C => {
                p.cycles += 5;
                p.r[2] = p.r[2] << 16;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[20] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x80105870 } else { 0x80105860 };
            }
            0x80105860 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000034)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80105A04 } else { 0x80105870 };
                if b_taken { return; }
            }
            0x80105870 => {
                p.cycles += 2;
                let b_taken = (p.r[17] as i32) < 0;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x80105A4C } else { 0x80105878 };
                if b_taken { return; }
            }
            0x80105878 => {
                p.cycles += 2;
                p.r[31] = 0x80105880;
                p.pc = 0x800D1C18;
                return;
            }
            0x80105880 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.pc = if b_taken { 0x80105898 } else { 0x80105888 };
            }
            0x80105888 => {
                p.cycles += 2;
                p.r[31] = 0x80105890;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.pc = 0x800D3550;
                return;
            }
            0x80105890 => {
                p.cycles += 2;
                p.pc = 0x801058A0;
            }
            0x80105898 => {
                p.cycles += 2;
                p.r[31] = 0x801058A0;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x801058A0 => {
                p.cycles += 2;
                p.r[31] = 0x801058A8;
                p.pc = 0x800D3590;
                return;
            }
            0x801058A8 => {
                p.cycles += 2;
                p.r[31] = 0x801058B0;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801058b0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801058B0 => {
                p.cycles += 5;
                p.r[4] = 0u32 | 0xE;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x801058C4;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3334;
                return;
            }
            0x801058C4 => {
                p.cycles += 2;
                p.pc = 0x80105A04;
                return;
            }
            0x801058CC => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[29].wrapping_add(0x00000038);
                p.pc = if b_taken { 0x8010590C } else { 0x801058DC };
            }
            0x801058DC => {
                p.cycles += 4;
                p.r[6] = p.r[20] & 0xFF;
                p.w8(p.r[17].wrapping_add(0x00000005), 0u32 as u8);
                p.r[31] = 0x801058EC;
                p.pc = 0x8010A2AC;
                return;
            }
            0x801058EC => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                p.w32(p.r[29].wrapping_add(0x0000002C), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                                p.r[2] = p.r[2].wrapping_add(0x00000800);
                p.r[2] = p.r[2] & 0xFFF;
                p.pc = 0x80105930;
            }
            0x8010590C => {
                p.cycles += 2;
                p.r[31] = 0x80105914;
                p.r[6] = p.r[20] & 0xFF;
                p.pc = 0x80109F94;
                return;
            }
            0x80105914 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000002C));
                                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000030));
                                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000034));
                p.pc = 0x80105930;
            }
            0x80105930 => {
                p.cycles += 6;
                                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.r[2] = p.r8(p.r[17].wrapping_add(0x00000009)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x1E;
                p.pc = if b_taken { 0x80105968 } else { 0x80105948 };
            }
            0x80105948 => {
                p.cycles += 6;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r32(p.r[21].wrapping_add(0x00000118));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[6] = p.r[29].wrapping_add(0x00000028);
                p.r[31] = 0x80105960;
                p.r[7] = p.r[29].wrapping_add(0x00000018);
                p.pc = 0x800DA2EC;
                return;
            }
            0x80105960 => {
                p.cycles += 2;
                p.r[2] = p.r[2] << 16;
                p.pc = 0x80105988;
            }
            0x80105968 => {
                p.cycles += 7;
                p.r[2] = 0u32 | 0xA;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r32(p.r[21].wrapping_add(0x00000118));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[6] = p.r[29].wrapping_add(0x00000028);
                p.r[31] = 0x80105984;
                p.r[7] = p.r[29].wrapping_add(0x00000018);
                p.pc = 0x800DA190;
                return;
            }
            0x80105984 => {
                p.cycles += 1;
                p.r[2] = p.r[2] << 16;
                p.pc = 0x80105988;
            }
            0x80105988 => {
                p.cycles += 4;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[20] & 0xFF;
                let b_taken = p.r[2] != 0u32;
                p.pc = if b_taken { 0x801059A8 } else { 0x80105998 };
            }
            0x80105998 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000034)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80105A04 } else { 0x801059A8 };
                if b_taken { return; }
            }
            0x801059A8 => {
                p.cycles += 2;
                let b_taken = (p.r[17] as i32) < 0;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x80105A4C } else { 0x801059B0 };
                if b_taken { return; }
            }
            0x801059B0 => {
                p.cycles += 2;
                p.r[31] = 0x801059B8;
                p.pc = 0x800D1C18;
                return;
            }
            0x801059B8 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.pc = if b_taken { 0x801059D0 } else { 0x801059C0 };
            }
            0x801059C0 => {
                p.cycles += 2;
                p.r[31] = 0x801059C8;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.pc = 0x800D3550;
                return;
            }
            0x801059C8 => {
                p.cycles += 2;
                p.pc = 0x801059D8;
                return;
            }
            0x801059D0 => {
                p.cycles += 2;
                p.r[31] = 0x801059D8;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801059d8(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801059D8 => {
                p.cycles += 2;
                p.r[31] = 0x801059E0;
                p.pc = 0x800D3590;
                return;
            }
            0x801059E0 => {
                p.cycles += 2;
                p.r[31] = 0x801059E8;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x801059E8 => {
                p.cycles += 3;
                p.r[3] = p.r[17].wrapping_add(0x00000001);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.r[4] = 0u32 | 0xF;
                p.pc = 0x801059F4;
            }
            0x801059F4 => {
                p.cycles += 4;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[2].wrapping_add(0u32);
                p.r[31] = 0x80105A04;
                p.r[7] = 0u32 | 0x63;
                p.pc = 0x800D3398;
                return;
            }
            0x80105A04 => {
                p.cycles += 2;
                let b_taken = (p.r[17] as i32) < 0;
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.pc = if b_taken { 0x80105A4C } else { 0x80105A0C };
            }
            0x80105A0C => {
                p.cycles += 4;
                p.r[2] = 0u32 | 0x1;
                p.w8(p.r[23].wrapping_add(0x00000009), p.r[2] as u8);
                p.r[31] = 0x80105A1C;
                p.pc = 0x800DC308;
                return;
            }
            0x80105A1C => {
                p.cycles += 7;
                p.r[3] = p.r16(p.r[22].wrapping_add(0x00000042)) as u32;
                                p.r[3] = p.r[3] << 16;
                p.r[3] = ((p.r[3] as i32) >> 16) as u32;
                p.r[3] = p.r[3].wrapping_add(0xFFFFFFE8);
                let b_taken = (p.r[3] as i32) <= 0;
                p.r[4] = p.r[2].wrapping_add(0u32);
                p.pc = if b_taken { 0x80105A44 } else { 0x80105A38 };
            }
            0x80105A38 => {
                p.cycles += 3;
                p.r[2] = p.r16(p.r[22].wrapping_add(0x00000042)) as u32;
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFE8);
                p.pc = 0x80105A48;
            }
            0x80105A44 => {
                p.cycles += 1;
                p.r[2] = 0u32.wrapping_add(0u32);
                p.pc = 0x80105A48;
            }
            0x80105A48 => {
                p.cycles += 1;
                p.w16(p.r[4].wrapping_add(0x00000046), p.r[2] as u16);
                p.pc = 0x80105A4C;
            }
            0x80105A4C => {
                p.cycles += 12;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000060));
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
            0x80105A7C => {
                p.cycles += 15;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF48);
                p.w32(p.r[29].wrapping_add(0x000000A8), p.r[22]);
                p.r[22] = p.r[4].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x000000B0), p.r[30]);
                p.r[30] = p.r[5].wrapping_add(0u32);
                p.r[2] = p.r[30] & 0xFF;
                p.w32(p.r[29].wrapping_add(0x000000B4), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x000000AC), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x000000A4), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x000000A0), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000009C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000098), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000094), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000090), p.r[16]);
                p.pc = if b_taken { 0x80105AF8 } else { 0x80105AB8 };
            }
            0x80105AB8 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[22].wrapping_add(0x00000000)) as u32;
                p.r[4] = p.r16(p.r[22].wrapping_add(0x00000000)) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[31] = 0x80105AD4;
                p.w16(p.r[29].wrapping_add(0x00000070), p.r[2] as u16);
                p.pc = 0x8011CB50;
                return;
            }
            0x80105AD4 => {
                p.cycles += 9;
                p.r[20] = p.r32(p.r[22].wrapping_add(0x00000090));
                p.r[3] = p.r16(p.r[22].wrapping_add(0x00000000)) as u32;
                p.r[8] = p.r[22].wrapping_add(0x0000009C);
                p.w32(p.r[29].wrapping_add(0x00000080), p.r[8]);
                p.r[4] = p.r16(p.r[22].wrapping_add(0x00000004)) as u32;
                p.r[23] = p.r[22].wrapping_add(0x0000014C);
                p.r[18] = p.r[22].wrapping_add(0x000006DC);
                p.r[19] = p.r[22].wrapping_add(0x000007C8);
                p.pc = 0x80105B34;
            }
            0x80105AF8 => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[22].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r16(p.r[22].wrapping_add(0x00000004)) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000032);
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[31] = 0x80105B14;
                p.w16(p.r[29].wrapping_add(0x00000070), p.r[2] as u16);
                p.pc = 0x8011CB70;
                return;
            }
            0x80105B14 => {
                p.cycles += 8;
                p.r[20] = p.r32(p.r[22].wrapping_add(0x00000030));
                p.r[3] = p.r16(p.r[22].wrapping_add(0x00000004)) as u32;
                p.r[8] = p.r[22].wrapping_add(0x0000006C);
                p.w32(p.r[29].wrapping_add(0x00000080), p.r[8]);
                p.r[4] = p.r16(p.r[22].wrapping_add(0x00000006)) as u32;
                p.r[23] = p.r[22].wrapping_add(0x000004FC);
                p.r[18] = p.r[22].wrapping_add(0x0000071C);
                p.r[19] = p.r[22].wrapping_add(0x00000808);
                p.pc = 0x80105B34;
            }
            0x80105B34 => {
                p.cycles += 11;
                p.w32(p.r[29].wrapping_add(0x00000078), p.r[2]);
                p.r[3] = p.r[3] << 16;
                p.r[21] = ((p.r[3] as i32) >> 16) as u32;
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000088), p.r[4]);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) <= 0;
                p.pc = if b_taken { 0x80107380 } else { 0x80105B60 };
                if b_taken { return; }
            }
            0x80105B60 => {
                p.cycles += 2;
                p.r[31] = 0x80105B68;
                p.pc = 0x800D1C18;
                return;
            }
            0x80105B68 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                p.pc = if b_taken { 0x80105B80 } else { 0x80105B70 };
                if b_taken { return; }
            }
            0x80105B70 => {
                p.cycles += 2;
                p.r[31] = 0x80105B78;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                p.pc = 0x800D3550;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80105b78(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80105B78 => {
                p.cycles += 2;
                p.w32(p.r[29].wrapping_add(0x00000028), 0u32);
                p.pc = 0x80105B8C;
            }
            0x80105B80 => {
                p.cycles += 2;
                p.r[31] = 0x80105B88;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x80105B88 => {
                p.cycles += 1;
                p.w32(p.r[29].wrapping_add(0x00000028), 0u32);
                p.pc = 0x80105B8C;
            }
            0x80105B8C => {
                p.cycles += 14;
                p.r[2] = p.r16(p.r[23].wrapping_add(0x000000DA)) as u32;
                p.r[17] = p.r[18].wrapping_add(0x00000050);
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r16(p.r[23].wrapping_add(0x000000DC)) as u32;
                p.r[16] = p.r[29].wrapping_add(0x00000028);
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[31] = 0x80105BC4;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.pc = 0x80154118;
                return;
            }
            0x80105BC4 => {
                p.cycles += 24;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[4] = p.r[17].wrapping_add(0u32);
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[7] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[16] = p.r[29].wrapping_add(0x00000038);
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.r[2] = 0u32.wrapping_add(0xFFFFFF9C);
                p.w32(p.r[29].wrapping_add(0x00000028), 0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000030), 0u32);
                p.r[3] = p.r[3].wrapping_add(0x00000018);
                p.r[3] = p.r[3].wrapping_add(p.r[7]);
                p.r[31] = 0x80105C24;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[3]);
                p.pc = 0x80154118;
                return;
            }
            0x80105C24 => {
                p.cycles += 3;
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000034));
                p.r[31] = 0x80105C30;
                p.pc = 0x8013F260;
                return;
            }
            0x80105C30 => {
                p.cycles += 5;
                p.r[2] = ((p.r[2] as i32) >> 6) as u32;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[2]);
                p.r[4] = p.r32(p.r[18].wrapping_add(0x00000034));
                p.r[31] = 0x80105C44;
                p.pc = 0x8013F33C;
                return;
            }
            0x80105C44 => {
                p.cycles += 5;
                p.r[2] = ((p.r[2] as i32) >> 6) as u32;
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[2]);
                p.r[4] = p.r32(p.r[18].wrapping_add(0x0000002C));
                p.r[31] = 0x80105C58;
                p.pc = 0x8013F260;
                return;
            }
            0x80105C58 => {
                p.cycles += 6;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[2] = ((p.r[2] as i32) >> 6) as u32;
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[2]);
                p.r[2] = 0u32 | 0x80;
                let b_taken = p.r[20] == p.r[2];
                p.r[2] = if (p.r[20] as i32) < 129 { 1 } else { 0 };
                p.pc = if b_taken { 0x801063E4 } else { 0x80105C70 };
                if b_taken { return; }
            }
            0x80105C70 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x40;
                p.pc = if b_taken { 0x80105CF4 } else { 0x80105C78 };
                if b_taken { return; }
            }
            0x80105C78 => {
                p.cycles += 2;
                let b_taken = p.r[20] == p.r[2];
                p.r[2] = if (p.r[20] as i32) < 65 { 1 } else { 0 };
                p.pc = if b_taken { 0x80105F0C } else { 0x80105C80 };
                if b_taken { return; }
            }
            0x80105C80 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x20;
                p.pc = if b_taken { 0x80105CBC } else { 0x80105C88 };
            }
            0x80105C88 => {
                p.cycles += 2;
                let b_taken = p.r[20] == p.r[2];
                p.r[2] = if (p.r[20] as i32) < 33 { 1 } else { 0 };
                p.pc = if b_taken { 0x80105E7C } else { 0x80105C90 };
                if b_taken { return; }
            }
            0x80105C90 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x10;
                p.pc = if b_taken { 0x80105CA8 } else { 0x80105C98 };
            }
            0x80105C98 => {
                p.cycles += 2;
                let b_taken = p.r[20] == p.r[2];
                p.pc = if b_taken { 0x80105D60 } else { 0x80105CA0 };
                if b_taken { return; }
            }
            0x80105CA0 => {
                p.cycles += 2;
                p.pc = 0x80107374;
                return;
            }
            0x80105CA8 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x30;
                let b_taken = p.r[20] == p.r[2];
                p.r[4] = p.r[22].wrapping_add(0u32);
                p.pc = if b_taken { 0x80105E98 } else { 0x80105CB4 };
                if b_taken { return; }
            }
            0x80105CB4 => {
                p.cycles += 2;
                p.pc = 0x80107374;
                return;
            }
            0x80105CBC => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x60;
                let b_taken = p.r[20] == p.r[2];
                p.r[2] = if (p.r[20] as i32) < 97 { 1 } else { 0 };
                p.pc = if b_taken { 0x80106358 } else { 0x80105CC8 };
                if b_taken { return; }
            }
            0x80105CC8 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x50;
                p.pc = if b_taken { 0x80105CE0 } else { 0x80105CD0 };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80105cd0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80105CD0 => {
                p.cycles += 2;
                let b_taken = p.r[20] == p.r[2];
                p.pc = if b_taken { 0x801061F8 } else { 0x80105CD8 };
                if b_taken { return; }
            }
            0x80105CD8 => {
                p.cycles += 2;
                p.pc = 0x80107374;
                return;
            }
            0x80105CE0 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0x70;
                let b_taken = p.r[20] == p.r[2];
                p.r[4] = p.r[22].wrapping_add(0u32);
                p.pc = if b_taken { 0x801063D0 } else { 0x80105CEC };
                if b_taken { return; }
            }
            0x80105CEC => {
                p.cycles += 2;
                p.pc = 0x80107374;
                return;
            }
            0x80105CF4 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xC0;
                let b_taken = p.r[20] == p.r[2];
                p.r[2] = if (p.r[20] as i32) < 193 { 1 } else { 0 };
                p.pc = if b_taken { 0x80106DCC } else { 0x80105D00 };
                if b_taken { return; }
            }
            0x80105D00 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xA0;
                p.pc = if b_taken { 0x80105D3C } else { 0x80105D08 };
            }
            0x80105D08 => {
                p.cycles += 2;
                let b_taken = p.r[20] == p.r[2];
                p.r[2] = if (p.r[20] as i32) < 161 { 1 } else { 0 };
                p.pc = if b_taken { 0x801066E0 } else { 0x80105D10 };
                if b_taken { return; }
            }
            0x80105D10 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0x90;
                p.pc = if b_taken { 0x80105D28 } else { 0x80105D18 };
            }
            0x80105D18 => {
                p.cycles += 2;
                let b_taken = p.r[20] == p.r[2];
                p.pc = if b_taken { 0x8010654C } else { 0x80105D20 };
                if b_taken { return; }
            }
            0x80105D20 => {
                p.cycles += 2;
                p.pc = 0x80107374;
                return;
            }
            0x80105D28 => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xB0;
                let b_taken = p.r[20] == p.r[2];
                p.r[4] = 0u32 | 0x914;
                p.pc = if b_taken { 0x8010686C } else { 0x80105D34 };
                if b_taken { return; }
            }
            0x80105D34 => {
                p.cycles += 2;
                p.pc = 0x80107374;
                return;
            }
            0x80105D3C => {
                p.cycles += 3;
                p.r[2] = 0u32 | 0xE0;
                let b_taken = p.r[20] == p.r[2];
                p.r[2] = if (p.r[20] as i32) < 225 { 1 } else { 0 };
                p.pc = if b_taken { 0x80107044 } else { 0x80105D48 };
                if b_taken { return; }
            }
            0x80105D48 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0u32 | 0xD0;
                p.pc = if b_taken { 0x80107374 } else { 0x80105D50 };
                if b_taken { return; }
            }
            0x80105D50 => {
                p.cycles += 2;
                let b_taken = p.r[20] == p.r[2];
                p.pc = if b_taken { 0x80106E24 } else { 0x80105D58 };
                if b_taken { return; }
            }
            0x80105D58 => {
                p.cycles += 2;
                p.pc = 0x80107374;
                return;
            }
            0x80105D60 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.pc = if b_taken { 0x80105DA4 } else { 0x80105D70 };
            }
            0x80105D70 => {
                p.cycles += 5;
                p.r[5] = p.r[29].wrapping_add(0x00000058);
                p.r[6] = p.r[30] & 0xFF;
                p.w8(p.r[19].wrapping_add(0x00000005), 0u32 as u8);
                p.r[31] = 0x80105D84;
                p.pc = 0x8010A2AC;
                return;
            }
            0x80105D84 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000002C));
                p.w32(p.r[29].wrapping_add(0x0000004C), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000034));
                                p.r[2] = p.r[2].wrapping_add(0x00000800);
                p.r[2] = p.r[2] & 0xFFF;
                p.pc = 0x80105DCC;
                return;
            }
            0x80105DA4 => {
                p.cycles += 3;
                p.r[5] = p.r[29].wrapping_add(0x00000058);
                p.r[31] = 0x80105DB0;
                p.r[6] = p.r[30] & 0xFF;
                p.pc = 0x80109F94;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80105db0(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80105DB0 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000002C));
                                p.w32(p.r[29].wrapping_add(0x00000048), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000030));
                                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000034));
                p.pc = 0x80105DCC;
            }
            0x80105DCC => {
                p.cycles += 13;
                                p.w32(p.r[29].wrapping_add(0x00000050), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000078));
                p.r[2] = p.r[2].wrapping_add(0x00000028);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = 0u32 | 0xF;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[4] = p.r32(p.r[8].wrapping_add(0x00000118));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[6] = p.r[29].wrapping_add(0x00000048);
                p.r[31] = 0x80105E00;
                p.r[7] = p.r[29].wrapping_add(0x00000018);
                p.pc = 0x800D9C5C;
                return;
            }
            0x80105E00 => {
                p.cycles += 4;
                p.r[2] = p.r[2] << 16;
                p.r[5] = p.r[30] & 0xFF;
                let b_taken = p.r[5] != 0u32;
                p.r[17] = ((p.r[2] as i32) >> 16) as u32;
                p.pc = if b_taken { 0x80105E20 } else { 0x80105E10 };
            }
            0x80105E10 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[22].wrapping_add(0x00000034)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80107374 } else { 0x80105E20 };
                if b_taken { return; }
            }
            0x80105E20 => {
                p.cycles += 2;
                let b_taken = (p.r[17] as i32) < 0;
                p.pc = if b_taken { 0x80107374 } else { 0x80105E28 };
                if b_taken { return; }
            }
            0x80105E28 => {
                p.cycles += 2;
                let b_taken = p.r[5] == 0u32;
                p.r[4] = 0u32 | 0x3D;
                p.pc = if b_taken { 0x80105E3C } else { 0x80105E30 };
            }
            0x80105E30 => {
                p.cycles += 3;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x8010736C;
                return;
            }
            0x80105E3C => {
                p.cycles += 2;
                p.r[31] = 0x80105E44;
                p.pc = 0x800D1C18;
                return;
            }
            0x80105E44 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.pc = if b_taken { 0x80105E5C } else { 0x80105E4C };
            }
            0x80105E4C => {
                p.cycles += 2;
                p.r[31] = 0x80105E54;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.pc = 0x800D3550;
                return;
            }
            0x80105E54 => {
                p.cycles += 2;
                p.pc = 0x80105E64;
            }
            0x80105E5C => {
                p.cycles += 2;
                p.r[31] = 0x80105E64;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x80105E64 => {
                p.cycles += 2;
                p.r[31] = 0x80105E6C;
                p.pc = 0x800D3590;
                return;
            }
            0x80105E6C => {
                p.cycles += 2;
                p.r[31] = 0x80105E74;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x80105E74 => {
                p.cycles += 2;
                p.r[4] = 0u32 | 0x3D;
                p.pc = 0x80107364;
                return;
            }
            0x80105E7C => {
                p.cycles += 7;
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000000E)) as u32;
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w16(p.r[19].wrapping_add(0x0000000E), p.r[2] as u16);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x0000000E)) as u32;
                p.pc = 0x80107380;
                return;
            }
            0x80105E98 => {
                p.cycles += 6;
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000070)) as u32;
                p.r[16] = p.r[30] & 0xFF;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = p.r[8] << 16;
                p.r[31] = 0x80105EB0;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.pc = 0x801075C8;
                return;
            }
            0x80105EB0 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.pc = if b_taken { 0x80107374 } else { 0x80105EB8 };
                if b_taken { return; }
            }
            0x80105EB8 => {
                p.cycles += 2;
                let b_taken = p.r[16] == 0u32;
                p.r[4] = 0u32 | 0x27;
                p.pc = if b_taken { 0x80105ECC } else { 0x80105EC0 };
                if b_taken { return; }
            }
            0x80105EC0 => {
                p.cycles += 3;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x80106814;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80105ecc(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x80105ECC => {
                p.cycles += 2;
                p.r[31] = 0x80105ED4;
                p.pc = 0x800D1C18;
                return;
            }
            0x80105ED4 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                p.pc = if b_taken { 0x80105EEC } else { 0x80105EDC };
            }
            0x80105EDC => {
                p.cycles += 2;
                p.r[31] = 0x80105EE4;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                p.pc = 0x800D3550;
                return;
            }
            0x80105EE4 => {
                p.cycles += 2;
                p.pc = 0x80105EF4;
            }
            0x80105EEC => {
                p.cycles += 2;
                p.r[31] = 0x80105EF4;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x80105EF4 => {
                p.cycles += 2;
                p.r[31] = 0x80105EFC;
                p.pc = 0x800D3590;
                return;
            }
            0x80105EFC => {
                p.cycles += 2;
                p.r[31] = 0x80105F04;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x80105F04 => {
                p.cycles += 2;
                p.r[4] = 0u32 | 0x27;
                p.pc = 0x8010680C;
                return;
            }
            0x80105F0C => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[29].wrapping_add(0x00000058);
                p.pc = if b_taken { 0x80105F50 } else { 0x80105F1C };
            }
            0x80105F1C => {
                p.cycles += 5;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.r[6] = p.r[30] & 0xFF;
                p.w8(p.r[19].wrapping_add(0x00000005), 0u32 as u8);
                p.r[31] = 0x80105F30;
                p.pc = 0x8010A2AC;
                return;
            }
            0x80105F30 => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000002C));
                p.w32(p.r[29].wrapping_add(0x0000004C), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000034));
                                p.r[2] = p.r[2].wrapping_add(0x00000800);
                p.r[2] = p.r[2] & 0xFFF;
                p.pc = 0x80105F78;
            }
            0x80105F50 => {
                p.cycles += 3;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.r[31] = 0x80105F5C;
                p.r[6] = p.r[30] & 0xFF;
                p.pc = 0x80109F94;
                return;
            }
            0x80105F5C => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000002C));
                                p.w32(p.r[29].wrapping_add(0x00000048), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000030));
                                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000034));
                p.pc = 0x80105F78;
            }
            0x80105F78 => {
                p.cycles += 18;
                                p.w32(p.r[29].wrapping_add(0x00000050), p.r[2]);
                p.r[2] = p.r16(p.r[23].wrapping_add(0x000000E0)) as u32;
                p.r[20] = p.r[18].wrapping_add(0x00000050);
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), 0u32);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r16(p.r[23].wrapping_add(0x00000044)) as u32;
                p.r[17] = p.r[29].wrapping_add(0x00000028);
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000008);
                p.r[31] = 0x80105FC0;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.pc = 0x80154118;
                return;
            }
            0x80105FC0 => {
                p.cycles += 27;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000024));
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000070)) as u32;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[21] = 0u32 | 0x6;
                p.r[16] = p.r[29].wrapping_add(0x00000048);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[5] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[2] = p.r[8] << 16;
                p.r[19] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000B10);
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.r[7] = p.r[29].wrapping_add(0x00000018);
                p.r[31] = 0x8010602C;
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.pc = 0x800DA448;
                return;
            }
            0x8010602C => {
                p.cycles += 3;
                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                p.pc = if b_taken { 0x8010604C } else { 0x80106038 };
            }
            0x80106038 => {
                p.cycles += 5;
                p.r[2] = p.r16(p.r[23].wrapping_add(0x000000D8)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.pc = 0x8010604C;
            }
            0x8010604C => {
                p.cycles += 13;
                p.r[2] = p.r16(p.r[23].wrapping_add(0x000000DA)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r16(p.r[23].wrapping_add(0x000000DC)) as u32;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[31] = 0x80106080;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.pc = 0x80154118;
                return;
            }
            0x80106080 => {
                p.cycles += 24;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000B18);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x801060E0;
                p.r[7] = p.r[29].wrapping_add(0x00000018);
                p.pc = 0x800DA448;
                return;
            }
            0x801060E0 => {
                p.cycles += 3;
                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                p.pc = if b_taken { 0x80106104 } else { 0x801060EC };
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801060ec(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x801060EC => {
                p.cycles += 6;
                p.r[2] = p.r16(p.r[23].wrapping_add(0x000000D8)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                p.pc = 0x80106104;
            }
            0x80106104 => {
                p.cycles += 13;
                p.r[2] = p.r16(p.r[23].wrapping_add(0x000000DA)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r16(p.r[23].wrapping_add(0x000000DC)) as u32;
                p.r[4] = p.r[20].wrapping_add(0u32);
                p.r[5] = p.r[17].wrapping_add(0u32);
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[31] = 0x80106138;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.pc = 0x80154118;
                return;
            }
            0x80106138 => {
                p.cycles += 24;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = 0x80180000;
                p.r[2] = p.r[2].wrapping_add(0x00000B20);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[4] = p.r[19].wrapping_add(0u32);
                p.r[6] = p.r[16].wrapping_add(0u32);
                p.r[31] = 0x80106198;
                p.r[7] = p.r[29].wrapping_add(0x00000018);
                p.pc = 0x800DA448;
                return;
            }
            0x80106198 => {
                p.cycles += 3;
                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                p.r[2] = p.r[30] & 0xFF;
                p.pc = if b_taken { 0x80107374 } else { 0x801061A4 };
                if b_taken { return; }
            }
            0x801061A4 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x29;
                p.pc = if b_taken { 0x801061B8 } else { 0x801061AC };
            }
            0x801061AC => {
                p.cycles += 3;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x8010736C;
                return;
            }
            0x801061B8 => {
                p.cycles += 2;
                p.r[31] = 0x801061C0;
                p.pc = 0x800D1C18;
                return;
            }
            0x801061C0 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                p.pc = if b_taken { 0x801061D8 } else { 0x801061C8 };
            }
            0x801061C8 => {
                p.cycles += 2;
                p.r[31] = 0x801061D0;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                p.pc = 0x800D3550;
                return;
            }
            0x801061D0 => {
                p.cycles += 2;
                p.pc = 0x801061E0;
            }
            0x801061D8 => {
                p.cycles += 2;
                p.r[31] = 0x801061E0;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x801061E0 => {
                p.cycles += 2;
                p.r[31] = 0x801061E8;
                p.pc = 0x800D3590;
                return;
            }
            0x801061E8 => {
                p.cycles += 2;
                p.r[31] = 0x801061F0;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x801061F0 => {
                p.cycles += 2;
                p.r[4] = 0u32 | 0x29;
                p.pc = 0x80107364;
                return;
            }
            0x801061F8 => {
                p.cycles += 4;
                p.r[2] = p.r8(p.r[19].wrapping_add(0x00000005)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[29].wrapping_add(0x00000058);
                p.pc = if b_taken { 0x8010623C } else { 0x80106208 };
            }
            0x80106208 => {
                p.cycles += 5;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.r[6] = p.r[30] & 0xFF;
                p.w8(p.r[19].wrapping_add(0x00000005), 0u32 as u8);
                p.r[31] = 0x8010621C;
                p.pc = 0x8010A2AC;
                return;
            }
            0x8010621C => {
                p.cycles += 8;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000002C));
                p.w32(p.r[29].wrapping_add(0x0000004C), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000034));
                                p.r[2] = p.r[2].wrapping_add(0x00000800);
                p.r[2] = p.r[2] & 0xFFF;
                p.pc = 0x80106264;
            }
            0x8010623C => {
                p.cycles += 3;
                p.r[4] = p.r[21].wrapping_add(0u32);
                p.r[31] = 0x80106248;
                p.r[6] = p.r[30] & 0xFF;
                p.pc = 0x80109F94;
                return;
            }
            0x80106248 => {
                p.cycles += 7;
                p.r[2] = p.r32(p.r[18].wrapping_add(0x0000002C));
                                p.w32(p.r[29].wrapping_add(0x00000048), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000030));
                                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[2]);
                p.r[2] = p.r32(p.r[18].wrapping_add(0x00000034));
                p.pc = 0x80106264;
            }
            0x80106264 => {
                p.cycles += 14;
                                p.w32(p.r[29].wrapping_add(0x00000050), p.r[2]);
                p.r[2] = 0u32 | 0xA0;
                p.w32(p.r[29].wrapping_add(0x00000028), 0u32);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[2]);
                p.r[2] = p.r16(p.r[23].wrapping_add(0x00000044)) as u32;
                p.r[4] = p.r[18].wrapping_add(0x00000050);
                p.r[5] = p.r[29].wrapping_add(0x00000028);
                p.r[6] = p.r[29].wrapping_add(0x00000018);
                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.r[2] = p.r[2].wrapping_add(0x00000008);
                p.r[31] = 0x8010629C;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.pc = 0x80154118;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8010629c(p: &mut Psx) {
    let mut ran = false;
    loop {
        match p.pc {
            0x8010629C => {
                p.cycles += 23;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000024));
                                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[2]);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[3] = p.r32(p.r[18].wrapping_add(0x00000028));
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000070)) as u32;
                p.r[6] = p.r[29].wrapping_add(0x00000048);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = 0u32 | 0x28;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[7] = p.r[29].wrapping_add(0x00000018);
                p.r[4] = p.r[8] << 16;
                p.r[31] = 0x801062F8;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.pc = 0x800D9A08;
                return;
            }
            0x801062F8 => {
                p.cycles += 3;
                p.r[2] = p.r[2] << 16;
                let b_taken = (p.r[2] as i32) < 0;
                p.r[2] = p.r[30] & 0xFF;
                p.pc = if b_taken { 0x80107374 } else { 0x80106304 };
                if b_taken { return; }
            }
            0x80106304 => {
                p.cycles += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = 0u32 | 0x2B;
                p.pc = if b_taken { 0x80106318 } else { 0x8010630C };
            }
            0x8010630C => {
                p.cycles += 3;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x8010736C;
                return;
            }
            0x80106318 => {
                p.cycles += 2;
                p.r[31] = 0x80106320;
                p.pc = 0x800D1C18;
                return;
            }
            0x80106320 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                p.pc = if b_taken { 0x80106338 } else { 0x80106328 };
            }
            0x80106328 => {
                p.cycles += 2;
                p.r[31] = 0x80106330;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                p.pc = 0x800D3550;
                return;
            }
            0x80106330 => {
                p.cycles += 2;
                p.pc = 0x80106340;
            }
            0x80106338 => {
                p.cycles += 2;
                p.r[31] = 0x80106340;
                p.r[5] = 0u32.wrapping_add(0xFFFFFFFF);
                p.pc = 0x800D3570;
                return;
            }
            0x80106340 => {
                p.cycles += 2;
                p.r[31] = 0x80106348;
                p.pc = 0x800D3590;
                return;
            }
            0x80106348 => {
                p.cycles += 2;
                p.r[31] = 0x80106350;
                p.r[16] = p.r[2].wrapping_add(0u32);
                p.pc = 0x800D35A0;
                return;
            }
            0x80106350 => {
                p.cycles += 2;
                p.r[4] = 0u32 | 0x2B;
                p.pc = 0x80107364;
                return;
            }
            0x80106358 => {
                p.cycles += 6;
                p.r[4] = p.r[22].wrapping_add(0u32);
                p.r[16] = p.r[30] & 0xFF;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.r[6] = 0u32 | 0x7;
                p.r[31] = 0x80106370;
                p.r[7] = 0u32 | 0x1;
                p.pc = 0x800E5FFC;
                return;
            }
            0x80106370 => {
                p.cycles += 3;
                p.r[4] = p.r[22].wrapping_add(0u32);
                p.r[31] = 0x8010637C;
                p.r[5] = p.r[16].wrapping_add(0u32);
                p.pc = 0x8010EF44;
                return;
            }
            0x8010637C => {
                p.cycles += 2;
                let b_taken = p.r[16] == 0u32;
                p.r[4] = 0u32 | 0x2D;
                p.pc = if b_taken { 0x80106390 } else { 0x80106384 };
            }
            0x80106384 => {
                p.cycles += 3;
                p.r[5] = 0u32.wrapping_add(0u32);
                p.r[6] = 0u32.wrapping_add(0u32);
                p.pc = 0x8010736C;
                return;
            }
            0x80106390 => {
                p.cycles += 2;
                p.r[31] = 0x80106398;
                p.pc = 0x800D1C18;
                return;
            }
            0x80106398 => {
                p.cycles += 2;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                p.pc = if b_taken { 0x801063B0 } else { 0x801063A0 };
                if b_taken { return; }
            }
            0x801063A0 => {
                p.cycles += 2;
                p.r[31] = 0x801063A8;
                p.r[4] = p.r[18].wrapping_add(0x00000020);
                p.pc = 0x800D3550;
                return;
            }
            0x801063A8 => {
                p.cycles += 2;
                p.pc = 0x801063B8;
                return;
            }
            _ => { if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

