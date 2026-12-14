// Disc assets: TIM textures and menu plates, in pure Rust.
// From reference/OpenTM2 src/assets/tim.h and tim.c (read as
// reference, not copied): tim_parse reads a TIM from a blob,
// tim_scan finds TIMs in a blob, tim_rgba converts one to RGBA
// (w * h * 4 bytes; colour 0 is transparent).
//
// TIM layout, from OpenTM2 src/assets/tim.c and tools/disc/
// tim.py (read as reference, not copied): u32 magic 0x10, u32
// flags (bits 0-1 pixel mode: 0 = 4bpp, 1 = 8bpp, 2 = 16bpp,
// 3 = 24bpp; bit 3 = CLUT present; bit 4 set on many PC .TPC
// images), then an optional CLUT block and the image block.
// Each block is u32 length (including its 12-byte header), u16
// x, y, w, h (VRAM position; w in 16-bit units), data. There
// is NO version field: flags sit at offset 4. The CLUT holds
// npal palettes of per colours (16 for 4bpp, 256 for 8bpp).
// 4bpp packs two pixels per byte, 8bpp one per byte, 16bpp one
// u16 per pixel (15-bit colour + STP), 24bpp three bytes per
// pixel. Colours are 15-bit BGR (the PC .TPC packs are RGB;
// the disc TIMs are BGR as on the PS1).
//
// TimImage borrows the source bytes: it holds the CLUT (copied,
// at most 256 entries) and the pixel data's offset and length,
// so no large allocation lives in the struct. Callers supply
// the bytes (disc TIMs in BIOS/ and SCREEN/).

use crate::tm2::gpu::rgb15_to_rgba;

use core::fmt;
pub const TIM_MAGIC: u32 = 0x10;
pub const TIM_MAX_CLUT: usize = 256;

pub struct TimImage {
    pub bpp: u32,
    pub width: u32,
    pub height: u32,
    pub vram_x: u32,
    pub vram_y: u32,
    pub clut_x: i32,
    pub clut_y: i32,
    pub npal: usize,
    pub per: usize,
    pub stride: usize,
    pub clut_count: usize,
    pub clut: [u16; TIM_MAX_CLUT],
    pub data_off: usize,
    pub data_len: usize,
    pub total_size: usize,
}

// Manual Clone / Copy / Debug / PartialEq impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for TimImage {
    fn clone(&self) -> Self {
        Self { bpp: self.bpp.clone(), width: self.width.clone(), height: self.height.clone(), vram_x: self.vram_x.clone(), vram_y: self.vram_y.clone(), clut_x: self.clut_x.clone(), clut_y: self.clut_y.clone(), npal: self.npal.clone(), per: self.per.clone(), stride: self.stride.clone(), clut_count: self.clut_count.clone(), clut: self.clut.clone(), data_off: self.data_off.clone(), data_len: self.data_len.clone(), total_size: self.total_size.clone() }
    }
}

impl Copy for TimImage {}

impl PartialEq for TimImage {
    fn eq(&self, other: &Self) -> bool {
        self.bpp == other.bpp && self.width == other.width && self.height == other.height && self.vram_x == other.vram_x && self.vram_y == other.vram_y && self.clut_x == other.clut_x && self.clut_y == other.clut_y && self.npal == other.npal && self.per == other.per && self.stride == other.stride && self.clut_count == other.clut_count && self.clut == other.clut && self.data_off == other.data_off && self.data_len == other.data_len && self.total_size == other.total_size
    }
}

impl fmt::Debug for TimImage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TimImage")
            .field("bpp", &self.bpp)
            .field("width", &self.width)
            .field("height", &self.height)
            .field("vram_x", &self.vram_x)
            .field("vram_y", &self.vram_y)
            .field("clut_x", &self.clut_x)
            .field("clut_y", &self.clut_y)
            .field("npal", &self.npal)
            .field("per", &self.per)
            .field("stride", &self.stride)
            .field("clut_count", &self.clut_count)
            .field("clut", &self.clut)
            .field("data_off", &self.data_off)
            .field("data_len", &self.data_len)
            .field("total_size", &self.total_size)
            .finish()
    }
}


