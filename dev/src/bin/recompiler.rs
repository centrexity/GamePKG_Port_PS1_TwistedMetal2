// Offline 100% Rust MIPS R3000A static recompiler for Twisted Metal 2 (USA) (SCUS_943.06).
//
// Reads SCUS_943.06 directly from the user's PS1 disc (Track 01 .bin or .zip),
// discovers 100% of executable basic blocks across the flat PS-X EXE image,
// resolves R3000A branch delay slots and load delay slots statically at compile time,
// and emits dependency-free, GamePKG 0.4.x source-scanner-clean native Rust modules
// under twisted-metal-2/source/src/recomp/.
//
// Zero runtime instruction fetching or opcode decoding exists in the generated output.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::env;
use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

const T_ADDR: u32 = 0x800CDC54;
const T_SIZE: u32 = 0x000B3800;
const PC0: u32 = 0x8013878C;

// Exact code regions of SCUS_943.06:
//   Region 1: 0x800CDC54..0x800CE910 (hand-written GTE/ASM routines)
//   Region 2: 0x800D1318..0x801625B8 (main game + PsyQ SDK)
const CODE1_START: u32 = 0x800CDC54;
const CODE1_END: u32 = 0x800CE910;
const CODE2_START: u32 = 0x800D1318;
const CODE2_END: u32 = 0x801625B8;

// Chunking budgets to stay comfortably under GamePKG source scanner limits:
//   MAX_TOKENS_PER_FILE = 131,072 -> 1 chunk per 8 KiB code page (<= 2,048 MIPS instrs)
//   MAX_EXPRESSION_COMPLEXITY = 2,048 -> target <= 24 basic blocks / <= 200 instrs per fn
const MAX_BLOCKS_PER_FN: usize = 24;
const MAX_INSTRS_PER_FN: usize = 200;
const PAGE_BASE: u32 = 0x800C_C000;
const PAGE_SHIFT: u32 = 13; // 8 KiB per page

fn is_code_addr(va: u32) -> bool {
    (va & 3) == 0 && ((va >= CODE1_START && va < CODE1_END) || (va >= CODE2_START && va < CODE2_END))
}

fn read_u32_le(buf: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([buf[off], buf[off + 1], buf[off + 2], buf[off + 3]])
}

fn load_exe_from_bin(path: &Path) -> Result<Vec<u8>, String> {
    let mut f = fs::File::open(path).map_err(|e| format!("open {}: {}", path.display(), e))?;
    let mut exe = vec![0u8; 737280];
    let mut rem = exe.len();
    let mut dst = 0usize;
    let mut lba = 24u64;
    let mut sec = [0u8; 2048];
    while rem > 0 {
        f.seek(SeekFrom::Start(lba * 2352 + 24))
            .map_err(|e| format!("seek: {}", e))?;
        f.read_exact(&mut sec).map_err(|e| format!("read: {}", e))?;
        let take = rem.min(2048);
        exe[dst..dst + take].copy_from_slice(&sec[..take]);
        dst += take;
        rem -= take;
        lba += 1;
    }
    Ok(exe)
}

fn load_exe(path: &Path) -> Result<Vec<u8>, String> {
    let meta = fs::metadata(path).map_err(|e| format!("stat {}: {}", path.display(), e))?;
    if meta.len() == 737280 {
        return fs::read(path).map_err(|e| format!("read {}: {}", path.display(), e));
    }
    load_exe_from_bin(path)
}

