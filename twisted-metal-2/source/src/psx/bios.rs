// PlayStation 1 BIOS Kernel HLE for Twisted Metal 2 (USA) (SCUS_943.06).
// Implements all 33 BIOS A0/B0/C0 stubs + EnterCriticalSection/ExitCriticalSection
// + hardware IRQ / Event / SetCustomExitFromException / ReturnFromException +
// InitPAD / StartPAD / StopPAD / ChangeClearPAD / ChangeClearRCnt.
// 100% pure Rust, zero crates, GamePKG-scanner-clean.

use crate::psx::Psx;

pub const MAX_EVENTS: usize = 32;
pub const EV_FREE: u32 = 0x0000;
pub const EV_DISABLED: u32 = 0x1000;
pub const EV_ENABLED: u32 = 0x2000;
pub const EV_DELIVERED: u32 = 0x4000;

pub const EV_MODE_CALLBACK: u32 = 0x1000;
pub const EV_MODE_NO_CALLBACK: u32 = 0x2000;

pub struct BiosEvent {
    pub class: u32,
    pub spec: u32,
    pub mode: u32,
    pub callback: u32,
    pub status: u32,
}

impl BiosEvent {
    pub fn empty() -> BiosEvent {
        BiosEvent {
            class: 0,
            spec: 0,
            mode: 0,
            callback: 0,
            status: EV_FREE,
        }
    }
}

pub struct SavedFrame {
    pub active: bool,
    pub r: [u32; 32],
    pub hi: u32,
    pub lo: u32,
    pub pc: u32,
    pub sr: u32,
}

impl SavedFrame {
    pub fn empty() -> SavedFrame {
        SavedFrame {
            active: false,
            r: [0; 32],
            hi: 0,
            lo: 0,
            pc: 0,
            sr: 0,
        }
    }
}

pub struct Bios {
    pub events: [BiosEvent; MAX_EVENTS],
    pub custom_exit_buf: u32, // Set by B0:19 SetCustomExitFromException
    pub saved_frame: SavedFrame,

    // BIOS PAD driver state (InitPAD / StartPAD / StopPAD / ChangeClearPAD)
    pub pad_started: bool,
    pub pad_buf1: u32,
    pub pad_len1: u32,
    pub pad_buf2: u32,
    pub pad_len2: u32,
    pub clear_pad_irq: bool,

    // ChangeClearRCnt flags for t=0..3 (t=3 is VBlank)
    pub clear_rcnt_irq: [bool; 4],

    // BIOS rand() state & simple heap allocator
    pub rand_seed: u32,
    pub heap_base: u32,
    pub heap_end: u32,
    pub heap_cur: u32,

    pub exited: bool,
    pub exit_code: i32,
}

impl Bios {
    pub fn new() -> Bios {
        Bios {
            events: [
                BiosEvent::empty(), BiosEvent::empty(), BiosEvent::empty(), BiosEvent::empty(),
                BiosEvent::empty(), BiosEvent::empty(), BiosEvent::empty(), BiosEvent::empty(),
                BiosEvent::empty(), BiosEvent::empty(), BiosEvent::empty(), BiosEvent::empty(),
                BiosEvent::empty(), BiosEvent::empty(), BiosEvent::empty(), BiosEvent::empty(),
                BiosEvent::empty(), BiosEvent::empty(), BiosEvent::empty(), BiosEvent::empty(),
                BiosEvent::empty(), BiosEvent::empty(), BiosEvent::empty(), BiosEvent::empty(),
                BiosEvent::empty(), BiosEvent::empty(), BiosEvent::empty(), BiosEvent::empty(),
                BiosEvent::empty(), BiosEvent::empty(), BiosEvent::empty(), BiosEvent::empty(),
            ],
            custom_exit_buf: 0,
            saved_frame: SavedFrame::empty(),
            pad_started: false,
            pad_buf1: 0,
            pad_len1: 0,
            pad_buf2: 0,
            pad_len2: 0,
            clear_pad_irq: true,
            clear_rcnt_irq: [true, true, true, true],
            rand_seed: 1,
            heap_base: 0,
            heap_end: 0,
            heap_cur: 0,
            exited: false,
            exit_code: 0,
        }
    }
}

