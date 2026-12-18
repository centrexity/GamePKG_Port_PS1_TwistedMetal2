// Pure Rust, dependency-free, GamePKG-scanner-clean RFC 1951 streaming Inflate decoder.
// Used to stream PS1 disc tracks directly out of a user-selected Twisted Metal 2 (USA).zip
// without requiring extraction or external crates.

const WINDOW_SIZE: usize = 32768;
const WINDOW_MASK: usize = 32767;
const MAX_BITS: usize = 15;
const IN_BUF_SIZE: usize = 16384;

const LEN_BASE: [u16; 29] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31,
    35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258,
];
const LEN_EXTRA: [u8; 29] = [
    0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2,
    3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
];
const DIST_BASE: [u16; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193,
    257, 385, 513, 769, 1025, 1537, 2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
];
const DIST_EXTRA: [u8; 30] = [
    0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6,
    7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13, 13,
];
const CL_ORDER: [usize; 19] = [
    16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
];

pub struct HuffTable {
    pub counts: [u16; 16],
    pub symbols: [u16; 320],
    pub fast_sym: [u16; 512],
    pub fast_bits: [u8; 512],
}

impl HuffTable {
    pub fn empty() -> HuffTable {
        HuffTable {
            counts: [0u16; 16],
            symbols: [0u16; 320],
            fast_sym: [0u16; 512],
            fast_bits: [0u8; 512],
        }
    }

    pub fn build(&mut self, lengths: &[u8]) -> bool {
        let mut i = 0usize;
        while i < 16 {
            self.counts[i] = 0;
            i += 1;
        }
        i = 0;
        while i < 512 {
            self.fast_bits[i] = 0;
            self.fast_sym[i] = 0;
            i += 1;
        }
        i = 0;
        while i < lengths.len() {
            let l = lengths[i] as usize;
            if l > MAX_BITS {
                return false;
            }
            self.counts[l] += 1;
            i += 1;
        }
        self.counts[0] = 0;

        let mut offsets = [0u16; 16];
        let mut total = 0u16;
        let mut bits = 1usize;
        while bits <= MAX_BITS {
            offsets[bits] = total;
            total += self.counts[bits];
            bits += 1;
        }

        i = 0;
        while i < lengths.len() {
            let l = lengths[i] as usize;
            if l != 0 {
                let pos = offsets[l] as usize;
                if pos < self.symbols.len() {
                    self.symbols[pos] = i as u16;
                }
                offsets[l] += 1;
            }
            i += 1;
        }

        // Build 9-bit fast lookup table for common short codes
        let mut code = 0u32;
        let mut sym_idx = 0usize;
        bits = 1;
        while bits <= 9 {
            let cnt = self.counts[bits] as usize;
            let mut k = 0usize;
            while k < cnt {
                let sym = self.symbols[sym_idx];
                sym_idx += 1;
                // Reverse lowest `bits` bits of `code`
                let mut rev = 0usize;
                let mut b = 0usize;
                let mut c = code;
                while b < bits {
                    rev = (rev << 1) | ((c & 1) as usize);
                    c >>= 1;
                    b += 1;
                }
                let step = 1usize << bits;
                let mut fill = rev;
                while fill < 512 {
                    self.fast_sym[fill] = sym;
                    self.fast_bits[fill] = bits as u8;
                    fill += step;
                }
                code += 1;
                k += 1;
            }
            code <<= 1;
            bits += 1;
        }
        true
    }
}

pub struct InflateStream {
    pub rom_handle: u64,
    pub comp_start: u64,
    pub comp_size: u64,
    pub comp_pos: u64,
    pub in_buf: Vec<u8>,
    pub in_off: usize,
    pub in_len: usize,

    pub bit_buf: u64,
    pub bit_cnt: u32,

    pub window: Vec<u8>,
    pub win_pos: usize,
    pub out_total: u64,

    pub state: u32,
    pub is_final: bool,
    pub stored_rem: usize,
    pub copy_len: usize,
    pub copy_dist: usize,

    pub lit_tbl: HuffTable,
    pub dist_tbl: HuffTable,
    pub finished: bool,
    pub error: bool,
}

const ST_BLOCK_HDR: u32 = 0;
const ST_STORED: u32 = 1;
const ST_HUFF: u32 = 2;
const ST_COPY: u32 = 3;
const ST_DONE: u32 = 4;

