// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x80136ED0 {
        if v_pc >= 0x80136010 && v_pc <= 0x80136244 { f_80136010(p); return; }
        if v_pc >= 0x80136248 && v_pc <= 0x801364A0 { f_80136248(p); return; }
        if v_pc >= 0x801364BC && v_pc <= 0x801366F8 { f_801364bc(p); return; }
        if v_pc >= 0x80136714 && v_pc <= 0x8013692C { f_80136714(p); return; }
        if v_pc >= 0x80136934 && v_pc <= 0x80136AC0 { f_80136934(p); return; }
        if v_pc >= 0x80136AC8 && v_pc <= 0x80136C18 { f_80136ac8(p); return; }
        if v_pc >= 0x80136C20 && v_pc <= 0x80136D0C { f_80136c20(p); return; }
        if v_pc >= 0x80136D14 && v_pc <= 0x80136EBC { f_80136d14(p); return; }
    } else {
        if v_pc >= 0x80136ED0 && v_pc <= 0x8013709C { f_80136ed0(p); return; }
        if v_pc >= 0x801370B8 && v_pc <= 0x80137300 { f_801370b8(p); return; }
        if v_pc >= 0x80137334 && v_pc <= 0x8013759C { f_80137334(p); return; }
        if v_pc >= 0x801375A8 && v_pc <= 0x80137854 { f_801375a8(p); return; }
        if v_pc >= 0x80137864 && v_pc <= 0x801379CC { f_80137864(p); return; }
        if v_pc >= 0x801379EC && v_pc <= 0x80137C74 { f_801379ec(p); return; }
        if v_pc >= 0x80137C84 && v_pc <= 0x80137EE4 { f_80137c84(p); return; }
        if v_pc >= 0x80137EF0 && v_pc <= 0x80137FD0 { f_80137ef0(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_80136010(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80136010 => {
                cyc += 7;
                p.r[4] = p.r[30];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000788));
                p.r[5] = 0x00000008;
                p.r[6] = p.r[17];
                p.r[7] = 0x00000002;
                p.r[31] = 0x8013602C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x8013602C => {
                cyc += 7;
                p.r[4] = p.r[30];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000770));
                p.r[5] = 0x00000008;
                p.r[6] = p.r[17];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80136048;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x80136048 => {
                cyc += 7;
                p.r[4] = p.r[30];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007A8));
                p.r[5] = 0x00000009;
                p.r[6] = p.r[17];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80136064;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x80136064 => {
                cyc += 7;
                p.r[4] = p.r[30];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007B8));
                p.r[5] = 0x00000009;
                p.r[6] = p.r[17];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80136080;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x80136080 => {
                cyc += 7;
                p.r[4] = p.r[30];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007A0));
                p.r[5] = 0x0000000A;
                p.r[6] = p.r[17];
                p.r[7] = 0x00000002;
                p.r[31] = 0x8013609C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x8013609C => {
                cyc += 7;
                p.r[4] = p.r[30];
                p.r[8] = p.r32(p.r[29].wrapping_add(0x000007B8));
                p.r[5] = 0x0000000A;
                p.r[6] = p.r[17];
                p.r[7] = 0x00000002;
                p.r[31] = 0x801360B8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x801360B8 => {
                cyc += 7;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000750));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000760));
                p.r[4] = p.r[30];
                p.r[5] = 0x00000002;
                p.r[7] = 0x00000002;
                p.r[31] = 0x801360D4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.cycles = cyc; p.pc = 0x80122574; return;
            }
            0x801360D4 => {
                cyc += 4;
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800D0064;
                p.r[31] = 0x801360E4;
                p.r[4] = p.r[30];
                p.cycles = cyc; p.pc = 0x80122750; return;
            }
            0x801360E4 => {
                cyc += 2;
                p.r[31] = 0x801360EC;
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                p.cycles = cyc; p.pc = 0x80121FE8; return;
            }
            0x801360EC => {
                cyc += 12;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x602F3];
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x00000008));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[5] = 0x0000000B;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x8013611C;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013611C => {
                cyc += 2;
                p.r[31] = 0x80136124;
                p.cycles = cyc; p.pc = 0x800D362C; return;
            }
            0x80136124 => {
                cyc += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x60389];
                p.r[3] = p.r[2];
                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[3];
                cur_pc = if b_taken { 0x80136140 } else { 0x8013613C };
            }
            0x8013613C => {
                cyc += 1;
                p.r[3] = p.r[4];
                cur_pc = 0x80136140;
            }
            0x80136140 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x6038A];
                p.r[1] = 0x80180000;
                p.w32_ram(0x60383, p.r[3]);
                p.r[3] = p.r[2];
                p.r[2] = if (p.r[5] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x00000000;
                cur_pc = if b_taken { 0x80136164 } else { 0x80136160 };
            }
            0x80136160 => {
                cyc += 1;
                p.r[3] = p.r[5];
                cur_pc = 0x80136164;
            }
            0x80136164 => {
                cyc += 6;
                p.r[5] = p.r[3] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[1] = 0x80180000;
                p.w32_ram(0x60383, p.r[3]);
                p.r[31] = 0x8013617C;
                p.r[6] = p.r[5];
                p.cycles = cyc; p.pc = 0x80145F8C; return;
            }
            0x8013617C => {
                cyc += 6;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x60383];
                                p.r[5] = p.r[2].wrapping_add(0x00000001);
                let b_taken = (p.r[5] as i32) >= 0;
                cur_pc = if b_taken { 0x80136198 } else { 0x80136194 };
            }
            0x80136194 => {
                cyc += 1;
                p.r[5] = p.r[2].wrapping_add(0x00000008);
                cur_pc = 0x80136198;
            }
            0x80136198 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000738));
                p.r[5] = ((p.r[5] as i32) >> 3) as u32;
                p.r[31] = 0x801361A8;
                p.r[5] = p.r[5] & 0xFFFF;
                p.cycles = cyc; p.pc = 0x80137614; return;
            }
            0x801361A8 => {
                cyc += 13;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x60386];
                p.r[3] = 0x92490000;
                p.r[3] = 0x92492493;
                p.op_mult(p.r[2], p.r[3]);
                p.r[4] = p.r[23];
                p.r[8] = p.hi;
                p.r[5] = p.r[8].wrapping_add(p.r[2]);
                p.r[5] = ((p.r[5] as i32) >> 2) as u32;
                p.r[2] = ((p.r[2] as i32) >> 31) as u32;
                p.r[5] = p.r[5].wrapping_sub(p.r[2]);
                p.r[31] = 0x801361DC;
                p.r[5] = p.r[5] & 0xFFFF;
                p.cycles = cyc; p.pc = 0x80137614; return;
            }
            0x801361DC => {
                cyc += 2;
                p.r[31] = 0x801361E4;
                p.r[4] = p.r[30];
                p.cycles = cyc; p.pc = 0x80122B34; return;
            }
            0x801361E4 => {
                cyc += 13;
                p.r[6] = 0x80180000;
                p.r[6] = p.ram[0x602F3];
                                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000008));
                                p.r[4] = p.r16(p.r[3].wrapping_add(0x00000018)) as u32;
                p.r[5] = 0x0000000B;
                p.r[16] = p.r[2];
                p.r[3] = p.r32(p.r[3].wrapping_add(0x0000001C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[3];
                p.r[31] = 0x80136218;
                p.r[4] = p.r[6].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80136218 => {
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
                if b_taken { p.cycles = cyc; p.pc = 0x80136248; return; }
                cur_pc = 0x80136244;
            }
            0x80136244 => {
                cyc += 1;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80136248; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80136248(p: &mut Psx) {
    match p.pc {
            0x80136248 => {
                p.cycles += 7;
                p.r[1] = 0x80180000;
                p.w32_ram(0x60383, p.r[5]);
                p.r[4] = 0x00000000;
                p.r[5] = p.r[5] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[31] = 0x80136264;
                p.r[6] = p.r[5];
                p.pc = 0x80145F8C; return;
            }
            0x80136264 => {
                p.cycles += 14;
                p.r[2] = p.r[16];
                p.r[31] = p.r32(p.r[29].wrapping_add(0x000007E4));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x000007E0));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x000007DC));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x000007D8));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x000007D4));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x000007D0));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x000007CC));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x000007C8));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x000007C4));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x000007C0));
                p.r[29] = p.r[29].wrapping_add(0x000007E8);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x8013629C => {
                p.cycles += 22;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFD58);
                p.w32(p.r[29].wrapping_add(0x00000280), p.r[16]);
                p.r[16] = 0x80160000;
                p.r[16] = 0x8016303C;
                p.r[4] = 0x8016303C;
                p.r[5] = 0x80130000;
                p.r[5] = 0x8012DF84;
                p.r[6] = 0x80130000;
                p.r[6] = 0x80133C08;
                p.r[7] = 0x80130000;
                p.r[7] = 0x8012DE3C;
                p.w32(p.r[29].wrapping_add(0x000002A4), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x000002A0), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x0000029C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000298), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000294), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000290), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000028C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000288), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000284), p.r[17]);
                p.r[31] = 0x801362F4;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x801222F0; return;
            }
            0x801362F4 => {
                p.cycles += 8;
                p.r[4] = p.r[16];
                p.r[5] = 0x00000000;
                p.r[6] = 0xFFFFFB50;
                p.r[7] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.w32(p.r[29].wrapping_add(0x00000014), 0u32);
                p.r[31] = 0x80136314;
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.pc = 0x80137F34; return;
            }
            0x80136314 => {
                p.cycles += 6;
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800D0074;
                p.r[6] = 0x80040000;
                p.r[31] = 0x8013632C;
                p.r[6] = 0x80048270;
                p.pc = 0x80121FA8; return;
            }
            0x8013632C => {
                p.cycles += 7;
                p.r[18] = p.r[29].wrapping_add(0x00000050);
                p.r[4] = p.r[18];
                p.r[5] = 0x00002329;
                p.r[7] = 0x80130000;
                p.r[7] = 0x801368D8;
                p.r[31] = 0x80136348;
                p.r[6] = 0x00000001;
                p.pc = 0x80137F60; return;
            }
            0x80136348 => {
                p.cycles += 5;
                p.r[4] = p.r[18];
                p.r[5] = 0xFFFFF908;
                p.r[6] = 0x00000000;
                p.r[31] = 0x8013635C;
                p.r[7] = 0x00000168;
                p.pc = 0x80123E1C; return;
            }
            0x8013635C => {
                p.cycles += 3;
                p.r[4] = p.r[18];
                p.r[31] = 0x80136368;
                p.r[5] = 0x00000000;
                p.pc = 0x80123E74; return;
            }
            0x80136368 => {
                p.cycles += 3;
                p.r[4] = p.r[18];
                p.r[31] = 0x80136374;
                p.r[5] = 0x00000000;
                p.pc = 0x80123E5C; return;
            }
            0x80136374 => {
                p.cycles += 3;
                p.r[4] = p.r[18];
                p.r[31] = 0x80136380;
                p.r[5] = 0x00000001;
                p.pc = 0x80123E3C; return;
            }
            0x80136380 => {
                p.cycles += 7;
                p.r[19] = p.r[29].wrapping_add(0x00000088);
                p.r[4] = p.r[19];
                p.r[5] = 0x0000232A;
                p.r[7] = 0x80130000;
                p.r[7] = 0x80136A3C;
                p.r[31] = 0x8013639C;
                p.r[6] = 0x00000001;
                p.pc = 0x80137F60; return;
            }
            0x8013639C => {
                p.cycles += 5;
                p.r[4] = p.r[19];
                p.r[5] = 0xFFFFFDB8;
                p.r[6] = 0x00000000;
                p.r[31] = 0x801363B0;
                p.r[7] = 0x000000B0;
                p.pc = 0x80123E1C; return;
            }
            0x801363B0 => {
                p.cycles += 3;
                p.r[4] = p.r[19];
                p.r[31] = 0x801363BC;
                p.r[5] = 0x00000000;
                p.pc = 0x80123E74; return;
            }
            0x801363BC => {
                p.cycles += 3;
                p.r[4] = p.r[19];
                p.r[31] = 0x801363C8;
                p.r[5] = 0x00000000;
                p.pc = 0x80123E5C; return;
            }
            0x801363C8 => {
                p.cycles += 3;
                p.r[4] = p.r[19];
                p.r[31] = 0x801363D4;
                p.r[5] = 0x00000001;
                p.pc = 0x80123E3C; return;
            }
            0x801363D4 => {
                p.cycles += 5;
                p.r[3] = p.r[29].wrapping_add(0x000000C0);
                p.w32(p.r[29].wrapping_add(0x00000240), p.r[3]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000240));
                p.r[31] = 0x801363E8;
                p.r[5] = p.r[16];
                p.pc = 0x80137B8C; return;
            }
            0x801363E8 => {
                p.cycles += 4;
                p.r[23] = p.r[29].wrapping_add(0x000000D0);
                p.r[4] = p.r[23];
                p.r[31] = 0x801363F8;
                p.r[5] = p.r[16];
                p.pc = 0x80137B34; return;
            }
            0x801363F8 => {
                p.cycles += 6;
                p.r[20] = p.r[29].wrapping_add(0x000000E0);
                p.r[4] = p.r[20];
                p.r[5] = p.r[16];
                p.r[6] = 0x00000000;
                p.r[31] = 0x80136410;
                p.r[7] = 0x000007D0;
                p.pc = 0x80123828; return;
            }
            0x80136410 => {
                p.cycles += 6;
                p.r[3] = p.r[29].wrapping_add(0x000000F8);
                p.w32(p.r[29].wrapping_add(0x00000248), p.r[3]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000248));
                p.r[5] = p.r[16];
                p.r[31] = 0x80136428;
                p.r[6] = 0x00000000;
                p.pc = 0x80123870; return;
            }
            0x80136428 => {
                p.cycles += 6;
                p.r[3] = p.r[29].wrapping_add(0x00000110);
                p.w32(p.r[29].wrapping_add(0x00000250), p.r[3]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000250));
                p.r[5] = p.r[16];
                p.r[31] = 0x80136440;
                p.r[6] = 0x00000001;
                p.pc = 0x80123870; return;
            }
            0x80136440 => {
                p.cycles += 6;
                p.r[3] = p.r[29].wrapping_add(0x00000128);
                p.w32(p.r[29].wrapping_add(0x00000258), p.r[3]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000258));
                p.r[5] = p.r[16];
                p.r[31] = 0x80136458;
                p.r[6] = 0x00000002;
                p.pc = 0x80123870; return;
            }
            0x80136458 => {
                p.cycles += 9;
                p.r[22] = p.r[29].wrapping_add(0x00000140);
                p.r[4] = p.r[22];
                p.r[5] = p.r[18];
                p.r[6] = 0x00000028;
                p.r[7] = 0x00000000;
                p.r[17] = 0x0000000F;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x8013647C;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.pc = 0x80123A20; return;
            }
            0x8013647C => {
                p.cycles += 9;
                p.r[3] = p.r[29].wrapping_add(0x00000160);
                p.w32(p.r[29].wrapping_add(0x00000260), p.r[3]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000260));
                p.r[5] = p.r[19];
                p.r[6] = 0xFFFFFFD8;
                p.r[7] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.r[31] = 0x801364A0;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.pc = 0x80123A20; return;
            }
            0x801364A0 => {
                p.cycles += 7;
                p.r[30] = p.r[29].wrapping_add(0x00000180);
                p.r[4] = p.r[30];
                p.r[5] = p.r[18];
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x801364BC;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_801364bc(p: &mut Psx) {
    match p.pc {
            0x801364BC => {
                p.cycles += 8;
                p.r[3] = p.r[29].wrapping_add(0x000001A0);
                p.w32(p.r[29].wrapping_add(0x00000268), p.r[3]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000268));
                p.r[5] = p.r[18];
                p.r[6] = 0x00000000;
                p.r[7] = 0xFFFFFFFF;
                p.r[31] = 0x801364DC;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64; return;
            }
            0x801364DC => {
                p.cycles += 8;
                p.r[3] = p.r[29].wrapping_add(0x000001C0);
                p.w32(p.r[29].wrapping_add(0x00000270), p.r[3]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000270));
                p.r[5] = p.r[19];
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x801364FC;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64; return;
            }
            0x801364FC => {
                p.cycles += 8;
                p.r[3] = p.r[29].wrapping_add(0x000001E0);
                p.w32(p.r[29].wrapping_add(0x00000278), p.r[3]);
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000278));
                p.r[5] = p.r[19];
                p.r[6] = 0x00000000;
                p.r[7] = 0xFFFFFFFF;
                p.r[31] = 0x8013651C;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80123B64; return;
            }
            0x8013651C => {
                p.cycles += 8;
                p.r[21] = p.r[29].wrapping_add(0x00000200);
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x602F2];
                p.r[4] = p.r[21];
                p.r[6] = 0x0000001C;
                p.r[7] = 0x00000000;
                p.r[31] = 0x8013653C;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80137DE8; return;
            }
            0x8013653C => {
                p.cycles += 8;
                p.r[17] = p.r[29].wrapping_add(0x00000220);
                p.r[5] = 0x80180000;
                p.r[5] = p.ram[0x602F2];
                p.r[4] = p.r[17];
                p.r[6] = 0x0000001D;
                p.r[7] = 0x00000000;
                p.r[31] = 0x8013655C;
                p.w32(p.r[29].wrapping_add(0x00000010), 0u32);
                p.pc = 0x80137DE8; return;
            }
            0x8013655C => {
                p.cycles += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x80136568;
                p.r[5] = p.r[29].wrapping_add(0x00000020);
                p.pc = 0x80137E50; return;
            }
            0x80136568 => {
                p.cycles += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x80136574;
                p.r[5] = p.r[18];
                p.pc = 0x80122534; return;
            }
            0x80136574 => {
                p.cycles += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x80136580;
                p.r[5] = p.r[19];
                p.pc = 0x80122534; return;
            }
            0x80136580 => {
                p.cycles += 6;
                p.r[4] = p.r[16];
                p.r[5] = 0x00000007;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80136598;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.pc = 0x80122574; return;
            }
            0x80136598 => {
                p.cycles += 6;
                p.r[4] = p.r[16];
                p.r[5] = 0x00000007;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x801365B0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[23]);
                p.pc = 0x80122574; return;
            }
            0x801365B0 => {
                p.cycles += 6;
                p.r[4] = p.r[16];
                p.r[5] = 0x00000008;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x801365C8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.pc = 0x80122574; return;
            }
            0x801365C8 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000240));
                p.r[5] = 0x00000008;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x801365E4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = 0x80122574; return;
            }
            0x801365E4 => {
                p.cycles += 6;
                p.r[4] = p.r[16];
                p.r[5] = 0x00000003;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x801365FC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.pc = 0x80122574; return;
            }
            0x801365FC => {
                p.cycles += 6;
                p.r[4] = p.r[16];
                p.r[5] = 0x00000003;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x80136614;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[20]);
                p.pc = 0x80122574; return;
            }
            0x80136614 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000248));
                p.r[5] = 0x00000003;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80136630;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = 0x80122574; return;
            }
            0x80136630 => {
                p.cycles += 6;
                p.r[4] = p.r[16];
                p.r[5] = 0x0000000E;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80136648;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.pc = 0x80122574; return;
            }
            0x80136648 => {
                p.cycles += 6;
                p.r[4] = p.r[16];
                p.r[5] = 0x0000000E;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x80136660;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[20]);
                p.pc = 0x80122574; return;
            }
            0x80136660 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000248));
                p.r[5] = 0x0000000E;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x8013667C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = 0x80122574; return;
            }
            0x8013667C => {
                p.cycles += 6;
                p.r[4] = p.r[16];
                p.r[5] = 0x0000000F;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x80136694;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.pc = 0x80122574; return;
            }
            0x80136694 => {
                p.cycles += 6;
                p.r[4] = p.r[16];
                p.r[5] = 0x0000000F;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x801366AC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[20]);
                p.pc = 0x80122574; return;
            }
            0x801366AC => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000250));
                p.r[5] = 0x0000000F;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x801366C8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = 0x80122574; return;
            }
            0x801366C8 => {
                p.cycles += 6;
                p.r[4] = p.r[16];
                p.r[5] = 0x00000010;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000002;
                p.r[31] = 0x801366E0;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.pc = 0x80122574; return;
            }
            0x801366E0 => {
                p.cycles += 6;
                p.r[4] = p.r[16];
                p.r[5] = 0x00000010;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000001;
                p.r[31] = 0x801366F8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[20]);
                p.pc = 0x80122574; return;
            }
            0x801366F8 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000258));
                p.r[5] = 0x00000010;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80136714;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = 0x80122574; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80136714(p: &mut Psx) {
    match p.pc {
            0x80136714 => {
                p.cycles += 6;
                p.r[4] = p.r[16];
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x8013672C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[22]);
                p.pc = 0x80122574; return;
            }
            0x8013672C => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000260));
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000000;
                p.r[31] = 0x80136748;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = 0x80122574; return;
            }
            0x80136748 => {
                p.cycles += 6;
                p.r[4] = p.r[16];
                p.r[5] = 0x00000002;
                p.r[6] = p.r[22];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80136760;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[21]);
                p.pc = 0x80122574; return;
            }
            0x80136760 => {
                p.cycles += 6;
                p.r[4] = p.r[16];
                p.r[5] = 0x00000002;
                p.r[6] = p.r[22];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80136778;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[30]);
                p.pc = 0x80122574; return;
            }
            0x80136778 => {
                p.cycles += 6;
                p.r[4] = p.r[16];
                p.r[5] = 0x00000002;
                p.r[6] = p.r[22];
                p.r[7] = 0x00000000;
                p.r[31] = 0x80136790;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[20]);
                p.pc = 0x80122574; return;
            }
            0x80136790 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000268));
                p.r[5] = 0x00000007;
                p.r[6] = p.r[18];
                p.r[7] = 0x00000002;
                p.r[31] = 0x801367AC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = 0x80122574; return;
            }
            0x801367AC => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000270));
                p.r[5] = 0x00000007;
                p.r[6] = p.r[18];
                p.r[7] = 0x00000002;
                p.r[31] = 0x801367C8;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = 0x80122574; return;
            }
            0x801367C8 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000268));
                p.r[5] = 0x00000008;
                p.r[6] = p.r[18];
                p.r[7] = 0x00000002;
                p.r[31] = 0x801367E4;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = 0x80122574; return;
            }
            0x801367E4 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000270));
                p.r[5] = 0x00000008;
                p.r[6] = p.r[18];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80136800;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = 0x80122574; return;
            }
            0x80136800 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000278));
                p.r[5] = 0x00000007;
                p.r[6] = p.r[19];
                p.r[7] = 0x00000002;
                p.r[31] = 0x8013681C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = 0x80122574; return;
            }
            0x8013681C => {
                p.cycles += 6;
                p.r[4] = p.r[16];
                p.r[5] = 0x00000007;
                p.r[6] = p.r[19];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80136834;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[30]);
                p.pc = 0x80122574; return;
            }
            0x80136834 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000278));
                p.r[5] = 0x00000008;
                p.r[6] = p.r[19];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80136850;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = 0x80122574; return;
            }
            0x80136850 => {
                p.cycles += 6;
                p.r[4] = p.r[16];
                p.r[5] = 0x00000008;
                p.r[6] = p.r[19];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80136868;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[30]);
                p.pc = 0x80122574; return;
            }
            0x80136868 => {
                p.cycles += 7;
                p.r[4] = p.r[16];
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000258));
                p.r[5] = 0x00000002;
                p.r[6] = p.r[20];
                p.r[7] = 0x00000002;
                p.r[31] = 0x80136884;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[3]);
                p.pc = 0x80122574; return;
            }
            0x80136884 => {
                p.cycles += 4;
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800D008C;
                p.r[31] = 0x80136894;
                p.r[4] = p.r[16];
                p.pc = 0x80122750; return;
            }
            0x80136894 => {
                p.cycles += 2;
                p.r[31] = 0x8013689C;
                p.r[4] = p.r[29].wrapping_add(0x00000020);
                p.pc = 0x80121FE8; return;
            }
            0x8013689C => {
                p.cycles += 2;
                p.r[31] = 0x801368A4;
                p.r[4] = p.r[16];
                p.pc = 0x80122B34; return;
            }
            0x801368A4 => {
                p.cycles += 13;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x000002A4));
                p.r[30] = p.r32(p.r[29].wrapping_add(0x000002A0));
                p.r[23] = p.r32(p.r[29].wrapping_add(0x0000029C));
                p.r[22] = p.r32(p.r[29].wrapping_add(0x00000298));
                p.r[21] = p.r32(p.r[29].wrapping_add(0x00000294));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000290));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000028C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000288));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000284));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000280));
                p.r[29] = p.r[29].wrapping_add(0x000002A8);
                let j_tgt = p.r[31];
                p.pc = j_tgt; return;
            }
            0x801368D8 => {
                p.cycles += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[4] = 0x0000001B;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.r[31] = 0x801368EC;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.pc = 0x800D3464; return;
            }
            0x801368EC => {
                p.cycles += 2;
                p.r[31] = 0x801368F4;
                p.pc = 0x800D34C0; return;
            }
            0x801368F4 => {
                p.cycles += 2;
                p.r[31] = 0x801368FC;
                p.pc = 0x800D34E8; return;
            }
            0x801368FC => {
                p.cycles += 10;
                p.r[4] = 0x80160000;
                p.r[4] = 0x8016475C;
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800D00A0;
                p.r[6] = 0x000004E5;
                p.r[7] = 0x00000001;
                p.r[2] = 0x80130000;
                p.r[2] = 0x8012D024;
                p.r[31] = 0x80136924;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.pc = 0x8012B898; return;
            }
            0x80136924 => {
                p.cycles += 2;
                p.r[31] = 0x8013692C;
                p.r[4] = 0x00000000;
                p.pc = 0x801414CC; return;
            }
            0x8013692C => {
                p.cycles += 2;
                p.r[31] = 0x80136934;
                p.r[4] = 0x00000000;
                p.pc = 0x8014510C; return;
            }
            _ => { p.on_uncompiled(); }
    }
}

