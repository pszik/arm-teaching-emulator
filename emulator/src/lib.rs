//! This crate implements the core of the teaching emulator. It provides
//! the algorithms and data structures necessary to read an ARM32 binary file
//! and execute it.

// This file is part of arm-teaching-emulator.
//
// arm-teaching-emulator is free software: you can redistribute it and/or modify it under the terms
// of the GNU General Public License as published by the Free Software Foundation,
// either version 3 of the License, or (at your option) any later version.
//
// arm-teaching-emulator is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY;
// without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR
// PURPOSE. See the GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License along with arm-teaching-emulator.
// If not, see <https://www.gnu.org/licenses/>.

pub mod cpu;
pub mod decoder;
pub mod errors;
mod execute;
pub mod memory;

use crate::errors::*;
use common::*;
use cpu::Cpu;
use memory::Memory;

#[derive(Debug, Clone)]
pub enum EmuState {
    Halted,
    Running,
    Paused,
    AwaitingInput,
    AwaitingNumOutput(u32),
    AwaitingStrOutput(String),
    Terminated,
}

/// The emulator coordinates the actions of the different components.
pub struct ArmEmulator {
    cpu: Cpu,
    memory: Memory,
    pub state: EmuState,
}

impl Default for ArmEmulator {
    fn default() -> Self {
        ArmEmulator {
            cpu: Cpu::default(),
            memory: Memory::default(),
            state: EmuState::Halted,
        }
    }
}

impl ArmEmulator {
    /// Construct a new emulator.
    pub fn new(memsize: u32) -> ArmEmulator {
        ArmEmulator {
            cpu: Cpu::default(),
            memory: Memory::new(memsize),
            state: EmuState::Halted,
        }
    }

    /// Load the provided image into memory, ready to run.
    pub fn load(&mut self, img: Image) -> EmuResult<()> {
        for (mut addr, bytes) in img.bytes {
            for b in bytes {
                self.memory.write_byte(addr, b)?;
                addr += 1;
            }
        }

        for (addr, word) in img.code {
            self.memory.write_word(addr, word)?;
        }

        self.cpu.set_reg(Reg::pc, img.entry);

        Ok(())
    }

    /// Runs a single fetch-decode-execute cycle.
    pub fn step(&mut self) -> EmuResult<EmuState> {
        // fetch
        let addr = self.cpu.get_reg(Reg::pc);
        if !addr.is_multiple_of(4) {
            return Err(errors::EmuError::Misaligned { addr, align: 4 });
        }
        let code = self.memory.read_word(addr)?;
        self.cpu.set_reg(Reg::pc, self.cpu.get_reg(Reg::pc) + 4);
        // decode
        let instr = decoder::decode(code)?;
        // execute
        self.state = self.execute(instr)?;
        Ok(self.state.clone())
    }
}