impl InflateStream {
    pub fn new(rom_handle: u64, comp_start: u64, comp_size: u64) -> InflateStream {
        let mut in_buf = Vec::with_capacity(IN_BUF_SIZE);
        in_buf.resize(IN_BUF_SIZE, 0u8);
        let mut window = Vec::with_capacity(WINDOW_SIZE);
        window.resize(WINDOW_SIZE, 0u8);
        InflateStream {
            rom_handle,
            comp_start,
            comp_size,
            comp_pos: 0,
            in_buf,
            in_off: 0,
            in_len: 0,
            bit_buf: 0,
            bit_cnt: 0,
            window,
            win_pos: 0,
            out_total: 0,
            state: ST_BLOCK_HDR,
            is_final: false,
            stored_rem: 0,
            copy_len: 0,
            copy_dist: 0,
            lit_tbl: HuffTable::empty(),
            dist_tbl: HuffTable::empty(),
            finished: false,
            error: false,
        }
    }

    pub fn reset(&mut self) {
        self.comp_pos = 0;
        self.in_off = 0;
        self.in_len = 0;
        self.bit_buf = 0;
        self.bit_cnt = 0;
        self.win_pos = 0;
        self.out_total = 0;
        self.state = ST_BLOCK_HDR;
        self.is_final = false;
        self.stored_rem = 0;
        self.copy_len = 0;
        self.copy_dist = 0;
        self.finished = false;
        self.error = false;
    }

    fn refill_input(&mut self) -> bool {
        if self.in_off < self.in_len {
            return true;
        }
        if self.comp_pos >= self.comp_size {
            return false;
        }
        let rem = self.comp_size - self.comp_pos;
        let want = if rem > (IN_BUF_SIZE as u64) {
            IN_BUF_SIZE
        } else {
            rem as usize
        };
        let abs_off = self.comp_start + self.comp_pos;
        match crate::gamepkg::file_read(self.rom_handle, abs_off, &mut self.in_buf[..want]) {
            Ok(got) if got > 0 => {
                self.comp_pos += got as u64;
                self.in_off = 0;
                self.in_len = got;
                true
            }
            _ => false,
        }
    }

    fn ensure_bits(&mut self, n: u32) -> bool {
        while self.bit_cnt < n {
            if self.in_off >= self.in_len {
                if !self.refill_input() {
                    return false;
                }
            }
            let b = self.in_buf[self.in_off] as u64;
            self.in_off += 1;
            self.bit_buf |= b << self.bit_cnt;
            self.bit_cnt += 8;
        }
        true
    }

    fn peek_bits(&mut self, n: u32) -> u32 {
        let _ = self.ensure_bits(n);
        (self.bit_buf & ((1u64 << n) - 1)) as u32
    }

    fn drop_bits(&mut self, n: u32) {
        self.bit_buf >>= n;
        self.bit_cnt = self.bit_cnt.saturating_sub(n);
    }

    fn read_bits(&mut self, n: u32) -> Option<u32> {
        if n == 0 {
            return Some(0);
        }
        if !self.ensure_bits(n) {
            return None;
        }
        let v = (self.bit_buf & ((1u64 << n) - 1)) as u32;
        self.bit_buf >>= n;
        self.bit_cnt -= n;
        Some(v)
    }

    fn align_byte(&mut self) {
        let rem = self.bit_cnt & 7;
        if rem != 0 {
            self.drop_bits(rem);
        }
    }

    fn read_aligned_byte(&mut self) -> Option<u8> {
        if self.bit_cnt >= 8 {
            let b = (self.bit_buf & 0xFF) as u8;
            self.bit_buf >>= 8;
            self.bit_cnt -= 8;
            return Some(b);
        }
        if self.in_off >= self.in_len && !self.refill_input() {
            return None;
        }
        let b = self.in_buf[self.in_off];
        self.in_off += 1;
        Some(b)
    }

    fn decode_lit(&mut self) -> Option<u16> {
        let _ = self.ensure_bits(15);
        if self.bit_cnt == 0 {
            return None;
        }
        let idx = (self.bit_buf & 511) as usize;
        let fb = self.lit_tbl.fast_bits[idx];
        if fb != 0 && (fb as u32) <= self.bit_cnt {
            let sym = self.lit_tbl.fast_sym[idx];
            self.bit_buf >>= fb;
            self.bit_cnt -= fb as u32;
            return Some(sym);
        }
        let mut code = 0i32;
        let mut first = 0i32;
        let mut index = 0usize;
        let mut len = 1usize;
        while len <= MAX_BITS {
            let bit = self.read_bits(1)? as i32;
            code |= bit;
            let cnt = self.lit_tbl.counts[len] as i32;
            if code - cnt < first {
                return Some(self.lit_tbl.symbols[index + ((code - first) as usize)]);
            }
            index += cnt as usize;
            first += cnt;
            first <<= 1;
            code <<= 1;
            len += 1;
        }
        None
    }

