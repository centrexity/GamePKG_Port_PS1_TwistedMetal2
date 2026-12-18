// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::psx::Psx;

pub fn dispatch(p: &mut Psx) {
    let v_pc = p.pc;
    if v_pc < 0x80121144 {
        if v_pc >= 0x8012001C && v_pc <= 0x8012031C { f_8012001c(p); return; }
        if v_pc >= 0x80120328 && v_pc <= 0x80120620 { f_80120328(p); return; }
        if v_pc >= 0x8012062C && v_pc <= 0x80120894 { f_8012062c(p); return; }
        if v_pc >= 0x80120898 && v_pc <= 0x80120B70 { f_80120898(p); return; }
        if v_pc >= 0x80120B80 && v_pc <= 0x80120D04 { f_80120b80(p); return; }
        if v_pc >= 0x80120D08 && v_pc <= 0x80120EF4 { f_80120d08(p); return; }
        if v_pc >= 0x80120F34 && v_pc <= 0x80121134 { f_80120f34(p); return; }
    } else {
        if v_pc >= 0x80121144 && v_pc <= 0x80121358 { f_80121144(p); return; }
        if v_pc >= 0x80121368 && v_pc <= 0x80121568 { f_80121368(p); return; }
        if v_pc >= 0x80121580 && v_pc <= 0x80121764 { f_80121580(p); return; }
        if v_pc >= 0x8012179C && v_pc <= 0x80121A00 { f_8012179c(p); return; }
        if v_pc >= 0x80121A04 && v_pc <= 0x80121BE4 { f_80121a04(p); return; }
        if v_pc >= 0x80121C14 && v_pc <= 0x80121E58 { f_80121c14(p); return; }
        if v_pc >= 0x80121E64 && v_pc <= 0x80121F38 { f_80121e64(p); return; }
        if v_pc >= 0x80121F40 && v_pc <= 0x80121FE8 { f_80121f40(p); return; }
    }
    p.on_uncompiled();
}

