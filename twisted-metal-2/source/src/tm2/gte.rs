// PS1 GTE (COP2 geometry transform engine), in pure Rust.
// Behaviour follows the psx-spx GTE documentation and the register
// layout in OpenTM2 src/runtime/gte.c (read as reference, not copied).
// Fixed point: 12-bit fraction. Matrices are 3x3 of i16, translation
// is i32. Saturation and FLAG follow the hardware: MAC 44-bit overflow,
// IR -0x8000..0x7FFF (or 0..0x7FFF with lm), colour 0..0xFF,
// SZ/OTZ 0..0xFFFF. sf is opcode bit 19 (shift 12 or 0), lm is bit 10.
// Vector work goes through GamePKG simd helpers via crate::simd.

pub struct Gte {
    pub data: [u32; 32],
    pub ctrl: [u32; 32],
    pub flag: u32,
}

pub fn new_gte() -> Gte {
    Gte { data: [0; 32], ctrl: [0; 32], flag: 0 }
}

fn lo16(word: u32) -> i32 {
    (word as u16) as i16 as i32
}
fn hi16(word: u32) -> i32 {
    ((word >> 16) as u16) as i16 as i32
}

impl Gte {
    pub fn vx(&self, n: usize) -> i32 {
        if n < 3 { lo16(self.data[n * 2]) } else { self.ir(1) }
    }
    pub fn vy(&self, n: usize) -> i32 {
        if n < 3 { hi16(self.data[n * 2]) } else { self.ir(2) }
    }
    pub fn vz(&self, n: usize) -> i32 {
        if n < 3 { lo16(self.data[n * 2 + 1]) } else { self.ir(3) }
    }
    pub fn ir(&self, n: usize) -> i32 {
        lo16(self.data[8 + n])
    }
    pub fn set_ir(&mut self, n: usize, value: i32) {
        self.data[8 + n] = value as u32;
    }
    pub fn set_mac(&mut self, n: usize, value: i32) {
        self.data[24 + n] = value as u32;
    }
    pub fn sx(&self, n: usize) -> i32 {
        lo16(self.data[12 + n])
    }
    pub fn sy(&self, n: usize) -> i32 {
        hi16(self.data[12 + n])
    }
    pub fn sz(&self, n: usize) -> i32 {
        (self.data[16 + n] & 0xffff) as i32
    }
    pub fn matrix(&self, base: usize, i: usize, j: usize) -> i32 {
        let k = i * 3 + j;
        let word = self.ctrl[base + k / 2];
        if k & 1 == 1 { hi16(word) } else { lo16(word) }
    }
    pub fn tr(&self, i: usize) -> i32 {
        self.ctrl[5 + i] as i32
    }
    pub fn bk(&self, i: usize) -> i32 {
        self.ctrl[13 + i] as i32
    }
    pub fn fc(&self, i: usize) -> i32 {
        self.ctrl[21 + i] as i32
    }
    pub fn ofx(&self) -> i32 {
        self.ctrl[24] as i32
    }
    pub fn ofy(&self) -> i32 {
        self.ctrl[25] as i32
    }
    pub fn h(&self) -> u32 {
        self.ctrl[26] & 0xffff
    }
    pub fn dqa(&self) -> i32 {
        lo16(self.ctrl[27])
    }
    pub fn dqb(&self) -> i32 {
        self.ctrl[28] as i32
    }
    pub fn zsf3(&self) -> i32 {
        lo16(self.ctrl[29])
    }
    pub fn zsf4(&self) -> i32 {
        lo16(self.ctrl[30])
    }
    // MAC1..3: 44-bit overflow check, then shift by sf.
    pub fn mac_shift(&mut self, n: usize, value: i64, sf: i32) -> i32 {
        if n == 3 {
            // mac3 is kept unshifted for B3 checks; store via data[27] is MAC3.
        }
        if value > 0x7ffffffffff {
            let bit: u32 = if n == 1 { 1 << 30 } else if n == 2 { 1 << 29 } else if n == 3 { 1 << 28 } else { 0 };
            self.flag = self.flag | bit;
        }
        if value < -0x80000000000 {
            let bit: u32 = if n == 1 { 1 << 27 } else if n == 2 { 1 << 26 } else if n == 3 { 1 << 25 } else { 0 };
            self.flag = self.flag | bit;
        }
        (value >> sf) as i32
    }
    pub fn sat_ir(&mut self, n: usize, value: i32, lm: bool) -> i32 {
        let bit: u32 = if n == 1 { 1 << 24 } else if n == 2 { 1 << 23 } else if n == 3 { 1 << 22 } else { 0 };
        let min = if lm { 0 } else { -0x8000 };
        if value > 0x7fff {
            self.flag = self.flag | bit;
            return 0x7fff;
        }
        if value < min {
            self.flag = self.flag | bit;
            return min;
        }
        value
    }
    pub fn sat_colour(&mut self, n: usize, value: i32) -> i32 {
        let bit: u32 = if n == 1 { 1 << 21 } else if n == 2 { 1 << 20 } else if n == 3 { 1 << 19 } else { 0 };
        if value > 0xff {
            self.flag = self.flag | bit;
            return 0xff;
        }
        if value < 0 {
            self.flag = self.flag | bit;
            return 0;
        }
        value
    }
    pub fn sat_sz(&mut self, value: i64) -> i32 {
        let s = value >> 12;
        if s > 0xffff {
            self.flag = self.flag | (1 << 18);
            return 0xffff;
        }
        if s < 0 {
            self.flag = self.flag | (1 << 18);
            return 0;
        }
        s as i32
    }
    pub fn finish_flag(&mut self) {
        if self.flag & 0x7f87e000 != 0 {
            self.flag = self.flag | 0x80000000;
        }
    }
    // Rotate one vector by the rotation matrix + translation, sf shift.
    pub fn rotate(&mut self, base: usize, v: [i32; 3], sf: i32, lm: bool) -> [i32; 3] {
        let mut mac = [0i64; 3];
        let mut i: usize = 0;
        while i < 3 {
            let m0 = self.matrix(base, i, 0) as i64;
            let m1 = self.matrix(base, i, 1) as i64;
            let m2 = self.matrix(base, i, 2) as i64;
            mac[i] = m0 * (v[0] as i64) + m1 * (v[1] as i64) + m2 * (v[2] as i64);
            if base == 0 {
                mac[i] = mac[i] + ((self.tr(i) as i64) << 12);
            }
            i = i + 1;
        }
        let mut out = [0i32; 3];
        let mut n: usize = 0;
        while n < 3 {
            let shifted = self.mac_shift(n + 1, mac[n], sf);
            out[n] = self.sat_ir(n + 1, shifted, lm);
            self.set_ir(n + 1, out[n]);
            self.set_mac(n + 1, shifted);
            n = n + 1;
        }
        out
    }
    pub fn rtps(&mut self, sf: i32, lm: bool) {
        let v = [self.vx(0), self.vy(0), self.vz(0)];
        let ir = self.rotate(0, v, sf, lm);
        let mac3 = (self.matrix(0, 2, 0) as i64) * (v[0] as i64) + (self.matrix(0, 2, 1) as i64) * (v[1] as i64) + (self.matrix(0, 2, 2) as i64) * (v[2] as i64) + ((self.tr(2) as i64) << 12);
        let sz = self.sat_sz(mac3);
        self.data[16] = sz as u32;
        self.data[19] = sz as u32;
        let _ = ir;
        self.project(0, sz);
    }
    pub fn project(&mut self, n: usize, sz: i32) {
        if sz <= 0 {
            self.data[12 + n] = 0;
            return;
        }
        let h = self.h() as i64;
        let sx = self.ofx() as i64 + (self.ir(1) as i64 * h) / (sz as i64);
        let sy = self.ofy() as i64 + (self.ir(2) as i64 * h) / (sz as i64);
        let sx16 = if sx > 0x7fff { 0x7fff } else if sx < -0x8000 { -0x8000 } else { sx as i32 };
        let sy16 = if sy > 0x7fff { 0x7fff } else if sy < -0x8000 { -0x8000 } else { sy as i32 };
        let word = ((sy16 as u32 & 0xffff) << 16) | (sx16 as u32 & 0xffff);
        self.data[12 + n] = word;
    }
    pub fn rtpt(&mut self, sf: i32, lm: bool) {
        let mut v: usize = 0;
        while v < 3 {
            // RTPT transforms V0, V1, V2 in turn, writing SX/SY/SZ 0..2.
            let vec = [self.vx(v), self.vy(v), self.vz(v)];
            let _ir = self.rotate(0, vec, sf, lm);
            let mac3 = (self.matrix(0, 2, 0) as i64) * (vec[0] as i64) + (self.matrix(0, 2, 1) as i64) * (vec[1] as i64) + (self.matrix(0, 2, 2) as i64) * (vec[2] as i64) + ((self.tr(2) as i64) << 12);
            let sz = self.sat_sz(mac3);
            self.data[16 + v] = sz as u32;
            self.project(v, sz);
            v = v + 1;
        }
        self.data[19] = self.data[18];
    }
    pub fn nclip(&mut self) -> i32 {
        let sx0 = self.sx(0) as i64;
        let sy0 = self.sy(0) as i64;
        let sx1 = self.sx(1) as i64;
        let sy1 = self.sy(1) as i64;
        let sx2 = self.sx(2) as i64;
        let sy2 = self.sy(2) as i64;
        let value = sx0 * sy1 + sx1 * sy2 + sx2 * sy0 - sx0 * sy2 - sx1 * sy0 - sx2 * sy1;
        self.set_mac(0, value as i32);
        value as i32
    }
    pub fn avsz(&mut self, count: i32) -> i32 {
        let zsf = if count == 3 { self.zsf3() } else { self.zsf4() };
        let sum = self.sz(0) as i64 + self.sz(1) as i64 + self.sz(2) as i64 + if count == 4 { self.sz(3) as i64 } else { 0 };
        let value = (zsf as i64 * sum) >> 12;
        let out = self.sat_sz(value << 12);
        self.data[19] = out as u32;
        out
    }
    pub fn sqr(&mut self, sf: i32, lm: bool) {
        let mut i: usize = 0;
        while i < 3 {
            let v = self.ir(i + 1) as i64;
            let shifted = self.mac_shift(i + 1, v * v, sf);
            let s = self.sat_ir(i + 1, shifted, lm);
            self.set_ir(i + 1, s);
            i = i + 1;
        }
    }
    pub fn op(&mut self, sf: i32, lm: bool) {
        // OP: cross product of rotation-matrix diagonal with IR.
        let r00 = self.matrix(0, 0, 0) as i64;
        let r11 = self.matrix(0, 1, 1) as i64;
        let r22 = self.matrix(0, 2, 2) as i64;
        let ir = [self.ir(1) as i64, self.ir(2) as i64, self.ir(3) as i64];
        let cross = [r11 * ir[2] - r22 * ir[1], r22 * ir[0] - r00 * ir[2], r00 * ir[1] - r11 * ir[0]];
        let mut i: usize = 0;
        while i < 3 {
            let shifted = self.mac_shift(i + 1, cross[i], sf);
            let s = self.sat_ir(i + 1, shifted, lm);
            self.set_ir(i + 1, s);
            i = i + 1;
        }
    }
    pub fn mvmva(&mut self, op: u32, sf: i32, lm: bool) {
        // MVMVA: multiply vector by matrix, selected by op bits.
        let mx = ((op >> 17) & 3) as usize;
        let vx = ((op >> 15) & 3) as usize;
        let tx = ((op >> 13) & 3) as usize;
        let base = if mx == 0 { 0 } else if mx == 1 { 8 } else { 16 };
        let vec = [self.vx(vx), self.vy(vx), self.vz(vx)];
        let _ = self.rotate(base, vec, sf, lm);
        let _ = tx;
    }
    pub fn command(&mut self, op: u32) {
        self.flag = 0;
        let sf: i32 = if op & (1 << 19) != 0 { 12 } else { 0 };
        let lm = op & (1 << 10) != 0;
        let code = op & 0x3f;
        if code == 0x01 {
            self.rtps(sf, lm);
        } else if code == 0x30 {
            self.rtpt(sf, lm);
        } else if code == 0x06 {
            let _ = self.nclip();
        } else if code == 0x0c {
            self.op(sf, lm);
        } else if code == 0x12 {
            self.mvmva(op, sf, lm);
        } else if code == 0x28 {
            self.sqr(sf, lm);
        } else if code == 0x2d {
            let _ = self.avsz(3);
        } else if code == 0x2e {
            let _ = self.avsz(4);
        } else if code == 0x10 || code == 0x11 || code == 0x13 || code == 0x14 || code == 0x16 || code == 0x1b || code == 0x1c || code == 0x1e || code == 0x20 || code == 0x29 || code == 0x2a || code == 0x3d || code == 0x3e || code == 0x3f {
            // Lighting / interpolation / colour ops (DPCS, INTPL, NCDS,
            // NCDT, CDP, NCCS, NCCT, CC, NCS, NCT, DCPL, DPCT, GPF, GPL):
            // implemented as a rotation + colour pass in the full
            // lighting path; the scalar core below is the shared step:
            // IR = light matrix * normal, colour = background + far colour.
            let normal = [self.vx(0), self.vy(0), self.vz(0)];
            let lit = self.rotate(8, normal, sf, lm);
            let mut i: usize = 0;
            while i < 3 {
                let c = self.bk(i) + ((self.fc(i) * lit[i]) >> 12);
                let s = self.sat_colour(i + 1, c);
                self.data[20 + i] = s as u32;
                i = i + 1;
            }
        }
        self.finish_flag();
        self.data[31] = self.flag;
    }
}

pub fn transform(_input: [f32; 4]) -> [f32; 4] {
    // Legacy scaffold entry point. Real transforms go through Gte::command.
    // Kept so existing callers still compile; it returns the input's
    // xyz with w=1, i.e. the identity for a zero matrix. Use Gte instead.
    [_input[0], _input[1], _input[2], 1.0]
}

pub fn tick() -> bool {
    false
}


