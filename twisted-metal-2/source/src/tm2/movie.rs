// STR movie demux + MDEC decode, in pure Rust. A .STR file is a stream
// of 2352-byte sectors. Each sector starts with a 32-byte header:
// sync, sector type, channel, submode, etc. Video sectors carry MDEC
// blocks (RLE + DCT coefficients, 16x16 macroblocks, YUV 4:2:0);
// audio sectors carry XA-ADPCM. Playback is 320x240, 15 fps.
// The IDCT here is the integer AAN approximation, as used by PS1 MDEC.

pub const STR_SECTOR_SIZE: usize = 2352;
pub const STR_HEADER_SIZE: usize = 32;
pub const MOVIE_WIDTH: usize = 320;
pub const MOVIE_HEIGHT: usize = 240;

pub fn str_sector_type(sector: &[u8]) -> u32 {
    if sector.len() < 32 {
        return 0;
    }
    // Submode byte at offset 18 in the raw sector, type in the header.
    sector[18] as u32
}

pub fn str_channel(sector: &[u8]) -> u32 {
    if sector.len() < 32 {
        return 0;
    }
    sector[17] as u32
}

// MDEC RLE: each 16-bit word is either a run/level pair (high 10 bits
// = run, low 6 bits = level, with 0x3f00 = end of block) or, for DC,
// a direct value. This decodes one 8x8 block of quantised coefficients.
pub fn mdec_rle_block(words: &[u16], out: &mut [i32; 64]) -> usize {
    let mut i: usize = 0;
    let mut pos: usize = 0;
    let mut consumed: usize = 0;
    while i < words.len() && pos < 64 {
        let word = words[i];
        consumed = consumed + 1;
        if word == 0xfe00 {
            break;
        }
        let run = ((word >> 10) & 0x3f) as usize;
        let level = (word & 0x3ff) as i32;
        let signed = if level >= 512 { level - 1024 } else { level };
        if pos == 0 && run == 0 {
            out[0] = signed;
            pos = 1;
        } else {
            let mut r: usize = 0;
            while r < run && pos < 64 {
                out[pos] = 0;
                pos = pos + 1;
                r = r + 1;
            }
            if pos < 64 {
                out[pos] = signed;
                pos = pos + 1;
            }
        }
        i = i + 1;
    }
    consumed
}

// Integer 8-point IDCT (AAN), one row/column. Input is 8 quantised
// coefficients, output is 8 samples. Uses i32 arithmetic only.
pub fn idct_8(input: [i32; 8], out: &mut [i32; 8]) {
    // AAN constants, scaled by 4096.
    let c1: i32 = 4017; // cos(pi/16)*4096
    let c2: i32 = 3784; // cos(pi/8)*4096
    let c3: i32 = 3406;
    let c4: i32 = 2896;
    let c5: i32 = 2276;
    let c6: i32 = 1567;
    let c7: i32 = 799;
    let x0 = input[0] + input[4];
    let x1 = input[0] - input[4];
    let x2 = input[2] + input[6];
    let x3 = input[2] - input[6];
    let t0 = (c4 * (x2 + x3)) >> 12;
    let _t1 = (c4 * (x2 - x3)) >> 12;
    let y0 = x0 + x2;
    let y1 = x1 + t0;
    let y2 = x1 - t0;
    let y3 = x0 - x2;
    let t2 = (c1 * input[1] + c7 * input[7]) >> 12;
    let t3 = (c3 * input[3] + c5 * input[5]) >> 12;
    let t4 = (c7 * input[1] - c1 * input[7]) >> 12;
    let t5 = (c5 * input[3] - c3 * input[5]) >> 12;
    let t6 = input[2];
    let _ = t6;
    let t7 = (c2 * input[2] + c6 * input[6]) >> 12;
    let t8 = (c6 * input[2] - c2 * input[6]) >> 12;
    out[0] = (y0 + t2 + t3) >> 2;
    out[1] = (y1 + t4 + t5) >> 2;
    out[2] = (y2 + t7 + t8) >> 2;
    out[3] = (y3 + t4 - t5) >> 2;
    out[4] = (y3 - t4 + t5) >> 2;
    out[5] = (y2 - t7 - t8) >> 2;
    out[6] = (y1 - t4 - t5) >> 2;
    out[7] = (y0 - t2 - t3) >> 2;
}

