//! The CPU tracks the current state of the emulator's registers and flags.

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

pub mod alu;
pub mod shifter;

use common::Reg;

/// Container for CPU flag values.
#[derive(Debug, Copy, Clone, Default)]
pub struct Flags {
    /// Negative flag
    pub n: bool,
    /// Zero flag
    pub z: bool,
    /// Carry flag
    pub c: bool,
    /// Overflow flag
    pub v: bool,
}

/// The CPU manages the state of the processor.
#[derive(Debug, Copy, Clone, Default)]
pub struct Cpu {
    pub registers: [u32; 16],
    pub flags: Flags,
}

impl Cpu {
    /// Returns the current value of the specified register.
    ///
    /// If the register is [Reg::r15], the specified offset is added to simulate the prefetch
    /// behaviour of a real CPU.
    #[inline]
    pub fn get_reg(&self, r: Reg, r15_offset: u32) -> u32 {
        if r == Reg::r15 {
            self.registers[r as usize].wrapping_add(r15_offset)
        } else {
            self.registers[r as usize]
        }
    }

    /// Sets the value of the specified register.
    #[inline]
    pub fn set_reg(&mut self, r: Reg, value: u32) {
        self.registers[r as usize] = value
    }

    /// Adds the given value to the specified register.
    #[inline]
    pub fn add_reg(&mut self, r: Reg, value: u32) {
        self.registers[r as usize] = self.registers[r as usize].overflowing_add(value).0;
    }

    /// Subtracts the given value from the specified register.
    #[inline]
    pub fn sub_reg(&mut self, r: Reg, value: u32) {
        self.registers[r as usize] = self.registers[r as usize].overflowing_sub(value).0;
    }
}