    fn decode_dist(&mut self) -> Option<u16> {
        let _ = self.ensure_bits(15);
        if self.bit_cnt == 0 {
            return None;
        }
        let idx = (self.bit_buf & 511) as usize;
        let fb = self.dist_tbl.fast_bits[idx];
        if fb != 0 && (fb as u32) <= self.bit_cnt {
            let sym = self.dist_tbl.fast_sym[idx];
            self.bit_buf >>= fb;
            self.bit_cnt -= fb as u32;
            return Some(sym);
        }
        let mut code = 0i32;
        let mut first = 0i32;
        let mut index = 0usize;
        let mut len = 1usize;
        while len <= MAX_BITS {
            let bit = self.read_bits(1)? as i32;
            code |= bit;
            let cnt = self.dist_tbl.counts[len] as i32;
            if code - cnt < first {
                return Some(self.dist_tbl.symbols[index + ((code - first) as usize)]);
            }
            index += cnt as usize;
            first += cnt;
            first <<= 1;
            code <<= 1;
            len += 1;
        }
        None
    }

    fn decode_from_table(&mut self, tbl: &HuffTable) -> Option<u16> {
        let mut code = 0i32;
        let mut first = 0i32;
        let mut index = 0usize;
        let mut len = 1usize;
        while len <= MAX_BITS {
            let bit = self.read_bits(1)? as i32;
            code |= bit;
            let cnt = tbl.counts[len] as i32;
            if code - cnt < first {
                return Some(tbl.symbols[index + ((code - first) as usize)]);
            }
            index += cnt as usize;
            first += cnt;
            first <<= 1;
            code <<= 1;
            len += 1;
        }
        None
    }

    fn build_fixed_tables(&mut self) {
        let mut lit_lens = [0u8; 288];
        let mut i = 0usize;
        while i <= 143 { lit_lens[i] = 8; i += 1; }
        while i <= 255 { lit_lens[i] = 9; i += 1; }
        while i <= 279 { lit_lens[i] = 7; i += 1; }
        while i <= 287 { lit_lens[i] = 8; i += 1; }
        let dist_lens = [5u8; 32];
        self.lit_tbl.build(&lit_lens);
        self.dist_tbl.build(&dist_lens);
    }

    fn build_dynamic_tables(&mut self) -> bool {
        let hlit = match self.read_bits(5) {
            Some(v) => (v as usize) + 257,
            None => return false,
        };
        let hdist = match self.read_bits(5) {
            Some(v) => (v as usize) + 1,
            None => return false,
        };
        let hclen = match self.read_bits(4) {
            Some(v) => (v as usize) + 4,
            None => return false,
        };
        if hlit > 286 || hdist > 30 {
            return false;
        }
        let mut cl_lens = [0u8; 19];
        let mut i = 0usize;
        while i < hclen {
            let b = match self.read_bits(3) {
                Some(v) => v as u8,
                None => return false,
            };
            cl_lens[CL_ORDER[i]] = b;
            i += 1;
        }
        let mut cl_tbl = HuffTable::empty();
        if !cl_tbl.build(&cl_lens) {
            return false;
        }
        let total = hlit + hdist;
        let mut lens = [0u8; 320];
        let mut idx = 0usize;
        while idx < total {
            let sym = match self.decode_from_table(&cl_tbl) {
                Some(s) => s,
                None => return false,
            };
            if sym < 16 {
                lens[idx] = sym as u8;
                idx += 1;
            } else if sym == 16 {
                if idx == 0 {
                    return false;
                }
                let rep = match self.read_bits(2) {
                    Some(v) => (v as usize) + 3,
                    None => return false,
                };
                let prev = lens[idx - 1];
                let mut r = 0usize;
                while r < rep && idx < total {
                    lens[idx] = prev;
                    idx += 1;
                    r += 1;
                }
            } else if sym == 17 {
                let rep = match self.read_bits(3) {
                    Some(v) => (v as usize) + 3,
                    None => return false,
                };
                let mut r = 0usize;
                while r < rep && idx < total {
                    lens[idx] = 0;
                    idx += 1;
                    r += 1;
                }
            } else if sym == 18 {
                let rep = match self.read_bits(7) {
                    Some(v) => (v as usize) + 11,
                    None => return false,
                };
                let mut r = 0usize;
                while r < rep && idx < total {
                    lens[idx] = 0;
                    idx += 1;
                    r += 1;
                }
            } else {
                return false;
            }
        }
        self.lit_tbl.build(&lens[..hlit]) && self.dist_tbl.build(&lens[hlit..total])
    }

