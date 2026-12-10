#[derive(Debug, Clone)]
pub struct Memory<const MEMSIZE: usize> {
    pub bytes: Box<[u8; MEMSIZE]>,
}

impl<const MEMSIZE: usize> Memory<MEMSIZE> {
    pub fn new() -> Memory<MEMSIZE> {
        Memory {
            bytes: Box::new([0; MEMSIZE]),
        }
    }

    #[inline]
    pub fn read_byte(&self, addr: usize) -> u8 {
        assert!(addr < MEMSIZE, "address out of range");
        self.bytes[addr]
    }

    #[inline]
    pub fn write_byte(&mut self, addr: usize, byte: u8) {
        assert!(addr < MEMSIZE, "address out of range");
        self.bytes[addr] = byte
    }

    pub fn read_word(&self, addr: usize) -> u32 {
        assert!(addr + 3 < MEMSIZE, "address out of range");
        let b0 = self.bytes[addr] as u32;
        let b1 = (self.bytes[addr + 1] as u32) << 8;
        let b2 = (self.bytes[addr + 2] as u32) << 16;
        let b3 = (self.bytes[addr + 3] as u32) << 24;
        b0 | b1 | b2 | b3
    }

    pub fn write_word(&mut self, addr: usize, word: u32) {
        assert!(addr + 3 < MEMSIZE, "address out of range");
        self.bytes[addr] = (word & 0xff) as u8;
        self.bytes[addr + 1] = ((word & 0xff00) >> 8) as u8;
        self.bytes[addr + 2] = ((word & 0xff0000) >> 16) as u8;
        self.bytes[addr + 3] = ((word & 0xff000000) >> 24) as u8;
    }
}
