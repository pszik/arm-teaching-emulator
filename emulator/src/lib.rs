//! This crate implements the core of the teaching emulator. It provides
//! the algorithms and data structures necessary to read an ARM32 binary file
//! and execute it.

pub mod cpu;
pub mod decoder;
mod macros;
pub mod memory;

use common::Reg;
use cpu::Cpu;
use memory::Memory;

/// An `ArmEmulator` coordinates the actions of the different components.
///
/// The constant `MEMSIZE` defines the amount of memory the emulator should use,
/// in bytes.
pub struct ArmEmulator<const MEMSIZE: usize> {
    cpu: Cpu,
    memory: Memory<MEMSIZE>,
}

impl<const MEMSIZE: usize> ArmEmulator<MEMSIZE> {
    /// Construct a new emulator.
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
