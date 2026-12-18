// Bit-accurate PlayStation 1 Geometry Transformation Engine (COP2 / GTE).
// Implements all 32 data registers, 32 control registers, authentic hardware UNR
// divide table, 44-bit MAC saturation + FLAG bits, and all 22 GTE opcodes.
// 100% pure Rust, zero crates, GamePKG-scanner-clean.

const UNR_TABLE: [u8; 257] = [
    0xFF, 0xFD, 0xFB, 0xF9, 0xF7, 0xF5, 0xF3, 0xF1, 0xEF, 0xEE, 0xEC, 0xEA, 0xE8, 0xE6, 0xE4, 0xE3,
    0xE1, 0xDF, 0xDD, 0xDC, 0xDA, 0xD8, 0xD6, 0xD5, 0xD3, 0xD1, 0xD0, 0xCE, 0xCD, 0xCB, 0xC9, 0xC8,
    0xC6, 0xC5, 0xC3, 0xC1, 0xC0, 0xBE, 0xBD, 0xBB, 0xBA, 0xB8, 0xB7, 0xB5, 0xB4, 0xB2, 0xB1, 0xB0,
    0xAE, 0xAD, 0xAB, 0xAA, 0xA9, 0xA7, 0xA6, 0xA4, 0xA3, 0xA2, 0xA0, 0x9F, 0x9E, 0x9C, 0x9B, 0x9A,
    0x99, 0x97, 0x96, 0x95, 0x94, 0x92, 0x91, 0x90, 0x8F, 0x8D, 0x8C, 0x8B, 0x8A, 0x89, 0x87, 0x86,
    0x85, 0x84, 0x83, 0x82, 0x81, 0x7F, 0x7E, 0x7D, 0x7C, 0x7B, 0x7A, 0x79, 0x78, 0x77, 0x75, 0x74,
    0x73, 0x72, 0x71, 0x70, 0x6F, 0x6E, 0x6D, 0x6C, 0x6B, 0x6A, 0x69, 0x68, 0x67, 0x66, 0x65, 0x64,
    0x63, 0x62, 0x61, 0x60, 0x5F, 0x5E, 0x5D, 0x5D, 0x5C, 0x5B, 0x5A, 0x59, 0x58, 0x57, 0x56, 0x55,
    0x54, 0x53, 0x53, 0x52, 0x51, 0x50, 0x4F, 0x4E, 0x4D, 0x4D, 0x4C, 0x4B, 0x4A, 0x49, 0x48, 0x48,
    0x47, 0x46, 0x45, 0x44, 0x43, 0x43, 0x42, 0x41, 0x40, 0x3F, 0x3F, 0x3E, 0x3D, 0x3C, 0x3C, 0x3B,
    0x3A, 0x39, 0x39, 0x38, 0x37, 0x36, 0x36, 0x35, 0x34, 0x33, 0x33, 0x32, 0x31, 0x31, 0x30, 0x2F,
    0x2E, 0x2E, 0x2D, 0x2C, 0x2C, 0x2B, 0x2A, 0x2A, 0x29, 0x28, 0x28, 0x27, 0x26, 0x26, 0x25, 0x24,
    0x24, 0x23, 0x22, 0x22, 0x21, 0x20, 0x20, 0x1F, 0x1E, 0x1E, 0x1D, 0x1D, 0x1C, 0x1B, 0x1B, 0x1A,
    0x19, 0x19, 0x18, 0x18, 0x17, 0x16, 0x16, 0x15, 0x15, 0x14, 0x14, 0x13, 0x12, 0x12, 0x11, 0x11,
    0x10, 0x0F, 0x0F, 0x0E, 0x0E, 0x0D, 0x0D, 0x0C, 0x0C, 0x0B, 0x0A, 0x0A, 0x09, 0x09, 0x08, 0x08,
    0x07, 0x07, 0x06, 0x06, 0x05, 0x05, 0x04, 0x04, 0x03, 0x03, 0x02, 0x02, 0x01, 0x01, 0x00, 0x00,
    0x00,
];

pub struct Gte {
    pub v: [[i16; 3]; 3],
    pub rgbc: [u8; 4],
    pub otz: u16,
    pub ir: [i16; 4],
    pub sxy: [[i16; 2]; 3],
    pub sz: [u16; 4],
    pub rgb_fifo: [[u8; 4]; 3],
    pub res1: u32,
    pub mac: [i32; 4],
    pub lzcs: i32,
    pub lzcr: i32,

    pub rot: [[i16; 3]; 3],
    pub tr: [i32; 3],
    pub llm: [[i16; 3]; 3],
    pub bk: [i32; 3],
    pub lcm: [[i16; 3]; 3],
    pub fc: [i32; 3],
    pub ofx: i32,
    pub ofy: i32,
    pub h: u16,
    pub dqa: i16,
    pub dqb: i32,
    pub zsf3: i16,
    pub zsf4: i16,
    pub flag: u32,
}