pub fn handle_bios_call(p: &mut Psx, vec: u32) {
    let fn_id = p.r[9] & 0xFF;
    let a0 = p.r[4];
    let a1 = p.r[5];
    let a2 = p.r[6];
    let a3 = p.r[7];
    let ret_pc = p.r[31];

    match (vec, fn_id) {
        // ---- A0 Table ----
        (0xA0, 0x06) | (0xB0, 0x38) => {
            // exit(code)
            p.bios.exited = true;
            p.bios.exit_code = a0 as i32;
            p.halted = true;
            return;
        }
        (0xA0, 0x0E) | (0xA0, 0x0F) => {
            // abs / labs
            let v = a0 as i32;
            p.r[2] = v.wrapping_abs() as u32;
        }
        (0xA0, 0x13) => {
            // setjmp / SaveState(buf)
            // Layout: [0]=ra, [1]=sp, [2]=fp, [3..10]=s0..s7, [11]=gp
            p.w32(a0, p.r[31]);
            p.w32(a0.wrapping_add(4), p.r[29]);
            p.w32(a0.wrapping_add(8), p.r[30]);
            let mut i = 0u32;
            while i < 8 {
                p.w32(a0.wrapping_add(12 + i * 4), p.r[(16 + i) as usize]);
                i += 1;
            }
            p.w32(a0.wrapping_add(44), p.r[28]);
            p.r[2] = 0;
        }
        (0xA0, 0x14) => {
            // longjmp(buf, val)
            let ra = p.r32(a0);
            p.r[29] = p.r32(a0.wrapping_add(4));
            p.r[30] = p.r32(a0.wrapping_add(8));
            let mut i = 0u32;
            while i < 8 {
                p.r[(16 + i) as usize] = p.r32(a0.wrapping_add(12 + i * 4));
                i += 1;
            }
            p.r[28] = p.r32(a0.wrapping_add(44));
            p.r[2] = if a1 == 0 { 1 } else { a1 };
            p.pc = ra;
            return;
        }
        (0xA0, 0x17) => {
            // strcmp(s1, s2)
            let mut i = 0u32;
            let res;
            loop {
                let c1 = p.r8(a0.wrapping_add(i));
                let c2 = p.r8(a1.wrapping_add(i));
                if c1 != c2 || c1 == 0 {
                    res = (c1 as i32) - (c2 as i32);
                    break;
                }
                i += 1;
            }
            p.r[2] = res as u32;
        }
        (0xA0, 0x18) => {
            // strncmp(s1, s2, n)
            let mut i = 0u32;
            let mut res = 0i32;
            while i < a2 {
                let c1 = p.r8(a0.wrapping_add(i));
                let c2 = p.r8(a1.wrapping_add(i));
                if c1 != c2 || c1 == 0 {
                    res = (c1 as i32) - (c2 as i32);
                    break;
                }
                i += 1;
            }
            p.r[2] = res as u32;
        }
        (0xA0, 0x19) => {
            // strcpy(dst, src)
            let mut i = 0u32;
            loop {
                let c = p.r8(a1.wrapping_add(i));
                p.w8(a0.wrapping_add(i), c);
                if c == 0 {
                    break;
                }
                i += 1;
            }
            p.r[2] = a0;
        }
        (0xA0, 0x1B) => {
            // strlen(s)
            if a0 == 0 {
                p.r[2] = 0;
            } else {
                let mut i = 0u32;
                while p.r8(a0.wrapping_add(i)) != 0 {
                    i += 1;
                }
                p.r[2] = i;
            }
        }
        (0xA0, 0x2A) => {
            // memcpy(dst, src, len) with aligned 32-bit fast path
            let mut i = 0u32;
            if ((a0 | a1) & 3) == 0 {
                let words_end = a2 & !3;
                while i < words_end {
                    let w = p.r32(a1.wrapping_add(i));
                    p.w32(a0.wrapping_add(i), w);
                    i += 4;
                }
            }
            while i < a2 {
                let b = p.r8(a1.wrapping_add(i));
                p.w8(a0.wrapping_add(i), b);
                i += 1;
            }
            p.r[2] = a0;
        }
        (0xA0, 0x2B) => {
            // memset(dst, byte, len) with aligned 32-bit fast path
            let fill = (a1 & 0xFF) as u8;
            let mut i = 0u32;
            if (a0 & 3) == 0 && a2 >= 4 {
                let fill_u = fill as u32;
                let fill_w = fill_u | (fill_u << 8) | (fill_u << 16) | (fill_u << 24);
                let words_end = a2 & !3;
                while i < words_end {
                    p.w32(a0.wrapping_add(i), fill_w);
                    i += 4;
                }
            }
            while i < a2 {
                p.w8(a0.wrapping_add(i), fill);
                i += 1;
            }
            p.r[2] = a0;
        }
        (0xA0, 0x2E) => {
            // memchr(src, byte, len)
            let needle = (a1 & 0xFF) as u8;
            let mut found = 0u32;
            let mut i = 0u32;
            while i < a2 {
                if p.r8(a0.wrapping_add(i)) == needle {
                    found = a0.wrapping_add(i);
                    break;
                }
                i += 1;
            }
            p.r[2] = found;
        }
        (0xA0, 0x2F) => {
            // rand() -> exact PS1 BIOS LCG
            p.bios.rand_seed = p.bios.rand_seed.wrapping_mul(0x41C6_4E6D).wrapping_add(0x3039);
            p.r[2] = (p.bios.rand_seed >> 16) & 0x7FFF;
        }
        (0xA0, 0x30) => {
            // srand(seed)
            p.bios.rand_seed = a0;
        }
        (0xA0, 0x33) => {
            // malloc(size)
            let sz = (a0.wrapping_add(7)) & !7;
            if p.bios.heap_cur.wrapping_add(sz) <= p.bios.heap_end && sz > 0 {
                let alloc_addr = p.bios.heap_cur;
                p.bios.heap_cur = alloc_addr.wrapping_add(sz);
                p.r[2] = alloc_addr;
            } else {
                p.r[2] = 0;
            }
        }
        (0xA0, 0x34) => {
            // free(ptr) - bump allocator no-op
        }
        (0xA0, 0x39) => {
            // InitHeap(addr, size)
            p.bios.heap_base = a0;
            p.bios.heap_cur = (a0.wrapping_add(7)) & !7;
            p.bios.heap_end = a0.wrapping_add(a1);
        }
        (0xA0, 0x3F) | (0xB0, 0x3F) => {
            // printf / puts (silent in game runtime)
            p.r[2] = 0;
        }
        (0xA0, 0x44) => {
            // FlushCache - no-op (no icache/dcache hazard in static recomp)
        }
        (0xA0, 0x49) => {
            // GPU_cw(gp0cmd)
            p.gpu.gp0(a0);
        }
        (0xA0, 0x72) => {
            // CdRemove
        }

        // ---- B0 Table ----
        (0xB0, 0x07) => {
            // DeliverEvent(class, spec)
            deliver_event(p, a0, a1);
        }
        (0xB0, 0x08) => {
            // OpenEvent(class, spec, mode, func) -> handle (0xF100_0000 | idx)
            let mut handle = 0xFFFF_FFFFu32;
            let mut i = 0usize;
            while i < MAX_EVENTS {
                if p.bios.events[i].status == EV_FREE {
                    p.bios.events[i] = BiosEvent {
                        class: a0,
                        spec: a1,
                        mode: a2,
                        callback: a3,
                        status: EV_DISABLED,
                    };
                    handle = 0xF100_0000 | (i as u32);
                    break;
                }
                i += 1;
            }
            p.r[2] = handle;
        }
        (0xB0, 0x09) => {
            // CloseEvent(handle)
            let idx = (a0 & 0xFFFF) as usize;
            if idx < MAX_EVENTS {
                p.bios.events[idx].status = EV_FREE;
                p.r[2] = 1;
            } else {
                p.r[2] = 0;
            }
        }
        (0xB0, 0x0B) => {
            // TestEvent(handle) -> 1 if delivered (and resets to enabled), else 0
            let idx = (a0 & 0xFFFF) as usize;
            if idx < MAX_EVENTS && p.bios.events[idx].status == EV_DELIVERED {
                p.bios.events[idx].status = EV_ENABLED;
                p.r[2] = 1;
            } else {
                p.r[2] = 0;
            }
        }
        (0xB0, 0x0C) => {
            // EnableEvent(handle)
            let idx = (a0 & 0xFFFF) as usize;
            if idx < MAX_EVENTS && p.bios.events[idx].status != EV_FREE {
                p.bios.events[idx].status = EV_ENABLED;
                p.r[2] = 1;
            } else {
                p.r[2] = 0;
            }
        }
        (0xB0, 0x0D) => {
            // DisableEvent(handle)
            let idx = (a0 & 0xFFFF) as usize;
            if idx < MAX_EVENTS && p.bios.events[idx].status != EV_FREE {
                p.bios.events[idx].status = EV_DISABLED;
                p.r[2] = 1;
            } else {
                p.r[2] = 0;
            }
        }
        (0xB0, 0x12) => {
            // InitPAD(buf1, len1, buf2, len2)
            p.bios.pad_buf1 = a0;
            p.bios.pad_len1 = a1;
            p.bios.pad_buf2 = a2;
            p.bios.pad_len2 = a3;
            p.bios.pad_started = false;
            p.bios.clear_pad_irq = true;
            // Immediately seed pad buffers with idle digital controller state
            write_bios_pad_buffers(p);
            p.r[2] = 1;
        }
        (0xB0, 0x13) => {
            // StartPAD()
            p.bios.pad_started = true;
            p.bios.clear_pad_irq = true;
            write_bios_pad_buffers(p);
            // Enable VBlank IRQ in I_MASK as BIOS StartPAD does
            p.i_mask |= 1;
            p.r[2] = 1;
        }
        (0xB0, 0x14) => {
            // StopPAD()
            p.bios.pad_started = false;
        }
        (0xB0, 0x17) => {
            // ReturnFromException() -> restores interrupted CPU context & SR (RFE)
            return_from_exception(p);
            return;
        }
        (0xB0, 0x18) => {
            // SetDefaultExitFromException()
            p.bios.custom_exit_buf = 0;
        }
        (0xB0, 0x19) => {
            // SetCustomExitFromException(buf)
            p.bios.custom_exit_buf = a0;
        }
        (0xB0, 0x5B) => {
            // ChangeClearPAD(int) -> returns previous state (0 or 1)
            let prev = if p.bios.clear_pad_irq { 1u32 } else { 0u32 };
            p.bios.clear_pad_irq = a0 != 0;
            p.r[2] = prev;
        }

        // ---- C0 Table ----
        (0xC0, 0x0A) => {
            // ChangeClearRCnt(t, flag)
            let t = (a0 & 3) as usize;
            let prev = if p.bios.clear_rcnt_irq[t] { 1u32 } else { 0u32 };
            p.bios.clear_rcnt_irq[t] = a1 != 0;
            p.r[2] = prev;
        }

        _ => {
            p.r[2] = 0;
        }
    }

    p.pc = ret_pc;
}