fn read_u32_le(data: &[u8], off: usize) -> u32 {
    if off + 4 > data.len() {
        return 0;
    }
    u32::from_le_bytes([data[off], data[off + 1], data[off + 2], data[off + 3]])
}

fn read_u16_le(data: &[u8], off: usize) -> u16 {
    if off + 2 > data.len() {
        return 0;
    }
    u16::from_le_bytes([data[off], data[off + 1]])
}

// Parse a TIM at the given offset. Returns None on a bad magic,
// bad flag bits, or a truncated blob. Width comes from the
// image block's w in 16-bit units: 4bpp pixels = w * 4, 8bpp
// pixels = w * 2, 16/24bpp pixels = w.
pub fn parse_tim(data: &[u8], off: usize) -> Option<TimImage> {
    if off + 20 > data.len() {
        return None;
    }
    if read_u32_le(data, off) != TIM_MAGIC {
        return None;
    }
    let flags = read_u32_le(data, off + 4);
    if flags & !0x1b != 0 {
        return None;
    }
    let mode = flags & 3;
    let bpp: u32 = if mode == 0 { 4 } else if mode == 1 { 8 } else if mode == 2 { 16 } else { 24 };
    let has_clut = flags & 8 != 0;
    let mut pos = off + 8;
    let mut clut = [0u16; TIM_MAX_CLUT];
    let mut clut_count: usize = 0;
    let mut clut_x: i32 = -1;
    let mut clut_y: i32 = -1;
    let mut npal: usize = 0;
    let mut per: usize = 0;
    if has_clut {
        if pos + 12 > data.len() {
            return None;
        }
        let blen = read_u32_le(data, pos) as usize;
        if blen < 12 || pos + blen > data.len() {
            return None;
        }
        let cx = read_u16_le(data, pos + 4) as i32;
        let cy = read_u16_le(data, pos + 6) as i32;
        let cw = read_u16_le(data, pos + 8) as usize;
        let ch = read_u16_le(data, pos + 10) as usize;
        let count = cw * ch;
        if count * 2 + 12 > blen {
            return None;
        }
        per = if bpp == 4 { 16 } else if bpp == 8 { 256 } else { cw };
        if per > 0 {
            npal = count / per;
        }
        let mut i: usize = 0;
        while i < count && i < TIM_MAX_CLUT {
            clut[i] = read_u16_le(data, pos + 12 + i * 2);
            i = i + 1;
        }
        clut_count = count;
        clut_x = cx;
        clut_y = cy;
        pos = pos + blen;
    }
    if pos + 12 > data.len() {
        return None;
    }
    let blen = read_u32_le(data, pos) as usize;
    if blen < 12 || pos + blen > data.len() {
        return None;
    }
    let vx = read_u16_le(data, pos + 4) as u32;
    let vy = read_u16_le(data, pos + 6) as u32;
    let w_units = read_u16_le(data, pos + 8) as u32;
    let h = read_u16_le(data, pos + 10) as u32;
    let width: u32 = if bpp == 4 { w_units * 4 } else if bpp == 8 { w_units * 2 } else { w_units };
    let data_off = pos + 12;
    let data_len = blen - 12;
    let stride = (w_units * 2) as usize;
    let total_size = pos + blen - off;
    Some(TimImage { bpp: bpp, width: width, height: h, vram_x: vx, vram_y: vy, clut_x: clut_x, clut_y: clut_y, npal: npal, per: per, stride: stride, clut_count: clut_count, clut: clut, data_off: data_off, data_len: data_len, total_size: total_size })
}