fn clz_sign(v: i32) -> i32 {
    let val = if v < 0 { !(v as u32) } else { v as u32 };
    val.leading_zeros() as i32
}

fn clamp_i64(v: i64, lo: i64, hi: i64) -> i64 {
    if v < lo { lo } else if v > hi { hi } else { v }
}

impl Gte {
    pub fn new() -> Gte {
        Gte {
            v: [[0; 3]; 3],
            rgbc: [0; 4],
            otz: 0,
            ir: [0; 4],
            sxy: [[0; 2]; 3],
            sz: [0; 4],
            rgb_fifo: [[0; 4]; 3],
            res1: 0,
            mac: [0; 4],
            lzcs: 0,
            lzcr: 32,
            rot: [[0; 3]; 3],
            tr: [0; 3],
            llm: [[0; 3]; 3],
            bk: [0; 3],
            lcm: [[0; 3]; 3],
            fc: [0; 3],
            ofx: 0,
            ofy: 0,
            h: 0,
            dqa: 0,
            dqb: 0,
            zsf3: 0,
            zsf4: 0,
            flag: 0,
        }
    }

    pub fn read_data(&self, r: u32) -> u32 {
        match r & 31 {
            0 => ((self.v[0][0] as u16) as u32) | (((self.v[0][1] as u16) as u32) << 16),
            1 => (self.v[0][2] as i32) as u32,
            2 => ((self.v[1][0] as u16) as u32) | (((self.v[1][1] as u16) as u32) << 16),
            3 => (self.v[1][2] as i32) as u32,
            4 => ((self.v[2][0] as u16) as u32) | (((self.v[2][1] as u16) as u32) << 16),
            5 => (self.v[2][2] as i32) as u32,
            6 => u32::from_le_bytes(self.rgbc),
            7 => self.otz as u32,
            8 => (self.ir[0] as i32) as u32,
            9 => (self.ir[1] as i32) as u32,
            10 => (self.ir[2] as i32) as u32,
            11 => (self.ir[3] as i32) as u32,
            12 => ((self.sxy[0][0] as u16) as u32) | (((self.sxy[0][1] as u16) as u32) << 16),
            13 => ((self.sxy[1][0] as u16) as u32) | (((self.sxy[1][1] as u16) as u32) << 16),
            14 | 15 => ((self.sxy[2][0] as u16) as u32) | (((self.sxy[2][1] as u16) as u32) << 16),
            16 => self.sz[0] as u32,
            17 => self.sz[1] as u32,
            18 => self.sz[2] as u32,
            19 => self.sz[3] as u32,
            20 => u32::from_le_bytes(self.rgb_fifo[0]),
            21 => u32::from_le_bytes(self.rgb_fifo[1]),
            22 => u32::from_le_bytes(self.rgb_fifo[2]),
            23 => self.res1,
            24 => self.mac[0] as u32,
            25 => self.mac[1] as u32,
            26 => self.mac[2] as u32,
            27 => self.mac[3] as u32,
            28 | 29 => {
                let r = clamp_i64((self.ir[1] >> 7) as i64, 0, 31) as u32;
                let g = clamp_i64((self.ir[2] >> 7) as i64, 0, 31) as u32;
                let b = clamp_i64((self.ir[3] >> 7) as i64, 0, 31) as u32;
                r | (g << 5) | (b << 10)
            }
            30 => self.lzcs as u32,
            31 => self.lzcr as u32,
            _ => 0,
        }
    }

