// PlayStation 1 SIO0 Joypad controller (0x1F801040..0x1F80104E) for Ports 1 & 2.
// Digital pad format (active-low bits):
//   Byte 0: bit0=Select, bit3=Start, bit4=Up, bit5=Right, bit6=Down, bit7=Left
//   Byte 1: bit0=L2, bit1=R2, bit2=L1, bit3=R1, bit4=Triangle, bit5=Circle, bit6=Cross, bit7=Square
// 100% pure Rust, zero crates, GamePKG-scanner-clean.

pub const BTN_SELECT: u16 = 1 << 0;
pub const BTN_START: u16 = 1 << 3;
pub const BTN_UP: u16 = 1 << 4;
pub const BTN_RIGHT: u16 = 1 << 5;
pub const BTN_DOWN: u16 = 1 << 6;
pub const BTN_LEFT: u16 = 1 << 7;
pub const BTN_L2: u16 = 1 << 8;
pub const BTN_R2: u16 = 1 << 9;
pub const BTN_L1: u16 = 1 << 10;
pub const BTN_R1: u16 = 1 << 11;
pub const BTN_TRIANGLE: u16 = 1 << 12;
pub const BTN_CIRCLE: u16 = 1 << 13;
pub const BTN_CROSS: u16 = 1 << 14;
pub const BTN_SQUARE: u16 = 1 << 15;

pub struct Pad {
    // Active-high button masks set by host input (converted to active-low for PS1)
    pub buttons: [u16; 2],

    // SIO0 serial protocol state
    pub ctrl: u16,
    pub mode: u16,
    pub baud: u16,
    pub rx_data: u8,
    pub rx_ready: bool,
    pub irq: bool,
    pub ack: bool,
    pub step: u8,
    pub active_dev: u8, // 0=none, 1=pad
}

impl Pad {
    pub fn new() -> Pad {
        Pad {
            buttons: [0, 0],
            ctrl: 0,
            mode: 0,
            baud: 0x0088,
            rx_data: 0xFF,
            rx_ready: false,
            irq: false,
            ack: false,
            step: 0,
            active_dev: 0,
        }
    }

    pub fn active_low_bytes(&self, port: usize) -> [u8; 2] {
        let mask = !self.buttons[port & 1];
        [(mask & 0xFF) as u8, (mask >> 8) as u8]
    }

    pub fn read_data(&mut self) -> u8 {
        self.rx_ready = false;
        self.rx_data
    }

    pub fn read_stat(&self) -> u32 {
        let mut s = 0x0005u32; // TX Ready 1 & 2
        if self.rx_ready { s |= 1 << 1; }
        if self.ack { s |= 1 << 7; }
        if self.irq { s |= 1 << 9; }
        s
    }

    pub fn write_ctrl(&mut self, val: u16) {
        self.ctrl = val;
        if (val & 0x0010) != 0 {
            self.irq = false;
        }
        if (val & 0x0040) != 0 || (val & 0x0002) == 0 {
            // Reset or deselect
            self.step = 0;
            self.active_dev = 0;
            self.ack = false;
            self.rx_ready = false;
        }
    }

    pub fn write_tx(&mut self, val: u8) -> bool {
        let port = ((self.ctrl >> 13) & 1) as usize;
        self.rx_ready = true;
        self.ack = false;

        if (self.ctrl & 0x0002) == 0 {
            self.rx_data = 0xFF;
            return false;
        }

        if self.step == 0 {
            if val == 0x01 {
                self.active_dev = 1;
                self.step = 1;
                self.rx_data = 0xFF;
                self.ack = true;
            } else {
                self.active_dev = 0;
                self.rx_data = 0xFF;
            }
        } else if self.active_dev == 1 {
            let b = self.active_low_bytes(port);
            match self.step {
                1 => {
                    if val == 0x42 {
                        self.rx_data = 0x41; // Digital pad ID
                        self.step = 2;
                        self.ack = true;
                    } else {
                        self.rx_data = 0xFF;
                        self.step = 0;
                        self.active_dev = 0;
                    }
                }
                2 => {
                    self.rx_data = 0x5A;
                    self.step = 3;
                    self.ack = true;
                }
                3 => {
                    self.rx_data = b[0];
                    self.step = 4;
                    self.ack = true;
                }
                4 => {
                    self.rx_data = b[1];
                    self.step = 0;
                    self.active_dev = 0;
                    self.ack = false;
                }
                _ => {
                    self.rx_data = 0xFF;
                    self.step = 0;
                    self.active_dev = 0;
                }
            }
        } else {
            self.rx_data = 0xFF;
        }

        if self.ack && (self.ctrl & 0x1000) != 0 {
            self.irq = true;
            return true;
        }
        false
    }
}