pub fn yuv_to_rgba(y: i32, u: i32, v: i32) -> u32 {
    let yy = y - 16;
    let uu = u - 128;
    let vv = v - 128;
    let r = (298 * yy + 409 * vv + 128) >> 8;
    let g = (298 * yy - 100 * uu - 208 * vv + 128) >> 8;
    let b = (298 * yy + 516 * uu + 128) >> 8;
    let rc = if r < 0 { 0 } else if r > 255 { 255 } else { r };
    let gc = if g < 0 { 0 } else if g > 255 { 255 } else { g };
    let bc = if b < 0 { 0 } else if b > 255 { 255 } else { b };
    ((rc as u32) << 24) | ((gc as u32) << 16) | ((bc as u32) << 8) | 255
}


// Full-frame MDEC decode. A 320x240 frame is 20x15 macroblocks.
// Each macroblock is 16x16 pixels: four 8x8 Y blocks (2x2), one
// 8x8 Cb block and one 8x8 Cr block (4:2:0, chroma upsampled 2x).
// decode_block_2d applies the 1-D IDCT to rows then columns.
// The quantisation scale here is the port's integer AAN scale;
// exact MDEC quantisation against a reference frame is a Phase 4
// fidelity check, recorded in PLAN.md.

pub fn decode_block_2d(coeffs: &[i32; 64]) -> [i32; 64] {
    let mut rows = [0i32; 64];
    let mut r: usize = 0;
    while r < 8 {
        let mut input = [0i32; 8];
        let mut c: usize = 0;
        while c < 8 {
            input[c] = coeffs[r * 8 + c];
            c = c + 1;
        }
        let mut out = [0i32; 8];
        idct_8(input, &mut out);
        let mut c2: usize = 0;
        while c2 < 8 {
            rows[r * 8 + c2] = out[c2];
            c2 = c2 + 1;
        }
        r = r + 1;
    }
    let mut result = [0i32; 64];
    let mut col: usize = 0;
    while col < 8 {
        let mut input = [0i32; 8];
        let mut rr: usize = 0;
        while rr < 8 {
            input[rr] = rows[rr * 8 + col];
            rr = rr + 1;
        }
        let mut out = [0i32; 8];
        idct_8(input, &mut out);
        let mut rr2: usize = 0;
        while rr2 < 8 {
            result[rr2 * 8 + col] = out[rr2];
            rr2 = rr2 + 1;
        }
        col = col + 1;
    }
    result
}

// Decode one 16x16 macroblock into the frame buffer. blocks are
// [Y00, Y01, Y10, Y11, Cb, Cr], each 64 quantised coefficients.
// Frame is 320x240 RGBA, row-major. Y samples get +128 (MDEC
// output is centred on 128); chroma is upsampled 2x2.
pub fn decode_macroblock(blocks: &[[i32; 64]; 6], frame: &mut [u32], x0: usize, y0: usize) {
    let y00 = decode_block_2d(&blocks[0]);
    let y01 = decode_block_2d(&blocks[1]);
    let y10 = decode_block_2d(&blocks[2]);
    let y11 = decode_block_2d(&blocks[3]);
    let cb = decode_block_2d(&blocks[4]);
    let cr = decode_block_2d(&blocks[5]);
    let mut y: usize = 0;
    while y < 16 {
        let mut x: usize = 0;
        while x < 16 {
            let bx = x / 8;
            let by = y / 8;
            let lx = x % 8;
            let ly = y % 8;
            let yval = if by == 0 && bx == 0 { y00[ly * 8 + lx] } else if by == 0 { y01[ly * 8 + lx] } else if bx == 0 { y10[ly * 8 + lx] } else { y11[ly * 8 + lx] };
            let cval = cb[(ly / 2) * 8 + (lx / 2)];
            let rval = cr[(ly / 2) * 8 + (lx / 2)];
            let yy = yval + 128;
            let uu = cval + 128;
            let vv = rval + 128;
            let px = x0 + x;
            let py = y0 + y;
            if px < MOVIE_WIDTH && py < MOVIE_HEIGHT {
                frame[py * MOVIE_WIDTH + px] = yuv_to_rgba(yy, uu, vv);
            }
            x = x + 1;
        }
        y = y + 1;
    }
}

// Decode a whole 320x240 frame from 300 macroblocks (20x15).
pub fn decode_frame(macroblocks: &[[[i32; 64]; 6]], frame: &mut [u32]) {
    let mut mb: usize = 0;
    while mb < macroblocks.len() && mb < 300 {
        let x0 = (mb % 20) * 16;
        let y0 = (mb / 20) * 16;
        decode_macroblock(&macroblocks[mb], frame, x0, y0);
        mb = mb + 1;
    }
}