    pub fn write_data(&mut self, r: u32, val: u32) {
        match r & 31 {
            0 => { self.v[0][0] = val as i16; self.v[0][1] = (val >> 16) as i16; }
            1 => { self.v[0][2] = val as i16; }
            2 => { self.v[1][0] = val as i16; self.v[1][1] = (val >> 16) as i16; }
            3 => { self.v[1][2] = val as i16; }
            4 => { self.v[2][0] = val as i16; self.v[2][1] = (val >> 16) as i16; }
            5 => { self.v[2][2] = val as i16; }
            6 => { self.rgbc = u32::to_le_bytes(val); }
            7 => { self.otz = val as u16; }
            8 => { self.ir[0] = val as i16; }
            9 => { self.ir[1] = val as i16; }
            10 => { self.ir[2] = val as i16; }
            11 => { self.ir[3] = val as i16; }
            12 => { self.sxy[0][0] = val as i16; self.sxy[0][1] = (val >> 16) as i16; }
            13 => { self.sxy[1][0] = val as i16; self.sxy[1][1] = (val >> 16) as i16; }
            14 => { self.sxy[2][0] = val as i16; self.sxy[2][1] = (val >> 16) as i16; }
            15 => {
                self.sxy[0] = self.sxy[1];
                self.sxy[1] = self.sxy[2];
                self.sxy[2][0] = val as i16;
                self.sxy[2][1] = (val >> 16) as i16;
            }
            16 => { self.sz[0] = val as u16; }
            17 => { self.sz[1] = val as u16; }
            18 => { self.sz[2] = val as u16; }
            19 => { self.sz[3] = val as u16; }
            20 => { self.rgb_fifo[0] = u32::to_le_bytes(val); }
            21 => { self.rgb_fifo[1] = u32::to_le_bytes(val); }
            22 => { self.rgb_fifo[2] = u32::to_le_bytes(val); }
            23 => { self.res1 = val; }
            24 => { self.mac[0] = val as i32; }
            25 => { self.mac[1] = val as i32; }
            26 => { self.mac[2] = val as i32; }
            27 => { self.mac[3] = val as i32; }
            28 => {
                self.ir[1] = ((val & 0x1F) << 7) as i16;
                self.ir[2] = (((val >> 5) & 0x1F) << 7) as i16;
                self.ir[3] = (((val >> 10) & 0x1F) << 7) as i16;
            }
            29 => {}
            30 => {
                self.lzcs = val as i32;
                self.lzcr = clz_sign(self.lzcs);
            }
            31 => {}
            _ => {}
        }
    }

    pub fn read_ctrl(&self, r: u32) -> u32 {
        match r & 31 {
            0 => ((self.rot[0][0] as u16) as u32) | (((self.rot[0][1] as u16) as u32) << 16),
            1 => ((self.rot[0][2] as u16) as u32) | (((self.rot[1][0] as u16) as u32) << 16),
            2 => ((self.rot[1][1] as u16) as u32) | (((self.rot[1][2] as u16) as u32) << 16),
            3 => ((self.rot[2][0] as u16) as u32) | (((self.rot[2][1] as u16) as u32) << 16),
            4 => (self.rot[2][2] as i32) as u32,
            5 => self.tr[0] as u32,
            6 => self.tr[1] as u32,
            7 => self.tr[2] as u32,
            8 => ((self.llm[0][0] as u16) as u32) | (((self.llm[0][1] as u16) as u32) << 16),
            9 => ((self.llm[0][2] as u16) as u32) | (((self.llm[1][0] as u16) as u32) << 16),
            10 => ((self.llm[1][1] as u16) as u32) | (((self.llm[1][2] as u16) as u32) << 16),
            11 => ((self.llm[2][0] as u16) as u32) | (((self.llm[2][1] as u16) as u32) << 16),
            12 => (self.llm[2][2] as i32) as u32,
            13 => self.bk[0] as u32,
            14 => self.bk[1] as u32,
            15 => self.bk[2] as u32,
            16 => ((self.lcm[0][0] as u16) as u32) | (((self.lcm[0][1] as u16) as u32) << 16),
            17 => ((self.lcm[0][2] as u16) as u32) | (((self.lcm[1][0] as u16) as u32) << 16),
            18 => ((self.lcm[1][1] as u16) as u32) | (((self.lcm[1][2] as u16) as u32) << 16),
            19 => ((self.lcm[2][0] as u16) as u32) | (((self.lcm[2][1] as u16) as u32) << 16),
            20 => (self.lcm[2][2] as i32) as u32,
            21 => self.fc[0] as u32,
            22 => self.fc[1] as u32,
            23 => self.fc[2] as u32,
            24 => self.ofx as u32,
            25 => self.ofy as u32,
            26 => (self.h as i16 as i32) as u32,
            27 => (self.dqa as i32) as u32,
            28 => self.dqb as u32,
            29 => (self.zsf3 as i32) as u32,
            30 => (self.zsf4 as i32) as u32,
            31 => self.flag,
            _ => 0,
        }
    }

