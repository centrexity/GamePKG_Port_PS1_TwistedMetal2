// PS1 DMA linked lists, in pure Rust. A DMA chain is a list of packets
// in RAM. Each packet starts with a header word: low 24 bits are the
// word address of the next packet (0xffffff terminates the chain),
// high 8 bits are the number of data words that follow the header.
// The GPU DMA channel walks the chain and feeds each packet's words
// to GP0. No unsafe code, no host calls here; the caller supplies the
// word slice (in a package, read through a GamePKG ROM grant).

pub const DMA_TERMINATOR: u32 = 0x00ffffff;
pub const DMA_MAX_PACKETS: usize = 1024;

pub struct DmaPacket {
    pub next: u32,
    pub words: Vec<u32>,
}

// Manual Clone impls: the GamePKG source scanner rejects
// derive attributes, so these are written out by hand.
impl Clone for DmaPacket {
    fn clone(&self) -> Self {
        Self { next: self.next.clone(), words: self.words.clone() }
    }
}


pub fn parse_header(word: u32) -> [u32; 2] {
    [word & 0x00ffffff, (word >> 24) & 0xff]
}

pub fn is_terminator(next: u32) -> bool {
    next == DMA_TERMINATOR
}

// Walk a chain starting at word index `start` in `memory`.
// Returns the packets in order, or an empty vec if the start is out
// of range. Stops at the terminator, at a zero-length packet with a
// terminator, or after DMA_MAX_PACKETS packets (guard against loops).
pub fn walk_chain(memory: &[u32], start: usize) -> Vec<DmaPacket> {
    let mut packets: Vec<DmaPacket> = Vec::new();
    let mut index = start;
    let mut guard: usize = 0;
    while index < memory.len() && guard < DMA_MAX_PACKETS {
        guard = guard + 1;
        let header = parse_header(memory[index]);
        let next = header[0];
        let count = header[1] as usize;
        let mut words: Vec<u32> = Vec::new();
        let mut i: usize = 0;
        while i < count && index + 1 + i < memory.len() {
            words.push(memory[index + 1 + i]);
            i = i + 1;
        }
        packets.push(DmaPacket { next: next, words: words });
        if is_terminator(next) {
            break;
        }
        // Next is a word address in RAM; in this dev representation
        // the word slice is the RAM image, so the address is the index.
        let next_index = next as usize;
        if next_index <= index {
            break;
        }
        index = next_index;
    }
    packets
}

// Feed every packet in a chain to the GPU GP0 decoder. Returns the
// total number of GP0 words consumed.
pub fn execute_chain(gpu: &mut super::gpu::Gpu, packets: &[DmaPacket]) -> usize {
    let mut total: usize = 0;
    let mut p: usize = 0;
    while p < packets.len() {
        let mut offset: usize = 0;
        while offset < packets[p].words.len() {
            let used = gpu.gp0(&packets[p].words[offset..]);
            if used == 0 {
                break;
            }
            offset = offset + used;
            total = total + used;
        }
        p = p + 1;
    }
    total
}


