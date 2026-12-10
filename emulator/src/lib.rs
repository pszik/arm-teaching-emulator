pub mod cpu;
pub mod memory;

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
}