    pub fn write_ctrl(&mut self, r: u32, val: u32) {
        match r & 31 {
            0 => { self.rot[0][0] = val as i16; self.rot[0][1] = (val >> 16) as i16; }
            1 => { self.rot[0][2] = val as i16; self.rot[1][0] = (val >> 16) as i16; }
            2 => { self.rot[1][1] = val as i16; self.rot[1][2] = (val >> 16) as i16; }
            3 => { self.rot[2][0] = val as i16; self.rot[2][1] = (val >> 16) as i16; }
            4 => { self.rot[2][2] = val as i16; }
            5 => { self.tr[0] = val as i32; }
            6 => { self.tr[1] = val as i32; }
            7 => { self.tr[2] = val as i32; }
            8 => { self.llm[0][0] = val as i16; self.llm[0][1] = (val >> 16) as i16; }
            9 => { self.llm[0][2] = val as i16; self.llm[1][0] = (val >> 16) as i16; }
            10 => { self.llm[1][1] = val as i16; self.llm[1][2] = (val >> 16) as i16; }
            11 => { self.llm[2][0] = val as i16; self.llm[2][1] = (val >> 16) as i16; }
            12 => { self.llm[2][2] = val as i16; }
            13 => { self.bk[0] = val as i32; }
            14 => { self.bk[1] = val as i32; }
            15 => { self.bk[2] = val as i32; }
            16 => { self.lcm[0][0] = val as i16; self.lcm[0][1] = (val >> 16) as i16; }
            17 => { self.lcm[0][2] = val as i16; self.lcm[1][0] = (val >> 16) as i16; }
            18 => { self.lcm[1][1] = val as i16; self.lcm[1][2] = (val >> 16) as i16; }
            19 => { self.lcm[2][0] = val as i16; self.lcm[2][1] = (val >> 16) as i16; }
            20 => { self.lcm[2][2] = val as i16; }
            21 => { self.fc[0] = val as i32; }
            22 => { self.fc[1] = val as i32; }
            23 => { self.fc[2] = val as i32; }
            24 => { self.ofx = val as i32; }
            25 => { self.ofy = val as i32; }
            26 => { self.h = val as u16; }
            27 => { self.dqa = val as i16; }
            28 => { self.dqb = val as i32; }
            29 => { self.zsf3 = val as i16; }
            30 => { self.zsf4 = val as i16; }
            31 => {
                self.flag = val & 0x7FFF_F000;
                if (self.flag & 0x7F87_E000) != 0 {
                    self.flag |= 0x8000_0000;
                }
            }
            _ => {}
        }
    }

    fn check_mac_44(&mut self, idx: usize, v: i64) -> i64 {
        const MAX44: i64 = (1i64 << 43) - 1;
        const MIN44: i64 = -(1i64 << 43);
        if v > MAX44 {
            self.flag |= 1u32 << (31 - idx);
        } else if v < MIN44 {
            self.flag |= 1u32 << (28 - idx);
        }
        (v << 20) >> 20
    }

    fn set_mac0(&mut self, v: i64) -> i32 {
        if v > 0x7FFF_FFFF {
            self.flag |= 1u32 << 16;
        } else if v < -0x8000_0000i64 {
            self.flag |= 1u32 << 15;
        }
        self.mac[0] = v as i32;
        self.mac[0]
    }

    fn set_mac(&mut self, idx: usize, v: i64, sf: u32) -> i32 {
        let masked = self.check_mac_44(idx, v);
        let shifted = (masked >> sf) as i32;
        self.mac[idx] = shifted;
        shifted
    }

    fn set_ir0(&mut self, v: i64) {
        if v < 0 {
            self.flag |= 1u32 << 12;
            self.ir[0] = 0;
        } else if v > 0x1000 {
            self.flag |= 1u32 << 12;
            self.ir[0] = 0x1000;
        } else {
            self.ir[0] = v as i16;
        }
    }

    fn set_ir(&mut self, idx: usize, v: i32, lm: bool) {
        let lo = if lm { 0i32 } else { -0x8000i32 };
        let hi = 0x7FFFi32;
        if v < lo {
            self.flag |= 1u32 << (25 - idx);
            self.ir[idx] = lo as i16;
        } else if v > hi {
            self.flag |= 1u32 << (25 - idx);
            self.ir[idx] = hi as i16;
        } else {
            self.ir[idx] = v as i16;
        }
    }

    fn set_sz3(&mut self, v: i64) {
        self.sz[0] = self.sz[1];
        self.sz[1] = self.sz[2];
        self.sz[2] = self.sz[3];
        if v < 0 {
            self.flag |= 1u32 << 18;
            self.sz[3] = 0;
        } else if v > 0xFFFF {
            self.flag |= 1u32 << 18;
            self.sz[3] = 0xFFFF;
        } else {
            self.sz[3] = v as u16;
        }
    }

    fn set_otz(&mut self, v: i64) {
        if v < 0 {
            self.flag |= 1u32 << 18;
            self.otz = 0;
        } else if v > 0xFFFF {
            self.flag |= 1u32 << 18;
            self.otz = 0xFFFF;
        } else {
            self.otz = v as u16;
        }
    }