pub fn write_bios_pad_buffers(p: &mut Psx) {
    let b1 = p.pad.active_low_bytes(0);
    if p.bios.pad_buf1 != 0 && p.bios.pad_len1 >= 4 {
        p.w8(p.bios.pad_buf1, 0x00); // Status: OK
        p.w8(p.bios.pad_buf1.wrapping_add(1), 0x41); // Type 4 (digital pad), 1 halfword
        p.w8(p.bios.pad_buf1.wrapping_add(2), b1[0]);
        p.w8(p.bios.pad_buf1.wrapping_add(3), b1[1]);
    }
    let b2 = p.pad.active_low_bytes(1);
    if p.bios.pad_buf2 != 0 && p.bios.pad_len2 >= 4 {
        p.w8(p.bios.pad_buf2, 0x00);
        p.w8(p.bios.pad_buf2.wrapping_add(1), 0x41);
        p.w8(p.bios.pad_buf2.wrapping_add(2), b2[0]);
        p.w8(p.bios.pad_buf2.wrapping_add(3), b2[1]);
    }
}

pub fn deliver_event(p: &mut Psx, class: u32, spec: u32) {
    let mut i = 0usize;
    while i < MAX_EVENTS {
        if p.bios.events[i].status == EV_ENABLED
            && p.bios.events[i].class == class
            && p.bios.events[i].spec == spec
        {
            if p.bios.events[i].mode == EV_MODE_NO_CALLBACK {
                p.bios.events[i].status = EV_DELIVERED;
            } else if p.bios.events[i].mode == EV_MODE_CALLBACK && p.bios.events[i].callback != 0 {
                // Execute callback synchronously in nested dispatch
                let cb = p.bios.events[i].callback;
                run_callback(p, cb);
            }
        }
        i += 1;
    }
}