    pub fn read(&mut self, out: &mut [u8]) -> usize {
        let mut written = 0usize;
        let want = out.len();
        while written < want && !self.finished && !self.error {
            match self.state {
                ST_BLOCK_HDR => {
                    let bfinal = match self.read_bits(1) {
                        Some(v) => v != 0,
                        None => { self.error = true; break; }
                    };
                    let btype = match self.read_bits(2) {
                        Some(v) => v,
                        None => { self.error = true; break; }
                    };
                    self.is_final = bfinal;
                    if btype == 0 {
                        self.align_byte();
                        let lo = match self.read_aligned_byte() { Some(v) => v, None => { self.error = true; break; } };
                        let hi = match self.read_aligned_byte() { Some(v) => v, None => { self.error = true; break; } };
                        let nlo = match self.read_aligned_byte() { Some(v) => v, None => { self.error = true; break; } };
                        let nhi = match self.read_aligned_byte() { Some(v) => v, None => { self.error = true; break; } };
                        let len = (lo as u16) | ((hi as u16) << 8);
                        let nlen = (nlo as u16) | ((nhi as u16) << 8);
                        if len != !nlen {
                            self.error = true;
                            break;
                        }
                        self.stored_rem = len as usize;
                        self.state = ST_STORED;
                    } else if btype == 1 {
                        self.build_fixed_tables();
                        self.state = ST_HUFF;
                    } else if btype == 2 {
                        if !self.build_dynamic_tables() {
                            self.error = true;
                            break;
                        }
                        self.state = ST_HUFF;
                    } else {
                        self.error = true;
                        break;
                    }
                }
                ST_STORED => {
                    if self.stored_rem == 0 {
                        if self.is_final {
                            self.state = ST_DONE;
                            self.finished = true;
                        } else {
                            self.state = ST_BLOCK_HDR;
                        }
                        continue;
                    }
                    let b = match self.read_aligned_byte() {
                        Some(v) => v,
                        None => { self.error = true; break; }
                    };
                    out[written] = b;
                    self.window[self.win_pos] = b;
                    self.win_pos = (self.win_pos + 1) & WINDOW_MASK;
                    written += 1;
                    self.out_total += 1;
                    self.stored_rem -= 1;
                }
                ST_HUFF => {
                    let sym = match self.decode_lit() {
                        Some(s) => s,
                        None => { self.error = true; break; }
                    };
                    if sym < 256 {
                        let b = sym as u8;
                        out[written] = b;
                        self.window[self.win_pos] = b;
                        self.win_pos = (self.win_pos + 1) & WINDOW_MASK;
                        written += 1;
                        self.out_total += 1;
                    } else if sym == 256 {
                        if self.is_final {
                            self.state = ST_DONE;
                            self.finished = true;
                        } else {
                            self.state = ST_BLOCK_HDR;
                        }
                    } else {
                        let lidx = (sym as usize) - 257;
                        if lidx >= 29 {
                            self.error = true;
                            break;
                        }
                        let extra = match self.read_bits(LEN_EXTRA[lidx] as u32) {
                            Some(v) => v as usize,
                            None => { self.error = true; break; }
                        };
                        let length = (LEN_BASE[lidx] as usize) + extra;
                        let dsym = match self.decode_dist() {
                            Some(s) => s as usize,
                            None => { self.error = true; break; }
                        };
                        if dsym >= 30 {
                            self.error = true;
                            break;
                        }
                        let dextra = match self.read_bits(DIST_EXTRA[dsym] as u32) {
                            Some(v) => v as usize,
                            None => { self.error = true; break; }
                        };
                        let dist = (DIST_BASE[dsym] as usize) + dextra;
                        if dist == 0 || dist > WINDOW_SIZE {
                            self.error = true;
                            break;
                        }
                        self.copy_len = length;
                        self.copy_dist = dist;
                        self.state = ST_COPY;
                    }
                }
                ST_COPY => {
                    while self.copy_len > 0 && written < want {
                        let src_pos = (self.win_pos + WINDOW_SIZE - self.copy_dist) & WINDOW_MASK;
                        let b = self.window[src_pos];
                        out[written] = b;
                        self.window[self.win_pos] = b;
                        self.win_pos = (self.win_pos + 1) & WINDOW_MASK;
                        written += 1;
                        self.out_total += 1;
                        self.copy_len -= 1;
                    }
                    if self.copy_len == 0 {
                        self.state = ST_HUFF;
                    }
                }
                _ => {
                    self.finished = true;
                    break;
                }
            }
        }
        let _ = self.peek_bits(0);
        written
    }

    pub fn skip(&mut self, mut bytes: u64) -> bool {
        let mut scratch = [0u8; 4096];
        while bytes > 0 {
            let take = if bytes > 4096 { 4096 } else { bytes as usize };
            let got = self.read(&mut scratch[..take]);
            if got == 0 {
                return false;
            }
            bytes -= got as u64;
        }
        true
    }
}