    fn push_sxy(&mut self, x: i64, y: i64) {
        self.sxy[0] = self.sxy[1];
        self.sxy[1] = self.sxy[2];
        let sx = if x < -1024 {
            self.flag |= 1u32 << 14;
            -1024i16
        } else if x > 1023 {
            self.flag |= 1u32 << 14;
            1023i16
        } else {
            x as i16
        };
        let sy = if y < -1024 {
            self.flag |= 1u32 << 13;
            -1024i16
        } else if y > 1023 {
            self.flag |= 1u32 << 13;
            1023i16
        } else {
            y as i16
        };
        self.sxy[2] = [sx, sy];
    }

    fn push_rgb(&mut self, r: i32, g: i32, b: i32) {
        self.rgb_fifo[0] = self.rgb_fifo[1];
        self.rgb_fifo[1] = self.rgb_fifo[2];
        let cr = if r < 0 {
            self.flag |= 1u32 << 21;
            0u8
        } else if r > 255 {
            self.flag |= 1u32 << 21;
            255u8
        } else {
            r as u8
        };
        let cg = if g < 0 {
            self.flag |= 1u32 << 20;
            0u8
        } else if g > 255 {
            self.flag |= 1u32 << 20;
            255u8
        } else {
            g as u8
        };
        let cb = if b < 0 {
            self.flag |= 1u32 << 19;
            0u8
        } else if b > 255 {
            self.flag |= 1u32 << 19;
            255u8
        } else {
            b as u8
        };
        self.rgb_fifo[2] = [cr, cg, cb, self.rgbc[3]];
    }

    fn unr_divide(&mut self, lhs: u32, rhs: u32) -> u32 {
        if lhs >= rhs * 2 {
            self.flag |= 1u32 << 17;
            return 0x1_FFFF;
        }
        let shift = (rhs as u16).leading_zeros();
        let n = (lhs as u64) << shift;
        let d = ((rhs as u64) << shift) | 0x8000;
        let idx = ((d & 0x7FFF) + 0x40) >> 7;
        let u = (UNR_TABLE[idx as usize] as u64) + 0x101;
        let x = ((0x200_0080u64).wrapping_sub(d * u)) >> 8;
        let r = ((0x80u64 + u * x) >> 8) as u64;
        let res = (n * r + 0x8000) >> 16;
        if res > 0x1_FFFF {
            0x1_FFFF
        } else {
            res as u32
        }
    }

    fn rtp_single(&mut self, vi: usize, sf: u32, lm: bool, calc_dq: bool) {
        let vx = self.v[vi][0] as i64;
        let vy = self.v[vi][1] as i64;
        let vz = self.v[vi][2] as i64;

        let mut acc1 = (self.tr[0] as i64) << 12;
        acc1 = self.check_mac_44(1, acc1 + (self.rot[0][0] as i64) * vx);
        acc1 = self.check_mac_44(1, acc1 + (self.rot[0][1] as i64) * vy);
        acc1 = self.check_mac_44(1, acc1 + (self.rot[0][2] as i64) * vz);
        let m1 = self.set_mac(1, acc1, sf);

        let mut acc2 = (self.tr[1] as i64) << 12;
        acc2 = self.check_mac_44(2, acc2 + (self.rot[1][0] as i64) * vx);
        acc2 = self.check_mac_44(2, acc2 + (self.rot[1][1] as i64) * vy);
        acc2 = self.check_mac_44(2, acc2 + (self.rot[1][2] as i64) * vz);
        let m2 = self.set_mac(2, acc2, sf);

        let mut acc3 = (self.tr[2] as i64) << 12;
        acc3 = self.check_mac_44(3, acc3 + (self.rot[2][0] as i64) * vx);
        acc3 = self.check_mac_44(3, acc3 + (self.rot[2][1] as i64) * vy);
        acc3 = self.check_mac_44(3, acc3 + (self.rot[2][2] as i64) * vz);
        let m3 = self.set_mac(3, acc3, sf);

        self.set_ir(1, m1, lm);
        self.set_ir(2, m2, lm);
        // IR3 overflow checked against unshifted acc3 >> 12, then saturated with lm
        let z_unshifted = (acc3 >> 12) as i32;
        if z_unshifted < -0x8000 || z_unshifted > 0x7FFF {
            self.flag |= 1u32 << 22;
        }
        let lo = if lm { 0i32 } else { -0x8000i32 };
        self.ir[3] = clamp_i64(m3 as i64, lo as i64, 0x7FFF) as i16;

        self.set_sz3(acc3 >> 12);

        let div = self.unr_divide(self.h as u32, self.sz[3] as u32) as i64;
        let sx = self.set_mac0(div * (self.ir[1] as i64) + (self.ofx as i64)) >> 16;
        let sy = self.set_mac0(div * (self.ir[2] as i64) + (self.ofy as i64)) >> 16;
        self.push_sxy(sx as i64, sy as i64);

        if calc_dq {
            let p = self.set_mac0(div * (self.dqa as i64) + (self.dqb as i64));
            self.set_ir0((p >> 12) as i64);
        }
    }