fn run_callback(p: &mut Psx, cb_pc: u32) {
    let saved_r = p.r;
    let saved_hi = p.hi;
    let saved_lo = p.lo;
    let saved_pc = p.pc;
    let saved_sr = p.cop0_sr;
    let sentinel = 0x8000_0080u32;
    // Disable interrupts during synchronous BIOS event callback and isolate stack
    p.cop0_sr &= !1;
    p.r[29] = p.r[29].wrapping_sub(64) & !7;
    p.r[31] = sentinel;
    p.pc = cb_pc;
    let mut steps = 0u32;
    while p.pc != sentinel && !p.halted && steps < 200_000 {
        crate::recomp::dispatch::dispatch(p);
        steps += 1;
    }
    p.r = saved_r;
    p.hi = saved_hi;
    p.lo = saved_lo;
    p.pc = saved_pc;
    p.cop0_sr = saved_sr;
}

pub fn handle_syscall(p: &mut Psx, va: u32) {
    let code = p.r[4];
    match code {
        1 => {
            // EnterCriticalSection: disable interrupts (SR bits 2 & 10)
            let was_enabled = (p.cop0_sr & 0x0401) == 0x0401;
            p.cop0_sr &= !0x0401;
            p.r[2] = if was_enabled { 1 } else { 0 };
        }
        2 => {
            // ExitCriticalSection: re-enable interrupts (SR bits 0 & 10)
            p.cop0_sr |= 0x0401;
        }
        _ => {}
    }
    p.pc = va.wrapping_add(4);
}

