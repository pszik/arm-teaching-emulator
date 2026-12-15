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

use crate::{cpu::Flags, errors::*};
use common::*;
use cpu::Cpu;
use memory::Memory;

/// Execution states the emulator can be in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EmuState {
    /// Not running, execution has not started
    Halted,
    /// Executing a program
    Running,
    /// Execution paused by the user
    Paused,
    /// Execution paused while awaiting user input
    AwaitingInput,
    /// Execution paused while awaiting integer output
    AwaitingNumOutput(i32),
    /// Execution paused while awaiting string output
    AwaitingStrOutput(String),
    /// Not running, execution finished
    Terminated,
}

/// View of the current state of the emulator, for passing to the view.
pub struct Snapshot<'a> {
    pub registers: &'a [u32; 16],
    pub flags: &'a Flags,
    pub memory: &'a Memory,
    pub state: &'a EmuState,
}

/// The emulator coordinates the actions of the different components.
pub struct ArmEmulator {
    cpu: Cpu,
    memory: Memory,
    state: EmuState,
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
    /// Construct a new emulator with the given memory size.
    ///
    /// The emulator begins in the [Halted](EmuState::Halted) state.
    pub fn new(memsize: u32) -> ArmEmulator {
        ArmEmulator {
            cpu: Cpu::default(),
            memory: Memory::new(memsize),
            state: EmuState::Halted,
        }
    }

    /// Returns the current state of the emulator.
    pub fn state(&self) -> &EmuState {
        &self.state
    }

    /// Returns a snapshot of the current emulator state.
    pub fn snapshot(&self) -> Snapshot<'_> {
        Snapshot {
            registers: &self.cpu.registers,
            flags: &self.cpu.flags,
            memory: &self.memory,
            state: &self.state,
        }
    }

    /// Load the provided image into memory, ready to run.
    pub fn load(&mut self, img: Image) -> EmuResult<()> {
        self.cpu.registers.fill(0);
        self.cpu.flags.n = false;
        self.cpu.flags.z = false;
        self.cpu.flags.c = false;
        self.cpu.flags.v = false;

        self.memory.bytes.fill(0);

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
        self.state = EmuState::Halted;

        Ok(())
    }

    /// Runs a single fetch-decode-execute cycle.
    ///
    /// Emulator can only be stepped if it is in the [Running](EmuState::Running) state.
    pub fn step(&mut self) -> EmuResult<EmuState> {
        if self.state != EmuState::Running {
            return Ok(self.state.clone());
        }

        // fetch
        let addr = self.cpu.get_reg(Reg::pc);
        if !addr.is_multiple_of(4) {
            return Err(errors::EmuError::Misaligned { addr, align: 4 });
        }
        let code = self.memory.read_word(addr)?;
        // decode
        let instr = decoder::decode(code)?;
        self.cpu.set_reg(Reg::pc, self.cpu.get_reg(Reg::pc) + 4);
        // execute
        self.state = self.execute(instr)?;
        Ok(self.state.clone())
    }
}