// One pixel's raw index: the CLUT index for 4bpp/8bpp, the
// 15-bit colour itself for 16bpp, a 24-bit packed RGB for
// 24bpp. Returns 0 for out-of-range coordinates. A TIM can
// hold several palettes (npal of them, `per` entries each);
// tim_pixel resolves through palette 0 only, tim_pixel_pal
// through the given palette. The GPU's CLUT word selects the
// palette by its y row: pal = clut_y - t.clut_y.
pub fn tim_index(t: &TimImage, data: &[u8], x: u32, y: u32) -> u32 {
    if x >= t.width || y >= t.height {
        return 0;
    }
    let idx = (y * t.width + x) as usize;
    if t.bpp == 16 {
        let off = t.data_off + idx * 2;
        if off + 2 > data.len() {
            return 0;
        }
        return read_u16_le(data, off) as u32;
    }
    if t.bpp == 24 {
        let off = t.data_off + idx * 3;
        if off + 3 > data.len() {
            return 0;
        }
        let r = data[off] as u32;
        let g = data[off + 1] as u32;
        let b = data[off + 2] as u32;
        return r | (g << 8) | (b << 16);
    }
    if t.bpp == 4 {
        let off = t.data_off + idx / 2;
        if off >= data.len() {
            return 0;
        }
        let byte = data[off];
        if idx % 2 == 0 {
            (byte & 0x0f) as u32
        } else {
            ((byte >> 4) & 0x0f) as u32
        }
    } else {
        let off = t.data_off + idx;
        if off >= data.len() {
            return 0;
        }
        data[off] as u32
    }
}

// One pixel as a 15-bit colour through palette `pal`.
// 16bpp ignores the palette; 24bpp converts the packed RGB
// the same way tim_pixel did (5 bits per channel).
pub fn tim_pixel_pal(t: &TimImage, data: &[u8], x: u32, y: u32, pal: usize) -> u16 {
    if t.bpp == 16 || t.bpp == 24 {
        let raw = tim_index(t, data, x, y);
        if t.bpp == 16 {
            return raw as u16;
        }
        let r = (raw & 0xff) >> 3;
        let g = ((raw >> 8) & 0xff) >> 3;
        let b = ((raw >> 16) & 0xff) >> 3;
        return ((b << 10) | (g << 5) | r) as u16;
    }
    let px = tim_index(t, data, x, y) as usize;
    let slot = pal * t.per + px;
    if slot < t.clut_count {
        t.clut[slot]
    } else {
        0
    }
}

// One pixel as a 15-bit colour (or a CLUT index resolved to a
// 15-bit colour through palette 0). Returns 0 for
// out-of-range coordinates.
pub fn tim_pixel(t: &TimImage, data: &[u8], x: u32, y: u32) -> u16 {
    tim_pixel_pal(t, data, x, y, 0)
}

// Convert the whole TIM to RGBA u32s (out must hold w*h
// entries). Colour 0 is transparent (0x00000000); other colours
// go through the 15-bit to RGBA conversion.
pub fn tim_rgba(t: &TimImage, data: &[u8], out: &mut [u32]) {
    let total = (t.width * t.height) as usize;
    let mut i: usize = 0;
    while i < total && i < out.len() {
        let x = (i as u32) % t.width;
        let y = (i as u32) / t.width;
        let px = tim_pixel(t, data, x, y);
        if px == 0 {
            out[i] = 0;
        } else {
            out[i] = rgb15_to_rgba(px);
        }
        i = i + 1;
    }
}

// Find TIMs in a blob (tim_scan): returns the offsets of up to
// max TIMs. A TIM starts with the magic 0x10 at a 4-byte
// aligned offset.
pub fn tim_scan(data: &[u8], max: usize) -> [usize; 16] {
    let mut found = [0usize; 16];
    let mut count: usize = 0;
    let mut off: usize = 0;
    while off + 4 <= data.len() && count < max && count < 16 {
        if read_u32_le(data, off) == TIM_MAGIC {
            if parse_tim(data, off).is_some() {
                found[count] = off;
                count = count + 1;
            }
        }
        off = off + 4;
    }
    found
}