pub fn f_80136934(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80136934 => {
                cyc += 5;
                p.r[4] = 0x00000000;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000140;
                p.r[31] = 0x80136948;
                p.r[7] = 0x000000F0;
                p.cycles = cyc; p.pc = 0x80121BE4; return;
            }
            0x80136948 => {
                cyc += 3;
                p.r[4] = 0x00000000;
                p.r[31] = 0x80136954;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80121D38; return;
            }
            0x80136954 => {
                cyc += 2;
                p.r[31] = 0x8013695C;
                p.cycles = cyc; p.pc = 0x80121BAC; return;
            }
            0x8013695C => {
                cyc += 4;
                p.r[16] = 0x80180000;
                p.r[16] = p.ram[0x60386];
                p.r[31] = 0x8013696C;
                p.cycles = cyc; p.pc = 0x800D362C; return;
            }
            0x8013696C => {
                cyc += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x60389];
                p.r[3] = p.r[2];
                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[3];
                cur_pc = if b_taken { 0x80136988 } else { 0x80136984 };
            }
            0x80136984 => {
                cyc += 1;
                p.r[3] = p.r[4];
                cur_pc = 0x80136988;
            }
            0x80136988 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x6038A];
                p.r[1] = 0x80180000;
                p.w32_ram(0x60386, p.r[3]);
                p.r[3] = p.r[2];
                p.r[2] = if (p.r[5] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x801369AC } else { 0x801369A8 };
            }
            0x801369A8 => {
                cyc += 1;
                p.r[3] = p.r[5];
                cur_pc = 0x801369AC;
            }
            0x801369AC => {
                cyc += 7;
                p.r[4] = 0x0000001B;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[1] = 0x80180000;
                p.w32_ram(0x60386, p.r[3]);
                p.r[31] = 0x801369C8;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x801369C8 => {
                cyc += 2;
                p.r[31] = 0x801369D0;
                p.cycles = cyc; p.pc = 0x800D34C0; return;
            }
            0x801369D0 => {
                cyc += 2;
                p.r[31] = 0x801369D8;
                p.cycles = cyc; p.pc = 0x800D34E8; return;
            }
            0x801369D8 => {
                cyc += 6;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x60389];
                                p.r[2] = if (p.r[3] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x801369F4 } else { 0x801369F0 };
            }
            0x801369F0 => {
                cyc += 1;
                p.r[4] = p.r[3];
                cur_pc = 0x801369F4;
            }
            0x801369F4 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x6038A];
                p.r[1] = 0x80180000;
                p.w32_ram(0x60386, p.r[4]);
                p.r[3] = p.r[2];
                p.r[2] = if (p.r[16] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80136A18 } else { 0x80136A14 };
            }
            0x80136A14 => {
                cyc += 1;
                p.r[3] = p.r[16];
                cur_pc = 0x80136A18;
            }
            0x80136A18 => {
                cyc += 9;
                p.r[1] = 0x80180000;
                p.w32_ram(0x60386, p.r[3]);
                p.r[2] = 0x80130000;
                p.r[2] = 0x8013629C;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80136A3C => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[16]);
                p.r[16] = 0x80180000;
                p.r[16] = p.ram[0x60386];
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.r[31] = 0x80136A5C;
                p.r[17] = p.r[4];
                p.cycles = cyc; p.pc = 0x800D362C; return;
            }
            0x80136A5C => {
                cyc += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x60389];
                p.r[3] = p.r[2];
                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[3];
                cur_pc = if b_taken { 0x80136A78 } else { 0x80136A74 };
            }
            0x80136A74 => {
                cyc += 1;
                p.r[3] = p.r[4];
                cur_pc = 0x80136A78;
            }
            0x80136A78 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x6038A];
                p.r[1] = 0x80180000;
                p.w32_ram(0x60386, p.r[3]);
                p.r[3] = p.r[2];
                p.r[2] = if (p.r[5] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80136A9C } else { 0x80136A98 };
            }
            0x80136A98 => {
                cyc += 1;
                p.r[3] = p.r[5];
                cur_pc = 0x80136A9C;
            }
            0x80136A9C => {
                cyc += 7;
                p.r[4] = 0x0000001B;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[1] = 0x80180000;
                p.w32_ram(0x60386, p.r[3]);
                p.r[31] = 0x80136AB8;
                p.r[7] = 0x00000063;
                p.cycles = cyc; p.pc = 0x800D3334; return;
            }
            0x80136AB8 => {
                cyc += 2;
                p.r[31] = 0x80136AC0;
                p.cycles = cyc; p.pc = 0x800D34C0; return;
            }
            0x80136AC0 => {
                cyc += 2;
                p.r[31] = 0x80136AC8;
                p.cycles = cyc; p.pc = 0x800D34E8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80136ac8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80136AC8 => {
                cyc += 6;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x60389];
                                p.r[2] = if (p.r[3] as i32) < (p.r[16] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x80136AE4 } else { 0x80136AE0 };
            }
            0x80136AE0 => {
                cyc += 1;
                p.r[4] = p.r[3];
                cur_pc = 0x80136AE4;
            }
            0x80136AE4 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x6038A];
                p.r[1] = 0x80180000;
                p.w32_ram(0x60386, p.r[4]);
                p.r[3] = p.r[2];
                p.r[2] = if (p.r[16] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80136B08 } else { 0x80136B04 };
            }
            0x80136B04 => {
                cyc += 1;
                p.r[3] = p.r[16];
                cur_pc = 0x80136B08;
            }
            0x80136B08 => {
                cyc += 4;
                p.r[1] = 0x80180000;
                p.w32_ram(0x60386, p.r[3]);
                p.r[16] = 0x00000001;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                cur_pc = 0x80136B18;
            }
            0x80136B18 => {
                cyc += 6;
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800D00B8;
                p.r[6] = 0x800D0000;
                p.r[6] = 0x800D00C4;
                p.r[31] = 0x80136B30;
                p.r[7] = p.r[16];
                p.cycles = cyc; p.pc = 0x801388B8; return;
            }
            0x80136B30 => {
                cyc += 2;
                p.r[31] = 0x80136B38;
                p.cycles = cyc; p.pc = 0x80121BAC; return;
            }
            0x80136B38 => {
                cyc += 3;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[31] = 0x80136B44;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80121C64; return;
            }
            0x80136B44 => {
                cyc += 6;
                p.r[4] = 0x00000001;
                p.r[5] = 0x80040000;
                p.r[5] = 0x80048270;
                p.r[6] = 0x00000000;
                p.r[31] = 0x80136B5C;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80121C8C; return;
            }
            0x80136B5C => {
                cyc += 3;
                p.r[4] = 0x00000000;
                p.r[31] = 0x80136B68;
                p.r[5] = 0x00000168;
                p.cycles = cyc; p.pc = 0x801290CC; return;
            }
            0x80136B68 => {
                cyc += 2;
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80136B80 } else { 0x80136B70 };
            }
            0x80136B70 => {
                cyc += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x80136B18 } else { 0x80136B80 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80136B80 => {
                cyc += 4;
                p.r[3] = 0x80130000;
                p.r[3] = 0x8013629C;
                let b_taken = p.r[17] == p.r[3];
                p.r[2] = 0x8013629C;
                cur_pc = if b_taken { 0x80136B98 } else { 0x80136B90 };
            }
            0x80136B90 => {
                cyc += 2;
                p.r[2] = 0x80130000;
                p.r[2] = 0x8012DF84;
                cur_pc = 0x80136B98;
            }
            0x80136B98 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80136BB0 => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[4] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[31] = 0x80136BCC;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = 0x801414CC; return;
            }
            0x80136BCC => {
                cyc += 2;
                p.r[31] = 0x80136BD4;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8014510C; return;
            }
            0x80136BD4 => {
                cyc += 4;
                p.r[17] = 0x80160000;
                p.r[17] = 0x8016475C;
                p.r[31] = 0x80136BE4;
                p.r[4] = 0x8016475C;
                p.cycles = cyc; p.pc = 0x8012BE5C; return;
            }
            0x80136BE4 => {
                cyc += 4;
                p.r[18] = 0x00000000;
                p.r[4] = p.r[17];
                p.r[31] = 0x80136BF4;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x8013793C; return;
            }
            0x80136BF4 => {
                cyc += 3;
                p.r[3] = 0x00000001;
                let b_taken = p.r[2] == p.r[3];
                cur_pc = if b_taken { 0x80136C14 } else { 0x80136C00 };
            }
            0x80136C00 => {
                cyc += 2;
                p.r[31] = 0x80136C08;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8013793C; return;
            }
            0x80136C08 => {
                cyc += 3;
                p.r[3] = 0x00000002;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x80136C18 } else { 0x80136C14 };
            }
            0x80136C14 => {
                cyc += 1;
                p.r[18] = 0x00000001;
                cur_pc = 0x80136C18;
            }
            0x80136C18 => {
                cyc += 2;
                let b_taken = p.r[18] == 0u32;
                p.r[2] = 0x00000002;
                p.cycles = cyc; p.pc = if b_taken { 0x80136D74 } else { 0x80136C20 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80136c20(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80136C20 => {
                cyc += 2;
                let b_taken = p.r[16] == p.r[2];
                p.r[2] = if (p.r[16] as i32) < 3 { 1 } else { 0 };
                cur_pc = if b_taken { 0x80136C38 } else { 0x80136C28 };
            }
            0x80136C28 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000001;
                cur_pc = if b_taken { 0x80136C50 } else { 0x80136C30 };
            }
            0x80136C30 => {
                cyc += 2;
                let b_taken = p.r[16] != p.r[2];
                p.r[16] = 0x00000000;
                cur_pc = if b_taken { 0x80136C54 } else { 0x80136C38 };
            }
            0x80136C38 => {
                cyc += 4;
                p.r[4] = 0x80160000;
                p.r[4] = 0x8016475C;
                p.r[31] = 0x80136C48;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80137814; return;
            }
            0x80136C48 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x80136D74; return;
            }
            0x80136C50 => {
                cyc += 1;
                p.r[16] = 0x00000000;
                cur_pc = 0x80136C54;
            }
            0x80136C54 => {
                cyc += 4;
                p.r[17] = 0x80160000;
                p.r[17] = 0x8016475C;
                p.r[31] = 0x80136C64;
                p.r[4] = 0x8016475C;
                p.cycles = cyc; p.pc = 0x80137808; return;
            }
            0x80136C64 => {
                cyc += 3;
                p.r[3] = 0x00000004;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x80136C80 } else { 0x80136C70 };
            }
            0x80136C70 => {
                cyc += 2;
                p.r[31] = 0x80136C78;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x801377D8; return;
            }
            0x80136C78 => {
                cyc += 2;
                p.r[2] = p.r[2] & 0xFF;
                p.r[16] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                cur_pc = 0x80136C80;
            }
            0x80136C80 => {
                cyc += 2;
                let b_taken = p.r[16] == 0u32;
                cur_pc = if b_taken { 0x80136CA8 } else { 0x80136C88 };
            }
            0x80136C88 => {
                cyc += 2;
                p.r[31] = 0x80136C90;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801414CC; return;
            }
            0x80136C90 => {
                cyc += 2;
                p.r[31] = 0x80136C98;
                p.cycles = cyc; p.pc = 0x80121BAC; return;
            }
            0x80136C98 => {
                cyc += 4;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D00D4;
                p.cycles = cyc; p.pc = 0x80136D48; return;
            }
            0x80136CA8 => {
                cyc += 2;
                p.r[31] = 0x80136CB0;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x80137808; return;
            }
            0x80136CB0 => {
                cyc += 3;
                p.r[2] = if (p.r[2] as i32) < 8 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80136D0C } else { 0x80136CBC };
            }
            0x80136CBC => {
                cyc += 2;
                p.r[31] = 0x80136CC4;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x80137808; return;
            }
            0x80136CC4 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x80136CD0;
                p.r[5] = p.r[2].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = 0x80137814; return;
            }
            0x80136CD0 => {
                cyc += 2;
                p.r[31] = 0x80136CD8;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x80137808; return;
            }
            0x80136CD8 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x80136CE4;
                p.r[5] = p.r[2];
                p.cycles = cyc; p.pc = 0x8012AFE8; return;
            }
            0x80136CE4 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x80136CF0;
                p.r[16] = p.r[2];
                p.cycles = cyc; p.pc = 0x80137924; return;
            }
            0x80136CF0 => {
                cyc += 3;
                p.r[4] = p.r[17];
                p.r[31] = 0x80136CFC;
                p.r[5] = p.r[16].wrapping_sub(p.r[2]);
                p.cycles = cyc; p.pc = 0x80137918; return;
            }
            0x80136CFC => {
                cyc += 4;
                p.r[2] = 0x80130000;
                p.r[2] = 0x801334C0;
                p.cycles = cyc; p.pc = 0x80136D7C; return;
            }
            0x80136D0C => {
                cyc += 2;
                p.r[31] = 0x80136D14;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x8013793C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80136d14(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80136D14 => {
                cyc += 3;
                p.r[3] = 0x00000001;
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x80136D30 } else { 0x80136D20 };
            }
            0x80136D20 => {
                cyc += 4;
                p.r[2] = 0x80130000;
                p.r[2] = 0x80136D98;
                cur_pc = 0x80136D7C;
            }
            0x80136D30 => {
                cyc += 2;
                p.r[31] = 0x80136D38;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801414CC; return;
            }
            0x80136D38 => {
                cyc += 2;
                p.r[31] = 0x80136D40;
                p.cycles = cyc; p.pc = 0x80121BAC; return;
            }
            0x80136D40 => {
                cyc += 2;
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800D00E8;
                cur_pc = 0x80136D48;
            }
            0x80136D48 => {
                cyc += 2;
                p.r[31] = 0x80136D50;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80121C64; return;
            }
            0x80136D50 => {
                cyc += 6;
                p.r[4] = 0x00000001;
                p.r[5] = 0x80040000;
                p.r[5] = 0x80048270;
                p.r[6] = 0x00000000;
                p.r[31] = 0x80136D68;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80121C8C; return;
            }
            0x80136D68 => {
                cyc += 3;
                p.r[4] = 0x0000012C;
                p.r[31] = 0x80136D74;
                p.r[5] = 0x00000258;
                p.cycles = cyc; p.pc = 0x801290CC; return;
            }
            0x80136D74 => {
                cyc += 2;
                p.r[2] = 0x80130000;
                p.r[2] = 0x8012DF84;
                cur_pc = 0x80136D7C;
            }
            0x80136D7C => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80136D98 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.r[18] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.r[19] = 0x80160000;
                p.r[19] = 0x8016475C;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                cur_pc = 0x80136DBC;
            }
            0x80136DBC => {
                cyc += 2;
                p.r[31] = 0x80136DC4;
                p.r[4] = p.r[19];
                p.cycles = cyc; p.pc = 0x80137924; return;
            }
            0x80136DC4 => {
                cyc += 3;
                p.r[2] = if (p.r[18] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[19];
                cur_pc = if b_taken { 0x80136EAC } else { 0x80136DD0 };
            }
            0x80136DD0 => {
                cyc += 2;
                p.r[31] = 0x80136DD8;
                p.r[5] = p.r[18];
                p.cycles = cyc; p.pc = 0x8013788C; return;
            }
            0x80136DD8 => {
                cyc += 8;
                p.r[4] = p.r[19];
                p.r[5] = p.r[18];
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[17] = p.r[2] << 1;
                p.r[17] = p.r[17].wrapping_add(p.r[2]);
                p.r[31] = 0x80136DF8;
                p.r[17] = p.r[17] << 2;
                p.cycles = cyc; p.pc = 0x8013788C; return;
            }
            0x80136DF8 => {
                cyc += 8;
                p.r[4] = p.r[19];
                p.r[5] = p.r[18];
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[16] = p.r[2] << 1;
                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.r[31] = 0x80136E18;
                p.r[16] = p.r[16] << 2;
                p.cycles = cyc; p.pc = 0x8013788C; return;
            }
            0x80136E18 => {
                cyc += 19;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[3] = p.r[2] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[17]);
                p.r[5] = p.r32(p.r[1].wrapping_add(0x000048C4));
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[6] = p.r32(p.r[1].wrapping_add(0x000048C8));
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[3]);
                p.r[7] = p.r32(p.r[1].wrapping_add(0x000048CC));
                p.r[4] = p.r[19];
                p.r[2] = 0x80130000;
                p.r[2] = 0x8012B82C;
                p.r[31] = 0x80136E64;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.cycles = cyc; p.pc = 0x8012B898; return;
            }
            0x80136E64 => {
                cyc += 3;
                p.r[4] = p.r[19];
                p.r[31] = 0x80136E70;
                p.r[5] = p.r[18];
                p.cycles = cyc; p.pc = 0x8013788C; return;
            }
            0x80136E70 => {
                cyc += 5;
                p.r[2] = p.r[2] << 24;
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.r[3] = 0x00000004;
                let b_taken = p.r[2] == p.r[3];
                p.r[4] = p.r[19];
                cur_pc = if b_taken { 0x80136EA4 } else { 0x80136E84 };
            }
            0x80136E84 => {
                cyc += 8;
                p.r[2] = 0x80130000;
                p.r[2] = 0x8012D024;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[5] = 0x800D0000;
                p.r[5] = 0x800D0240;
                p.r[6] = 0x00000076;
                p.r[31] = 0x80136EA4;
                p.r[7] = 0x00000001;
                p.cycles = cyc; p.pc = 0x8012B898; return;
            }
            0x80136EA4 => {
                cyc += 2;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                cur_pc = 0x80136DBC;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80136EAC => {
                cyc += 2;
                p.r[31] = 0x80136EB4;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801414CC; return;
            }
            0x80136EB4 => {
                cyc += 2;
                p.r[31] = 0x80136EBC;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x8014510C; return;
            }
            0x80136EBC => {
                cyc += 5;
                p.r[4] = 0x00000000;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000140;
                p.r[31] = 0x80136ED0;
                p.r[7] = 0x000000F0;
                p.cycles = cyc; p.pc = 0x80121BE4; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80136ed0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80136ED0 => {
                cyc += 3;
                p.r[4] = 0x00000000;
                p.r[31] = 0x80136EDC;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80121D38; return;
            }
            0x80136EDC => {
                cyc += 2;
                p.r[31] = 0x80136EE4;
                p.cycles = cyc; p.pc = 0x80121BAC; return;
            }
            0x80136EE4 => {
                cyc += 10;
                p.r[2] = 0x80130000;
                p.r[2] = 0x80136A3C;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80136F0C => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.r[4] = 0x00000000;
                p.r[5] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[31] = 0x80136F28;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.cycles = cyc; p.pc = 0x8012DD74; return;
            }
            0x80136F28 => {
                cyc += 5;
                p.r[16] = 0x80130000;
                p.r[16] = 0x8012DF84;
                p.r[4] = 0x8012DF84;
                let b_taken = p.r[16] == 0u32;
                p.r[17] = 0x8012DF84;
                cur_pc = if b_taken { 0x80136F54 } else { 0x80136F3C };
            }
            0x80136F3C => {
                cyc += 2;
                let j_tgt = p.r[16];
                p.r[31] = 0x80136F44;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80136F44 => {
                cyc += 4;
                p.r[4] = p.r[16];
                p.r[16] = p.r[2];
                let b_taken = p.r[16] != 0u32;
                cur_pc = if b_taken { 0x80136F3C } else { 0x80136F54 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80136F54 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80136F6C => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[31] = 0x80136F88;
                p.cycles = cyc; p.pc = 0x801220B0; return;
            }
            0x80136F88 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x00000018));
                                let j_tgt = p.r[3];
                p.r[31] = 0x80136F98;
                p.r[4] = p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80136F98 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[31] = 0x80136FA4;
                p.r[5] = p.r[2];
                p.cycles = cyc; p.pc = 0x80137388; return;
            }
            0x80136FA4 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80136FB8 => {
                cyc += 16;
                p.r[2] = p.r[4];
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800D03AC;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800D038C;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800D025C;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[5]);
                p.w32(p.r[2].wrapping_add(0x00000010), p.r[6]);
                p.w32(p.r[2].wrapping_add(0x00000014), p.r[5]);
                p.w32(p.r[2].wrapping_add(0x00000018), p.r[7]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80136FF8 => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000010)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801370D0; return; }
                cur_pc = 0x80137018;
            }
            0x80137018 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[31] = 0x80137024;
                p.cycles = cyc; p.pc = 0x80137620; return;
            }
            0x80137024 => {
                cyc += 7;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x60385];
                p.r[2] = p.r[2] & 0xFFFF;
                p.r[2] = p.r[2] << 3;
                p.r[2] = if (p.r[2] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80137058 } else { 0x80137040 };
            }
            0x80137040 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[31] = 0x8013704C;
                p.cycles = cyc; p.pc = 0x80137620; return;
            }
            0x8013704C => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFFFF;
                p.r[4] = p.r[2] << 3;
                cur_pc = 0x8013705C;
            }
            0x80137058 => {
                cyc += 1;
                p.r[4] = p.r[3];
                cur_pc = 0x8013705C;
            }
            0x8013705C => {
                cyc += 6;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x60389];
                                p.r[2] = if (p.r[3] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[4];
                cur_pc = if b_taken { 0x80137078 } else { 0x80137074 };
            }
            0x80137074 => {
                cyc += 1;
                p.r[5] = p.r[3];
                cur_pc = 0x80137078;
            }
            0x80137078 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x6038A];
                p.r[1] = 0x80180000;
                p.w32_ram(0x60383, p.r[5]);
                p.r[3] = p.r[2];
                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8013709C } else { 0x80137098 };
            }
            0x80137098 => {
                cyc += 1;
                p.r[3] = p.r[4];
                cur_pc = 0x8013709C;
            }
            0x8013709C => {
                cyc += 7;
                p.r[4] = 0x00000000;
                p.r[5] = p.r[3] << 16;
                p.r[5] = ((p.r[5] as i32) >> 16) as u32;
                p.r[1] = 0x80180000;
                p.w32_ram(0x60383, p.r[3]);
                p.r[31] = 0x801370B8;
                p.r[6] = p.r[5];
                p.cycles = cyc; p.pc = 0x80145F8C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801370b8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801370B8 => {
                cyc += 4;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x60383];
                p.r[31] = 0x801370C8;
                p.cycles = cyc; p.pc = 0x800D3620; return;
            }
            0x801370C8 => {
                cyc += 2;
                cur_pc = 0x801371EC;
            }
            0x801370D0 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[31] = 0x801370DC;
                p.cycles = cyc; p.pc = 0x80137620; return;
            }
            0x801370DC => {
                cyc += 8;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x60388];
                p.r[2] = p.r[2] & 0xFFFF;
                p.r[3] = p.r[2] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                p.r[3] = if (p.r[3] as i32) < (p.r[4] as i32) { 1 } else { 0 };
                let b_taken = p.r[3] == 0u32;
                cur_pc = if b_taken { 0x80137118 } else { 0x801370FC };
            }
            0x801370FC => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[31] = 0x80137108;
                p.cycles = cyc; p.pc = 0x80137620; return;
            }
            0x80137108 => {
                cyc += 4;
                p.r[2] = p.r[2] & 0xFFFF;
                p.r[3] = p.r[2] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[2]);
                cur_pc = 0x8013711C;
            }
            0x80137118 => {
                cyc += 1;
                p.r[3] = p.r[4];
                cur_pc = 0x8013711C;
            }
            0x8013711C => {
                cyc += 6;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x60389];
                                p.r[2] = if (p.r[4] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[3];
                cur_pc = if b_taken { 0x80137138 } else { 0x80137134 };
            }
            0x80137134 => {
                cyc += 1;
                p.r[5] = p.r[4];
                cur_pc = 0x80137138;
            }
            0x80137138 => {
                cyc += 8;
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x6038A];
                p.r[1] = 0x80180000;
                p.w32_ram(0x60386, p.r[5]);
                p.r[8] = p.r[2];
                p.r[2] = if (p.r[3] as i32) < (p.r[8] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8013715C } else { 0x80137158 };
            }
            0x80137158 => {
                cyc += 1;
                p.r[8] = p.r[3];
                cur_pc = 0x8013715C;
            }
            0x8013715C => {
                cyc += 21;
                p.r[7] = 0x80180000;
                p.r[7] = p.ram[0x602F2];
                                p.r[3] = p.r32(p.r[7].wrapping_add(0x000000C8));
                                p.r[4] = p.r16(p.r[3].wrapping_add(0x00000008)) as u32;
                p.r[5] = 0x00000018;
                p.r[6] = 0x00000000;
                p.r[2] = 0x00000063;
                p.r[1] = 0x80180000;
                p.w32_ram(0x60386, p.r[8]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0xFFFFFFFF;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x0000000C));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                p.r[4] = p.r[7].wrapping_add(p.r[4]);
                let j_tgt = p.r[2];
                p.r[31] = 0x801371B0;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801371B0 => {
                cyc += 4;
                p.r[4] = 0x80180000;
                p.r[4] = p.ram[0x602F2];
                p.r[31] = 0x801371C0;
                p.cycles = cyc; p.pc = 0x80160428; return;
            }
            0x801371C0 => {
                cyc += 11;
                p.r[3] = 0x80180000;
                p.r[3] = p.ram[0x602F2];
                                p.r[2] = p.r32(p.r[3].wrapping_add(0x000000C8));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x801371EC;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801371EC => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80137200 => {
                cyc += 19;
                p.r[2] = p.r[4];
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800D03AC;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800D038C;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800D026C;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0xFFFFFFFF;
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[5]);
                p.w16(p.r[2].wrapping_add(0x00000010), p.r[6] as u16);
                p.w32(p.r[2].wrapping_add(0x00000004), p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000004));
                                p.w32(p.r[2], p.r[3]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013724C => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[31] = 0x80137268;
                p.cycles = cyc; p.pc = 0x801220B0; return;
            }
            0x80137268 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[31] = 0x80137274;
                p.r[5] = p.r[2];
                p.cycles = cyc; p.pc = 0x80122078; return;
            }
            0x80137274 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80137288 => {
                cyc += 15;
                p.r[2] = p.r[4];
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800D03AC;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800D038C;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800D027C;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[5]);
                p.w32(p.r[2].wrapping_add(0x00000010), p.r[6]);
                p.w32(p.r[2].wrapping_add(0x00000014), p.r[5]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801372C4 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[2] = p.r16(p.r[16].wrapping_add(0x00000008)) as u32;
                                let b_taken = p.r[2] == 0u32;
                p.r[17] = p.r[5];
                if b_taken { p.cycles = cyc; p.pc = 0x80137370; return; }
                cur_pc = 0x801372E8;
            }
            0x801372E8 => {
                cyc += 2;
                p.r[31] = 0x801372F0;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801414CC; return;
            }
            0x801372F0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000003C)) as u32;
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x8013733C; return; }
                cur_pc = 0x80137300;
            }
            0x80137300 => {
                cyc += 13;
                p.r[4] = p.r8(p.r[16].wrapping_add(0x00000034)) as u32;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x0000003E)) as u32;
                p.r[6] = p.r16(p.r[16].wrapping_add(0x00000040)) as u32;
                p.r[2] = 0x80190000;
                p.r[2] = 0x80191260;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[7] = 0x80190000;
                p.r[7] = 0x80191254;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[17]);
                p.r[31] = 0x80137334;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.cycles = cyc; p.pc = 0x80113A14; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80137334(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80137334 => {
                cyc += 2;
                cur_pc = 0x80137370;
            }
            0x8013733C => {
                cyc += 13;
                p.r[4] = p.r8(p.r[16].wrapping_add(0x00000034)) as u32;
                p.r[5] = p.r16(p.r[16].wrapping_add(0x0000003E)) as u32;
                p.r[6] = p.r16(p.r[16].wrapping_add(0x00000040)) as u32;
                p.r[2] = 0x80190000;
                p.r[2] = 0x80191260;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000038));
                p.r[7] = 0x80190000;
                p.r[7] = 0x80191254;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[17]);
                p.r[31] = 0x80137370;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[2]);
                p.cycles = cyc; p.pc = 0x801139D8; return;
            }
            0x80137370 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000030);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80137388 => {
                cyc += 3;
                p.w32(p.r[4].wrapping_add(0x00000038), p.r[5]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80137394 => {
                cyc += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4];
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800D028C;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.w32(p.r[17].wrapping_add(0x00000030), p.r[2]);
                p.r[4] = p.r8(p.r[17].wrapping_add(0x00000034)) as u32;
                p.r[31] = 0x801373C0;
                p.r[16] = p.r[5];
                p.cycles = cyc; p.pc = 0x801142B0; return;
            }
            0x801373C0 => {
                cyc += 3;
                p.r[16] = p.r[16] & 0x1;
                let b_taken = p.r[16] == 0u32;
                cur_pc = if b_taken { 0x801373D4 } else { 0x801373CC };
            }
            0x801373CC => {
                cyc += 2;
                p.r[31] = 0x801373D4;
                p.r[4] = p.r[17];
                p.cycles = cyc; p.pc = 0x80145EC4; return;
            }
            0x801373D4 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801373EC => {
                cyc += 17;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.r[21] = p.r[6];
                p.r[6] = p.r16(p.r[29].wrapping_add(0x00000048)) as u32;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r16(p.r[29].wrapping_add(0x00000040)) as u32;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r16(p.r[29].wrapping_add(0x00000044)) as u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[5];
                p.r[5] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.r[31] = 0x80137430;
                p.r[17] = p.r[7];
                p.cycles = cyc; p.pc = 0x80123E98; return;
            }
            0x80137430 => {
                cyc += 13;
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800D028C;
                p.w32(p.r[16].wrapping_add(0x00000030), p.r[2]);
                p.w8(p.r[16].wrapping_add(0x00000034), p.r[20] as u8);
                p.w32(p.r[16].wrapping_add(0x00000038), p.r[21]);
                p.w8(p.r[16].wrapping_add(0x0000003C), p.r[17] as u8);
                p.w16(p.r[16].wrapping_add(0x0000003E), p.r[18] as u16);
                p.w16(p.r[16].wrapping_add(0x00000040), p.r[19] as u16);
                p.r[4] = p.r8(p.r[16].wrapping_add(0x00000034)) as u32;
                p.r[5] = 0x000000FF;
                p.r[6] = 0x000000A1;
                p.r[31] = 0x80137464;
                p.r[7] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80114284; return;
            }
            0x80137464 => {
                cyc += 11;
                p.r[2] = p.r[16];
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
            0x80137490 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000030)) as u32;
                                p.r[2] = p.r[2] << 24;
                let j_tgt = p.r[31];
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801374A4 => {
                cyc += 3;
                p.w8(p.r[4].wrapping_add(0x00000030), p.r[5] as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801374B0 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x801374C0;
                p.cycles = cyc; p.pc = 0x8012381C; return;
            }
            0x801374C0 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801374D0 => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[31] = 0x801374EC;
                p.cycles = cyc; p.pc = 0x80137620; return;
            }
            0x801374EC => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFFFF;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80137514 } else { 0x801374F8 };
            }
            0x801374F8 => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[31] = 0x80137504;
                p.cycles = cyc; p.pc = 0x80137620; return;
            }
            0x80137504 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.r[31] = 0x80137514;
                p.r[5] = p.r[2] & 0xFFFF;
                p.cycles = cyc; p.pc = 0x80137614; return;
            }
            0x80137514 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80137528 => {
                cyc += 18;
                p.r[2] = p.r[4];
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800D03AC;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800D038C;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800D02AC;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0xFFFFFFFF;
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[5]);
                p.w32(p.r[2].wrapping_add(0x00000004), p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000004));
                                p.w32(p.r[2], p.r[3]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80137570 => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[31] = 0x8013758C;
                p.cycles = cyc; p.pc = 0x80137620; return;
            }
            0x8013758C => {
                cyc += 4;
                p.r[2] = p.r[2] & 0xFFFF;
                p.r[2] = if p.r[2] < 0x00000010 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801375B8; return; }
                cur_pc = 0x8013759C;
            }
            0x8013759C => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[31] = 0x801375A8;
                p.cycles = cyc; p.pc = 0x80137620; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801375a8(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801375A8 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.r[31] = 0x801375B8;
                p.r[5] = p.r[2] & 0xFFFF;
                p.cycles = cyc; p.pc = 0x80137614; return;
            }
            0x801375B8 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801375CC => {
                cyc += 18;
                p.r[2] = p.r[4];
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800D03AC;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800D038C;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800D02BC;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0xFFFFFFFF;
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[5]);
                p.w32(p.r[2].wrapping_add(0x00000004), p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000004));
                                p.w32(p.r[2], p.r[3]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80137614 => {
                cyc += 3;
                p.w8(p.r[4].wrapping_add(0x00000210), p.r[5] as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80137620 => {
                cyc += 3;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000210)) as u32;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013762C => {
                cyc += 25;
                p.r[2] = 0x2AAA0000;
                p.r[2] = 0x2AAAAAAB;
                p.op_mult(p.r[5], p.r[2]);
                p.r[3] = ((p.r[5] as i32) >> 31) as u32;
                p.r[8] = p.hi;
                p.r[3] = p.r[8].wrapping_sub(p.r[3]);
                p.r[2] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 1;
                p.r[5] = p.r[5].wrapping_sub(p.r[2]);
                p.r[2] = p.r[5] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 3;
                p.r[4] = p.r[4].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000094));
                p.r[3] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.w32(p.r[6], p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000098));
                                p.w32(p.r[7], p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x0000009C));
                                p.w32(p.r[3], p.r[2]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80137690 => {
                cyc += 45;
                p.r[5] = p.r16(p.r[4].wrapping_add(0x0000012A)) as u32;
                p.r[6] = p.r16(p.r[4].wrapping_add(0x00000128)) as u32;
                p.r[5] = p.r[5] & 0xFFFF;
                p.r[2] = p.r[5] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[3] = p.r[2] << 6;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[5]);
                p.r[2] = p.r[2] << 5;
                p.r[6] = p.r[6] & 0xFFFF;
                p.r[3] = p.r[6] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[6]);
                p.r[3] = p.r[3] << 3;
                p.r[3] = p.r[3].wrapping_sub(p.r[6]);
                p.r[3] = p.r[3] << 4;
                p.r[5] = p.r16(p.r[4].wrapping_add(0x00000126)) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[6]);
                p.r[3] = p.r[3] << 4;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[6] = p.r16(p.r[4].wrapping_add(0x00000124)) as u32;
                p.r[5] = p.r[5] & 0xFFFF;
                p.r[3] = p.r[5] << 5;
                p.r[3] = p.r[3].wrapping_sub(p.r[5]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[3] = p.r[3] << 3;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[6] = p.r[6] & 0xFFFF;
                p.r[3] = p.r[6] << 1;
                p.r[3] = p.r[3].wrapping_add(p.r[6]);
                p.r[3] = p.r[3] << 3;
                p.r[5] = p.r16(p.r[4].wrapping_add(0x00000122)) as u32;
                p.r[3] = p.r[3].wrapping_add(p.r[6]);
                p.r[3] = p.r[3] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[4] = p.r16(p.r[4].wrapping_add(0x00000120)) as u32;
                p.r[3] = p.r[5] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[3] = p.r[3] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                let j_tgt = p.r[31];
                p.r[2] = p.r[4].wrapping_add(p.r[2]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80137744 => {
                cyc += 6;
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000010));
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000014)) as u32;
                                p.w8(p.r[3], p.r[2] as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013775C => {
                cyc += 15;
                p.r[2] = p.r[4];
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800D03AC;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800D037C;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800D02FC;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[5]);
                p.w32(p.r[2].wrapping_add(0x00000010), p.r[6]);
                p.w8(p.r[2].wrapping_add(0x00000014), p.r[7] as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80137798 => {
                cyc += 5;
                p.r[5] = p.r[5] & 0xFF;
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000026)) as u32;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801377AC => {
                cyc += 5;
                p.r[5] = p.r[5] & 0xFF;
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                p.w8(p.r[4].wrapping_add(0x00000026), p.r[6] as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801377C0 => {
                cyc += 3;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000025)) as u32;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801377CC => {
                cyc += 3;
                p.w8(p.r[4].wrapping_add(0x00000025), p.r[5] as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801377D8 => {
                cyc += 3;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000024)) as u32;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801377E4 => {
                cyc += 3;
                p.w8(p.r[4].wrapping_add(0x00000024), p.r[5] as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801377F0 => {
                cyc += 3;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000001D)) as u32;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801377FC => {
                cyc += 3;
                p.w8(p.r[4].wrapping_add(0x0000001D), p.r[5] as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80137808 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000018));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80137814 => {
                cyc += 3;
                p.w32(p.r[4].wrapping_add(0x00000018), p.r[5]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80137820 => {
                cyc += 3;
                p.r[2] = if (p.r[6] as i32) < 7 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                cur_pc = if b_taken { 0x80137830 } else { 0x8013782C };
            }
            0x8013782C => {
                cyc += 1;
                p.r[6] = 0x00000006;
                cur_pc = 0x80137830;
            }
            0x80137830 => {
                cyc += 3;
                p.w8(p.r[4].wrapping_add(0x00000014), p.r[6] as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013783C => {
                cyc += 6;
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x0000000A)) as u32;
                                p.r[2] = p.r[2] << 24;
                let j_tgt = p.r[31];
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80137854 => {
                cyc += 4;
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                p.w8(p.r[4].wrapping_add(0x0000000A), p.r[6] as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80137864(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80137864 => {
                cyc += 2;
                p.r[3] = 0x00000000;
                p.r[5] = 0xFFFFFFFF;
                cur_pc = 0x8013786C;
            }
            0x8013786C => {
                cyc += 6;
                p.r[2] = p.r[4].wrapping_add(p.r[3]);
                p.w8(p.r[2].wrapping_add(0x0000000A), p.r[5] as u8);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 13 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x8013786C } else { 0x80137884 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80137884 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013788C => {
                cyc += 6;
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000008)) as u32;
                                p.r[2] = p.r[2] << 24;
                let j_tgt = p.r[31];
                p.r[2] = ((p.r[2] as i32) >> 24) as u32;
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801378A4 => {
                cyc += 4;
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                p.w8(p.r[4].wrapping_add(0x00000008), p.r[6] as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801378B4 => {
                cyc += 2;
                p.r[3] = 0x00000000;
                p.r[5] = 0xFFFFFFFF;
                cur_pc = 0x801378BC;
            }
            0x801378BC => {
                cyc += 6;
                p.r[2] = p.r[4].wrapping_add(p.r[3]);
                p.w8(p.r[2].wrapping_add(0x00000008), p.r[5] as u8);
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < 13 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x801378BC } else { 0x801378D4 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801378D4 => {
                cyc += 2;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801378DC => {
                cyc += 3;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000007)) as u32;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801378E8 => {
                cyc += 3;
                p.w8(p.r[4].wrapping_add(0x00000007), p.r[5] as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801378F4 => {
                cyc += 3;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000006)) as u32;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80137900 => {
                cyc += 3;
                p.w8(p.r[4].wrapping_add(0x00000006), p.r[5] as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013790C => {
                cyc += 3;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000005)) as u32;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80137918 => {
                cyc += 3;
                p.w8(p.r[4].wrapping_add(0x00000005), p.r[5] as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80137924 => {
                cyc += 3;
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000004)) as u32;
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80137930 => {
                cyc += 3;
                p.w8(p.r[4].wrapping_add(0x00000004), p.r[5] as u8);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8013793C => {
                cyc += 3;
                p.r[2] = p.r32(p.r[4]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80137948 => {
                cyc += 3;
                p.w32(p.r[4], p.r[5]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80137954 => {
                cyc += 16;
                p.r[9] = p.r[4];
                p.r[10] = p.r[5];
                p.r[2] = p.r32(p.r[10]);
                p.r[3] = p.r8(p.r[10].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r8(p.r[10].wrapping_add(0x00000005)) as u32;
                p.r[5] = p.r8(p.r[10].wrapping_add(0x00000006)) as u32;
                p.r[6] = p.r8(p.r[10].wrapping_add(0x00000007)) as u32;
                p.w32(p.r[9], p.r[2]);
                p.w8(p.r[9].wrapping_add(0x00000004), p.r[3] as u8);
                p.w8(p.r[9].wrapping_add(0x00000005), p.r[4] as u8);
                p.w8(p.r[9].wrapping_add(0x00000006), p.r[5] as u8);
                p.w8(p.r[9].wrapping_add(0x00000007), p.r[6] as u8);
                p.r[2] = p.r8(p.r[9].wrapping_add(0x00000004)) as u32;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[4] = 0x00000000;
                cur_pc = if b_taken { 0x801379B8 } else { 0x80137994 };
            }
            0x80137994 => {
                cyc += 1;
                p.r[2] = p.r[10].wrapping_add(p.r[4]);
                cur_pc = 0x80137998;
            }
            0x80137998 => {
                cyc += 8;
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000008)) as u32;
                p.r[2] = p.r[9].wrapping_add(p.r[4]);
                p.w8(p.r[2].wrapping_add(0x00000008), p.r[3] as u8);
                p.r[2] = p.r8(p.r[9].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[10].wrapping_add(p.r[4]);
                cur_pc = if b_taken { 0x80137998 } else { 0x801379B8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801379B8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[9].wrapping_add(0x00000005)) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[4] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x801379EC; return; }
                cur_pc = 0x801379C8;
            }
            0x801379C8 => {
                cyc += 1;
                p.r[2] = p.r[10].wrapping_add(p.r[4]);
                cur_pc = 0x801379CC;
            }
            0x801379CC => {
                cyc += 8;
                p.r[3] = p.r8(p.r[2].wrapping_add(0x0000000A)) as u32;
                p.r[2] = p.r[9].wrapping_add(p.r[4]);
                p.w8(p.r[2].wrapping_add(0x0000000A), p.r[3] as u8);
                p.r[2] = p.r8(p.r[9].wrapping_add(0x00000005)) as u32;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[10].wrapping_add(p.r[4]);
                if !b_taken { p.cycles = cyc; p.pc = 0x801379EC; return; }
                cur_pc = 0x801379CC;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_801379ec(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x801379EC => {
                cyc += 4;
                p.r[2] = p.r8(p.r[9].wrapping_add(0x00000004)) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[4] = 0x00000000;
                cur_pc = if b_taken { 0x80137A20 } else { 0x801379FC };
            }
            0x801379FC => {
                cyc += 1;
                p.r[2] = p.r[10].wrapping_add(p.r[4]);
                cur_pc = 0x80137A00;
            }
            0x80137A00 => {
                cyc += 8;
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000014)) as u32;
                p.r[2] = p.r[9].wrapping_add(p.r[4]);
                p.w8(p.r[2].wrapping_add(0x00000014), p.r[3] as u8);
                p.r[2] = p.r8(p.r[9].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[10].wrapping_add(p.r[4]);
                cur_pc = if b_taken { 0x80137A00 } else { 0x80137A20 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80137A20 => {
                cyc += 18;
                p.r[2] = p.r32(p.r[10].wrapping_add(0x00000018));
                p.r[3] = p.r8(p.r[10].wrapping_add(0x0000001C)) as u32;
                p.r[4] = p.r8(p.r[10].wrapping_add(0x0000001D)) as u32;
                p.r[5] = p.r8(p.r[10].wrapping_add(0x0000001E)) as u32;
                p.r[6] = p.r32(p.r[10].wrapping_add(0x00000020));
                p.r[7] = p.r8(p.r[10].wrapping_add(0x00000024)) as u32;
                p.r[8] = p.r8(p.r[10].wrapping_add(0x00000025)) as u32;
                p.w32(p.r[9].wrapping_add(0x00000018), p.r[2]);
                p.w8(p.r[9].wrapping_add(0x0000001C), p.r[3] as u8);
                p.w8(p.r[9].wrapping_add(0x0000001D), p.r[4] as u8);
                p.w8(p.r[9].wrapping_add(0x0000001E), p.r[5] as u8);
                p.w32(p.r[9].wrapping_add(0x00000020), p.r[6]);
                p.w8(p.r[9].wrapping_add(0x00000024), p.r[7] as u8);
                p.w8(p.r[9].wrapping_add(0x00000025), p.r[8] as u8);
                p.r[2] = p.r8(p.r[9].wrapping_add(0x00000004)) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[4] = 0x00000000;
                cur_pc = if b_taken { 0x80137A8C } else { 0x80137A68 };
            }
            0x80137A68 => {
                cyc += 1;
                p.r[2] = p.r[10].wrapping_add(p.r[4]);
                cur_pc = 0x80137A6C;
            }
            0x80137A6C => {
                cyc += 8;
                p.r[3] = p.r8(p.r[2].wrapping_add(0x00000026)) as u32;
                p.r[2] = p.r[9].wrapping_add(p.r[4]);
                p.w8(p.r[2].wrapping_add(0x00000026), p.r[3] as u8);
                p.r[2] = p.r8(p.r[9].wrapping_add(0x00000004)) as u32;
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = p.r[10].wrapping_add(p.r[4]);
                cur_pc = if b_taken { 0x80137A6C } else { 0x80137A8C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80137A8C => {
                cyc += 8;
                p.r[2] = p.r8(p.r[10].wrapping_add(0x00000028)) as u32;
                p.r[3] = p.r8(p.r[10].wrapping_add(0x00000029)) as u32;
                p.w8(p.r[9].wrapping_add(0x00000028), p.r[2] as u8);
                p.r[2] = p.r[9];
                p.w8(p.r[9].wrapping_add(0x00000029), p.r[3] as u8);
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80137AAC => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = p.r32(p.r[2].wrapping_add(0x0000000C));
                p.r[5] = p.r32(p.r[2].wrapping_add(0x00000010));
                p.r[31] = 0x80137AC8;
                p.cycles = cyc; p.pc = 0x80137F10; return;
            }
            0x80137AC8 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80137AD8 => {
                cyc += 14;
                p.r[2] = p.r[4];
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800D03AC;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800D037C;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800D030C;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[5]);
                p.w32(p.r[2].wrapping_add(0x00000010), p.r[6]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80137B10 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[31] = 0x80137B24;
                p.cycles = cyc; p.pc = 0x80137E78; return;
            }
            0x80137B24 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80137B34 => {
                cyc += 13;
                p.r[2] = p.r[4];
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800D03AC;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800D037C;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800D031C;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[5]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80137B68 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[31] = 0x80137B7C;
                p.cycles = cyc; p.pc = 0x80137EC8; return;
            }
            0x80137B7C => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80137B8C => {
                cyc += 13;
                p.r[2] = p.r[4];
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800D03AC;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800D037C;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800D032C;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[5]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80137BC0 => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[31] = 0x80137BDC;
                p.cycles = cyc; p.pc = 0x80137E44; return;
            }
            0x80137BDC => {
                cyc += 2;
                p.r[31] = 0x80137BE4;
                p.r[4] = p.r[2];
                p.cycles = cyc; p.pc = 0x80137FC4; return;
            }
            0x80137BE4 => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[31] = 0x80137BF0;
                p.r[5] = p.r[16].wrapping_add(0x00000010);
                p.cycles = cyc; p.pc = 0x8014DA30; return;
            }
            0x80137BF0 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80137C04 => {
                cyc += 17;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800D03AC;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800D037C;
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = 0x800D0000;
                p.r[2] = 0x800D033C;
                p.r[4] = p.r[16].wrapping_add(0x00000010);
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.w32(p.r[16].wrapping_add(0x0000000C), p.r[5]);
                p.r[31] = 0x80137C48;
                p.r[5] = p.r[6];
                p.cycles = cyc; p.pc = 0x80138868; return;
            }
            0x80137C48 => {
                cyc += 6;
                p.r[2] = p.r[16];
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80137C60 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[31] = 0x80137C74;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80123E8C; return;
            }
            0x80137C74 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80137c84(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80137C84 => {
                cyc += 18;
                p.r[2] = p.r[4];
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800D03AC;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800D038C;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800D034C;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0xFFFFFFFF;
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[5]);
                p.w32(p.r[2].wrapping_add(0x00000004), p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000004));
                                p.w32(p.r[2], p.r[3]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80137CCC => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = p.r32(p.r[4].wrapping_add(0x0000000C));
                p.r[31] = 0x80137CE0;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80123E8C; return;
            }
            0x80137CE0 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80137CF0 => {
                cyc += 18;
                p.r[2] = p.r[4];
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800D03AC;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800D038C;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800D035C;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0xFFFFFFFF;
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[5]);
                p.w32(p.r[2].wrapping_add(0x00000004), p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000004));
                                p.w32(p.r[2], p.r[3]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80137D38 => {
                cyc += 8;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80137DD4 } else { 0x80137D58 };
            }
            0x80137D58 => {
                cyc += 17;
                p.r[3] = p.r32(p.r[2].wrapping_add(0x000000C8));
                                p.r[4] = p.r16(p.r[3].wrapping_add(0x00000008)) as u32;
                p.r[8] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.r[2] = 0x00000063;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = 0xFFFFFFFF;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[3].wrapping_add(0x0000000C));
                p.w32(p.r[29].wrapping_add(0x00000018), 0u32);
                p.r[5] = p.r32(p.r[16].wrapping_add(0x00000010));
                p.r[6] = p.r32(p.r[16].wrapping_add(0x00000014));
                p.r[7] = p.r32(p.r[16].wrapping_add(0x00000018));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x80137D9C;
                p.r[4] = p.r[8].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80137D9C => {
                cyc += 3;
                p.r[4] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.r[31] = 0x80137DA8;
                p.cycles = cyc; p.pc = 0x80160428; return;
            }
            0x80137DA8 => {
                cyc += 11;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000001C));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000C8));
                                p.r[4] = p.r16(p.r[2].wrapping_add(0x00000010)) as u32;
                p.r[3] = p.r32(p.r[16].wrapping_add(0x0000001C));
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000014));
                p.r[4] = p.r[4] << 16;
                p.r[4] = ((p.r[4] as i32) >> 16) as u32;
                let j_tgt = p.r[2];
                p.r[31] = 0x80137DD4;
                p.r[4] = p.r[3].wrapping_add(p.r[4]);
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80137DD4 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80137DE8 => {
                cyc += 17;
                p.r[2] = p.r[4];
                p.r[4] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800D03AC;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800D039C;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800D036C;
                p.w32(p.r[2].wrapping_add(0x00000008), p.r[3]);
                p.w32(p.r[2].wrapping_add(0x0000001C), p.r[5]);
                p.w32(p.r[2].wrapping_add(0x00000010), p.r[6]);
                p.w32(p.r[2].wrapping_add(0x00000014), p.r[7]);
                p.w32(p.r[2].wrapping_add(0x00000018), p.r[4]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80137E2C => {
                cyc += 3;
                p.w32(p.r[4].wrapping_add(0x00000958), 0u32);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80137E38 => {
                cyc += 3;
                p.w32(p.r[4].wrapping_add(0x0000092C), 0u32);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80137E44 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000038));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80137E50 => {
                cyc += 3;
                p.w32(p.r[4].wrapping_add(0x00000038), p.r[5]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80137E5C => {
                cyc += 7;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000034));
                                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x000000A8));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80137E78 => {
                cyc += 8;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x000000A4));
                p.r[5] = p.r32(p.r[4].wrapping_add(0x000000A4));
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2].wrapping_add(0xFFFFFFFF);
                p.op_div(p.r[2], p.r[5]);
                let b_taken = p.r[5] != 0u32;
                cur_pc = if b_taken { 0x80137E9C } else { 0x80137E98 };
            }
            0x80137E98 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80137E98); return;
            }
            0x80137E9C => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[5] != p.r[1];
                p.r[1] = 0x80000000;
                cur_pc = if b_taken { 0x80137EB4 } else { 0x80137EA8 };
            }
            0x80137EA8 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x80137EB4 } else { 0x80137EB0 };
            }
            0x80137EB0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80137EB0); return;
            }
            0x80137EB4 => {
                cyc += 5;
                p.r[3] = p.hi;
                                p.w32(p.r[4].wrapping_add(0x00000034), p.r[3]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80137EC8 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000034));
                p.r[3] = p.r32(p.r[4].wrapping_add(0x000000A4));
                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.op_div(p.r[2], p.r[3]);
                let b_taken = p.r[3] != 0u32;
                cur_pc = if b_taken { 0x80137EE4 } else { 0x80137EE0 };
            }
            0x80137EE0 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80137EE0); return;
            }
            0x80137EE4 => {
                cyc += 3;
                p.r[1] = 0xFFFFFFFF;
                let b_taken = p.r[3] != p.r[1];
                p.r[1] = 0x80000000;
                p.cycles = cyc; p.pc = if b_taken { 0x80137EFC } else { 0x80137EF0 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80137ef0(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80137EF0 => {
                cyc += 2;
                let b_taken = p.r[2] != p.r[1];
                cur_pc = if b_taken { 0x80137EFC } else { 0x80137EF8 };
            }
            0x80137EF8 => {
                cyc += 1;
                p.cycles = cyc; p.on_break(0x80137EF8); return;
            }
            0x80137EFC => {
                cyc += 5;
                p.r[3] = p.hi;
                                p.w32(p.r[4].wrapping_add(0x00000034), p.r[3]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80137F10 => {
                cyc += 3;
                p.w32(p.r[4].wrapping_add(0x00000034), p.r[5]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80137F1C => {
                cyc += 3;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000030));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80137F28 => {
                cyc += 3;
                p.w32(p.r[4].wrapping_add(0x0000002C), p.r[5]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80137F34 => {
                cyc += 11;
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000010)) as u32;
                p.r[3] = p.r16(p.r[29].wrapping_add(0x00000014)) as u32;
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000018)) as u32;
                p.w32(p.r[4].wrapping_add(0x00000010), p.r[5]);
                p.w32(p.r[4].wrapping_add(0x00000014), p.r[6]);
                p.w32(p.r[4].wrapping_add(0x00000018), p.r[7]);
                p.w16(p.r[4].wrapping_add(0x0000001C), p.r[2] as u16);
                p.w16(p.r[4].wrapping_add(0x0000001E), p.r[3] as u16);
                p.w16(p.r[4].wrapping_add(0x00000020), p.r[8] as u16);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80137F60 => {
                cyc += 9;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[7];
                p.r[5] = p.r[5] & 0xFFFF;
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x80137F84;
                p.r[6] = p.r[6] & 0xFFFF;
                p.cycles = cyc; p.pc = 0x80123E98; return;
            }
            0x80137F84 => {
                cyc += 11;
                p.r[2] = p.r[16];
                p.r[3] = 0x800D0000;
                p.r[3] = 0x800CF4C4;
                p.w32(p.r[2].wrapping_add(0x00000030), p.r[3]);
                p.w32(p.r[2].wrapping_add(0x00000034), p.r[17]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80137FB0 => {
                cyc += 5;
                p.r[2] = p.r[4];
                p.w16(p.r[2], p.r[5] as u16);
                p.w32(p.r[2].wrapping_add(0x00000004), 0u32);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80137FC4 => {
                cyc += 3;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000028));
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80137FD0 => {
                cyc += 31;
                p.r[12] = p.r[4];
                p.r[4] = 0x00010000;
                p.r[10] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[11] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[13] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[2] = 0x80180000;
                p.r[2] = p.ram[0x60356];
                p.r[9] = p.r8(p.r[28].wrapping_add(0x000006D8)) as u32;
                p.r[4] = 0x00012C00;
                p.r[3] = 0x00010000;
                p.r[5] = p.r[5] ^ 0x1;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[12], p.r[2]);
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w32(p.r[12].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w32(p.r[12].wrapping_add(0x00000008), 0u32);
                p.w32(p.r[12].wrapping_add(0x0000000C), p.r[2]);
                p.w32(p.r[12].wrapping_add(0x00000020), p.r[5]);
                p.w32(p.r[12].wrapping_add(0x0000002C), 0u32);
                p.w16(p.r[12].wrapping_add(0x00000010), p.r[6] as u16);
                p.w16(p.r[12].wrapping_add(0x00000012), p.r[7] as u16);
                p.w16(p.r[12].wrapping_add(0x00000014), p.r[8] as u16);
                p.w16(p.r[12].wrapping_add(0x00000016), p.r[13] as u16);
                p.w16(p.r[12].wrapping_add(0x00000018), p.r[10] as u16);
                p.w16(p.r[12].wrapping_add(0x0000001A), p.r[11] as u16);
                p.w16(p.r[12].wrapping_add(0x0000001C), p.r[8] as u16);
                p.w16(p.r[12].wrapping_add(0x0000001E), p.r[13] as u16);
                let b_taken = p.r[9] == 0u32;
                p.r[2] = 0x00000010;
                p.cycles = cyc; p.pc = if b_taken { 0x80138050 } else { 0x8013804C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

