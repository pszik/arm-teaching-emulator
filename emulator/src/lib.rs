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

mod bits;
pub mod cpu;
pub mod decoder;
pub mod errors;
mod execute;
pub mod memory;

use common::isa::Reg;
use common::*;
use cpu::{Cpu, Flags};
use errors::*;
use memory::{Bus, Memory};

/// Execution states the emulator can be in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EmuState {
    /// Not running, execution has not started
    Halted,
    /// Executing a program
    Running,
    /// Execution paused by the user
    Paused { prev: Box<EmuState> },
    /// Execution paused while awaiting user input
    AwaitingInput { prev: Box<EmuState> },
    /// Execution paused while awaiting integer output
    AwaitingNumOutput { n: i32, prev: Box<EmuState> },
    /// Execution paused while awaiting string output
    AwaitingStrOutput { s: String, prev: Box<EmuState> },
    /// Not running, execution finished
    Terminated,
}

/// View of the current state of the emulator, for passing to the view.
pub struct Snapshot<'a> {
    pub registers: &'a [u32; 16],
    pub flags: &'a Flags,
    pub memory: &'a Memory,
    pub state: &'a EmuState,
    pub program_text: &'a Vec<String>,
    pub byte_map: &'a ByteMap,
}

/// The emulator coordinates the actions of the different components.
pub struct ArmEmulator {
    cpu: Cpu,
    memory: Memory,
    state: EmuState,
    entry_point: u32,
    program_text: Vec<String>,
    byte_map: ByteMap,
}

impl Default for ArmEmulator {
    /// Construct a new emulator with the default memory size of 4MB.
    fn default() -> Self {
        ArmEmulator {
            cpu: Cpu::default(),
            memory: Memory::default(),
            state: EmuState::Halted,
            entry_point: 0,
            program_text: Vec::new(),
            byte_map: ByteMap::default(),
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
            entry_point: 0,
            program_text: Vec::new(),
            byte_map: ByteMap::default(),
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
            program_text: &self.program_text,
            byte_map: &self.byte_map,
        }
    }

    /// Load the provided image into memory, ready to run.
    pub fn load<'src>(&mut self, program: ProgramData<'src>) -> EmuResult<()> {
        self.entry_point = program.image.entry;
        self.reset();
        self.memory.reset();

        for (mut addr, bytes) in program.image.bytes {
            for b in bytes {
                self.memory.write_byte(addr, b)?;
                addr += 1;
            }
        }

        for (addr, word) in program.image.code {
            self.memory.write_word(addr, word)?;
        }

        self.program_text = program.program_text.lines().map(String::from).collect();
        self.byte_map = program.byte_map;

        Ok(())
    }

    /// Reset the state of the emulator: zero the registers and flags, and rewind PC
    /// to the previously set entry point.
    pub fn reset(&mut self) {
        self.cpu.registers.fill(0);
        self.cpu.registers[13] = (self.memory.memsize() - 1) & !3; // ensures SP begins at a word boundary
        self.cpu.flags.n = false;
        self.cpu.flags.z = false;
        self.cpu.flags.c = false;
        self.cpu.flags.v = false;
        self.cpu.set_reg(Reg::pc, self.entry_point);
        self.state = EmuState::Halted;
    }

    /// If this emulator is [Halted](EmuState::Halted), start it running.
    pub fn start(&mut self) {
        if self.state == EmuState::Halted {
            self.state = EmuState::Running;
        }
    }

    /// Set the emulator's state to [Paused](EmuState::Paused).
    pub fn pause(&mut self) {
        if self.state != EmuState::Halted && self.state != EmuState::Terminated {
            self.state = EmuState::Paused {
                prev: Box::new(self.state.clone()),
            };
        }
    }

    /// If this emulator is paused or awaiting IO, set its state to [Running](EmuState::Running).
    pub fn resume(&mut self) {
        match &self.state {
            EmuState::Paused { prev }
            | EmuState::AwaitingInput { prev }
            | EmuState::AwaitingNumOutput { n: _, prev }
            | EmuState::AwaitingStrOutput { s: _, prev } => self.state = *prev.clone(),
            _ => (),
        }
    }

    /// Immediately temrinate the running program.
    pub fn halt(&mut self) {
        self.state = EmuState::Terminated;
    }

    /// If this emulator is [awaiting input](EmuState::AwaitingInput), write the given value into R0 and
    /// set the state to [Running](EmuState::Running);
    pub fn provide_input(&mut self, c: char) {
        if let EmuState::AwaitingInput { prev } = &self.state {
            self.cpu.set_reg(Reg::r0, c as u32);
            self.state = *prev.clone();
        }
    }

    /// Runs a single fetch-decode-execute cycle.
    ///
    /// Emulator can only be stepped if it is in the [Running](EmuState::Running) state.
    pub fn step(&mut self) -> EmuResult<&EmuState> {
        if !(matches!(self.state, EmuState::Running)
            || matches!(self.state, EmuState::Paused { prev: _ }))
        {
            return Ok(&self.state);
        }

        // fetch
        let addr = self.cpu.get_reg(Reg::pc, 0);
        if !addr.is_multiple_of(4) {
            return Err(errors::EmuError::Misaligned { addr, align: 4 });
        }
        let code = self.memory.read_word(addr)?;
        // decode
        let instr = decoder::decode(code)?;
        self.cpu.add_reg(Reg::pc, 4);
        // execute
        match self.execute(instr) {
            Err(e) => {
                self.cpu.sub_reg(Reg::pc, 4);
                Err(e)
            }
            Ok(state) => {
                self.state = state.clone();
                Ok(&self.state)
            }
        }
    }

    /// Run the emulator until the program needs to wait for input, or the program terminates.
    pub fn run(&mut self) -> EmuResult<()> {
        while let EmuState::Running = self.state {
            self.step()?;
        }
        Ok(())
    }
}
