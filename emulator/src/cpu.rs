use common::Reg;

#[derive(Debug, Copy, Clone, Default)]
pub struct Flags {
    pub n: bool,
    pub z: bool,
    pub c: bool,
    pub v: bool,
}

#[derive(Debug, Copy, Clone, Default)]
pub struct Cpu {
    pub registers: [u32; 16],
    pub flags: Flags,
}

impl Cpu {
    pub fn get_reg(&self, r: Reg) -> u32 {
        self.registers[r as usize]
    }

    pub fn set_reg(&mut self, r: Reg, value: u32) {
        self.registers[r as usize] = value
    }
}