    fn mat_vec(&mut self, mat: [[i16; 3]; 3], vec: [i16; 3], tr: [i32; 3], sf: u32, lm: bool) {
        let vx = vec[0] as i64;
        let vy = vec[1] as i64;
        let vz = vec[2] as i64;
        let mut r = 0usize;
        while r < 3 {
            let mut acc = (tr[r] as i64) << 12;
            acc = self.check_mac_44(r + 1, acc + (mat[r][0] as i64) * vx);
            acc = self.check_mac_44(r + 1, acc + (mat[r][1] as i64) * vy);
            acc = self.check_mac_44(r + 1, acc + (mat[r][2] as i64) * vz);
            let m = self.set_mac(r + 1, acc, sf);
            self.set_ir(r + 1, m, lm);
            r += 1;
        }
    }

    fn depth_cue_interp(&mut self, r_in: i64, g_in: i64, b_in: i64, sf: u32, lm: bool) {
        let m1 = self.set_mac(1, ((self.fc[0] as i64) << 12) - r_in, sf);
        let m2 = self.set_mac(2, ((self.fc[1] as i64) << 12) - g_in, sf);
        let m3 = self.set_mac(3, ((self.fc[2] as i64) << 12) - b_in, sf);
        self.set_ir(1, m1, false);
        self.set_ir(2, m2, false);
        self.set_ir(3, m3, false);

        let ir0 = self.ir[0] as i64;
        let o1 = self.set_mac(1, r_in + (self.ir[1] as i64) * ir0, sf);
        let o2 = self.set_mac(2, g_in + (self.ir[2] as i64) * ir0, sf);
        let o3 = self.set_mac(3, b_in + (self.ir[3] as i64) * ir0, sf);
        self.set_ir(1, o1, lm);
        self.set_ir(2, o2, lm);
        self.set_ir(3, o3, lm);
        self.push_rgb(o1 >> 4, o2 >> 4, o3 >> 4);
    }

    fn ncs_single(&mut self, vi: usize, sf: u32, lm: bool) {
        self.mat_vec(self.llm, self.v[vi], [0, 0, 0], sf, lm);
        let irv = [self.ir[1], self.ir[2], self.ir[3]];
        self.mat_vec(self.lcm, irv, self.bk, sf, lm);
        self.push_rgb(self.mac[1] >> 4, self.mac[2] >> 4, self.mac[3] >> 4);
    }

    fn nccs_single(&mut self, vi: usize, sf: u32, lm: bool) {
        self.mat_vec(self.llm, self.v[vi], [0, 0, 0], sf, lm);
        let irv = [self.ir[1], self.ir[2], self.ir[3]];
        self.mat_vec(self.lcm, irv, self.bk, sf, lm);
        let m1 = self.set_mac(1, ((self.rgbc[0] as i64) * (self.ir[1] as i64)) << 4, sf);
        let m2 = self.set_mac(2, ((self.rgbc[1] as i64) * (self.ir[2] as i64)) << 4, sf);
        let m3 = self.set_mac(3, ((self.rgbc[2] as i64) * (self.ir[3] as i64)) << 4, sf);
        self.set_ir(1, m1, lm);
        self.set_ir(2, m2, lm);
        self.set_ir(3, m3, lm);
        self.push_rgb(m1 >> 4, m2 >> 4, m3 >> 4);
    }

    fn ncds_single(&mut self, vi: usize, sf: u32, lm: bool) {
        self.mat_vec(self.llm, self.v[vi], [0, 0, 0], sf, lm);
        let irv = [self.ir[1], self.ir[2], self.ir[3]];
        self.mat_vec(self.lcm, irv, self.bk, sf, lm);
        let r_in = ((self.rgbc[0] as i64) * (self.ir[1] as i64)) << 4;
        let g_in = ((self.rgbc[1] as i64) * (self.ir[2] as i64)) << 4;
        let b_in = ((self.rgbc[2] as i64) * (self.ir[3] as i64)) << 4;
        self.depth_cue_interp(r_in, g_in, b_in, sf, lm);
    }