// Enter hardware IRQ exception -> run BIOS VBlank PAD poll -> invoke PsyQ custom exit
// handler (installed via SetCustomExitFromException) if present!
pub fn enter_irq_exception(p: &mut Psx) {
    if p.bios.saved_frame.active {
        return; // Already inside exception handler
    }

    // Update BIOS PAD buffers on VBlank IRQ (bit 0)
    if (p.i_stat & 1) != 0 {
        if p.bios.pad_started {
            write_bios_pad_buffers(p);
        }
        deliver_event(p, 0xF200_0003, 0x0002); // EvSpINT for VBlank
        if p.bios.clear_rcnt_irq[3] && p.bios.clear_pad_irq {
            p.i_stat &= !1;
        }
    }
    if (p.i_stat & (1 << 4)) != 0 {
        deliver_event(p, 0xF200_0000, 0x0002); // RCnt0
        if p.bios.clear_rcnt_irq[0] { p.i_stat &= !(1 << 4); }
    }
    if (p.i_stat & (1 << 5)) != 0 {
        deliver_event(p, 0xF200_0001, 0x0002); // RCnt1
        if p.bios.clear_rcnt_irq[1] { p.i_stat &= !(1 << 5); }
    }
    if (p.i_stat & (1 << 6)) != 0 {
        deliver_event(p, 0xF200_0002, 0x0002); // RCnt2
        if p.bios.clear_rcnt_irq[2] { p.i_stat &= !(1 << 6); }
    }

    // If no custom exit handler is installed (early boot before ResetCallback),
    // clear remaining handled IRQs and continue without diverting PC.
    let buf = p.bios.custom_exit_buf;
    if buf == 0 || (p.i_stat & p.i_mask) == 0 {
        return;
    }

    // Save interrupted CPU context (exact TCB exception frame)
    p.bios.saved_frame = SavedFrame {
        active: true,
        r: p.r,
        hi: p.hi,
        lo: p.lo,
        pc: p.pc,
        sr: p.cop0_sr,
    };

    // Push COP0 SR mode/IE bits (hardware exception entry disables IEc)
    let low6 = p.cop0_sr & 0x3F;
    p.cop0_sr = (p.cop0_sr & !0x3F) | ((low6 << 2) & 0x3F);
    p.cop0_epc = p.pc;
    p.cop0_cause = (p.cop0_cause & !0x7C) | 0x0400; // Int exception + IP2

    // Jump to PsyQ IntHandler using the 12-word SetCustomExitFromException jmp_buf
    let handler_pc = p.r32(buf);
    p.r[29] = p.r32(buf.wrapping_add(4));
    p.r[30] = p.r32(buf.wrapping_add(8));
    let mut i = 0u32;
    while i < 8 {
        p.r[(16 + i) as usize] = p.r32(buf.wrapping_add(12 + i * 4));
        i += 1;
    }
    p.r[28] = p.r32(buf.wrapping_add(44));
    p.r[2] = 1;
    p.pc = handler_pc;
}

pub fn return_from_exception(p: &mut Psx) {
    if !p.bios.saved_frame.active {
        p.cop0_rfe();
        p.pc = p.r[31];
        return;
    }
    let sf_r = p.bios.saved_frame.r;
    let sf_hi = p.bios.saved_frame.hi;
    let sf_lo = p.bios.saved_frame.lo;
    let sf_pc = p.bios.saved_frame.pc;
    let sf_sr = p.bios.saved_frame.sr;
    p.bios.saved_frame.active = false;

    p.r = sf_r;
    p.hi = sf_hi;
    p.lo = sf_lo;
    p.cop0_sr = sf_sr;
    p.pc = sf_pc;
}