pub fn f_8012001c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8012001C => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0xFFFFE4F8;
                cur_pc = if b_taken { 0x80120164 } else { 0x80120028 };
            }
            0x80120028 => {
                cyc += 7;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61EC9, p.r[2]);
                p.r[2] = 0x00000A00;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61ECA, p.r[2]);
                p.r[2] = 0x000014A0;
                cur_pc = 0x80120158;
            }
            0x80120044 => {
                cyc += 24;
                p.r[2] = 0x0000000C;
                p.r[3] = 0x00000004;
                p.r[1] = 0x80190000;
                p.w32_ram(0x6244B, p.r[2]);
                p.r[2] = 0x00000003;
                p.r[1] = 0x80190000;
                p.w16_ram(0x6263B, 0, p.r[2] as u16);
                p.r[2] = 0x00000005;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62875, p.r[2]);
                p.r[2] = 0x00000007;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62A8A, p.r[2]);
                p.r[2] = 0x00000006;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62426, 0, p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.w32_ram(0x62660, p.r[16]);
                p.r[1] = 0x80190000;
                p.w16_ram(0x62850, 0, p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.w16_ram(0x62A65, 0, p.r[2] as u16);
                p.r[31] = 0x801200A4;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x801200A4 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000DE0;
                cur_pc = if b_taken { 0x80120164 } else { 0x801200B0 };
            }
            0x801200B0 => {
                cyc += 7;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61EC9, p.r[2]);
                p.r[2] = 0x00000770;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61ECA, p.r[2]);
                p.r[2] = 0x000014F0;
                cur_pc = 0x80120158;
            }
            0x801200CC => {
                cyc += 26;
                p.r[2] = 0x00000038;
                p.r[1] = 0x80190000;
                p.w32_ram(0x6244B, p.r[2]);
                p.r[2] = 0x00000037;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62426, 0, p.r[2] as u16);
                p.r[2] = 0x0000003A;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62660, p.r[2]);
                p.r[2] = 0x00000039;
                p.r[1] = 0x80190000;
                p.w16_ram(0x6263B, 0, p.r[2] as u16);
                p.r[2] = 0x0000003C;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62875, p.r[2]);
                p.r[2] = 0x0000003D;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62850, 0, p.r[2] as u16);
                p.r[2] = 0x00000035;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62A8A, p.r[2]);
                p.r[2] = 0x00000034;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62A65, 0, p.r[2] as u16);
                p.r[31] = 0x80120134;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80120134 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000640;
                cur_pc = if b_taken { 0x80120164 } else { 0x80120140 };
            }
            0x80120140 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61EC9, p.r[2]);
                p.r[2] = 0x00000410;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61ECA, p.r[2]);
                p.r[2] = 0x00001540;
                cur_pc = 0x80120158;
            }
            0x80120158 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x00000600), p.r[16]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61ECB, p.r[2]);
                cur_pc = 0x80120164;
            }
            0x80120164 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80120178 => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x00000001;
                let b_taken = p.r[4] == p.r[16];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                cur_pc = if b_taken { 0x80120224 } else { 0x8012018C };
            }
            0x8012018C => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000002;
                cur_pc = if b_taken { 0x801201A8 } else { 0x80120198 };
            }
            0x80120198 => {
                cyc += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0x00000003;
                cur_pc = if b_taken { 0x801202B4 } else { 0x801201A0 };
            }
            0x801201A0 => {
                cyc += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0x00000002;
                if b_taken { p.cycles = cyc; p.pc = 0x80120344; return; }
                cur_pc = 0x801201A8;
            }
            0x801201A8 => {
                cyc += 24;
                p.r[1] = 0x80190000;
                p.w32_ram(0x6244B, p.r[2]);
                p.r[2] = 0x0000000E;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62426, 0, p.r[2] as u16);
                p.r[2] = 0x00000005;
                p.r[1] = 0x80190000;
                p.w16_ram(0x6263B, 0, p.r[2] as u16);
                p.r[2] = 0x00000014;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62875, p.r[2]);
                p.r[2] = 0x0000000D;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62850, 0, p.r[2] as u16);
                p.r[2] = 0x00000016;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62A8A, p.r[2]);
                p.r[2] = 0x00000013;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62660, p.r[16]);
                p.r[1] = 0x80190000;
                p.w16_ram(0x62A65, 0, p.r[2] as u16);
                p.r[31] = 0x80120208;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80120208 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x000007D0;
                if b_taken { p.cycles = cyc; p.pc = 0x801203D8; return; }
                cur_pc = 0x80120214;
            }
            0x80120214 => {
                cyc += 4;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61EC9, p.r[2]);
                p.r[2] = 0x00000CD0;
                p.cycles = cyc; p.pc = 0x801203C0; return;
            }
            0x80120224 => {
                cyc += 26;
                p.r[2] = 0x00000011;
                p.r[1] = 0x80190000;
                p.w32_ram(0x6244B, p.r[2]);
                p.r[2] = 0x00000018;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62426, 0, p.r[2] as u16);
                p.r[2] = 0x0000000F;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62660, p.r[2]);
                p.r[2] = 0x00000012;
                p.r[1] = 0x80190000;
                p.w16_ram(0x6263B, 0, p.r[2] as u16);
                p.r[2] = 0x0000001E;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62875, p.r[2]);
                p.r[2] = 0x0000001A;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62850, 0, p.r[2] as u16);
                p.r[2] = 0x0000002D;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62A8A, p.r[2]);
                p.r[2] = 0x0000001D;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62A65, 0, p.r[2] as u16);
                p.r[31] = 0x8012028C;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8012028C => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0xFFFFFCE0;
                if b_taken { p.cycles = cyc; p.pc = 0x801203D8; return; }
                cur_pc = 0x80120298;
            }
            0x80120298 => {
                cyc += 7;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61EC9, p.r[2]);
                p.r[2] = 0xFFFFF5B0;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61ECA, p.r[2]);
                p.r[2] = 0x000001E0;
                p.cycles = cyc; p.pc = 0x801203CC; return;
            }
            0x801202B4 => {
                cyc += 26;
                p.r[2] = 0x00000023;
                p.r[1] = 0x80190000;
                p.w32_ram(0x6244B, p.r[2]);
                p.r[2] = 0x00000022;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62426, 0, p.r[2] as u16);
                p.r[2] = 0x0000002B;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62660, p.r[2]);
                p.r[2] = 0x00000024;
                p.r[1] = 0x80190000;
                p.w16_ram(0x6263B, 0, p.r[2] as u16);
                p.r[2] = 0x0000001B;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62875, p.r[2]);
                p.r[2] = 0x00000020;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62850, 0, p.r[2] as u16);
                p.r[2] = 0x00000027;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62A8A, p.r[2]);
                p.r[2] = 0x00000026;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62A65, 0, p.r[2] as u16);
                p.r[31] = 0x8012031C;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8012031C => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000C30;
                p.cycles = cyc; p.pc = if b_taken { 0x801203D8 } else { 0x80120328 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80120328(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80120328 => {
                cyc += 7;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61EC9, p.r[2]);
                p.r[2] = 0xFFFFF380;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61ECA, p.r[2]);
                p.r[2] = 0x00000230;
                cur_pc = 0x801203CC;
            }
            0x80120344 => {
                cyc += 25;
                p.r[2] = 0x0000000E;
                p.r[3] = 0x00000013;
                p.r[1] = 0x80190000;
                p.w32_ram(0x6244B, p.r[2]);
                p.r[2] = 0x0000000F;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62660, p.r[2]);
                p.r[2] = 0x0000001A;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62875, p.r[2]);
                p.r[2] = 0x00000017;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62850, 0, p.r[2] as u16);
                p.r[2] = 0x0000001B;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62A8A, p.r[2]);
                p.r[2] = 0x00000016;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62426, 0, p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.w16_ram(0x6263B, 0, p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.w16_ram(0x62A65, 0, p.r[2] as u16);
                p.r[31] = 0x801203A8;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x801203A8 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000780;
                cur_pc = if b_taken { 0x801203D8 } else { 0x801203B4 };
            }
            0x801203B4 => {
                cyc += 3;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61EC9, p.r[2]);
                p.r[2] = 0xFFFFFCE0;
                cur_pc = 0x801203C0;
            }
            0x801203C0 => {
                cyc += 3;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61ECA, p.r[2]);
                p.r[2] = 0x00000280;
                cur_pc = 0x801203CC;
            }
            0x801203CC => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x00000600), p.r[16]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61ECB, p.r[2]);
                cur_pc = 0x801203D8;
            }
            0x801203D8 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801203EC => {
                cyc += 5;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x00000001;
                let b_taken = p.r[4] == p.r[16];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                cur_pc = if b_taken { 0x801204A8 } else { 0x80120400 };
            }
            0x80120400 => {
                cyc += 3;
                p.r[2] = if (p.r[4] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[2] = 0x00000042;
                cur_pc = if b_taken { 0x80120420 } else { 0x8012040C };
            }
            0x8012040C => {
                cyc += 3;
                p.r[2] = 0x00000002;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0x00000003;
                cur_pc = if b_taken { 0x80120534 } else { 0x80120418 };
            }
            0x80120418 => {
                cyc += 2;
                let b_taken = p.r[4] == p.r[2];
                p.r[2] = 0x00000042;
                cur_pc = if b_taken { 0x801205B8 } else { 0x80120420 };
            }
            0x80120420 => {
                cyc += 25;
                p.r[1] = 0x80190000;
                p.w32_ram(0x6244B, p.r[2]);
                p.r[2] = 0x00000086;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62426, 0, p.r[2] as u16);
                p.r[2] = 0x00000048;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62660, p.r[2]);
                p.r[2] = 0x0000004A;
                p.r[1] = 0x80190000;
                p.w16_ram(0x6263B, 0, p.r[2] as u16);
                p.r[2] = 0x00000046;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62875, p.r[2]);
                p.r[2] = 0x0000004C;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62850, 0, p.r[2] as u16);
                p.r[2] = 0x00000044;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62A8A, p.r[2]);
                p.r[2] = 0x0000004B;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62A65, 0, p.r[2] as u16);
                p.r[31] = 0x80120484;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80120484 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0xFFFFF9C0;
                if b_taken { p.cycles = cyc; p.pc = 0x80120650; return; }
                cur_pc = 0x80120490;
            }
            0x80120490 => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61EC9, p.r[2]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61ECA, p.r[2]);
                p.r[2] = 0x00000640;
                p.cycles = cyc; p.pc = 0x80120644; return;
            }
            0x801204A8 => {
                cyc += 25;
                p.r[2] = 0x00000032;
                p.r[3] = 0x0000003A;
                p.r[1] = 0x80190000;
                p.w32_ram(0x6244B, p.r[2]);
                p.r[2] = 0x00000031;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62660, p.r[2]);
                p.r[2] = 0x00000032;
                p.r[1] = 0x80190000;
                p.w16_ram(0x6263B, 0, p.r[2] as u16);
                p.r[2] = 0x00000039;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62875, p.r[2]);
                p.r[2] = 0x00000033;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62A8A, p.r[2]);
                p.r[2] = 0x00000034;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62426, 0, p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.w16_ram(0x62850, 0, p.r[3] as u16);
                p.r[1] = 0x80190000;
                p.w16_ram(0x62A65, 0, p.r[2] as u16);
                p.r[31] = 0x8012050C;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x8012050C => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0xFFFFF9C0;
                if b_taken { p.cycles = cyc; p.pc = 0x80120650; return; }
                cur_pc = 0x80120518;
            }
            0x80120518 => {
                cyc += 7;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61EC9, p.r[2]);
                p.r[2] = 0xFFFFD800;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61ECA, p.r[2]);
                p.r[2] = 0x00000280;
                p.cycles = cyc; p.pc = 0x80120644; return;
            }
            0x80120534 => {
                cyc += 23;
                p.r[2] = 0x0000000B;
                p.r[1] = 0x80190000;
                p.w32_ram(0x6244B, p.r[2]);
                p.r[2] = 0x0000000C;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62426, 0, p.r[2] as u16);
                p.r[2] = 0x00000020;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62660, p.r[2]);
                p.r[2] = 0x0000000B;
                p.r[1] = 0x80190000;
                p.w16_ram(0x6263B, 0, p.r[2] as u16);
                p.r[2] = 0x00000001;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62875, p.r[16]);
                p.r[1] = 0x80190000;
                p.w16_ram(0x62850, 0, 0u32 as u16);
                p.r[1] = 0x80190000;
                p.w32_ram(0x62A8A, p.r[4]);
                p.r[1] = 0x80190000;
                p.w16_ram(0x62A65, 0, p.r[2] as u16);
                p.r[31] = 0x80120590;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80120590 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00000190;
                if b_taken { p.cycles = cyc; p.pc = 0x80120650; return; }
                cur_pc = 0x8012059C;
            }
            0x8012059C => {
                cyc += 7;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61EC9, p.r[2]);
                p.r[2] = 0xFFFFEE80;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61ECA, p.r[2]);
                p.r[2] = 0x00000280;
                p.cycles = cyc; p.pc = 0x80120644; return;
            }
            0x801205B8 => {
                cyc += 26;
                p.r[2] = 0x0000002D;
                p.r[1] = 0x80190000;
                p.w32_ram(0x6244B, p.r[2]);
                p.r[2] = 0x0000002C;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62426, 0, p.r[2] as u16);
                p.r[2] = 0x0000002E;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62660, p.r[2]);
                p.r[2] = 0x0000002D;
                p.r[1] = 0x80190000;
                p.w16_ram(0x6263B, 0, p.r[2] as u16);
                p.r[2] = 0x0000002A;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62875, p.r[2]);
                p.r[2] = 0x0000002B;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62850, 0, p.r[2] as u16);
                p.r[2] = 0x00000029;
                p.r[1] = 0x80190000;
                p.w32_ram(0x62A8A, p.r[2]);
                p.r[2] = 0x0000002A;
                p.r[1] = 0x80190000;
                p.w16_ram(0x62A65, 0, p.r[2] as u16);
                p.r[31] = 0x80120620;
                p.cycles = cyc; p.pc = 0x80138888; return;
            }
            0x80120620 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[2] = 0x00001388;
                p.cycles = cyc; p.pc = if b_taken { 0x80120650 } else { 0x8012062C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012062c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8012062C => {
                cyc += 6;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61EC9, p.r[2]);
                p.r[2] = 0xFFFFD850;
                p.r[1] = 0x80180000;
                p.w32_ram(0x61ECA, p.r[2]);
                p.r[2] = 0x00000258;
                cur_pc = 0x80120644;
            }
            0x80120644 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x00000600), p.r[16]);
                p.r[1] = 0x80180000;
                p.w32_ram(0x61ECB, p.r[2]);
                cur_pc = 0x80120650;
            }
            0x80120650 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80120664 => {
                cyc += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = 0x00000000;
                p.r[4] = p.r[4] << 16;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = ((p.r[4] as i32) >> 16) as u32;
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = 0x80160000;
                p.r[17] = 0x80162F64;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                cur_pc = 0x80120694;
            }
            0x80120694 => {
                cyc += 13;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[19]);
                p.r[2] = p.r8(p.r[1].wrapping_add(0x00000BA4)) as u32;
                p.r[1] = 0x80160000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.r[4] = p.r8(p.r[1].wrapping_add(0x00002F64)) as u32;
                p.r[16] = p.r[16].wrapping_add(0x00000005);
                p.r[2] = p.r[2].wrapping_add(p.r[17]);
                p.r[5] = p.r8(p.r[2].wrapping_add(0x00000001)) as u32;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.r[6] = p.r[19];
                p.r[31] = 0x801206C8;
                p.r[17] = p.r[17].wrapping_add(0x00000005);
                p.cycles = cyc; p.pc = 0x80150F70; return;
            }
            0x801206C8 => {
                cyc += 3;
                p.r[2] = if (p.r[18] as i32) < 43 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80120694 } else { 0x801206D4 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801206D4 => {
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
            0x801206F4 => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.r[2] = p.r[4] & 0xFF;
                p.r[2] = if p.r[2] < 0x00000004 { 1 } else { 0 };
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                cur_pc = if b_taken { 0x80120730 } else { 0x8012070C };
            }
            0x8012070C => {
                cyc += 7;
                p.r[16] = p.r[5] << 16;
                p.r[16] = ((p.r[16] as i32) >> 16) as u32;
                p.r[1] = 0x80180000;
                p.r[1] = p.r[1].wrapping_add(p.r[16]);
                p.w8(p.r[1].wrapping_add(0x00000BA4), p.r[4] as u8);
                p.r[31] = 0x80120728;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80120664; return;
            }
            0x80120728 => {
                cyc += 2;
                p.r[31] = 0x80120730;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80150FC0; return;
            }
            0x80120730 => {
                cyc += 5;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80120744 => {
                cyc += 6;
                p.r[11] = p.r[4];
                p.r[9] = p.r32(p.r[11].wrapping_add(0x0000000C));
                p.r[2] = p.r32(p.r[11].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                let b_taken = p.r[2] == 0u32;
                p.r[10] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x801209DC; return; }
                cur_pc = 0x8012075C;
            }
            0x8012075C => {
                cyc += 1;
                p.r[12] = 0x01800000;
                cur_pc = 0x80120760;
            }
            0x80120760 => {
                cyc += 5;
                p.r[2] = p.r8(p.r[9]) as u32;
                                p.r[2] = p.r[2] & 0x7F;
                let b_taken = (p.r[2] as i32) <= 0;
                if b_taken { p.cycles = cyc; p.pc = 0x801209C0; return; }
                cur_pc = 0x80120774;
            }
            0x80120774 => {
                cyc += 41;
                p.r[2] = p.r8(p.r[9].wrapping_add(0x0000000F)) as u32;
                p.r[3] = p.r[9].wrapping_add(0x00000010);
                p.r[4] = p.r32(p.r[28].wrapping_add(0x0000067C));
                p.r[2] = p.r[2] >> 2;
                p.r[2] = p.r[2] & 0x1C;
                p.r[7] = p.r[3].wrapping_add(p.r[2]);
                p.r[5] = p.r[7].wrapping_add(0x00000004);
                p.r[3] = p.r8(p.r[5].wrapping_add(0x00000002)) as u32;
                p.r[2] = p.r[4] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r[2] << 2;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000660));
                p.r[3] = p.r[3] & 0x1F;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[6] = p.r[3].wrapping_add(p.r[4]);
                p.r[2] = p.r32(p.r[6].wrapping_add(0x0000000C));
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000010));
                p.r[8] = p.r[7];
                p.r[2] = ((p.r[2] as i32) >> 4) as u32;
                p.r[2] = p.r[2] & 0x3F;
                p.r[3] = p.r[3] & 0x3FF;
                p.r[3] = p.r[3] << 6;
                p.r[2] = p.r[2] | p.r[3];
                p.w16(p.r[8].wrapping_add(0x00000002), p.r[2] as u16);
                p.r[2] = p.r32(p.r[6]);
                p.r[3] = p.r32(p.r[5]);
                p.r[4] = 0xFFE00000;
                p.r[4] = 0xFFE0FFFF;
                p.r[3] = p.r[3] & p.r[4];
                p.r[2] = p.r[2] & 0x1F;
                p.r[2] = p.r[2] << 16;
                p.r[3] = p.r[3] | p.r[2];
                p.w32(p.r[5], p.r[3]);
                p.r[2] = p.r32(p.r[5]);
                                p.r[2] = p.r[2] & p.r[12];
                let b_taken = p.r[2] != 0u32;
                p.r[7] = p.r[5];
                cur_pc = if b_taken { 0x80120844 } else { 0x80120818 };
            }
            0x80120818 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000004));
                                let b_taken = (p.r[4] as i32) >= 0;
                p.r[2] = p.r[4];
                cur_pc = if b_taken { 0x8012082C } else { 0x80120828 };
            }
            0x80120828 => {
                cyc += 1;
                p.r[2] = p.r[4].wrapping_add(0x0000003F);
                cur_pc = 0x8012082C;
            }
            0x8012082C => {
                cyc += 6;
                p.r[2] = ((p.r[2] as i32) >> 6) as u32;
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[2] = p.r[2] << 6;
                p.r[2] = p.r[4].wrapping_sub(p.r[2]);
                p.r[6] = p.r[2] << 2;
                p.cycles = cyc; p.pc = 0x801208A8; return;
            }
            0x80120844 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[5]);
                p.r[3] = 0x00800000;
                p.r[2] = p.r[2] & p.r[12];
                let b_taken = p.r[2] != p.r[3];
                cur_pc = if b_taken { 0x80120884 } else { 0x80120858 };
            }
            0x80120858 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000004));
                                let b_taken = (p.r[4] as i32) >= 0;
                p.r[2] = p.r[4];
                cur_pc = if b_taken { 0x8012086C } else { 0x80120868 };
            }
            0x80120868 => {
                cyc += 1;
                p.r[2] = p.r[4].wrapping_add(0x0000003F);
                cur_pc = 0x8012086C;
            }
            0x8012086C => {
                cyc += 6;
                p.r[2] = ((p.r[2] as i32) >> 6) as u32;
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[2] = p.r[2] << 6;
                p.r[2] = p.r[4].wrapping_sub(p.r[2]);
                p.r[6] = p.r[2] << 1;
                p.cycles = cyc; p.pc = 0x801208A8; return;
            }
            0x80120884 => {
                cyc += 4;
                p.r[4] = p.r32(p.r[6].wrapping_add(0x00000004));
                                let b_taken = (p.r[4] as i32) >= 0;
                p.r[2] = p.r[4];
                if b_taken { p.cycles = cyc; p.pc = 0x80120898; return; }
                cur_pc = 0x80120894;
            }
            0x80120894 => {
                cyc += 1;
                p.r[2] = p.r[4].wrapping_add(0x0000003F);
                p.cycles = cyc; p.pc = 0x80120898; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80120898(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80120898 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[6].wrapping_add(0x00000008));
                p.r[6] = ((p.r[2] as i32) >> 6) as u32;
                p.r[2] = p.r[6] << 6;
                p.r[6] = p.r[4].wrapping_sub(p.r[2]);
                cur_pc = 0x801208A8;
            }
            0x801208A8 => {
                cyc += 6;
                p.r[4] = p.r[3] & 0xFF;
                p.r[2] = p.r32(p.r[9]);
                                p.r[2] = p.r[2] & 0x80;
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80120924 } else { 0x801208C0 };
            }
            0x801208C0 => {
                cyc += 6;
                p.r[2] = p.r8(p.r[9]) as u32;
                                p.r[2] = p.r[2] & 0x7F;
                p.r[2] = if (p.r[2] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[7] = p.r[7].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x801208DC } else { 0x801208D8 };
            }
            0x801208D8 => {
                cyc += 1;
                p.r[7] = p.r[7].wrapping_add(0x00000004);
                cur_pc = 0x801208DC;
            }
            0x801208DC => {
                cyc += 18;
                p.r[7] = p.r[7].wrapping_add(0x00000004);
                p.r[3] = p.r32(p.r[7]);
                p.r[2] = 0xFFFF83FF;
                p.r[3] = p.r[3] & p.r[2];
                p.r[2] = p.r[6] << 7;
                p.r[2] = p.r[2] & 0x7C00;
                p.r[3] = p.r[3] | p.r[2];
                p.w32(p.r[7], p.r[3]);
                p.r[3] = p.r32(p.r[7]);
                p.r[2] = 0xFFF00000;
                p.r[2] = 0xFFF07FFF;
                p.r[3] = p.r[3] & p.r[2];
                p.r[2] = p.r[4] >> 3;
                p.r[2] = p.r[2] << 15;
                p.r[3] = p.r[3] | p.r[2];
                p.w32(p.r[7], p.r[3]);
                cur_pc = 0x801209C0;
            }
            0x80120924 => {
                cyc += 31;
                p.r[2] = p.r8(p.r[8]) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.w8(p.r[8], p.r[2] as u8);
                p.r[2] = p.r8(p.r[8].wrapping_add(0x00000001)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w8(p.r[8].wrapping_add(0x00000001), p.r[2] as u8);
                p.r[2] = p.r8(p.r[5]) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.w8(p.r[5], p.r[2] as u8);
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000001)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w8(p.r[5].wrapping_add(0x00000001), p.r[2] as u8);
                p.r[5] = p.r[7].wrapping_add(0x00000004);
                p.r[2] = p.r8(p.r[5]) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.w8(p.r[5], p.r[2] as u8);
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000001)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w8(p.r[5].wrapping_add(0x00000001), p.r[2] as u8);
                p.r[2] = p.r8(p.r[9]) as u32;
                                p.r[2] = p.r[2] & 0x7F;
                p.r[2] = if (p.r[2] as i32) < 4 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x801209C0 } else { 0x801209A0 };
            }
            0x801209A0 => {
                cyc += 8;
                p.r[2] = p.r8(p.r[5]) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[6]);
                p.w8(p.r[5], p.r[2] as u8);
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000001)) as u32;
                                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w8(p.r[5].wrapping_add(0x00000001), p.r[2] as u8);
                cur_pc = 0x801209C0;
            }
            0x801209C0 => {
                cyc += 7;
                p.r[2] = p.r8(p.r[9].wrapping_add(0x00000002)) as u32;
                p.r[3] = p.r32(p.r[11].wrapping_add(0x00000010));
                p.r[10] = p.r[10].wrapping_add(0x00000001);
                p.r[2] = p.r[2] << 2;
                p.r[3] = if p.r[10] < p.r[3] { 1 } else { 0 };
                let b_taken = p.r[3] != 0u32;
                p.r[9] = p.r[9].wrapping_add(p.r[2]);
                if b_taken { p.cycles = cyc; p.pc = 0x80120760; return; }
                cur_pc = 0x801209DC;
            }
            0x801209DC => {
                cyc += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801209E8 => {
                cyc += 29;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000670));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF78);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[5]);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[6]);
                p.r[3] = p.r[8] << 2;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.w32(p.r[29].wrapping_add(0x0000006C), p.r[19]);
                p.r[19] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000084), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000080), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x0000007C), p.r[23]);
                p.w32(p.r[29].wrapping_add(0x00000078), p.r[22]);
                p.w32(p.r[29].wrapping_add(0x00000074), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000070), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000068), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[16]);
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[4] = p.r32(p.r[3]);
                p.r[2] = p.r[8] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[8]);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[18] = 0x00000000;
                p.r[21] = 0x00000000;
                p.w32(p.r[28].wrapping_add(0x0000067C), p.r[6]);
                p.r[2] = p.r[2] << 2;
                p.r[31] = 0x80120A5C;
                p.r[16] = p.r[2].wrapping_add(p.r[8]);
                p.cycles = cyc; p.pc = 0x801218CC; return;
            }
            0x80120A5C => {
                cyc += 3;
                p.r[5] = p.r[2];
                let b_taken = p.r[5] == 0u32;
                p.r[3] = p.r[16] << 2;
                cur_pc = if b_taken { 0x80120AB8 } else { 0x80120A68 };
            }
            0x80120A68 => {
                cyc += 20;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000660));
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000004));
                p.r[3] = p.r[3].wrapping_add(p.r[16]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[4]);
                p.w32(p.r[3], p.r[2]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000008));
                                p.w32(p.r[3].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x0000000C));
                                p.w32(p.r[3].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000010));
                                p.w32(p.r[3].wrapping_add(0x0000000C), p.r[2]);
                p.r[4] = p.r32(p.r[5].wrapping_add(0x00000014));
                p.r[2] = 0x00000001;
                p.w32(p.r[3].wrapping_add(0x00000010), p.r[4]);
                p.cycles = cyc; p.pc = 0x80120D08; return;
            }
            0x80120AB8 => {
                cyc += 11;
                p.w32(p.r[29].wrapping_add(0x00000038), 0u32);
                p.r[2] = p.r16(p.r[19].wrapping_add(0x00000008)) as u32;
                p.r[4] = p.r16(p.r[19].wrapping_add(0x0000000A)) as u32;
                p.r[3] = p.r[16] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[16]);
                p.r[3] = p.r[3] << 2;
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[3]);
                p.r[2] = p.r[2] & 0xFFFF;
                p.r[30] = p.r[4] & 0xFFFF;
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[2]);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000038));
                cur_pc = 0x80120AE4;
            }
            0x80120AE4 => {
                cyc += 8;
                p.r[23] = 0x00000100;
                p.r[2] = if p.r[8] < 0x00000001 { 1 } else { 0 };
                p.r[8] = p.r[8].wrapping_add(0x00000001);
                p.r[2] = 0u32.wrapping_sub(p.r[2]);
                p.r[2] = p.r[2] & 0x3C0;
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[8]);
                let b_taken = p.r[18] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[2]);
                if b_taken { p.cycles = cyc; p.pc = 0x80120CC4; return; }
                cur_pc = 0x80120B04;
            }
            0x80120B04 => {
                cyc += 5;
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000040));
                                p.r[2] = if (p.r[20] as i32) < 1024 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80120CAC; return; }
                cur_pc = 0x80120B18;
            }
            0x80120B18 => {
                cyc += 2;
                let b_taken = p.r[18] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80120CAC; return; }
                cur_pc = 0x80120B20;
            }
            0x80120B20 => {
                cyc += 6;
                p.r[8] = p.r[23].wrapping_add(0x00000100);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[8]);
                p.r[8] = if (p.r[23] as i32) < (p.r[8] as i32) { 1 } else { 0 };
                p.r[22] = p.r[20].wrapping_add(0x00000100);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[8]);
                p.r[2] = if (p.r[20] as i32) < (p.r[22] as i32) { 1 } else { 0 };
                cur_pc = 0x80120B38;
            }
            0x80120B38 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[17] = p.r[20];
                if b_taken { p.cycles = cyc; p.pc = 0x80120C94; return; }
                cur_pc = 0x80120B40;
            }
            0x80120B40 => {
                cyc += 2;
                let b_taken = p.r[18] != 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80120C94; return; }
                cur_pc = 0x80120B48;
            }
            0x80120B48 => {
                cyc += 4;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000058));
                                let b_taken = p.r[8] == 0u32;
                p.r[16] = p.r[23];
                if b_taken { p.cycles = cyc; p.pc = 0x80120C74; return; }
                cur_pc = 0x80120B58;
            }
            0x80120B58 => {
                cyc += 2;
                let b_taken = p.r[18] != 0u32;
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x80120C74; return; }
                cur_pc = 0x80120B60;
            }
            0x80120B60 => {
                cyc += 2;
                p.r[31] = 0x80120B68;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x801216A8; return;
            }
            0x80120B68 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x80120C58; return; }
                cur_pc = 0x80120B70;
            }
            0x80120B70 => {
                cyc += 4;
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[5] = p.r[16];
                p.r[31] = 0x80120B80;
                p.r[7] = p.r[30];
                p.cycles = cyc; p.pc = 0x801215F8; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80120b80(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80120B80 => {
                cyc += 8;
                p.r[8] = p.r16(p.r[29].wrapping_add(0x00000030)) as u32;
                p.w16(p.r[29].wrapping_add(0x00000018), p.r[17] as u16);
                p.w16(p.r[29].wrapping_add(0x0000001A), p.r[16] as u16);
                p.w16(p.r[29].wrapping_add(0x0000001E), p.r[30] as u16);
                p.w16(p.r[29].wrapping_add(0x0000001C), p.r[8] as u16);
                p.r[5] = p.r32(p.r[19].wrapping_add(0x0000000C));
                p.r[31] = 0x80120BA0;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = 0x801416F4; return;
            }
            0x80120BA0 => {
                cyc += 2;
                p.r[31] = 0x80120BA8;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801414CC; return;
            }
            0x80120BA8 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[19]);
                                p.r[2] = p.r[2] >> 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[21] = 0x00000001;
                cur_pc = if b_taken { 0x80120C24 } else { 0x80120BC0 };
            }
            0x80120BC0 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[19]);
                                p.r[2] = p.r[2] & 0x7;
                let b_taken = p.r[2] != 0u32;
                p.r[4] = 0x00000010;
                cur_pc = if b_taken { 0x80120BF0 } else { 0x80120BD4 };
            }
            0x80120BD4 => {
                cyc += 7;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000028));
                                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.r[6] = p.r32(p.r[19].wrapping_add(0x00000018));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000020));
                cur_pc = 0x80120C18;
            }
            0x80120BF0 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[19]);
                                p.r[2] = p.r[2] & 0x7;
                let b_taken = p.r[2] != p.r[21];
                p.r[4] = 0x00000100;
                cur_pc = if b_taken { 0x80120C24 } else { 0x80120C04 };
            }
            0x80120C04 => {
                cyc += 5;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000028));
                                p.w32(p.r[29].wrapping_add(0x00000010), p.r[8]);
                p.r[6] = p.r32(p.r[19].wrapping_add(0x00000018));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000020));
                cur_pc = 0x80120C18;
            }
            0x80120C18 => {
                cyc += 2;
                p.r[31] = 0x80120C20;
                p.r[5] = 0x00000001;
                p.cycles = cyc; p.pc = 0x80120D3C; return;
            }
            0x80120C20 => {
                cyc += 1;
                p.r[21] = p.r[2];
                cur_pc = 0x80120C24;
            }
            0x80120C24 => {
                cyc += 5;
                p.r[4] = p.r32(p.r[19]);
                p.r[5] = 0x00000000;
                p.r[6] = p.r[17];
                p.r[31] = 0x80120C38;
                p.r[7] = p.r[16];
                p.cycles = cyc; p.pc = 0x80144978; return;
            }
            0x80120C38 => {
                cyc += 8;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000660));
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000048));
                p.r[18] = 0x00000001;
                p.r[2] = p.r[2] & 0x1F;
                p.r[3] = p.r[8].wrapping_add(p.r[3]);
                p.w32(p.r[3], p.r[2]);
                p.w32(p.r[3].wrapping_add(0x00000004), p.r[17]);
                p.w32(p.r[3].wrapping_add(0x00000008), p.r[16]);
                cur_pc = 0x80120C58;
            }
            0x80120C58 => {
                cyc += 5;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[16] = p.r[16].wrapping_add(p.r[30]);
                p.r[2] = if (p.r[16] as i32) < (p.r[8] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80120C74 } else { 0x80120C6C };
            }
            0x80120C6C => {
                cyc += 2;
                let b_taken = p.r[18] == 0u32;
                p.r[4] = p.r[17];
                if b_taken { p.cycles = cyc; p.pc = 0x80120B60; return; }
                cur_pc = 0x80120C74;
            }
            0x80120C74 => {
                cyc += 6;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000030));
                                p.r[17] = p.r[17].wrapping_add(p.r[8]);
                p.r[2] = if (p.r[17] as i32) < (p.r[22] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80120C94 } else { 0x80120C8C };
            }
            0x80120C8C => {
                cyc += 2;
                let b_taken = p.r[18] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80120B48; return; }
                cur_pc = 0x80120C94;
            }
            0x80120C94 => {
                cyc += 4;
                p.r[20] = p.r[20].wrapping_add(0x00000100);
                p.r[2] = if (p.r[20] as i32) < 1024 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[22] = p.r[22].wrapping_add(0x00000100);
                cur_pc = if b_taken { 0x80120CAC } else { 0x80120CA4 };
            }
            0x80120CA4 => {
                cyc += 2;
                let b_taken = p.r[18] == 0u32;
                p.r[2] = if (p.r[20] as i32) < (p.r[22] as i32) { 1 } else { 0 };
                if b_taken { p.cycles = cyc; p.pc = 0x80120B38; return; }
                cur_pc = 0x80120CAC;
            }
            0x80120CAC => {
                cyc += 4;
                p.r[23] = p.r[23].wrapping_add(0x00000100);
                p.r[2] = if (p.r[23] as i32) < 512 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80120CC4 } else { 0x80120CBC };
            }
            0x80120CBC => {
                cyc += 2;
                let b_taken = p.r[18] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80120B04; return; }
                cur_pc = 0x80120CC4;
            }
            0x80120CC4 => {
                cyc += 5;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000038));
                                p.r[2] = if (p.r[8] as i32) < 2 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80120CE0 } else { 0x80120CD8 };
            }
            0x80120CD8 => {
                cyc += 2;
                let b_taken = p.r[21] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x80120AE4; return; }
                cur_pc = 0x80120CE0;
            }
            0x80120CE0 => {
                cyc += 2;
                let b_taken = p.r[21] != 0u32;
                p.r[2] = p.r[21];
                if b_taken { p.cycles = cyc; p.pc = 0x80120D08; return; }
                cur_pc = 0x80120CE8;
            }
            0x80120CE8 => {
                cyc += 7;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[6] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[7] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[4] = 0x800D0000;
                p.r[4] = 0x800CF300;
                p.r[31] = 0x80120D04;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[30]);
                p.cycles = cyc; p.pc = 0x801388A8; return;
            }
            0x80120D04 => {
                cyc += 1;
                p.r[2] = p.r[21];
                p.cycles = cyc; p.pc = 0x80120D08; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80120d08(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80120D08 => {
                cyc += 13;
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
            0x80120D3C => {
                cyc += 26;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF98);
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000078));
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[20]);
                p.r[20] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[22]);
                p.r[22] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000048), p.r[18]);
                p.r[18] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[23]);
                p.r[23] = 0x00000000;
                p.w32(p.r[29].wrapping_add(0x00000064), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[30]);
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x0000004C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[16]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[6]);
                p.w32(p.r[29].wrapping_add(0x00000020), 0u32);
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[7]);
                p.r[2] = p.r[3] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r[2] << 2;
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[2]);
                cur_pc = 0x80120DA4;
            }
            0x80120DA4 => {
                cyc += 2;
                let b_taken = p.r[18] != 0u32;
                p.r[19] = 0x00000000;
                cur_pc = if b_taken { 0x80120EA4 } else { 0x80120DAC };
            }
            0x80120DAC => {
                cyc += 3;
                p.r[30] = p.r[23].wrapping_add(0x00000100);
                p.r[8] = if (p.r[23] as i32) < (p.r[30] as i32) { 1 } else { 0 };
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[8]);
                cur_pc = 0x80120DB8;
            }
            0x80120DB8 => {
                cyc += 4;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000030));
                                let b_taken = p.r[8] == 0u32;
                p.r[17] = p.r[23];
                cur_pc = if b_taken { 0x80120E8C } else { 0x80120DC8 };
            }
            0x80120DC8 => {
                cyc += 2;
                let b_taken = p.r[18] != 0u32;
                cur_pc = if b_taken { 0x80120E8C } else { 0x80120DD0 };
            }
            0x80120DD0 => {
                cyc += 3;
                p.r[21] = p.r[19].wrapping_add(0x00000100);
                p.r[8] = if (p.r[19] as i32) < (p.r[21] as i32) { 1 } else { 0 };
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[8]);
                cur_pc = 0x80120DDC;
            }
            0x80120DDC => {
                cyc += 4;
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000038));
                                let b_taken = p.r[8] == 0u32;
                p.r[16] = p.r[19];
                cur_pc = if b_taken { 0x80120E74 } else { 0x80120DEC };
            }
            0x80120DEC => {
                cyc += 2;
                let b_taken = p.r[18] != 0u32;
                cur_pc = if b_taken { 0x80120E74 } else { 0x80120DF4 };
            }
            0x80120DF4 => {
                cyc += 3;
                p.r[4] = p.r[16];
                p.r[31] = 0x80120E00;
                p.r[5] = p.r[17];
                p.cycles = cyc; p.pc = 0x801216A8; return;
            }
            0x80120E00 => {
                cyc += 2;
                let b_taken = p.r[2] == 0u32;
                p.r[5] = p.r[17];
                cur_pc = if b_taken { 0x80120E5C } else { 0x80120E08 };
            }
            0x80120E08 => {
                cyc += 4;
                p.r[4] = p.r[16];
                p.r[6] = p.r[20];
                p.r[31] = 0x80120E18;
                p.r[7] = p.r[22];
                p.cycles = cyc; p.pc = 0x801215F8; return;
            }
            0x80120E18 => {
                cyc += 15;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000660));
                p.r[8] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[8]);
                p.r[8] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.r[18] = 0x00000001;
                p.r[2] = p.r[8].wrapping_add(p.r[2]);
                p.w32(p.r[2].wrapping_add(0x0000000C), p.r[16]);
                p.w32(p.r[2].wrapping_add(0x00000010), p.r[17]);
                p.w16(p.r[29].wrapping_add(0x00000010), p.r[16] as u16);
                p.w16(p.r[29].wrapping_add(0x00000012), p.r[17] as u16);
                p.w16(p.r[29].wrapping_add(0x00000014), p.r[20] as u16);
                p.r[31] = 0x80120E54;
                p.w16(p.r[29].wrapping_add(0x00000016), p.r[22] as u16);
                p.cycles = cyc; p.pc = 0x801416F4; return;
            }
            0x80120E54 => {
                cyc += 2;
                p.r[31] = 0x80120E5C;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801414CC; return;
            }
            0x80120E5C => {
                cyc += 4;
                p.r[16] = p.r[16].wrapping_add(p.r[20]);
                p.r[2] = if (p.r[16] as i32) < (p.r[21] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80120E74 } else { 0x80120E6C };
            }
            0x80120E6C => {
                cyc += 2;
                let b_taken = p.r[18] == 0u32;
                cur_pc = if b_taken { 0x80120DF4 } else { 0x80120E74 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80120E74 => {
                cyc += 4;
                p.r[17] = p.r[17].wrapping_add(p.r[22]);
                p.r[2] = if (p.r[17] as i32) < (p.r[30] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80120E8C } else { 0x80120E84 };
            }
            0x80120E84 => {
                cyc += 2;
                let b_taken = p.r[18] == 0u32;
                cur_pc = if b_taken { 0x80120DDC } else { 0x80120E8C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80120E8C => {
                cyc += 4;
                p.r[19] = p.r[19].wrapping_add(0x00000100);
                p.r[2] = if (p.r[19] as i32) < 1024 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80120EA4 } else { 0x80120E9C };
            }
            0x80120E9C => {
                cyc += 2;
                let b_taken = p.r[18] == 0u32;
                cur_pc = if b_taken { 0x80120DB8 } else { 0x80120EA4 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80120EA4 => {
                cyc += 4;
                p.r[23] = p.r[23].wrapping_add(0x00000100);
                p.r[2] = if (p.r[23] as i32) < 512 { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80120EBC } else { 0x80120EB4 };
            }
            0x80120EB4 => {
                cyc += 2;
                let b_taken = p.r[18] == 0u32;
                cur_pc = if b_taken { 0x80120DA4 } else { 0x80120EBC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80120EBC => {
                cyc += 14;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000020));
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
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80120EF4 => {
                cyc += 16;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.r[6] = 0x7FFE0000;
                p.r[6] = 0x7FFE63C0;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.w32(p.r[28].wrapping_add(0x0000067C), p.r[5]);
                p.r[3] = p.r32(p.r[17]);
                p.r[2] = 0x50530000;
                p.r[2] = 0x50535844;
                let b_taken = p.r[3] == p.r[2];
                p.r[20] = p.r[17].wrapping_add(p.r[6]);
                p.cycles = cyc; p.pc = if b_taken { 0x80120F3C } else { 0x80120F34 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80120f34(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80120F34 => {
                cyc += 2;
                p.r[31] = 0x80120F3C;
                p.r[4] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x80138848; return;
            }
            0x80120F3C => {
                cyc += 5;
                p.r[17] = p.r[17].wrapping_add(0x00000004);
                p.r[3] = p.r32(p.r[17]);
                p.r[2] = 0x00000043;
                let b_taken = p.r[3] == p.r[2];
                p.r[17] = p.r[17].wrapping_add(0x0000000C);
                cur_pc = if b_taken { 0x80120F5C } else { 0x80120F50 };
            }
            0x80120F50 => {
                cyc += 3;
                p.r[17] = p.r[17].wrapping_add(0xFFFFFFF4);
                p.r[31] = 0x80120F5C;
                p.r[4] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x80138848; return;
            }
            0x80120F5C => {
                cyc += 3;
                p.r[4] = p.r32(p.r[17]);
                p.r[31] = 0x80120F68;
                p.cycles = cyc; p.pc = 0x8015166C; return;
            }
            0x80120F68 => {
                cyc += 7;
                p.r[2] = p.r32(p.r[17]);
                p.r[17] = p.r[17].wrapping_add(0x00000008);
                p.w32(p.r[28].wrapping_add(0x00000678), p.r[2]);
                p.r[19] = p.r32(p.r[17]);
                p.r[18] = 0x00000000;
                let b_taken = p.r[19] == 0u32;
                p.r[17] = p.r[17].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x80120FC8 } else { 0x80120F84 };
            }
            0x80120F84 => {
                cyc += 5;
                p.r[2] = p.r32(p.r[17]);
                                p.r[16] = p.r[2].wrapping_add(p.r[20]);
                let b_taken = p.r[16] == 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x80120FC8 } else { 0x80120F98 };
            }
            0x80120F98 => {
                cyc += 2;
                p.r[31] = 0x80120FA0;
                p.r[5] = p.r[20];
                p.cycles = cyc; p.pc = 0x80120FEC; return;
            }
            0x80120FA0 => {
                cyc += 7;
                p.r[4] = p.r[16];
                p.r[5] = p.r32(p.r[28].wrapping_add(0x00000678));
                p.r[17] = p.r[17].wrapping_add(0x00000004);
                p.r[6] = 0x800D0000;
                p.r[6] = 0x800D1DB0;
                p.r[31] = 0x80120FBC;
                p.r[18] = p.r[18].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = 0x8014ABF8; return;
            }
            0x80120FBC => {
                cyc += 3;
                p.r[2] = if p.r[18] < p.r[19] { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                cur_pc = if b_taken { 0x80120F84 } else { 0x80120FC8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80120FC8 => {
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
            0x80120FEC => {
                cyc += 11;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000668));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFF98);
                p.w32(p.r[29].wrapping_add(0x00000058), p.r[18]);
                p.r[18] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000054), p.r[17]);
                p.r[17] = 0x00000001;
                p.w32(p.r[29].wrapping_add(0x0000005C), p.r[19]);
                p.r[19] = 0x000000B1;
                p.w32(p.r[29].wrapping_add(0x00000060), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000050), p.r[16]);
                p.w32(p.r[2], p.r[4]);
                cur_pc = 0x80121018;
            }
            0x80121018 => {
                cyc += 8;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000668));
                p.r[17] = p.r[17].wrapping_add(0xFFFFFFFF);
                p.r[2] = p.r[17] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[16] = p.r32(p.r[2]);
                                let b_taken = p.r[16] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801214D4; return; }
                cur_pc = 0x80121038;
            }
            0x80121038 => {
                cyc += 6;
                p.r[2] = p.r8(p.r[16]) as u32;
                                p.r[3] = p.r[2] & 0xFF;
                p.r[2] = if p.r[3] < 0x0000000D { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[2] = p.r[3] << 2;
                if b_taken { p.cycles = cyc; p.pc = 0x801214D4; return; }
                cur_pc = 0x80121050;
            }
            0x80121050 => {
                cyc += 6;
                p.r[1] = 0x800D0000;
                p.r[1] = p.r[1].wrapping_add(p.r[2]);
                p.r[2] = p.r32(p.r[1].wrapping_add(0xFFFFF350));
                                let j_tgt = p.r[2];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80121068 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] == p.r[19];
                if b_taken { p.cycles = cyc; p.pc = 0x8012134C; return; }
                cur_pc = 0x80121078;
            }
            0x80121078 => {
                cyc += 14;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000004));
                                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000000C));
                p.r[4] = p.r[16];
                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w32(p.r[16].wrapping_add(0x0000000C), p.r[2]);
                p.r[31] = 0x801210B0;
                p.cycles = cyc; p.pc = 0x80120744; return;
            }
            0x801210B0 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x8012134C; return;
            }
            0x801210B8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] == p.r[19];
                p.r[6] = p.r[16];
                if b_taken { p.cycles = cyc; p.pc = 0x801213BC; return; }
                cur_pc = 0x801210C8;
            }
            0x801210C8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000014)) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[5] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x801213BC; return; }
                cur_pc = 0x801210D8;
            }
            0x801210D8 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000668));
                p.r[4] = p.r[16];
                p.r[2] = p.r[17] << 2;
                p.r[3] = p.r[2].wrapping_add(p.r[3]);
                cur_pc = 0x801210E8;
            }
            0x801210E8 => {
                cyc += 13;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000018));
                                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w32(p.r[4].wrapping_add(0x00000018), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000018));
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.w32(p.r[3], p.r[2]);
                p.r[2] = p.r8(p.r[6].wrapping_add(0x00000014)) as u32;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.r[2] = if (p.r[5] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x801210E8 } else { 0x8012111C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8012111C => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x801213BC; return;
            }
            0x80121124 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] == p.r[19];
                p.r[7] = p.r[16];
                if b_taken { p.cycles = cyc; p.pc = 0x801211AC; return; }
                cur_pc = 0x80121134;
            }
            0x80121134 => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000010));
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[6] = 0x00000000;
                p.cycles = cyc; p.pc = if b_taken { 0x801211AC } else { 0x80121144 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80121144(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80121144 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000668));
                p.r[4] = p.r[16];
                p.r[2] = p.r[17] << 2;
                p.r[5] = p.r[2].wrapping_add(p.r[3]);
                cur_pc = 0x80121154;
            }
            0x80121154 => {
                cyc += 22;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000014));
                                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w32(p.r[4].wrapping_add(0x00000014), p.r[2]);
                p.r[3] = p.r32(p.r[4].wrapping_add(0x00000014));
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000014));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w32(p.r[3].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000014));
                                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000008));
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.w32(p.r[5], p.r[2]);
                p.r[2] = p.r32(p.r[7].wrapping_add(0x00000010));
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.r[2] = if (p.r[6] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x80121154 } else { 0x801211AC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801211AC => {
                cyc += 3;
                p.w8(p.r[7].wrapping_add(0x00000001), p.r[19] as u8);
                p.cycles = cyc; p.pc = 0x801214D4; return;
            }
            0x801211B8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] == p.r[19];
                p.r[6] = p.r[16];
                if b_taken { p.cycles = cyc; p.pc = 0x801213BC; return; }
                cur_pc = 0x801211C8;
            }
            0x801211C8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x0000000B)) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[5] = 0x00000000;
                cur_pc = if b_taken { 0x8012121C } else { 0x801211D8 };
            }
            0x801211D8 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000668));
                p.r[4] = p.r[16];
                p.r[2] = p.r[17] << 2;
                p.r[3] = p.r[2].wrapping_add(p.r[3]);
                cur_pc = 0x801211E8;
            }
            0x801211E8 => {
                cyc += 13;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000020));
                                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w32(p.r[4].wrapping_add(0x00000020), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000020));
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.w32(p.r[3], p.r[2]);
                p.r[2] = p.r8(p.r[6].wrapping_add(0x0000000B)) as u32;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.r[2] = if (p.r[5] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x801211E8 } else { 0x8012121C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8012121C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x0000001C));
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801213BC; return; }
                cur_pc = 0x8012122C;
            }
            0x8012122C => {
                cyc += 6;
                p.r[2] = p.r32(p.r[6].wrapping_add(0x0000001C));
                                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w32(p.r[6].wrapping_add(0x0000001C), p.r[2]);
                p.cycles = cyc; p.pc = 0x801213BC; return;
            }
            0x80121244 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] == p.r[19];
                p.r[6] = p.r[16];
                if b_taken { p.cycles = cyc; p.pc = 0x801213BC; return; }
                cur_pc = 0x80121254;
            }
            0x80121254 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000012)) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[5] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x801213BC; return; }
                cur_pc = 0x80121264;
            }
            0x80121264 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000668));
                p.r[4] = p.r[16];
                p.r[2] = p.r[17] << 2;
                p.r[3] = p.r[2].wrapping_add(p.r[3]);
                cur_pc = 0x80121274;
            }
            0x80121274 => {
                cyc += 13;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000014));
                                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w32(p.r[4].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000014));
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.w32(p.r[3], p.r[2]);
                p.r[2] = p.r8(p.r[6].wrapping_add(0x00000012)) as u32;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.r[2] = if (p.r[5] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x80121274 } else { 0x801212A8 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801212A8 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x801213BC; return;
            }
            0x801212B0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] == p.r[19];
                p.r[6] = p.r[16];
                if b_taken { p.cycles = cyc; p.pc = 0x801213BC; return; }
                cur_pc = 0x801212C0;
            }
            0x801212C0 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000026)) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[5] = 0x00000000;
                if b_taken { p.cycles = cyc; p.pc = 0x801213BC; return; }
                cur_pc = 0x801212D0;
            }
            0x801212D0 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000668));
                p.r[4] = p.r[16];
                p.r[2] = p.r[17] << 2;
                p.r[3] = p.r[2].wrapping_add(p.r[3]);
                cur_pc = 0x801212E0;
            }
            0x801212E0 => {
                cyc += 13;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000028));
                                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w32(p.r[4].wrapping_add(0x00000028), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000028));
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.w32(p.r[3], p.r[2]);
                p.r[2] = p.r8(p.r[6].wrapping_add(0x00000026)) as u32;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.r[2] = if (p.r[5] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x801212E0 } else { 0x80121314 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80121314 => {
                cyc += 2;
                p.cycles = cyc; p.pc = 0x801213BC; return;
            }
            0x8012131C => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] == p.r[19];
                if b_taken { p.cycles = cyc; p.pc = 0x801214D4; return; }
                cur_pc = 0x8012132C;
            }
            0x8012132C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000000C));
                                let b_taken = p.r[2] == 0u32;
                if b_taken { p.cycles = cyc; p.pc = 0x801214D4; return; }
                cur_pc = 0x8012133C;
            }
            0x8012133C => {
                cyc += 4;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000000C));
                                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w32(p.r[16].wrapping_add(0x0000000C), p.r[2]);
                cur_pc = 0x8012134C;
            }
            0x8012134C => {
                cyc += 3;
                p.w8(p.r[16].wrapping_add(0x00000001), p.r[19] as u8);
                p.cycles = cyc; p.pc = 0x801214D4; return;
            }
            0x80121358 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] == p.r[19];
                p.r[6] = p.r[16];
                p.cycles = cyc; p.pc = if b_taken { 0x801213BC } else { 0x80121368 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80121368(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80121368 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000006)) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[5] = 0x00000000;
                cur_pc = if b_taken { 0x801213BC } else { 0x80121378 };
            }
            0x80121378 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000668));
                p.r[4] = p.r[16];
                p.r[2] = p.r[17] << 2;
                p.r[3] = p.r[2].wrapping_add(p.r[3]);
                cur_pc = 0x80121388;
            }
            0x80121388 => {
                cyc += 13;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w32(p.r[4].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000010));
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.w32(p.r[3], p.r[2]);
                p.r[2] = p.r8(p.r[6].wrapping_add(0x00000006)) as u32;
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.r[2] = if (p.r[5] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x80121388 } else { 0x801213BC };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801213BC => {
                cyc += 3;
                p.w8(p.r[6].wrapping_add(0x00000001), p.r[19] as u8);
                cur_pc = 0x801214D4;
            }
            0x801213C8 => {
                cyc += 4;
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] == p.r[19];
                p.r[5] = p.r[16];
                cur_pc = if b_taken { 0x8012145C } else { 0x801213D8 };
            }
            0x801213D8 => {
                cyc += 12;
                p.r[2] = p.r32(p.r[16].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r32(p.r[16].wrapping_add(0x0000000C));
                                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w32(p.r[16].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = p.r8(p.r[16].wrapping_add(0x00000006)) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[3] = 0x00000000;
                cur_pc = if b_taken { 0x80121430 } else { 0x80121408 };
            }
            0x80121408 => {
                cyc += 1;
                p.r[4] = p.r[16];
                cur_pc = 0x8012140C;
            }
            0x8012140C => {
                cyc += 9;
                p.r[2] = p.r32(p.r[4].wrapping_add(0x00000010));
                                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w32(p.r[4].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r8(p.r[5].wrapping_add(0x00000006)) as u32;
                p.r[3] = p.r[3].wrapping_add(0x00000001);
                p.r[2] = if (p.r[3] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x8012140C } else { 0x80121430 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80121430 => {
                cyc += 11;
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000668));
                p.r[3] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[2] = p.r[17] << 2;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w32(p.r[2], p.r[3]);
                p.r[3] = p.r32(p.r[5].wrapping_add(0x0000000C));
                p.r[2] = p.r[17] << 2;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.w32(p.r[2], p.r[3]);
                cur_pc = 0x8012145C;
            }
            0x8012145C => {
                cyc += 3;
                p.w8(p.r[5].wrapping_add(0x00000001), p.r[19] as u8);
                cur_pc = 0x801214D4;
            }
            0x80121468 => {
                cyc += 5;
                p.r[4] = p.r[16];
                p.r[2] = p.r8(p.r[4].wrapping_add(0x00000001)) as u32;
                                let b_taken = p.r[2] == p.r[19];
                cur_pc = if b_taken { 0x801214D0 } else { 0x8012147C };
            }
            0x8012147C => {
                cyc += 4;
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000006)) as u32;
                                let b_taken = (p.r[2] as i32) <= 0;
                p.r[6] = 0x00000000;
                cur_pc = if b_taken { 0x801214D0 } else { 0x8012148C };
            }
            0x8012148C => {
                cyc += 4;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000668));
                p.r[5] = p.r[4];
                p.r[2] = p.r[17] << 2;
                p.r[3] = p.r[2].wrapping_add(p.r[3]);
                cur_pc = 0x8012149C;
            }
            0x8012149C => {
                cyc += 13;
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000008));
                                p.r[2] = p.r[2].wrapping_add(p.r[18]);
                p.w32(p.r[5].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r32(p.r[5].wrapping_add(0x00000008));
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.w32(p.r[3], p.r[2]);
                p.r[2] = p.r16(p.r[4].wrapping_add(0x00000006)) as u32;
                p.r[6] = p.r[6].wrapping_add(0x00000001);
                p.r[5] = p.r[5].wrapping_add(0x00000004);
                p.r[2] = if (p.r[6] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x8012149C } else { 0x801214D0 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x801214D0 => {
                cyc += 1;
                p.w8(p.r[4].wrapping_add(0x00000001), p.r[19] as u8);
                cur_pc = 0x801214D4;
            }
            0x801214D4 => {
                cyc += 2;
                let b_taken = (p.r[17] as i32) > 0;
                if b_taken { p.cycles = cyc; p.pc = 0x80121018; return; }
                cur_pc = 0x801214DC;
            }
            0x801214DC => {
                cyc += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000060));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000005C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000058));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000054));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000050));
                p.r[29] = p.r[29].wrapping_add(0x00000068);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801214FC => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x8012150C;
                p.cycles = cyc; p.pc = 0x80151608; return;
            }
            0x8012150C => {
                cyc += 5;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000668));
                                p.w32(p.r[3], p.r[2]);
                p.r[31] = 0x80121520;
                p.cycles = cyc; p.pc = 0x800D1A64; return;
            }
            0x80121520 => {
                cyc += 7;
                p.r[3] = 0x00010000;
                p.r[3] = 0x00010004;
                p.w32(p.r[28].wrapping_add(0x00000664), p.r[2]);
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.w32(p.r[28].wrapping_add(0x00000660), p.r[2]);
                p.r[31] = 0x8012153C;
                p.cycles = cyc; p.pc = 0x800D1A74; return;
            }
            0x8012153C => {
                cyc += 5;
                p.w32(p.r[28].wrapping_add(0x0000066C), p.r[2]);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80121550 => {
                cyc += 4;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[31] = 0x80121560;
                p.cycles = cyc; p.pc = 0x801214FC; return;
            }
            0x80121560 => {
                cyc += 2;
                p.r[4] = 0x00000000;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000664));
                cur_pc = 0x80121568;
            }
            0x80121568 => {
                cyc += 6;
                                p.w32(p.r[3], 0u32);
                p.r[4] = p.r[4].wrapping_add(0x00000001);
                p.r[2] = if (p.r[4] as i32) < 16384 { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000004);
                if !b_taken { p.cycles = cyc; p.pc = 0x80121580; return; }
                cur_pc = 0x80121568;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80121580(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80121580 => {
                cyc += 7;
                p.r[4] = 0x00000000;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000280;
                p.r[2] = 0x00000001;
                p.w32(p.r[28].wrapping_add(0x000001D4), p.r[2]);
                p.r[31] = 0x8012159C;
                p.r[7] = 0x00000100;
                p.cycles = cyc; p.pc = 0x801215F8; return;
            }
            0x8012159C => {
                cyc += 5;
                p.r[4] = 0x000003C0;
                p.r[5] = 0x00000100;
                p.r[6] = 0x00000040;
                p.r[31] = 0x801215B0;
                p.r[7] = 0x00000020;
                p.cycles = cyc; p.pc = 0x801215F8; return;
            }
            0x801215B0 => {
                cyc += 5;
                p.r[4] = 0x000003C0;
                p.r[5] = 0x00000120;
                p.r[6] = 0x00000040;
                p.r[31] = 0x801215C4;
                p.r[7] = 0x00000080;
                p.cycles = cyc; p.pc = 0x801215F8; return;
            }
            0x801215C4 => {
                cyc += 5;
                p.r[4] = 0x000003C0;
                p.r[5] = 0x000001A0;
                p.r[6] = 0x00000020;
                p.r[31] = 0x801215D8;
                p.r[7] = 0x00000060;
                p.cycles = cyc; p.pc = 0x801215F8; return;
            }
            0x801215D8 => {
                cyc += 5;
                p.w32(p.r[28].wrapping_add(0x00000674), 0u32);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801215EC => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x000001D4), 0u32);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801215F8 => {
                cyc += 13;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x000001D4));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.r[20] = p.r[4];
                p.r[4] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[21]);
                p.r[21] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                let b_taken = p.r[2] == 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                cur_pc = if b_taken { 0x80121680 } else { 0x8012162C };
            }
            0x8012162C => {
                cyc += 5;
                p.r[17] = p.r[4];
                p.r[7] = p.r[17].wrapping_add(p.r[7]);
                p.r[2] = if (p.r[17] as i32) < (p.r[7] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[19] = p.r[7];
                cur_pc = if b_taken { 0x80121680 } else { 0x80121640 };
            }
            0x80121640 => {
                cyc += 1;
                p.r[16] = p.r[20];
                cur_pc = 0x80121644;
            }
            0x80121644 => {
                cyc += 4;
                p.r[3] = p.r[16].wrapping_add(p.r[21]);
                p.r[2] = if (p.r[16] as i32) < (p.r[3] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[17];
                cur_pc = if b_taken { 0x80121670 } else { 0x80121654 };
            }
            0x80121654 => {
                cyc += 1;
                p.r[18] = p.r[3];
                cur_pc = 0x80121658;
            }
            0x80121658 => {
                cyc += 2;
                p.r[31] = 0x80121660;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80121718; return;
            }
            0x80121660 => {
                cyc += 4;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.r[2] = if (p.r[16] as i32) < (p.r[18] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[4] = p.r[17];
                cur_pc = if b_taken { 0x80121658 } else { 0x80121670 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80121670 => {
                cyc += 4;
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[19] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[20];
                cur_pc = if b_taken { 0x80121644 } else { 0x80121680 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80121680 => {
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
            0x801216A8 => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[2] = p.r[4];
                p.r[4] = p.r[5];
                p.r[31] = 0x801216C0;
                p.r[5] = p.r[2];
                p.cycles = cyc; p.pc = 0x801216D0; return;
            }
            0x801216C0 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801216D0 => {
                cyc += 4;
                p.r[4] = p.r[4] << 10;
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                let b_taken = (p.r[4] as i32) >= 0;
                p.r[2] = p.r[4];
                cur_pc = if b_taken { 0x801216E4 } else { 0x801216E0 };
            }
            0x801216E0 => {
                cyc += 1;
                p.r[2] = p.r[4].wrapping_add(0x0000001F);
                cur_pc = 0x801216E4;
            }
            0x801216E4 => {
                cyc += 13;
                p.r[5] = ((p.r[2] as i32) >> 5) as u32;
                p.r[2] = p.r[5] << 5;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000664));
                p.r[5] = p.r[4].wrapping_sub(p.r[2]);
                p.r[4] = ((p.r[4] as i32) >> 5) as u32;
                p.r[2] = p.r[4] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[2] = p.r32(p.r[2]);
                p.r[3] = 0x00000001;
                p.r[3] = p.r[3] << (p.r[5] & 31);
                p.r[2] = p.r[2] & p.r[3];
                let j_tgt = p.r[31];
                p.r[2] = if p.r[2] < 0x00000001 { 1 } else { 0 };
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80121718 => {
                cyc += 4;
                p.r[4] = p.r[4] << 10;
                p.r[4] = p.r[4].wrapping_add(p.r[5]);
                let b_taken = (p.r[4] as i32) >= 0;
                p.r[2] = p.r[4];
                cur_pc = if b_taken { 0x8012172C } else { 0x80121728 };
            }
            0x80121728 => {
                cyc += 1;
                p.r[2] = p.r[4].wrapping_add(0x0000001F);
                cur_pc = 0x8012172C;
            }
            0x8012172C => {
                cyc += 14;
                p.r[5] = ((p.r[2] as i32) >> 5) as u32;
                p.r[2] = p.r[5] << 5;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000664));
                p.r[5] = p.r[4].wrapping_sub(p.r[2]);
                p.r[4] = ((p.r[4] as i32) >> 5) as u32;
                p.r[4] = p.r[4] << 2;
                p.r[4] = p.r[4].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[4]);
                p.r[2] = 0x00000001;
                p.r[2] = p.r[2] << (p.r[5] & 31);
                p.r[3] = p.r[3] | p.r[2];
                p.w32(p.r[4], p.r[3]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80121764 => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4];
                p.r[2] = p.r32(p.r[28].wrapping_add(0x0000067C));
                p.r[4] = p.r32(p.r[28].wrapping_add(0x000001D4));
                p.r[7] = p.r[5];
                p.r[9] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[3] = p.r[2] << 2;
                p.r[3] = p.r[3].wrapping_add(p.r[2]);
                p.r[3] = p.r[3] << 2;
                let b_taken = p.r[4] == 0u32;
                p.r[8] = p.r[3].wrapping_add(p.r[7]);
                p.cycles = cyc; p.pc = if b_taken { 0x801218A8 } else { 0x8012179C }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_8012179c(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x8012179C => {
                cyc += 13;
                p.r[5] = p.r32(p.r[28].wrapping_add(0x00000674));
                p.r[4] = p.r32(p.r[28].wrapping_add(0x00000670));
                p.r[6] = p.r32(p.r[28].wrapping_add(0x0000066C));
                p.r[2] = p.r[7] << 2;
                p.r[3] = p.r[5] << 1;
                p.r[2] = p.r[2].wrapping_add(p.r[4]);
                p.r[2] = p.r32(p.r[2]);
                p.r[3] = p.r[3].wrapping_add(p.r[5]);
                p.r[3] = p.r[3] << 3;
                p.r[16] = p.r[6].wrapping_add(p.r[3]);
                p.w32(p.r[16], p.r[2]);
                let b_taken = p.r[9] == 0u32;
                p.r[2] = p.r[8] << 2;
                cur_pc = if b_taken { 0x8012181C } else { 0x801217D0 };
            }
            0x801217D0 => {
                cyc += 19;
                p.r[3] = p.r32(p.r[28].wrapping_add(0x00000660));
                p.r[2] = p.r[2].wrapping_add(p.r[8]);
                p.r[2] = p.r[2] << 2;
                p.r[2] = p.r[2].wrapping_add(p.r[3]);
                p.r[3] = p.r32(p.r[2]);
                                p.w32(p.r[16].wrapping_add(0x00000004), p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000004));
                                p.w32(p.r[16].wrapping_add(0x00000008), p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x00000008));
                                p.w32(p.r[16].wrapping_add(0x0000000C), p.r[3]);
                p.r[3] = p.r32(p.r[2].wrapping_add(0x0000000C));
                                p.w32(p.r[16].wrapping_add(0x00000010), p.r[3]);
                p.r[2] = p.r32(p.r[2].wrapping_add(0x00000010));
                cur_pc = 0x80121894;
            }
            0x8012181C => {
                cyc += 9;
                p.r[6] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                p.r[7] = p.r16(p.r[17].wrapping_add(0x00000006)) as u32;
                p.r[4] = p.r32(p.r[17]);
                p.r[5] = 0x00000000;
                p.r[6] = p.r[6] << 16;
                p.r[7] = p.r[7] << 16;
                p.r[6] = ((p.r[6] as i32) >> 16) as u32;
                p.r[31] = 0x80121840;
                p.r[7] = ((p.r[7] as i32) >> 16) as u32;
                p.cycles = cyc; p.pc = 0x80144978; return;
            }
            0x80121840 => {
                cyc += 21;
                p.r[2] = p.r[2] & 0x1F;
                p.w32(p.r[16].wrapping_add(0x00000004), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000004)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[16].wrapping_add(0x00000008), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000006)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[16].wrapping_add(0x0000000C), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000010)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                p.w32(p.r[16].wrapping_add(0x00000010), p.r[2]);
                p.r[2] = p.r16(p.r[17].wrapping_add(0x00000012)) as u32;
                                p.r[2] = p.r[2] << 16;
                p.r[2] = ((p.r[2] as i32) >> 16) as u32;
                cur_pc = 0x80121894;
            }
            0x80121894 => {
                cyc += 5;
                p.w32(p.r[16].wrapping_add(0x00000014), p.r[2]);
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000674));
                                p.r[2] = p.r[2].wrapping_add(0x00000001);
                p.w32(p.r[28].wrapping_add(0x00000674), p.r[2]);
                cur_pc = 0x801218A8;
            }
            0x801218A8 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801218C0 => {
                cyc += 3;
                p.w32(p.r[28].wrapping_add(0x00000670), p.r[4]);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x801218CC => {
                cyc += 4;
                p.r[2] = p.r32(p.r[28].wrapping_add(0x00000674));
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFF8);
                let b_taken = (p.r[2] as i32) <= 0;
                p.r[5] = 0x00000000;
                cur_pc = if b_taken { 0x8012190C } else { 0x801218DC };
            }
            0x801218DC => {
                cyc += 2;
                p.r[6] = p.r[2];
                p.r[3] = p.r32(p.r[28].wrapping_add(0x0000066C));
                cur_pc = 0x801218E4;
            }
            0x801218E4 => {
                cyc += 5;
                                p.r[2] = p.r32(p.r[3]);
                                let b_taken = p.r[2] != p.r[4];
                p.r[5] = p.r[5].wrapping_add(0x00000001);
                cur_pc = if b_taken { 0x80121900 } else { 0x801218F8 };
            }
            0x801218F8 => {
                cyc += 2;
                p.r[2] = p.r[3];
                cur_pc = 0x80121910;
            }
            0x80121900 => {
                cyc += 3;
                p.r[2] = if (p.r[5] as i32) < (p.r[6] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[3] = p.r[3].wrapping_add(0x00000018);
                cur_pc = if b_taken { 0x801218E4 } else { 0x8012190C };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x8012190C => {
                cyc += 1;
                p.r[2] = 0x00000000;
                cur_pc = 0x80121910;
            }
            0x80121910 => {
                cyc += 3;
                p.r[29] = p.r[29].wrapping_add(0x00000008);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x8012191C => {
                cyc += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFB8);
                p.w32(p.r[29].wrapping_add(0x0000003C), p.r[17]);
                p.r[17] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000040), p.r[18]);
                p.r[18] = p.r[6];
                p.r[4] = p.r[4].wrapping_add(0x00000004);
                p.w32(p.r[29].wrapping_add(0x00000038), p.r[16]);
                p.r[16] = p.r[29].wrapping_add(0x00000018);
                p.w32(p.r[29].wrapping_add(0x00000044), p.r[31]);
                p.r[31] = 0x80121948;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x8013E8B0; return;
            }
            0x80121948 => {
                cyc += 2;
                let b_taken = p.r[17] == 0u32;
                p.r[4] = p.r[16];
                cur_pc = if b_taken { 0x80121964 } else { 0x80121950 };
            }
            0x80121950 => {
                cyc += 3;
                p.r[5] = p.r[18];
                p.r[31] = 0x8012195C;
                p.r[6] = p.r[17];
                p.cycles = cyc; p.pc = 0x801209E8; return;
            }
            0x8012195C => {
                cyc += 2;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = 0x80121A04; return;
            }
            0x80121964 => {
                cyc += 11;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[2] = p.r16(p.r[29].wrapping_add(0x0000001C)) as u32;
                p.r[3] = p.r16(p.r[29].wrapping_add(0x0000001E)) as u32;
                p.r[6] = p.r16(p.r[29].wrapping_add(0x00000020)) as u32;
                p.r[7] = p.r16(p.r[29].wrapping_add(0x00000022)) as u32;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.w16(p.r[29].wrapping_add(0x00000010), p.r[2] as u16);
                p.w16(p.r[29].wrapping_add(0x00000012), p.r[3] as u16);
                p.w16(p.r[29].wrapping_add(0x00000014), p.r[6] as u16);
                p.r[31] = 0x80121990;
                p.w16(p.r[29].wrapping_add(0x00000016), p.r[7] as u16);
                p.cycles = cyc; p.pc = 0x801416F4; return;
            }
            0x80121990 => {
                cyc += 6;
                p.r[4] = (p.r16(p.r[29].wrapping_add(0x00000010)) as i16 as i32) as u32;
                p.r[5] = (p.r16(p.r[29].wrapping_add(0x00000012)) as i16 as i32) as u32;
                p.r[6] = (p.r16(p.r[29].wrapping_add(0x00000014)) as i16 as i32) as u32;
                p.r[7] = (p.r16(p.r[29].wrapping_add(0x00000016)) as i16 as i32) as u32;
                p.r[31] = 0x801219A8;
                p.cycles = cyc; p.pc = 0x801215F8; return;
            }
            0x801219A8 => {
                cyc += 6;
                p.r[2] = p.r32(p.r[29].wrapping_add(0x00000018));
                                p.r[2] = p.r[2] >> 3;
                p.r[2] = p.r[2] & 0x1;
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                cur_pc = if b_taken { 0x80121A00 } else { 0x801219C0 };
            }
            0x801219C0 => {
                cyc += 10;
                p.r[5] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[2] = p.r16(p.r[29].wrapping_add(0x00000028)) as u32;
                p.r[3] = p.r16(p.r[29].wrapping_add(0x0000002A)) as u32;
                p.r[6] = p.r16(p.r[29].wrapping_add(0x0000002C)) as u32;
                p.r[7] = p.r16(p.r[29].wrapping_add(0x0000002E)) as u32;
                p.w16(p.r[29].wrapping_add(0x00000010), p.r[2] as u16);
                p.w16(p.r[29].wrapping_add(0x00000012), p.r[3] as u16);
                p.w16(p.r[29].wrapping_add(0x00000014), p.r[6] as u16);
                p.r[31] = 0x801219E8;
                p.w16(p.r[29].wrapping_add(0x00000016), p.r[7] as u16);
                p.cycles = cyc; p.pc = 0x801416F4; return;
            }
            0x801219E8 => {
                cyc += 6;
                p.r[4] = (p.r16(p.r[29].wrapping_add(0x00000010)) as i16 as i32) as u32;
                p.r[5] = (p.r16(p.r[29].wrapping_add(0x00000012)) as i16 as i32) as u32;
                p.r[6] = (p.r16(p.r[29].wrapping_add(0x00000014)) as i16 as i32) as u32;
                p.r[7] = (p.r16(p.r[29].wrapping_add(0x00000016)) as i16 as i32) as u32;
                p.r[31] = 0x80121A00;
                p.cycles = cyc; p.pc = 0x801215F8; return;
            }
            0x80121A00 => {
                cyc += 1;
                p.r[4] = p.r[29].wrapping_add(0x00000018);
                p.cycles = cyc; p.pc = 0x80121A04; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80121a04(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80121A04 => {
                cyc += 3;
                p.r[5] = p.r[18];
                p.r[31] = 0x80121A10;
                p.r[6] = p.r[17];
                p.cycles = cyc; p.pc = 0x80121764; return;
            }
            0x80121A10 => {
                cyc += 7;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000044));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000003C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000038));
                p.r[29] = p.r[29].wrapping_add(0x00000048);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80121A2C => {
                cyc += 11;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.r[20] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[21]);
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                let b_taken = p.r[16] != 0u32;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                cur_pc = if b_taken { 0x80121A60 } else { 0x80121A58 };
            }
            0x80121A58 => {
                cyc += 2;
                p.r[2] = 0x00000000;
                cur_pc = 0x80121B08;
            }
            0x80121A60 => {
                cyc += 5;
                p.r[3] = p.r32(p.r[16]);
                p.r[2] = 0x50530000;
                p.r[2] = 0x50535854;
                let b_taken = p.r[3] == p.r[2];
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x80121A80 } else { 0x80121A74 };
            }
            0x80121A74 => {
                cyc += 3;
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFC);
                p.r[31] = 0x80121A80;
                p.r[4] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x80138848; return;
            }
            0x80121A80 => {
                cyc += 4;
                p.r[3] = p.r32(p.r[16]);
                p.r[2] = 0x00000043;
                let b_taken = p.r[3] == p.r[2];
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x80121A9C } else { 0x80121A90 };
            }
            0x80121A90 => {
                cyc += 3;
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFC);
                p.r[31] = 0x80121A9C;
                p.r[4] = 0xFFFFFFFF;
                p.cycles = cyc; p.pc = 0x80138848; return;
            }
            0x80121A9C => {
                cyc += 6;
                p.r[21] = p.r32(p.r[16]);
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.r[19] = p.r32(p.r[16]);
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                p.r[31] = 0x80121AB4;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x801218C0; return;
            }
            0x80121AB4 => {
                cyc += 6;
                p.r[17] = 0x00000000;
                p.r[2] = p.r[19] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.r[18] = p.r32(p.r[16]);
                let b_taken = (p.r[19] as i32) <= 0;
                p.r[2] = p.r[21];
                cur_pc = if b_taken { 0x80121B08 } else { 0x80121ACC };
            }
            0x80121ACC => {
                cyc += 1;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                cur_pc = 0x80121AD0;
            }
            0x80121AD0 => {
                cyc += 4;
                p.r[4] = p.r[16];
                p.r[5] = p.r[20];
                p.r[31] = 0x80121AE0;
                p.r[6] = p.r[17];
                p.cycles = cyc; p.pc = 0x8012191C; return;
            }
            0x80121AE0 => {
                cyc += 8;
                p.r[2] = p.r[18] >> 2;
                p.r[2] = p.r[2] << 2;
                p.r[16] = p.r[16].wrapping_add(p.r[2]);
                p.r[18] = p.r32(p.r[16]);
                p.r[17] = p.r[17].wrapping_add(0x00000001);
                p.r[2] = if (p.r[17] as i32) < (p.r[19] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] != 0u32;
                p.r[16] = p.r[16].wrapping_add(0x00000004);
                cur_pc = if b_taken { 0x80121AD0 } else { 0x80121B00 };
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80121B00 => {
                cyc += 2;
                p.r[16] = p.r[16].wrapping_add(0xFFFFFFFC);
                p.r[2] = p.r[21];
                cur_pc = 0x80121B08;
            }
            0x80121B08 => {
                cyc += 10;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000030));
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
            0x80121B30 => {
                cyc += 13;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = 0x80190000;
                p.r[16] = 0x8018F474;
                p.r[4] = 0x8018F474;
                p.r[5] = 0x00000140;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000140;
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[17] = 0x000000F0;
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x80121B64;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.cycles = cyc; p.pc = 0x80143DA4; return;
            }
            0x80121B64 => {
                cyc += 2;
                p.r[31] = 0x80121B6C;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80141AA4; return;
            }
            0x80121B6C => {
                cyc += 8;
                p.r[16] = 0x80190000;
                p.r[16] = 0x8018F4D0;
                p.r[4] = 0x8018F4D0;
                p.r[5] = 0x00000140;
                p.r[6] = 0x00000000;
                p.r[7] = 0x00000140;
                p.r[31] = 0x80121B8C;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[17]);
                p.cycles = cyc; p.pc = 0x80143E64; return;
            }
            0x80121B8C => {
                cyc += 2;
                p.r[31] = 0x80121B94;
                p.r[4] = p.r[16];
                p.cycles = cyc; p.pc = 0x80141BA0; return;
            }
            0x80121B94 => {
                cyc += 6;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80121BAC => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[4] = 0x80190000;
                p.r[4] = 0x8018F4D0;
                p.r[31] = 0x80121BC4;
                p.cycles = cyc; p.pc = 0x80141BA0; return;
            }
            0x80121BC4 => {
                cyc += 4;
                p.r[4] = 0x80190000;
                p.r[4] = 0x8018F474;
                p.r[31] = 0x80121BD4;
                p.cycles = cyc; p.pc = 0x80141AA4; return;
            }
            0x80121BD4 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80121BE4 => {
                cyc += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFC8);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[17]);
                p.r[17] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[18]);
                p.r[18] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[19]);
                p.r[19] = p.r[7];
                p.w32(p.r[29].wrapping_add(0x00000030), p.r[31]);
                p.r[31] = 0x80121C14;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.cycles = cyc; p.pc = 0x80144E78; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80121c14(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80121C14 => {
                cyc += 10;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.w8(p.r[29].wrapping_add(0x00000014), 0u32 as u8);
                p.w8(p.r[29].wrapping_add(0x00000015), 0u32 as u8);
                p.w8(p.r[29].wrapping_add(0x00000016), 0u32 as u8);
                p.w16(p.r[29].wrapping_add(0x00000018), p.r[16] as u16);
                p.w16(p.r[29].wrapping_add(0x0000001A), p.r[17] as u16);
                p.w16(p.r[29].wrapping_add(0x0000001C), p.r[18] as u16);
                p.w16(p.r[29].wrapping_add(0x0000001E), p.r[19] as u16);
                p.r[31] = 0x80121C3C;
                p.cycles = cyc; p.pc = 0x801419D0; return;
            }
            0x80121C3C => {
                cyc += 2;
                p.r[31] = 0x80121C44;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801414CC; return;
            }
            0x80121C44 => {
                cyc += 8;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000030));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000002C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000028));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[29] = p.r[29].wrapping_add(0x00000038);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80121C64 => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                p.r[5] = p.r[4];
                p.r[4] = 0x80040000;
                p.r[31] = 0x80121C7C;
                p.r[4] = 0x80048270;
                p.cycles = cyc; p.pc = 0x8014DA30; return;
            }
            0x80121C7C => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80121C8C => {
                cyc += 12;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.r[17] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.r[19] = p.r[7];
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[31]);
                p.r[31] = 0x80121CBC;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801414CC; return;
            }
            0x80121CBC => {
                cyc += 4;
                p.r[5] = 0x80190000;
                p.r[5] = 0x8018F458;
                p.r[31] = 0x80121CCC;
                p.r[4] = p.r[16].wrapping_add(0x00000004);
                p.cycles = cyc; p.pc = 0x8013E8B0; return;
            }
            0x80121CCC => {
                cyc += 9;
                p.r[2] = 0x80190000;
                p.r[2] = p.ram[0x63D18] & 0xFFFF;
                p.r[3] = 0x80190000;
                p.r[3] = p.ram[0x63D18] >> 16;
                p.w16(p.r[28].wrapping_add(0x00000680), p.r[18] as u16);
                p.w16(p.r[28].wrapping_add(0x00000684), p.r[2] as u16);
                p.w16(p.r[28].wrapping_add(0x00000686), p.r[3] as u16);
                let b_taken = p.r[17] == 0u32;
                p.r[2] = p.r[18].wrapping_add(0x00000140);
                cur_pc = if b_taken { 0x80121CF4 } else { 0x80121CF0 };
            }
            0x80121CF0 => {
                cyc += 1;
                p.w16(p.r[28].wrapping_add(0x00000680), p.r[2] as u16);
                cur_pc = 0x80121CF4;
            }
            0x80121CF4 => {
                cyc += 7;
                p.r[5] = 0x80190000;
                p.r[5] = p.ram[0x63D19];
                p.r[4] = 0x80180000;
                p.r[4] = 0x80181054;
                p.w16(p.r[28].wrapping_add(0x00000682), p.r[19] as u16);
                p.r[31] = 0x80121D10;
                p.cycles = cyc; p.pc = 0x801416F4; return;
            }
            0x80121D10 => {
                cyc += 2;
                p.r[31] = 0x80121D18;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801414CC; return;
            }
            0x80121D18 => {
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
            0x80121D38 => {
                cyc += 3;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                let b_taken = p.r[4] != 0u32;
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[31]);
                cur_pc = if b_taken { 0x80121D54 } else { 0x80121D44 };
            }
            0x80121D44 => {
                cyc += 4;
                p.r[5] = 0x00000140;
                p.w16(p.r[28].wrapping_add(0x00000688), 0u32 as u16);
                p.r[6] = 0x00000000;
                cur_pc = 0x80121D64;
            }
            0x80121D54 => {
                cyc += 4;
                p.r[5] = 0x00000000;
                p.r[6] = 0x00000000;
                p.r[2] = 0x00000140;
                p.w16(p.r[28].wrapping_add(0x00000688), p.r[2] as u16);
                cur_pc = 0x80121D64;
            }
            0x80121D64 => {
                cyc += 9;
                p.w16(p.r[28].wrapping_add(0x0000068A), 0u32 as u16);
                p.r[2] = 0x00000140;
                p.w16(p.r[28].wrapping_add(0x0000068C), p.r[2] as u16);
                p.r[2] = 0x000000F0;
                p.r[4] = 0x80180000;
                p.r[4] = 0x8018105C;
                p.w16(p.r[28].wrapping_add(0x0000068E), p.r[2] as u16);
                p.r[31] = 0x80121D88;
                p.cycles = cyc; p.pc = 0x801417BC; return;
            }
            0x80121D88 => {
                cyc += 4;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000018);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80121D98 => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD0);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[18]);
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000040));
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[19]);
                p.r[19] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000028), p.r[20]);
                p.r[20] = p.r[5];
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[16]);
                p.r[16] = p.r[6];
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[17]);
                p.r[17] = p.r[7];
                p.w32(p.r[29].wrapping_add(0x0000002C), p.r[31]);
                p.r[31] = 0x80121DD0;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801414CC; return;
            }
            0x80121DD0 => {
                cyc += 7;
                p.r[4] = p.r[29].wrapping_add(0x00000010);
                p.w16(p.r[29].wrapping_add(0x00000014), p.r[16] as u16);
                p.w16(p.r[29].wrapping_add(0x00000016), p.r[17] as u16);
                p.w16(p.r[29].wrapping_add(0x00000010), p.r[19] as u16);
                p.w16(p.r[29].wrapping_add(0x00000012), p.r[20] as u16);
                p.r[31] = 0x80121DEC;
                p.r[5] = p.r[18];
                p.cycles = cyc; p.pc = 0x801416F4; return;
            }
            0x80121DEC => {
                cyc += 2;
                p.r[31] = 0x80121DF4;
                p.r[4] = 0x00000000;
                p.cycles = cyc; p.pc = 0x801414CC; return;
            }
            0x80121DF4 => {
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
            0x80121E18 => {
                cyc += 14;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFD8);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[18]);
                p.r[18] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000024), p.r[31]);
                p.w32(p.r[29].wrapping_add(0x00000020), p.r[20]);
                p.w32(p.r[29].wrapping_add(0x0000001C), p.r[19]);
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[2] = p.r16(p.r[18].wrapping_add(0x00000002)) as u32;
                p.r[17] = 0x00000000;
                p.r[16] = 0x00000000;
                p.r[19] = 0x80160000;
                p.r[19] = 0x8016303C;
                p.r[20] = p.r[2] & 0xFFFF;
                cur_pc = 0x80121E50;
            }
            0x80121E50 => {
                cyc += 2;
                p.r[31] = 0x80121E58;
                p.r[4] = p.r[19];
                p.cycles = cyc; p.pc = 0x80123CC0; return;
            }
            0x80121E58 => {
                cyc += 3;
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[19];
                p.cycles = cyc; p.pc = if b_taken { 0x80121EA0 } else { 0x80121E64 }; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80121e64(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let next_ev = p.next_event;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80121E64 => {
                cyc += 2;
                p.r[31] = 0x80121E6C;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80123CAC; return;
            }
            0x80121E6C => {
                cyc += 2;
                p.r[31] = 0x80121E74;
                p.r[4] = p.r[2];
                p.cycles = cyc; p.pc = 0x80123F4C; return;
            }
            0x80121E74 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFFFF;
                let b_taken = p.r[20] != p.r[2];
                p.r[4] = p.r[19];
                cur_pc = if b_taken { 0x80121E98 } else { 0x80121E80 };
            }
            0x80121E80 => {
                cyc += 2;
                p.r[31] = 0x80121E88;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80123CAC; return;
            }
            0x80121E88 => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[31] = 0x80121E94;
                p.r[5] = p.r[18];
                p.cycles = cyc; p.pc = 0x80123F40; return;
            }
            0x80121E94 => {
                cyc += 1;
                p.r[17] = 0x00000001;
                cur_pc = 0x80121E98;
            }
            0x80121E98 => {
                cyc += 2;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = 0x80121E50; return;
            }
            0x80121EA0 => {
                cyc += 3;
                p.r[16] = 0x00000000;
                p.r[19] = 0x80160000;
                p.r[19] = 0x8016303C;
                cur_pc = 0x80121EAC;
            }
            0x80121EAC => {
                cyc += 2;
                p.r[31] = 0x80121EB4;
                p.r[4] = p.r[19];
                p.cycles = cyc; p.pc = 0x80123CA0; return;
            }
            0x80121EB4 => {
                cyc += 3;
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[19];
                cur_pc = if b_taken { 0x80121EFC } else { 0x80121EC0 };
            }
            0x80121EC0 => {
                cyc += 2;
                p.r[31] = 0x80121EC8;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80123C8C; return;
            }
            0x80121EC8 => {
                cyc += 2;
                p.r[31] = 0x80121ED0;
                p.r[4] = p.r[2];
                p.cycles = cyc; p.pc = 0x80123F4C; return;
            }
            0x80121ED0 => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFFFF;
                let b_taken = p.r[20] != p.r[2];
                p.r[4] = p.r[19];
                cur_pc = if b_taken { 0x80121EF4 } else { 0x80121EDC };
            }
            0x80121EDC => {
                cyc += 2;
                p.r[31] = 0x80121EE4;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80123C8C; return;
            }
            0x80121EE4 => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[31] = 0x80121EF0;
                p.r[5] = p.r[18];
                p.cycles = cyc; p.pc = 0x80123F40; return;
            }
            0x80121EF0 => {
                cyc += 1;
                p.r[17] = 0x00000001;
                cur_pc = 0x80121EF4;
            }
            0x80121EF4 => {
                cyc += 2;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                cur_pc = 0x80121EAC;
                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }
            }
            0x80121EFC => {
                cyc += 3;
                p.r[16] = 0x00000000;
                p.r[19] = 0x80160000;
                p.r[19] = 0x8016303C;
                cur_pc = 0x80121F08;
            }
            0x80121F08 => {
                cyc += 2;
                p.r[31] = 0x80121F10;
                p.r[4] = p.r[19];
                p.cycles = cyc; p.pc = 0x80123C80; return;
            }
            0x80121F10 => {
                cyc += 3;
                p.r[2] = if (p.r[16] as i32) < (p.r[2] as i32) { 1 } else { 0 };
                let b_taken = p.r[2] == 0u32;
                p.r[4] = p.r[19];
                if b_taken { p.cycles = cyc; p.pc = 0x80121F58; return; }
                cur_pc = 0x80121F1C;
            }
            0x80121F1C => {
                cyc += 2;
                p.r[31] = 0x80121F24;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80123C6C; return;
            }
            0x80121F24 => {
                cyc += 2;
                p.r[31] = 0x80121F2C;
                p.r[4] = p.r[2];
                p.cycles = cyc; p.pc = 0x80123F4C; return;
            }
            0x80121F2C => {
                cyc += 3;
                p.r[2] = p.r[2] & 0xFFFF;
                let b_taken = p.r[20] != p.r[2];
                p.r[4] = p.r[19];
                if b_taken { p.cycles = cyc; p.pc = 0x80121F50; return; }
                cur_pc = 0x80121F38;
            }
            0x80121F38 => {
                cyc += 2;
                p.r[31] = 0x80121F40;
                p.r[5] = p.r[16];
                p.cycles = cyc; p.pc = 0x80123C6C; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

pub fn f_80121f40(p: &mut Psx) {
    let mut cur_pc = p.pc;
    let mut cyc = p.cycles;
    let mut ran = false;
    loop {
        match cur_pc {
            0x80121F40 => {
                cyc += 3;
                p.r[4] = p.r[2];
                p.r[31] = 0x80121F4C;
                p.r[5] = p.r[18];
                p.cycles = cyc; p.pc = 0x80123F40; return;
            }
            0x80121F4C => {
                cyc += 1;
                p.r[17] = 0x00000001;
                cur_pc = 0x80121F50;
            }
            0x80121F50 => {
                cyc += 2;
                p.r[16] = p.r[16].wrapping_add(0x00000001);
                p.cycles = cyc; p.pc = 0x80121F08; return;
            }
            0x80121F58 => {
                cyc += 2;
                let b_taken = p.r[17] != 0u32;
                cur_pc = if b_taken { 0x80121F84 } else { 0x80121F60 };
            }
            0x80121F60 => {
                cyc += 5;
                p.r[2] = 0x80160000;
                p.r[2] = p.ram[0x58F6D];
                                let b_taken = p.r[2] == 0u32;
                cur_pc = if b_taken { 0x80121F84 } else { 0x80121F74 };
            }
            0x80121F74 => {
                cyc += 4;
                p.r[4] = 0x80160000;
                p.r[4] = p.ram[0x58F6C];
                let j_tgt = p.r[2];
                p.r[31] = 0x80121F84;
                p.r[5] = p.r[18];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80121F84 => {
                cyc += 9;
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000024));
                p.r[20] = p.r32(p.r[29].wrapping_add(0x00000020));
                p.r[19] = p.r32(p.r[29].wrapping_add(0x0000001C));
                p.r[18] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000028);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80121FA8 => {
                cyc += 7;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE0);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[17]);
                p.w32(p.r[29].wrapping_add(0x00000018), p.r[31]);
                p.r[31] = 0x80121FC4;
                p.r[17] = p.r[6];
                p.cycles = cyc; p.pc = 0x80138868; return;
            }
            0x80121FC4 => {
                cyc += 9;
                p.r[2] = p.r[16];
                p.w32(p.r[2].wrapping_add(0x00000028), p.r[17]);
                p.w8(p.r[2].wrapping_add(0x0000002C), 0u32 as u8);
                p.r[31] = p.r32(p.r[29].wrapping_add(0x00000018));
                p.r[17] = p.r32(p.r[29].wrapping_add(0x00000014));
                p.r[16] = p.r32(p.r[29].wrapping_add(0x00000010));
                p.r[29] = p.r[29].wrapping_add(0x00000020);
                let j_tgt = p.r[31];
                p.cycles = cyc; p.pc = j_tgt; return;
            }
            0x80121FE8 => {
                cyc += 6;
                p.r[29] = p.r[29].wrapping_add(0xFFFFFFE8);
                p.w32(p.r[29].wrapping_add(0x00000010), p.r[16]);
                p.r[16] = p.r[4];
                p.w32(p.r[29].wrapping_add(0x00000014), p.r[31]);
                p.r[31] = 0x80122000;
                p.r[5] = 0x00000000;
                p.cycles = cyc; p.pc = 0x80121C64; return;
            }
            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }
        }
        ran = true;
    }
}

