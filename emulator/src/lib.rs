pub mod cpu;
pub mod decoder;
pub mod memory;

use common::Reg;
use cpu::Cpu;
use memory::Memory;

pub struct ArmEmulator<const MEMSIZE: usize> {
    cpu: Cpu,
    memory: Memory<MEMSIZE>,
}

impl<const MEMSIZE: usize> ArmEmulator<MEMSIZE> {
    pub fn new() -> ArmEmulator<MEMSIZE> {
        ArmEmulator {
            cpu: Cpu::default(),
            memory: Memory::new(),
        }
    }

    fn fetch(&self) -> u32 {
        let addr = self.cpu.get_reg(Reg::pc);
        assert!(addr % 4 == 0, "program counter in invalid state");
        self.memory.read_word(addr as usize)
    }

    pub fn cycle(&mut self) -> Option<()> {
        let code = self.fetch();
        let instr = decoder::decode(code)?;
        self.cpu.execute(instr);
        Some(())
    }
}