    pub fn execute(&mut self, cmd: u32) {
        self.flag = 0;
        let sf = if (cmd & (1 << 19)) != 0 { 12u32 } else { 0u32 };
        let lm = (cmd & (1 << 10)) != 0;
        let op = cmd & 0x3F;

        match op {
            0x01 => {
                // RTPS
                self.rtp_single(0, sf, lm, true);
            }
            0x06 => {
                // NCLIP
                let sx0 = self.sxy[0][0] as i64;
                let sy0 = self.sxy[0][1] as i64;
                let sx1 = self.sxy[1][0] as i64;
                let sy1 = self.sxy[1][1] as i64;
                let sx2 = self.sxy[2][0] as i64;
                let sy2 = self.sxy[2][1] as i64;
                let area = sx0 * sy1 + sx1 * sy2 + sx2 * sy0 - sx0 * sy2 - sx1 * sy0 - sx2 * sy1;
                let _ = self.set_mac0(area);
            }
            0x0C => {
                // OP (Outer product of rot diagonal and IR1..3)
                let d1 = self.rot[0][0] as i64;
                let d2 = self.rot[1][1] as i64;
                let d3 = self.rot[2][2] as i64;
                let i1 = self.ir[1] as i64;
                let i2 = self.ir[2] as i64;
                let i3 = self.ir[3] as i64;
                let m1 = self.set_mac(1, i3 * d2 - i2 * d3, sf);
                let m2 = self.set_mac(2, i1 * d3 - i3 * d1, sf);
                let m3 = self.set_mac(3, i2 * d1 - i1 * d2, sf);
                self.set_ir(1, m1, lm);
                self.set_ir(2, m2, lm);
                self.set_ir(3, m3, lm);
            }
            0x10 => {
                // DPCS
                let r_in = (self.rgbc[0] as i64) << 16;
                let g_in = (self.rgbc[1] as i64) << 16;
                let b_in = (self.rgbc[2] as i64) << 16;
                self.depth_cue_interp(r_in, g_in, b_in, sf, lm);
            }
            0x11 => {
                // INTPL
                let r_in = (self.ir[1] as i64) << 12;
                let g_in = (self.ir[2] as i64) << 12;
                let b_in = (self.ir[3] as i64) << 12;
                self.depth_cue_interp(r_in, g_in, b_in, sf, lm);
            }
            0x12 => {
                // MVMVA
                let mx = (cmd >> 17) & 3;
                let vx = (cmd >> 15) & 3;
                let tx = (cmd >> 13) & 3;
                let mat = match mx {
                    0 => self.rot,
                    1 => self.llm,
                    2 => self.lcm,
                    _ => [
                        [-((self.rgbc[0] as i16) << 4), (self.rgbc[0] as i16) << 4, self.ir[0]],
                        [self.rot[0][2], self.rot[0][2], self.rot[0][2]],
                        [self.rot[1][1], self.rot[1][1], self.rot[1][1]],
                    ],
                };
                let vec = match vx {
                    0 => self.v[0],
                    1 => self.v[1],
                    2 => self.v[2],
                    _ => [self.ir[1], self.ir[2], self.ir[3]],
                };
                let tr = match tx {
                    0 => self.tr,
                    1 => self.bk,
                    2 => self.fc,
                    _ => [0, 0, 0],
                };
                if tx == 2 {
                    // Hardware quirk: MVMVA with tx==2 (FC) only uses columns 1 & 2 after FC
                    let mut r = 0usize;
                    while r < 3 {
                        let c0 = self.check_mac_44(r + 1, ((tr[r] as i64) << 12) + (mat[r][0] as i64) * (vec[0] as i64));
                        self.set_ir(r + 1, (c0 >> sf) as i32, false);
                        let mut acc = (mat[r][1] as i64) * (vec[1] as i64);
                        acc = self.check_mac_44(r + 1, acc + (mat[r][2] as i64) * (vec[2] as i64));
                        let m = self.set_mac(r + 1, acc, sf);
                        self.set_ir(r + 1, m, lm);
                        r += 1;
                    }
                } else {
                    self.mat_vec(mat, vec, tr, sf, lm);
                }
            }
            0x13 => { self.ncds_single(0, sf, lm); }
            0x14 => {
                // CDP
                let irv = [self.ir[1], self.ir[2], self.ir[3]];
                self.mat_vec(self.lcm, irv, self.bk, sf, lm);
                let r_in = ((self.rgbc[0] as i64) * (self.ir[1] as i64)) << 4;
                let g_in = ((self.rgbc[1] as i64) * (self.ir[2] as i64)) << 4;
                let b_in = ((self.rgbc[2] as i64) * (self.ir[3] as i64)) << 4;
                self.depth_cue_interp(r_in, g_in, b_in, sf, lm);
            }
            0x16 => {
                // NCDT
                self.ncds_single(0, sf, lm);
                self.ncds_single(1, sf, lm);
                self.ncds_single(2, sf, lm);
            }
            0x1B => { self.nccs_single(0, sf, lm); }
            0x1C => {
                // CC
                let irv = [self.ir[1], self.ir[2], self.ir[3]];
                self.mat_vec(self.lcm, irv, self.bk, sf, lm);
                let m1 = self.set_mac(1, ((self.rgbc[0] as i64) * (self.ir[1] as i64)) << 4, sf);
                let m2 = self.set_mac(2, ((self.rgbc[1] as i64) * (self.ir[2] as i64)) << 4, sf);
                let m3 = self.set_mac(3, ((self.rgbc[2] as i64) * (self.ir[3] as i64)) << 4, sf);
                self.set_ir(1, m1, lm);
                self.set_ir(2, m2, lm);
                self.set_ir(3, m3, lm);
                self.push_rgb(m1 >> 4, m2 >> 4, m3 >> 4);
            }
            0x1E => { self.ncs_single(0, sf, lm); }
            0x20 => {
                // NCT
                self.ncs_single(0, sf, lm);
                self.ncs_single(1, sf, lm);
                self.ncs_single(2, sf, lm);
            }
            0x28 => {
                // SQR
                let m1 = self.set_mac(1, (self.ir[1] as i64) * (self.ir[1] as i64), sf);
                let m2 = self.set_mac(2, (self.ir[2] as i64) * (self.ir[2] as i64), sf);
                let m3 = self.set_mac(3, (self.ir[3] as i64) * (self.ir[3] as i64), sf);
                self.set_ir(1, m1, lm);
                self.set_ir(2, m2, lm);
                self.set_ir(3, m3, lm);
            }
            0x29 => {
                // DCPL
                let r_in = ((self.rgbc[0] as i64) * (self.ir[1] as i64)) << 4;
                let g_in = ((self.rgbc[1] as i64) * (self.ir[2] as i64)) << 4;
                let b_in = ((self.rgbc[2] as i64) * (self.ir[3] as i64)) << 4;
                self.depth_cue_interp(r_in, g_in, b_in, sf, lm);
            }
            0x2A => {
                // DPCT (3x using RGB FIFO[0])
                let mut k = 0usize;
                while k < 3 {
                    let r_in = (self.rgb_fifo[0][0] as i64) << 16;
                    let g_in = (self.rgb_fifo[0][1] as i64) << 16;
                    let b_in = (self.rgb_fifo[0][2] as i64) << 16;
                    self.depth_cue_interp(r_in, g_in, b_in, sf, lm);
                    k += 1;
                }
            }
            0x2D => {
                // AVSZ3
                let sum = (self.sz[1] as i64) + (self.sz[2] as i64) + (self.sz[3] as i64);
                let m0 = self.set_mac0((self.zsf3 as i64) * sum);
                self.set_otz((m0 >> 12) as i64);
            }
            0x2E => {
                // AVSZ4
                let sum = (self.sz[0] as i64) + (self.sz[1] as i64) + (self.sz[2] as i64) + (self.sz[3] as i64);
                let m0 = self.set_mac0((self.zsf4 as i64) * sum);
                self.set_otz((m0 >> 12) as i64);
            }
            0x30 => {
                // RTPT
                self.rtp_single(0, sf, lm, false);
                self.rtp_single(1, sf, lm, false);
                self.rtp_single(2, sf, lm, true);
            }
            0x3D => {
                // GPF
                let ir0 = self.ir[0] as i64;
                let m1 = self.set_mac(1, ir0 * (self.ir[1] as i64), sf);
                let m2 = self.set_mac(2, ir0 * (self.ir[2] as i64), sf);
                let m3 = self.set_mac(3, ir0 * (self.ir[3] as i64), sf);
                self.set_ir(1, m1, lm);
                self.set_ir(2, m2, lm);
                self.set_ir(3, m3, lm);
                self.push_rgb(m1 >> 4, m2 >> 4, m3 >> 4);
            }
            0x3E => {
                // GPL
                let ir0 = self.ir[0] as i64;
                let m1 = self.set_mac(1, ((self.mac[1] as i64) << sf) + ir0 * (self.ir[1] as i64), sf);
                let m2 = self.set_mac(2, ((self.mac[2] as i64) << sf) + ir0 * (self.ir[2] as i64), sf);
                let m3 = self.set_mac(3, ((self.mac[3] as i64) << sf) + ir0 * (self.ir[3] as i64), sf);
                self.set_ir(1, m1, lm);
                self.set_ir(2, m2, lm);
                self.set_ir(3, m3, lm);
                self.push_rgb(m1 >> 4, m2 >> 4, m3 >> 4);
            }
            0x3F => {
                // NCCT
                self.nccs_single(0, sf, lm);
                self.nccs_single(1, sf, lm);
                self.nccs_single(2, sf, lm);
            }
            _ => {}
        }

        if (self.flag & 0x7F87_E000) != 0 {
            self.flag |= 0x8000_0000;
        }
    }
}