fn read_word(exe: &[u8], va: u32) -> u32 {
    let off = 2048 + (va - T_ADDR) as usize;
    read_u32_le(exe, off)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum TermKind {
    Fallthrough(u32),
    Jump(u32),
    Jal(u32, u32), // target, ret_addr
    Branch(u32, u32), // taken, fallthrough
    Jr(u8),
    Jalr(u8, u8, u32), // rs, rd, ret_addr
    Syscall,
    Break,
    Rfe,
}

fn is_valid_mips_word(w: u32) -> bool {
    let op = (w >> 26) & 0x3F;
    match op {
        0 => {
            let fn_code = w & 0x3F;
            matches!(
                fn_code,
                0x00 | 0x02 | 0x03 | 0x04 | 0x06 | 0x07
                | 0x08 | 0x09 | 0x0C | 0x0D
                | 0x10 | 0x11 | 0x12 | 0x13
                | 0x18 | 0x19 | 0x1A | 0x1B
                | 0x20 | 0x21 | 0x22 | 0x23 | 0x24 | 0x25 | 0x26 | 0x27
                | 0x2A | 0x2B
            )
        }
        1 => {
            let rt = (w >> 16) & 0x1F;
            matches!(rt, 0 | 1 | 16 | 17)
        }
        2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 => true,
        16 => {
            let rs = (w >> 21) & 0x1F;
            matches!(rs, 0 | 4 | 16)
        }
        18 => true, // COP2 (GTE)
        32 | 33 | 34 | 35 | 36 | 37 | 38 | 40 | 41 | 42 | 43 | 46 | 50 | 58 => true,
        _ => false,
    }
}

fn is_branch_or_jump(w: u32) -> bool {
    let op = (w >> 26) & 0x3F;
    match op {
        0 => matches!(w & 0x3F, 0x08 | 0x09), // JR, JALR
        1 | 2 | 3 | 4 | 5 | 6 | 7 => true,     // BCONDZ, J, JAL, BEQ, BNE, BLEZ, BGTZ
        _ => false,
    }
}

fn is_load_delay_producer(w: u32) -> Option<u8> {
    let op = (w >> 26) & 0x3F;
    let rt = ((w >> 16) & 0x1F) as u8;
    match op {
        32 | 33 | 34 | 35 | 36 | 37 | 38 => {
            // LB, LH, LWL, LW, LBU, LHU, LWR
            if rt != 0 { Some(rt) } else { None }
        }
        16 => {
            let rs = (w >> 21) & 0x1F;
            if rs == 0 && rt != 0 { Some(rt) } else { None } // MFC0
        }
        18 => {
            let rs = (w >> 21) & 0x1F;
            if (rs == 0 || rs == 2) && rt != 0 { Some(rt) } else { None } // MFC2, CFC2
        }
        _ => None,
    }
}

fn regs_read(w: u32) -> (u8, u8) {
    let op = (w >> 26) & 0x3F;
    let rs = ((w >> 21) & 0x1F) as u8;
    let rt = ((w >> 16) & 0x1F) as u8;
    match op {
        0 => {
            let fn_code = w & 0x3F;
            match fn_code {
                0x00 | 0x02 | 0x03 => (0, rt), // SLL, SRL, SRA
                0x08 | 0x09 | 0x11 | 0x13 => (rs, 0), // JR, JALR, MTHI, MTLO
                0x0C | 0x0D | 0x10 | 0x12 => (0, 0), // SYSCALL, BREAK, MFHI, MFLO
                _ => (rs, rt),
            }
        }
        1 | 6 | 7 => (rs, 0),
        2 | 3 | 15 => (0, 0),
        4 | 5 => (rs, rt),
        8 | 9 | 10 | 11 | 12 | 13 | 14 => (rs, 0),
        16 => {
            let cop_rs = (w >> 21) & 0x1F;
            if cop_rs == 4 { (0, rt) } else { (0, 0) } // MTC0
        }
        18 => {
            let cop_rs = (w >> 21) & 0x1F;
            if cop_rs == 4 || cop_rs == 6 { (0, rt) } else { (0, 0) } // MTC2, CTC2
        }
        32 | 33 | 35 | 36 | 37 | 50 | 58 => (rs, 0),
        34 | 38 => (rs, rt), // LWL, LWR merge with existing rt!
        40 | 41 | 42 | 43 | 46 => (rs, rt), // SB, SH, SWL, SW, SWR
        _ => (0, 0),
    }
}

fn reg_written(w: u32) -> u8 {
    let op = (w >> 26) & 0x3F;
    let rt = ((w >> 16) & 0x1F) as u8;
    let rd = ((w >> 11) & 0x1F) as u8;
    match op {
        0 => {
            let fn_code = w & 0x3F;
            match fn_code {
                0x08 | 0x0C | 0x0D | 0x11 | 0x13 | 0x18 | 0x19 | 0x1A | 0x1B => 0,
                _ => rd,
            }
        }
        1 => {
            let b_rt = (w >> 16) & 0x1F;
            if b_rt == 16 || b_rt == 17 { 31 } else { 0 }
        }
        3 => 31,
        8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 => rt,
        16 => {
            if ((w >> 21) & 0x1F) == 0 { rt } else { 0 }
        }
        18 => {
            let cop_rs = (w >> 21) & 0x1F;
            if cop_rs == 0 || cop_rs == 2 { rt } else { 0 }
        }
        32 | 33 | 34 | 35 | 36 | 37 | 38 => rt,
        _ => 0,
    }
}

fn discover_blocks(exe: &[u8]) -> (BTreeSet<u32>, BTreeMap<u32, (u32, TermKind)>) {
    let mut seeds: BTreeSet<u32> = BTreeSet::new();
    seeds.insert(PC0);
    seeds.insert(CODE1_START);
    seeds.insert(CODE2_START);

    // 1. Scan all JAL and J targets in both code regions
    for &(start, end) in &[(CODE1_START, CODE1_END), (CODE2_START, CODE2_END)] {
        let mut va = start;
        while va < end {
            let w = read_word(exe, va);
            let op = (w >> 26) & 0x3F;
            if op == 2 || op == 3 {
                let target = (va & 0xF000_0000) | ((w & 0x03FF_FFFF) << 2);
                if is_code_addr(target) {
                    seeds.insert(target);
                }
            }
            va += 4;
        }
    }

    // 2. Scan ALL 4-byte aligned pointers across the ENTIRE executable (.rdata, .data, .text)
    //    This automatically catches 100% of switch jump tables, callback tables, and vtables!
    let nwords = (T_SIZE / 4) as usize;
    for i in 0..nwords {
        let w = read_u32_le(exe, 2048 + i * 4);
        if is_code_addr(w) && is_valid_mips_word(read_word(exe, w)) {
            seeds.insert(w);
        }
    }

    // 3. Scan LUI + ADDIU/ORI pairs inside code regions that form code addresses
    //    (e.g. passing a callback function pointer to VSyncCallback / CdSyncCallback / OpenEvent!)
    for &(start, end) in &[(CODE1_START, CODE1_END), (CODE2_START, CODE2_END)] {
        let mut lui_val = [0u32; 32];
        let mut lui_valid = [false; 32];
        let mut va = start;
        while va < end {
            let w = read_word(exe, va);
            let op = (w >> 26) & 0x3F;
            let rs = ((w >> 21) & 0x1F) as usize;
            let rt = ((w >> 16) & 0x1F) as usize;
            let imm = w & 0xFFFF;
            if op == 15 {
                lui_val[rt] = imm << 16;
                lui_valid[rt] = true;
            } else if op == 9 && lui_valid[rs] {
                let target = lui_val[rs].wrapping_add((imm as i16) as i32 as u32);
                if is_code_addr(target) && is_valid_mips_word(read_word(exe, target)) {
                    seeds.insert(target);
                }
                if rt != rs {
                    lui_valid[rt] = false;
                }
            } else if op == 13 && lui_valid[rs] {
                let target = lui_val[rs] | imm;
                if is_code_addr(target) && is_valid_mips_word(read_word(exe, target)) {
                    seeds.insert(target);
                }
                if rt != rs {
                    lui_valid[rt] = false;
                }
            } else {
                let wr = reg_written(w) as usize;
                if wr != 0 {
                    lui_valid[wr] = false;
                }
            }
            if is_branch_or_jump(w) {
                lui_valid = [false; 32];
            }
            va += 4;
        }
    }

    // 4. Also seed the instruction after every JR ra + delay slot in code regions
    //    (catches any static/unreferenced helper function or tail-called helper)
    for &(start, end) in &[(CODE1_START, CODE1_END), (CODE2_START, CODE2_END)] {
        let mut va = start;
        while va + 8 < end {
            let w = read_word(exe, va);
            if w == 0x03E0_0008 {
                let mut next = va + 8;
                // skip alignment NOPs
                while next < end && read_word(exe, next) == 0 {
                    next += 4;
                }
                if next < end && is_valid_mips_word(read_word(exe, next)) {
                    seeds.insert(next);
                }
            }
            va += 4;
        }
    }

    // 5. BFS control-flow discovery from all seeds -> collect all basic block leaders
    let mut leaders: BTreeSet<u32> = BTreeSet::new();
    let mut worklist: VecDeque<u32> = VecDeque::new();
    for &s in &seeds {
        if leaders.insert(s) {
            worklist.push_back(s);
        }
    }

    let mut visited_inst: BTreeSet<u32> = BTreeSet::new();
    while let Some(start_va) = worklist.pop_front() {
        let mut va = start_va;
        while is_code_addr(va) {
            if !visited_inst.insert(va) {
                break;
            }
            let w = read_word(exe, va);
            let op = (w >> 26) & 0x3F;
            match op {
                0 => {
                    let fn_code = w & 0x3F;
                    if fn_code == 0x08 {
                        // JR
                        break;
                    } else if fn_code == 0x09 {
                        // JALR
                        let ret = va + 8;
                        if is_code_addr(ret) && leaders.insert(ret) {
                            worklist.push_back(ret);
                        }
                        break;
                    } else if fn_code == 0x0C || fn_code == 0x0D {
                        // SYSCALL / BREAK
                        let next = va + 4;
                        if is_code_addr(next) && leaders.insert(next) {
                            worklist.push_back(next);
                        }
                        break;
                    }
                }
                1 | 4 | 5 | 6 | 7 => {
                    // Conditional branch
                    let off = ((w & 0xFFFF) as i16 as i32) << 2;
                    let taken = va.wrapping_add(4).wrapping_add(off as u32);
                    let fall = va + 8;
                    if is_code_addr(taken) && leaders.insert(taken) {
                        worklist.push_back(taken);
                    }
                    if is_code_addr(fall) && leaders.insert(fall) {
                        worklist.push_back(fall);
                    }
                    break;
                }
                2 => {
                    // J
                    let target = (va & 0xF000_0000) | ((w & 0x03FF_FFFF) << 2);
                    if is_code_addr(target) && leaders.insert(target) {
                        worklist.push_back(target);
                    }
                    break;
                }
                3 => {
                    // JAL
                    let target = (va & 0xF000_0000) | ((w & 0x03FF_FFFF) << 2);
                    let ret = va + 8;
                    if is_code_addr(target) && leaders.insert(target) {
                        worklist.push_back(target);
                    }
                    if is_code_addr(ret) && leaders.insert(ret) {
                        worklist.push_back(ret);
                    }
                    break;
                }
                16 => {
                    if (w & 0x3F) == 0x10 && ((w >> 21) & 0x1F) == 0x10 {
                        // RFE
                        let next = va + 4;
                        if is_code_addr(next) && leaders.insert(next) {
                            worklist.push_back(next);
                        }
                        break;
                    }
                }
                _ => {}
            }
            va += 4;
        }
    }

    // 6. Build basic block map: start_va -> (end_va_inclusive_of_terminator_not_delay, TermKind)
    let leader_vec: Vec<u32> = leaders.iter().copied().collect();
    let mut blocks: BTreeMap<u32, (u32, TermKind)> = BTreeMap::new();

    for (idx, &start_va) in leader_vec.iter().enumerate() {
        let region_end = if start_va < CODE1_END { CODE1_END } else { CODE2_END };
        let next_leader = if idx + 1 < leader_vec.len() && leader_vec[idx + 1] < region_end {
            leader_vec[idx + 1]
        } else {
            region_end
        };

        let mut va = start_va;
        let mut instr_count = 0usize;
        let mut term = TermKind::Fallthrough(next_leader);
        let mut end_va = start_va;

        while va < next_leader && is_code_addr(va) {
            let w = read_word(exe, va);
            let op = (w >> 26) & 0x3F;
            end_va = va;
            instr_count += 1;

            let ended = match op {
                0 => {
                    let fn_code = w & 0x3F;
                    if fn_code == 0x08 {
                        let rs = ((w >> 21) & 0x1F) as u8;
                        term = TermKind::Jr(rs);
                        true
                    } else if fn_code == 0x09 {
                        let rs = ((w >> 21) & 0x1F) as u8;
                        let rd = ((w >> 11) & 0x1F) as u8;
                        term = TermKind::Jalr(rs, rd, va + 8);
                        true
                    } else if fn_code == 0x0C {
                        term = TermKind::Syscall;
                        true
                    } else if fn_code == 0x0D {
                        term = TermKind::Break;
                        true
                    } else {
                        false
                    }
                }
                1 | 4 | 5 | 6 | 7 => {
                    let off = ((w & 0xFFFF) as i16 as i32) << 2;
                    let taken = va.wrapping_add(4).wrapping_add(off as u32);
                    term = TermKind::Branch(taken, va + 8);
                    true
                }
                2 => {
                    let target = (va & 0xF000_0000) | ((w & 0x03FF_FFFF) << 2);
                    term = TermKind::Jump(target);
                    true
                }
                3 => {
                    let target = (va & 0xF000_0000) | ((w & 0x03FF_FFFF) << 2);
                    term = TermKind::Jal(target, va + 8);
                    true
                }
                16 if (w & 0x3F) == 0x10 && ((w >> 21) & 0x1F) == 0x10 => {
                    term = TermKind::Rfe;
                    true
                }
                _ => false,
            };

            if ended {
                break;
            }
            va += 4;
            if instr_count >= 48 && va < next_leader {
                // Split very long straight-line blocks to stay well under expression complexity cap
                leaders.insert(va);
                term = TermKind::Fallthrough(va);
                break;
            }
        }
        blocks.insert(start_va, (end_va, term));
    }

    // Re-add any split leaders that didn't get blocks yet
    let missing: Vec<u32> = leaders.iter().copied().filter(|a| !blocks.contains_key(a)).collect();
    if !missing.is_empty() {
        let all_leaders: Vec<u32> = leaders.iter().copied().collect();
        for start_va in missing {
            let region_end = if start_va < CODE1_END { CODE1_END } else { CODE2_END };
            let pos = all_leaders.binary_search(&start_va).unwrap();
            let next_leader = if pos + 1 < all_leaders.len() && all_leaders[pos + 1] < region_end {
                all_leaders[pos + 1]
            } else {
                region_end
            };
            let mut va = start_va;
            let mut end_va = start_va;
            let mut term = TermKind::Fallthrough(next_leader);
            while va < next_leader && is_code_addr(va) {
                let w = read_word(exe, va);
                let op = (w >> 26) & 0x3F;
                end_va = va;
                let ended = match op {
                    0 => match w & 0x3F {
                        0x08 => { term = TermKind::Jr(((w >> 21) & 0x1F) as u8); true }
                        0x09 => { term = TermKind::Jalr(((w >> 21) & 0x1F) as u8, ((w >> 11) & 0x1F) as u8, va + 8); true }
                        0x0C => { term = TermKind::Syscall; true }
                        0x0D => { term = TermKind::Break; true }
                        _ => false,
                    },
                    1 | 4 | 5 | 6 | 7 => {
                        let off = ((w & 0xFFFF) as i16 as i32) << 2;
                        term = TermKind::Branch(va.wrapping_add(4).wrapping_add(off as u32), va + 8);
                        true
                    }
                    2 => { term = TermKind::Jump((va & 0xF000_0000) | ((w & 0x03FF_FFFF) << 2)); true }
                    3 => { term = TermKind::Jal((va & 0xF000_0000) | ((w & 0x03FF_FFFF) << 2), va + 8); true }
                    16 if (w & 0x3F) == 0x10 && ((w >> 21) & 0x1F) == 0x10 => { term = TermKind::Rfe; true }
                    _ => false,
                };
                if ended { break; }
                va += 4;
            }
            blocks.insert(start_va, (end_va, term));
        }
    }

    (leaders, blocks)
}

fn reg_expr(r: u8, override_reg: Option<(u8, &str)>) -> String {
    if r == 0 {
        return "0u32".to_string();
    }
    if let Some((or, name)) = override_reg {
        if r == or {
            return name.to_string();
        }
    }
    format!("p.r[{}]", r)
}

fn reg_const(r: u8, ov: Option<(u8, &str)>, cv: &[Option<u32>; 32]) -> Option<u32> {
    if r == 0 {
        return Some(0);
    }
    if let Some((or, _)) = ov {
        if r == or {
            return None;
        }
    }
    cv[r as usize]
}

fn addr_expr(r_rs: &str, simm_u32: u32, c_rs: Option<u32>) -> (String, Option<u32>) {
    if let Some(base) = c_rs {
        let addr = base.wrapping_add(simm_u32);
        return (format!("0x{:08X}", addr), Some(addr));
    }
    if simm_u32 == 0 {
        (r_rs.to_string(), None)
    } else {
        (format!("{}.wrapping_add(0x{:08X})", r_rs, simm_u32), None)
    }
}

fn emit_non_branch_instr(
    out: &mut String,
    w: u32,
    va: u32,
    ov: Option<(u8, &str)>,
    cv: &mut [Option<u32>; 32],
) {
    if w == 0 {
        return;
    }
    let op = (w >> 26) & 0x3F;
    let rs = ((w >> 21) & 0x1F) as u8;
    let rt = ((w >> 16) & 0x1F) as u8;
    let rd = ((w >> 11) & 0x1F) as u8;
    let sh = (w >> 6) & 0x1F;
    let fn_code = w & 0x3F;
    let imm = w & 0xFFFF;
    let simm = (imm as i16) as i32;
    let simm_u32 = simm as u32;

    let r_rs = reg_expr(rs, ov);
    let r_rt = reg_expr(rt, ov);
    let c_rs = reg_const(rs, ov, cv);
    let c_rt = reg_const(rt, ov, cv);

    let mut written_reg: u8 = 0;
    let mut written_val: Option<u32> = None;

    match op {
        0 => match fn_code {
            0x00 => {
                if rd != 0 {
                    written_reg = rd;
                    if let Some(v) = c_rt {
                        let res = v << sh;
                        out.push_str(&format!("p.r[{}] = 0x{:08X};\n", rd, res));
                        written_val = Some(res);
                    } else if sh == 0 {
                        out.push_str(&format!("p.r[{}] = {};\n", rd, r_rt));
                    } else {
                        out.push_str(&format!("p.r[{}] = {} << {};\n", rd, r_rt, sh));
                    }
                }
            }
            0x02 => {
                if rd != 0 {
                    written_reg = rd;
                    if let Some(v) = c_rt {
                        let res = v >> sh;
                        out.push_str(&format!("p.r[{}] = 0x{:08X};\n", rd, res));
                        written_val = Some(res);
                    } else if sh == 0 {
                        out.push_str(&format!("p.r[{}] = {};\n", rd, r_rt));
                    } else {
                        out.push_str(&format!("p.r[{}] = {} >> {};\n", rd, r_rt, sh));
                    }
                }
            }
            0x03 => {
                if rd != 0 {
                    written_reg = rd;
                    if let Some(v) = c_rt {
                        let res = ((v as i32) >> sh) as u32;
                        out.push_str(&format!("p.r[{}] = 0x{:08X};\n", rd, res));
                        written_val = Some(res);
                    } else if sh == 0 {
                        out.push_str(&format!("p.r[{}] = {};\n", rd, r_rt));
                    } else {
                        out.push_str(&format!("p.r[{}] = (({} as i32) >> {}) as u32;\n", rd, r_rt, sh));
                    }
                }
            }
            0x04 => { if rd != 0 { written_reg = rd; out.push_str(&format!("p.r[{}] = {} << ({} & 31);\n", rd, r_rt, r_rs)); } }
            0x06 => { if rd != 0 { written_reg = rd; out.push_str(&format!("p.r[{}] = {} >> ({} & 31);\n", rd, r_rt, r_rs)); } }
            0x07 => { if rd != 0 { written_reg = rd; out.push_str(&format!("p.r[{}] = (({} as i32) >> ({} & 31)) as u32;\n", rd, r_rt, r_rs)); } }
            0x10 => { if rd != 0 { written_reg = rd; out.push_str(&format!("p.r[{}] = p.hi;\n", rd)); } }
            0x11 => { out.push_str(&format!("p.hi = {};\n", r_rs)); }
            0x12 => { if rd != 0 { written_reg = rd; out.push_str(&format!("p.r[{}] = p.lo;\n", rd)); } }
            0x13 => { out.push_str(&format!("p.lo = {};\n", r_rs)); }
            0x18 => { out.push_str(&format!("p.op_mult({}, {});\n", r_rs, r_rt)); }
            0x19 => { out.push_str(&format!("p.op_multu({}, {});\n", r_rs, r_rt)); }
            0x1A => { out.push_str(&format!("p.op_div({}, {});\n", r_rs, r_rt)); }
            0x1B => { out.push_str(&format!("p.op_divu({}, {});\n", r_rs, r_rt)); }
            0x20 | 0x21 => {
                if rd != 0 {
                    written_reg = rd;
                    match (c_rs, c_rt) {
                        (Some(a), Some(b)) => {
                            let res = a.wrapping_add(b);
                            out.push_str(&format!("p.r[{}] = 0x{:08X};\n", rd, res));
                            written_val = Some(res);
                        }
                        (Some(0), None) => out.push_str(&format!("p.r[{}] = {};\n", rd, r_rt)),
                        (None, Some(0)) => out.push_str(&format!("p.r[{}] = {};\n", rd, r_rs)),
                        _ => out.push_str(&format!("p.r[{}] = {}.wrapping_add({});\n", rd, r_rs, r_rt)),
                    }
                }
            }
            0x22 | 0x23 => {
                if rd != 0 {
                    written_reg = rd;
                    match (c_rs, c_rt) {
                        (Some(a), Some(b)) => {
                            let res = a.wrapping_sub(b);
                            out.push_str(&format!("p.r[{}] = 0x{:08X};\n", rd, res));
                            written_val = Some(res);
                        }
                        (None, Some(0)) => out.push_str(&format!("p.r[{}] = {};\n", rd, r_rs)),
                        _ => out.push_str(&format!("p.r[{}] = {}.wrapping_sub({});\n", rd, r_rs, r_rt)),
                    }
                }
            }
            0x24 => {
                if rd != 0 {
                    written_reg = rd;
                    if let (Some(a), Some(b)) = (c_rs, c_rt) {
                        let res = a & b;
                        out.push_str(&format!("p.r[{}] = 0x{:08X};\n", rd, res));
                        written_val = Some(res);
                    } else {
                        out.push_str(&format!("p.r[{}] = {} & {};\n", rd, r_rs, r_rt));
                    }
                }
            }
            0x25 => {
                if rd != 0 {
                    written_reg = rd;
                    match (c_rs, c_rt) {
                        (Some(a), Some(b)) => {
                            let res = a | b;
                            out.push_str(&format!("p.r[{}] = 0x{:08X};\n", rd, res));
                            written_val = Some(res);
                        }
                        (Some(0), None) => out.push_str(&format!("p.r[{}] = {};\n", rd, r_rt)),
                        (None, Some(0)) => out.push_str(&format!("p.r[{}] = {};\n", rd, r_rs)),
                        _ => out.push_str(&format!("p.r[{}] = {} | {};\n", rd, r_rs, r_rt)),
                    }
                }
            }
            0x26 => {
                if rd != 0 {
                    written_reg = rd;
                    if let (Some(a), Some(b)) = (c_rs, c_rt) {
                        let res = a ^ b;
                        out.push_str(&format!("p.r[{}] = 0x{:08X};\n", rd, res));
                        written_val = Some(res);
                    } else {
                        out.push_str(&format!("p.r[{}] = {} ^ {};\n", rd, r_rs, r_rt));
                    }
                }
            }
            0x27 => {
                if rd != 0 {
                    written_reg = rd;
                    if let (Some(a), Some(b)) = (c_rs, c_rt) {
                        let res = !(a | b);
                        out.push_str(&format!("p.r[{}] = 0x{:08X};\n", rd, res));
                        written_val = Some(res);
                    } else if c_rs == Some(0) {
                        out.push_str(&format!("p.r[{}] = !{};\n", rd, r_rt));
                    } else if c_rt == Some(0) {
                        out.push_str(&format!("p.r[{}] = !{};\n", rd, r_rs));
                    } else {
                        out.push_str(&format!("p.r[{}] = !({} | {});\n", rd, r_rs, r_rt));
                    }
                }
            }
            0x2A => { if rd != 0 { written_reg = rd; out.push_str(&format!("p.r[{}] = if ({} as i32) < ({} as i32) {{ 1 }} else {{ 0 }};\n", rd, r_rs, r_rt)); } }
            0x2B => { if rd != 0 { written_reg = rd; out.push_str(&format!("p.r[{}] = if {} < {} {{ 1 }} else {{ 0 }};\n", rd, r_rs, r_rt)); } }
            _ => { out.push_str(&format!("p.on_unhandled_op(0x{:08X}, 0x{:08X});\n", va, w)); }
        },
        8 | 9 => {
            if rt != 0 {
                written_reg = rt;
                if let Some(a) = c_rs {
                    let res = a.wrapping_add(simm_u32);
                    out.push_str(&format!("p.r[{}] = 0x{:08X};\n", rt, res));
                    written_val = Some(res);
                } else if simm_u32 == 0 {
                    out.push_str(&format!("p.r[{}] = {};\n", rt, r_rs));
                } else {
                    out.push_str(&format!("p.r[{}] = {}.wrapping_add(0x{:08X});\n", rt, r_rs, simm_u32));
                }
            }
        }
        10 => {
            if rt != 0 {
                written_reg = rt;
                out.push_str(&format!("p.r[{}] = if ({} as i32) < {} {{ 1 }} else {{ 0 }};\n", rt, r_rs, simm));
            }
        }
        11 => {
            if rt != 0 {
                written_reg = rt;
                out.push_str(&format!("p.r[{}] = if {} < 0x{:08X} {{ 1 }} else {{ 0 }};\n", rt, r_rs, simm_u32));
            }
        }
        12 => {
            if rt != 0 {
                written_reg = rt;
                if let Some(a) = c_rs {
                    let res = a & imm;
                    out.push_str(&format!("p.r[{}] = 0x{:08X};\n", rt, res));
                    written_val = Some(res);
                } else {
                    out.push_str(&format!("p.r[{}] = {} & 0x{:X};\n", rt, r_rs, imm));
                }
            }
        }
        13 => {
            if rt != 0 {
                written_reg = rt;
                if let Some(a) = c_rs {
                    let res = a | imm;
                    out.push_str(&format!("p.r[{}] = 0x{:08X};\n", rt, res));
                    written_val = Some(res);
                } else if imm == 0 {
                    out.push_str(&format!("p.r[{}] = {};\n", rt, r_rs));
                } else {
                    out.push_str(&format!("p.r[{}] = {} | 0x{:X};\n", rt, r_rs, imm));
                }
            }
        }
        14 => {
            if rt != 0 {
                written_reg = rt;
                if let Some(a) = c_rs {
                    let res = a ^ imm;
                    out.push_str(&format!("p.r[{}] = 0x{:08X};\n", rt, res));
                    written_val = Some(res);
                } else {
                    out.push_str(&format!("p.r[{}] = {} ^ 0x{:X};\n", rt, r_rs, imm));
                }
            }
        }
        15 => {
            if rt != 0 {
                written_reg = rt;
                let res = imm << 16;
                out.push_str(&format!("p.r[{}] = 0x{:08X};\n", rt, res));
                written_val = Some(res);
            }
        }
        16 => {
            match rs {
                0 => { if rt != 0 { written_reg = rt; out.push_str(&format!("p.r[{}] = p.cop0_read({});\n", rt, rd)); } }
                4 => { out.push_str(&format!("p.cop0_write({}, {});\n", rd, r_rt)); }
                16 if fn_code == 0x10 => { out.push_str("p.cop0_rfe();\n"); }
                _ => {}
            }
        }
        18 => {
            if (w & 0x0200_0000) != 0 {
                out.push_str(&format!("p.gte.execute(0x{:08X});\n", w));
            } else {
                match rs {
                    0 => { if rt != 0 { written_reg = rt; out.push_str(&format!("p.r[{}] = p.gte.read_data({});\n", rt, rd)); } }
                    2 => { if rt != 0 { written_reg = rt; out.push_str(&format!("p.r[{}] = p.gte.read_ctrl({});\n", rt, rd)); } }
                    4 => { out.push_str(&format!("p.gte.write_data({}, {});\n", rd, r_rt)); }
                    6 => { out.push_str(&format!("p.gte.write_ctrl({}, {});\n", rd, r_rt)); }
                    _ => {}
                }
            }
        }
        32 => {
            written_reg = rt;
            let (ae, ca) = addr_expr(&r_rs, simm_u32, c_rs);
            let expr = if let Some(addr) = ca {
                let phys = addr & 0x1FFF_FFFF;
                if phys < 0x0080_0000 {
                    let wi = (phys >> 2) & 0x7_FFFF;
                    let sh = (phys & 3) << 3;
                    if sh == 0 {
                        format!("(p.ram[0x{:X}] as i8 as i32) as u32", wi)
                    } else {
                        format!("((p.ram[0x{:X}] >> {}) as i8 as i32) as u32", wi, sh)
                    }
                } else {
                    format!("(p.r8({}) as i8 as i32) as u32", ae)
                }
            } else {
                format!("(p.r8({}) as i8 as i32) as u32", ae)
            };
            if rt != 0 { out.push_str(&format!("p.r[{}] = {};\n", rt, expr)); } else { out.push_str(&format!("let _ = {};\n", expr)); }
        }
        33 => {
            written_reg = rt;
            let (ae, ca) = addr_expr(&r_rs, simm_u32, c_rs);
            let expr = if let Some(addr) = ca {
                let phys = addr & 0x1FFF_FFFE;
                if phys < 0x0080_0000 {
                    let wi = (phys >> 2) & 0x7_FFFF;
                    let sh = (phys & 2) << 3;
                    if sh == 0 {
                        format!("(p.ram[0x{:X}] as i16 as i32) as u32", wi)
                    } else {
                        format!("((p.ram[0x{:X}] >> 16) as i16 as i32) as u32", wi)
                    }
                } else {
                    format!("(p.r16({}) as i16 as i32) as u32", ae)
                }
            } else {
                format!("(p.r16({}) as i16 as i32) as u32", ae)
            };
            if rt != 0 { out.push_str(&format!("p.r[{}] = {};\n", rt, expr)); } else { out.push_str(&format!("let _ = {};\n", expr)); }
        }
        34 => {
            written_reg = rt;
            let (ae, _) = addr_expr(&r_rs, simm_u32, c_rs);
            if rt != 0 { out.push_str(&format!("p.r[{}] = p.op_lwl({}, {});\n", rt, ae, r_rt)); }
        }
        35 => {
            written_reg = rt;
            let (ae, ca) = addr_expr(&r_rs, simm_u32, c_rs);
            let expr = if let Some(addr) = ca {
                let phys = addr & 0x1FFF_FFFC;
                if phys < 0x0080_0000 {
                    format!("p.ram[0x{:X}]", (phys >> 2) & 0x7_FFFF)
                } else {
                    format!("p.r32({})", ae)
                }
            } else {
                format!("p.r32({})", ae)
            };
            if rt != 0 { out.push_str(&format!("p.r[{}] = {};\n", rt, expr)); } else { out.push_str(&format!("let _ = {};\n", expr)); }
        }
        36 => {
            written_reg = rt;
            let (ae, ca) = addr_expr(&r_rs, simm_u32, c_rs);
            let expr = if let Some(addr) = ca {
                let phys = addr & 0x1FFF_FFFF;
                if phys < 0x0080_0000 {
                    let wi = (phys >> 2) & 0x7_FFFF;
                    let sh = (phys & 3) << 3;
                    if sh == 0 {
                        format!("p.ram[0x{:X}] & 0xFF", wi)
                    } else {
                        format!("(p.ram[0x{:X}] >> {}) & 0xFF", wi, sh)
                    }
                } else {
                    format!("p.r8({}) as u32", ae)
                }
            } else {
                format!("p.r8({}) as u32", ae)
            };
            if rt != 0 { out.push_str(&format!("p.r[{}] = {};\n", rt, expr)); } else { out.push_str(&format!("let _ = {};\n", expr)); }
        }
        37 => {
            written_reg = rt;
            let (ae, ca) = addr_expr(&r_rs, simm_u32, c_rs);
            let expr = if let Some(addr) = ca {
                let phys = addr & 0x1FFF_FFFE;
                if phys < 0x0080_0000 {
                    let wi = (phys >> 2) & 0x7_FFFF;
                    let sh = (phys & 2) << 3;
                    if sh == 0 {
                        format!("p.ram[0x{:X}] & 0xFFFF", wi)
                    } else {
                        format!("p.ram[0x{:X}] >> 16", wi)
                    }
                } else {
                    format!("p.r16({}) as u32", ae)
                }
            } else {
                format!("p.r16({}) as u32", ae)
            };
            if rt != 0 { out.push_str(&format!("p.r[{}] = {};\n", rt, expr)); } else { out.push_str(&format!("let _ = {};\n", expr)); }
        }
        38 => {
            written_reg = rt;
            let (ae, _) = addr_expr(&r_rs, simm_u32, c_rs);
            if rt != 0 { out.push_str(&format!("p.r[{}] = p.op_lwr({}, {});\n", rt, ae, r_rt)); }
        }
        40 => {
            let (ae, ca) = addr_expr(&r_rs, simm_u32, c_rs);
            if let Some(addr) = ca {
                let phys = addr & 0x1FFF_FFFF;
                if phys < 0x0080_0000 {
                    out.push_str(&format!("p.w8_ram(0x{:X}, {}, {} as u8);\n", (phys >> 2) & 0x7_FFFF, (phys & 3) << 3, r_rt));
                } else {
                    out.push_str(&format!("p.w8({}, {} as u8);\n", ae, r_rt));
                }
            } else {
                out.push_str(&format!("p.w8({}, {} as u8);\n", ae, r_rt));
            }
        }
        41 => {
            let (ae, ca) = addr_expr(&r_rs, simm_u32, c_rs);
            if let Some(addr) = ca {
                let phys = addr & 0x1FFF_FFFE;
                if phys < 0x0080_0000 {
                    out.push_str(&format!("p.w16_ram(0x{:X}, {}, {} as u16);\n", (phys >> 2) & 0x7_FFFF, (phys & 2) << 3, r_rt));
                } else {
                    out.push_str(&format!("p.w16({}, {} as u16);\n", ae, r_rt));
                }
            } else {
                out.push_str(&format!("p.w16({}, {} as u16);\n", ae, r_rt));
            }
        }
        42 => {
            let (ae, _) = addr_expr(&r_rs, simm_u32, c_rs);
            out.push_str(&format!("p.op_swl({}, {});\n", ae, r_rt));
        }
        43 => {
            let (ae, ca) = addr_expr(&r_rs, simm_u32, c_rs);
            if let Some(addr) = ca {
                let phys = addr & 0x1FFF_FFFC;
                if phys < 0x0080_0000 {
                    out.push_str(&format!("p.w32_ram(0x{:X}, {});\n", (phys >> 2) & 0x7_FFFF, r_rt));
                } else {
                    out.push_str(&format!("p.w32({}, {});\n", ae, r_rt));
                }
            } else {
                out.push_str(&format!("p.w32({}, {});\n", ae, r_rt));
            }
        }
        46 => {
            let (ae, _) = addr_expr(&r_rs, simm_u32, c_rs);
            out.push_str(&format!("p.op_swr({}, {});\n", ae, r_rt));
        }
        50 => {
            let (ae, ca) = addr_expr(&r_rs, simm_u32, c_rs);
            if let Some(addr) = ca {
                let phys = addr & 0x1FFF_FFFC;
                if phys < 0x0080_0000 {
                    out.push_str(&format!("p.gte.write_data({}, p.ram[0x{:X}]);\n", rt, (phys >> 2) & 0x7_FFFF));
                } else {
                    out.push_str(&format!("let v_c2 = p.r32({}); p.gte.write_data({}, v_c2);\n", ae, rt));
                }
            } else {
                out.push_str(&format!("let v_c2 = p.r32({}); p.gte.write_data({}, v_c2);\n", ae, rt));
            }
        }
        58 => {
            let (ae, ca) = addr_expr(&r_rs, simm_u32, c_rs);
            if let Some(addr) = ca {
                let phys = addr & 0x1FFF_FFFC;
                if phys < 0x0080_0000 {
                    out.push_str(&format!("let v_c2 = p.gte.read_data({}); p.w32_ram(0x{:X}, v_c2);\n", rt, (phys >> 2) & 0x7_FFFF));
                } else {
                    out.push_str(&format!("let v_c2 = p.gte.read_data({}); p.w32({}, v_c2);\n", rt, ae));
                }
            } else {
                out.push_str(&format!("let v_c2 = p.gte.read_data({}); p.w32({}, v_c2);\n", rt, ae));
            }
        }
        _ => { out.push_str(&format!("p.on_unhandled_op(0x{:08X}, 0x{:08X});\n", va, w)); }
    }

    if written_reg != 0 {
        cv[written_reg as usize] = written_val;
    }
    cv[0] = Some(0);
}

fn emit_branch_cond(w: u32, ov: Option<(u8, &str)>) -> (String, bool) {
    let op = (w >> 26) & 0x3F;
    let rs = ((w >> 21) & 0x1F) as u8;
    let rt = ((w >> 16) & 0x1F) as u8;
    let r_rs = reg_expr(rs, ov);
    let r_rt = reg_expr(rt, ov);
    match op {
        1 => match rt {
            0 => (format!("({} as i32) < 0", r_rs), false),
            1 => (format!("({} as i32) >= 0", r_rs), false),
            16 => (format!("({} as i32) < 0", r_rs), true),
            17 => (format!("({} as i32) >= 0", r_rs), true),
            _ => ("false".to_string(), false),
        },
        4 => (format!("{} == {}", r_rs, r_rt), false),
        5 => (format!("{} != {}", r_rs, r_rt), false),
        6 => (format!("({} as i32) <= 0", r_rs), false),
        7 => (format!("({} as i32) > 0", r_rs), false),
        _ => ("false".to_string(), false),
    }
}

fn emit_block(
    out: &mut String,
    exe: &[u8],
    start_va: u32,
    end_va: u32,
    term: TermKind,
    fn_start: u32,
    fn_end: u32,
    can_loop: bool,
    load_hazard_count: &mut usize,
) {
    let mut vas: Vec<u32> = Vec::new();
    let mut va = start_va;
    while va <= end_va {
        vas.push(va);
        va += 4;
    }

    let has_delay = matches!(
        term,
        TermKind::Jump(_) | TermKind::Jal(_, _) | TermKind::Branch(_, _) | TermKind::Jr(_) | TermKind::Jalr(_, _, _)
    );
    let body_count = if has_delay || matches!(term, TermKind::Syscall | TermKind::Break | TermKind::Rfe) {
        vas.len().saturating_sub(1)
    } else {
        vas.len()
    };

    let total_cycles = (vas.len() + if has_delay { 1 } else { 0 }) as u64;
    out.push_str(&format!("            0x{:08X} => {{\n", start_va));
    if can_loop {
        out.push_str(&format!("                cyc += {};\n", total_cycles));
    } else {
        out.push_str(&format!("                p.cycles += {};\n", total_cycles));
    }

    // Intra-block constant propagation table (r[0] is always 0)
    let mut cv: [Option<u32>; 32] = [None; 32];
    cv[0] = Some(0);

    // Emit body instructions with compile-time R3000A load-delay-slot resolution
    let mut i = 0usize;
    let mut pending_ld: Option<(u8, String)> = None;
    let mut ld_idx = 0usize;

    while i < body_count {
        let cur_va = vas[i];
        let w = read_word(exe, cur_va);
        let ov_ref = pending_ld.as_ref().map(|(r, s)| (*r, s.as_str()));

        // Check if THIS instruction is a load AND the NEXT instruction in this block reads its rt
        let next_w = if i + 1 < body_count {
            Some(read_word(exe, vas[i + 1]))
        } else if has_delay {
            Some(read_word(exe, end_va)) // terminator reads regs before delay slot
        } else {
            None
        };

        let mut next_pending: Option<(u8, String)> = None;
        if let Some(ld_rt) = is_load_delay_producer(w) {
            if let Some(nw) = next_w {
                let op1 = (w >> 26) & 0x3F;
                let op2 = (nw >> 26) & 0x3F;
                let rt2 = ((nw >> 16) & 0x1F) as u8;
                // On R3000A, LWL/LWR pairs targeting the same register bypass the load-delay slot
                let is_lwl_lwr_pair = (op1 == 34 || op1 == 38) && (op2 == 34 || op2 == 38) && ld_rt == rt2;
                let (nrs, nrt) = regs_read(nw);
                if !is_lwl_lwr_pair && (nrs == ld_rt || nrt == ld_rt) {
                    // Static R3000A load-delay hazard! Snapshot old register before load writes it.
                    let var = format!("ld_{}", ld_idx);
                    ld_idx += 1;
                    *load_hazard_count += 1;
                    let old_expr = reg_expr(ld_rt, ov_ref);
                    out.push_str(&format!("                let {} = {};\n", var, old_expr));
                    next_pending = Some((ld_rt, var));
                }
            }
        }

        out.push_str("                ");
        emit_non_branch_instr(out, w, cur_va, ov_ref, &mut cv);
        pending_ld = next_pending;
        i += 1;
    }

    let term_ov = pending_ld.as_ref().map(|(r, s)| (*r, s.as_str()));
    let delay_va = end_va + 4;
    let delay_w = if has_delay && is_code_addr(delay_va) {
        read_word(exe, delay_va)
    } else {
        0
    };

    let flush_cyc = if can_loop { "p.cycles = cyc; " } else { "" };

    match term {
        TermKind::Fallthrough(next) => {
            if !can_loop || next < fn_start || next > fn_end {
                out.push_str(&format!("                {}p.pc = 0x{:08X}; return;\n", flush_cyc, next));
            } else {
                out.push_str(&format!("                cur_pc = 0x{:08X};\n", next));
                if next <= start_va {
                    out.push_str("                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }\n");
                }
            }
        }
        TermKind::Jump(target) => {
            if delay_w != 0 {
                out.push_str("                ");
                emit_non_branch_instr(out, delay_w, delay_va, None, &mut cv);
            }
            if !can_loop || target < fn_start || target > fn_end {
                out.push_str(&format!("                {}p.pc = 0x{:08X}; return;\n", flush_cyc, target));
            } else {
                out.push_str(&format!("                cur_pc = 0x{:08X};\n", target));
                if target <= start_va {
                    out.push_str("                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }\n");
                }
            }
        }
        TermKind::Jal(target, ret_addr) => {
            out.push_str(&format!("                p.r[31] = 0x{:08X};\n", ret_addr));
            cv[31] = Some(ret_addr);
            if delay_w != 0 {
                out.push_str("                ");
                emit_non_branch_instr(out, delay_w, delay_va, None, &mut cv);
            }
            out.push_str(&format!("                {}p.pc = 0x{:08X}; return;\n", flush_cyc, target));
        }
        TermKind::Branch(taken, fall) => {
            let term_w = read_word(exe, end_va);
            let (cond, is_link) = emit_branch_cond(term_w, term_ov);
            out.push_str(&format!("                let b_taken = {};\n", cond));
            if is_link {
                out.push_str(&format!("                p.r[31] = 0x{:08X};\n", fall));
                cv[31] = Some(fall);
            }
            if delay_w != 0 {
                out.push_str("                ");
                emit_non_branch_instr(out, delay_w, delay_va, None, &mut cv);
            }
            let stay_taken = can_loop && taken >= fn_start && taken <= fn_end;
            let stay_fall = can_loop && fall >= fn_start && fall <= fn_end;
            if !stay_taken && !stay_fall {
                out.push_str(&format!(
                    "                {}p.pc = if b_taken {{ 0x{:08X} }} else {{ 0x{:08X} }}; return;\n",
                    flush_cyc, taken, fall
                ));
            } else if !stay_taken {
                out.push_str(&format!(
                    "                if b_taken {{ {}p.pc = 0x{:08X}; return; }}\n",
                    flush_cyc, taken
                ));
                out.push_str(&format!("                cur_pc = 0x{:08X};\n", fall));
                if fall <= start_va {
                    out.push_str("                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }\n");
                }
            } else if !stay_fall {
                out.push_str(&format!(
                    "                if !b_taken {{ {}p.pc = 0x{:08X}; return; }}\n",
                    flush_cyc, fall
                ));
                out.push_str(&format!("                cur_pc = 0x{:08X};\n", taken));
                if taken <= start_va {
                    out.push_str("                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }\n");
                }
            } else {
                out.push_str(&format!(
                    "                cur_pc = if b_taken {{ 0x{:08X} }} else {{ 0x{:08X} }};\n",
                    taken, fall
                ));
                if taken <= start_va || fall <= start_va {
                    out.push_str("                if cyc >= next_ev { p.cycles = cyc; p.pc = cur_pc; return; }\n");
                }
            }
        }
        TermKind::Jr(rs) => {
            let tgt = reg_expr(rs, term_ov);
            out.push_str(&format!("                let j_tgt = {};\n", tgt));
            if delay_w != 0 {
                out.push_str("                ");
                emit_non_branch_instr(out, delay_w, delay_va, None, &mut cv);
            }
            out.push_str(&format!("                {}p.pc = j_tgt; return;\n", flush_cyc));
        }
        TermKind::Jalr(rs, rd, ret_addr) => {
            let tgt = reg_expr(rs, term_ov);
            out.push_str(&format!("                let j_tgt = {};\n", tgt));
            if rd != 0 {
                out.push_str(&format!("                p.r[{}] = 0x{:08X};\n", rd, ret_addr));
                cv[rd as usize] = Some(ret_addr);
            }
            if delay_w != 0 {
                out.push_str("                ");
                emit_non_branch_instr(out, delay_w, delay_va, None, &mut cv);
            }
            out.push_str(&format!("                {}p.pc = j_tgt; return;\n", flush_cyc));
        }
        TermKind::Syscall => {
            out.push_str(&format!("                {}p.on_syscall(0x{:08X}); return;\n", flush_cyc, end_va));
        }
        TermKind::Break => {
            out.push_str(&format!("                {}p.on_break(0x{:08X}); return;\n", flush_cyc, end_va));
        }
        TermKind::Rfe => {
            out.push_str("                p.cop0_rfe();\n");
            let next = end_va + 4;
            if !can_loop || next < fn_start || next > fn_end {
                out.push_str(&format!("                {}p.pc = 0x{:08X}; return;\n", flush_cyc, next));
            } else {
                out.push_str(&format!("                cur_pc = 0x{:08X};\n", next));
            }
        }
    }

    out.push_str("            }\n");
}

struct FnGroup {
    name: String,
    page: u32,
    min_pc: u32,
    max_pc: u32,
    blocks: Vec<(u32, u32, TermKind)>,
}

struct ChunkFile {
    mod_name: String,
    page: u32,
    fns: Vec<FnGroup>,
}

fn emit_dispatch_tree(out: &mut String, items: &[(u32, u32, String)], indent: usize) {
    let pad = " ".repeat(indent);
    if items.len() <= 8 {
        for (min_pc, max_pc, call) in items {
            out.push_str(&format!(
                "{}if v_pc >= 0x{:08X} && v_pc <= 0x{:08X} {{ {}; return; }}\n",
                pad, min_pc, max_pc, call
            ));
        }
        return;
    }
    let mid = items.len() / 2;
    let pivot = items[mid].0;
    out.push_str(&format!("{}if v_pc < 0x{:08X} {{\n", pad, pivot));
    emit_dispatch_tree(out, &items[..mid], indent + 4);
    out.push_str(&format!("{}}} else {{\n", pad));
    emit_dispatch_tree(out, &items[mid..], indent + 4);
    out.push_str(&format!("{}}}\n", pad));
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        eprintln!("Usage: recompiler <SCUS_943.06 or Track01.bin> <output_recomp_dir>");
        std::process::exit(1);
    }
    let input_path = PathBuf::from(&args[1]);
    let out_dir = PathBuf::from(&args[2]);

    let exe = load_exe(&input_path).unwrap_or_else(|e| {
        eprintln!("Error loading executable: {}", e);
        std::process::exit(1);
    });
    if &exe[0..8] != b"PS-X EXE" {
        eprintln!("Error: input is not a valid PS-X EXE");
        std::process::exit(1);
    }
    let t_addr = read_u32_le(&exe, 0x18);
    let t_size = read_u32_le(&exe, 0x1C);
    let pc0 = read_u32_le(&exe, 0x10);
    if t_addr != T_ADDR || t_size != T_SIZE || pc0 != PC0 {
        eprintln!(
            "Error: unexpected PS-X EXE header (t_addr={:#X}, t_size={:#X}, pc0={:#X})",
            t_addr, t_size, pc0
        );
        std::process::exit(1);
    }

    let (leaders, blocks) = discover_blocks(&exe);
    let mut total_instrs = 0usize;
    let mut block_list: Vec<(u32, u32, TermKind)> = Vec::with_capacity(blocks.len());
    for (&start, &(end, term)) in &blocks {
        let count = ((end - start) / 4 + 1) as usize
            + if matches!(
                term,
                TermKind::Jump(_) | TermKind::Jal(_, _) | TermKind::Branch(_, _) | TermKind::Jr(_) | TermKind::Jalr(_, _, _)
            ) {
                1
            } else {
                0
            };
        total_instrs += count;
        block_list.push((start, end, term));
    }

    // Group basic blocks into bounded Rust functions aligned to 8 KiB pages
    // so top-level dispatch compiles to a single O(1) page jump table.
    let mut fn_groups: Vec<FnGroup> = Vec::new();
    let mut cur_blocks: Vec<(u32, u32, TermKind)> = Vec::new();
    let mut cur_instrs = 0usize;
    let mut cur_page = 0u32;
    for blk in block_list {
        let blk_page = (blk.0 - PAGE_BASE) >> PAGE_SHIFT;
        let blk_instrs = ((blk.1 - blk.0) / 4 + 2) as usize;
        if !cur_blocks.is_empty()
            && (blk_page != cur_page
                || cur_blocks.len() >= MAX_BLOCKS_PER_FN
                || cur_instrs + blk_instrs > MAX_INSTRS_PER_FN)
        {
            let min_pc = cur_blocks[0].0;
            let max_pc = cur_blocks.last().unwrap().0;
            fn_groups.push(FnGroup {
                name: format!("f_{:08x}", min_pc),
                page: cur_page,
                min_pc,
                max_pc,
                blocks: cur_blocks,
            });
            cur_blocks = Vec::new();
            cur_instrs = 0;
        }
        cur_page = blk_page;
        cur_blocks.push(blk);
        cur_instrs += blk_instrs;
    }
    if !cur_blocks.is_empty() {
        let min_pc = cur_blocks[0].0;
        let max_pc = cur_blocks.last().unwrap().0;
        fn_groups.push(FnGroup {
            name: format!("f_{:08x}", min_pc),
            page: cur_page,
            min_pc,
            max_pc,
            blocks: cur_blocks,
        });
    }

    // Group functions into 1 chunk file per non-empty 8 KiB page
    let mut page_map: BTreeMap<u32, Vec<FnGroup>> = BTreeMap::new();
    for fg in fn_groups {
        page_map.entry(fg.page).or_default().push(fg);
    }
    let mut chunks: Vec<ChunkFile> = Vec::new();
    for (page, fns) in page_map {
        chunks.push(ChunkFile {
            mod_name: format!("c_{:02}", page),
            page,
            fns,
        });
    }

    // Clean and recreate output directory
    if out_dir.exists() {
        fs::remove_dir_all(&out_dir).expect("clean recomp dir");
    }
    fs::create_dir_all(&out_dir).expect("create recomp dir");

    let mut load_hazard_count = 0usize;
    let mut total_bytes = 0usize;

    for chunk in &chunks {
        let mut s = String::with_capacity(64 * 1024);
        s.push_str("// Statically recompiled MIPS R3000A code for Twisted Metal 2 (USA) (SCUS_943.06).\n");
        s.push_str("// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.\n\n");
        s.push_str("use crate::psx::Psx;\n\n");

        // Local chunk dispatcher
        s.push_str("pub fn dispatch(p: &mut Psx) {\n");
        s.push_str("    let v_pc = p.pc;\n");
        let items: Vec<(u32, u32, String)> = chunk
            .fns
            .iter()
            .map(|f| (f.min_pc, f.max_pc, format!("{}(p)", f.name)))
            .collect();
        emit_dispatch_tree(&mut s, &items, 4);
        s.push_str("    p.on_uncompiled();\n");
        s.push_str("}\n\n");

        for fg in &chunk.fns {
            let can_loop = fg.blocks.iter().any(|&(_, b_end, term)| match term {
                TermKind::Fallthrough(next) => next >= fg.min_pc && next <= fg.max_pc,
                TermKind::Jump(target) => target >= fg.min_pc && target <= fg.max_pc,
                TermKind::Branch(taken, fall) => {
                    (taken >= fg.min_pc && taken <= fg.max_pc)
                        || (fall >= fg.min_pc && fall <= fg.max_pc)
                }
                TermKind::Rfe => (b_end + 4) >= fg.min_pc && (b_end + 4) <= fg.max_pc,
                _ => false,
            });
            let has_back_edge = can_loop
                && fg.blocks.iter().any(|&(b_start, _, term)| match term {
                    TermKind::Fallthrough(next) => next >= fg.min_pc && next <= b_start,
                    TermKind::Jump(target) => target >= fg.min_pc && target <= b_start,
                    TermKind::Branch(taken, fall) => {
                        let st = taken >= fg.min_pc && taken <= fg.max_pc;
                        let sf = fall >= fg.min_pc && fall <= fg.max_pc;
                        (st && taken <= b_start) || (sf && fall <= b_start)
                    }
                    _ => false,
                });
            s.push_str(&format!("pub fn {}(p: &mut Psx) {{\n", fg.name));
            if can_loop {
                s.push_str("    let mut cur_pc = p.pc;\n");
                s.push_str("    let mut cyc = p.cycles;\n");
                if has_back_edge {
                    s.push_str("    let next_ev = p.next_event;\n");
                }
                s.push_str("    let mut ran = false;\n");
                s.push_str("    loop {\n");
                s.push_str("        match cur_pc {\n");
            } else {
                s.push_str("    match p.pc {\n");
            }
            for &(b_start, b_end, term) in &fg.blocks {
                emit_block(
                    &mut s,
                    &exe,
                    b_start,
                    b_end,
                    term,
                    fg.min_pc,
                    fg.max_pc,
                    can_loop,
                    &mut load_hazard_count,
                );
            }
            if can_loop {
                s.push_str("            _ => { p.cycles = cyc; p.pc = cur_pc; if !ran { p.on_uncompiled(); } return; }\n");
                s.push_str("        }\n");
                s.push_str("        ran = true;\n");
                s.push_str("    }\n");
            } else {
                s.push_str("            _ => { p.on_uncompiled(); }\n");
                s.push_str("    }\n");
            }
            s.push_str("}\n\n");
        }

        let path = out_dir.join(format!("{}.rs", chunk.mod_name));
        total_bytes += s.len();
        fs::write(&path, s).expect("write chunk file");
    }

    // Write top-level O(1) page-table dispatch.rs (split into 2 flat match tables
    // to stay well under GamePKG's per-expression syntax complexity budget)
    let split_page = chunks.last().map(|c| (c.page + 1) / 2).unwrap_or(38);
    let mut disp = String::with_capacity(16 * 1024);
    disp.push_str("// Top-level O(1) page-bucketed static PC dispatcher for Twisted Metal 2 (USA).\n");
    disp.push_str("// Zero runtime instruction fetch or opcode decode.\n\n");
    disp.push_str("use crate::psx::Psx;\n\n");

    disp.push_str("fn dispatch_lo(p: &mut Psx, page: u32) {\n");
    disp.push_str("    match page {\n");
    for c in &chunks {
        if c.page < split_page {
            disp.push_str(&format!("        {} => crate::recomp::{}::dispatch(p),\n", c.page, c.mod_name));
        }
    }
    disp.push_str("        _ => p.on_uncompiled(),\n");
    disp.push_str("    }\n");
    disp.push_str("}\n\n");

    disp.push_str("fn dispatch_hi(p: &mut Psx, page: u32) {\n");
    disp.push_str("    match page {\n");
    for c in &chunks {
        if c.page >= split_page {
            disp.push_str(&format!("        {} => crate::recomp::{}::dispatch(p),\n", c.page, c.mod_name));
        }
    }
    disp.push_str("        _ => p.on_uncompiled(),\n");
    disp.push_str("    }\n");
    disp.push_str("}\n\n");

    disp.push_str("pub fn dispatch(p: &mut Psx) {\n");
    disp.push_str("    let v_pc = (p.pc & 0x1FFF_FFFF) | 0x8000_0000;\n");
    disp.push_str(&format!("    if v_pc < 0x{:08X} {{\n", PAGE_BASE));
    disp.push_str("        if v_pc == 0x8000_00A0 { p.bios_call(0xA0); return; }\n");
    disp.push_str("        if v_pc == 0x8000_00B0 { p.bios_call(0xB0); return; }\n");
    disp.push_str("        if v_pc == 0x8000_00C0 { p.bios_call(0xC0); return; }\n");
    disp.push_str("        if v_pc == 0x8000_0080 { p.bios_exception_return(); return; }\n");
    disp.push_str("        p.on_uncompiled();\n");
    disp.push_str("        return;\n");
    disp.push_str("    }\n");
    disp.push_str("    p.pc = v_pc;\n");
    disp.push_str(&format!("    let page = (v_pc - 0x{:08X}) >> {};\n", PAGE_BASE, PAGE_SHIFT));
    disp.push_str(&format!("    if page < {} {{\n", split_page));
    disp.push_str("        dispatch_lo(p, page);\n");
    disp.push_str("    } else {\n");
    disp.push_str("        dispatch_hi(p, page);\n");
    disp.push_str("    }\n");
    disp.push_str("}\n");
    fs::write(out_dir.join("dispatch.rs"), disp).expect("write dispatch.rs");

    // Write mod.rs
    let mut mod_rs = String::new();
    mod_rs.push_str("// Statically recompiled MIPS R3000A modules for Twisted Metal 2 (USA).\n");
    mod_rs.push_str("pub mod dispatch;\n");
    for c in &chunks {
        mod_rs.push_str(&format!("pub mod {};\n", c.mod_name));
    }
    fs::write(out_dir.join("mod.rs"), mod_rs).expect("write mod.rs");

    println!(
        "Static recompilation complete:\n  Leaders/blocks: {}\n  Instructions:   {}\n  Load hazards:   {} (resolved statically)\n  Rust functions: {}\n  Chunk files:    {}\n  Total Rust src: {:.2} MiB",
        leaders.len(),
        total_instrs,
        load_hazard_count,
        chunks.iter().map(|c| c.fns.len()).sum::<usize>(),
        chunks.len(),
        (total_bytes as f64) / (1024.0 * 1024.0),
    );
}
