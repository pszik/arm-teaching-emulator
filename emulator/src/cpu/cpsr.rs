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

use std::ops::Deref;

#[derive(Debug, Copy, Clone)]
pub struct CPSR {
    value: u32,
}

impl Deref for CPSR {
    type Target = u32;
    fn deref(&self) -> &Self::Target {
        &self.value
    }
}

#[derive(Debug, Copy, Clone)]
pub enum OpState {
    ARM,
    THUMB,
}

#[derive(Debug, Copy, Clone)]
pub enum OpMode {
    User,
    FIQ,
    IRQ,
    Supervisor,
    Abort,
    Undefined,
    System,
}

impl From<OpMode> for u32 {
    fn from(value: OpMode) -> Self {
        match value {
            OpMode::User => 0b10000,
            OpMode::FIQ => 0b10001,
            OpMode::IRQ => 0b10010,
            OpMode::Supervisor => 0b10011,
            OpMode::Abort => 0b10111,
            OpMode::Undefined => 0b11011,
            OpMode::System => 0b11111,
        }
    }
}

const N: u32 = 0x80000000;
const Z: u32 = 0x40000000;
const C: u32 = 0x20000000;
const V: u32 = 0x10000000;
const I: u32 = 0x00000080;
const F: u32 = 0x00000040;
const T: u32 = 0x00000020;
const M4: u32 = 0x00000010;
const M3: u32 = 0x00000008;
const M2: u32 = 0x00000004;
const M1: u32 = 0x00000002;
const M0: u32 = 0x00000001;
const MODE: u32 = M4 | M3 | M2 | M1 | M0;

impl Default for CPSR {
    /// Default state of the CPSR is in ARM state and User mode.
    fn default() -> Self {
        CPSR::new()
    }
}

impl CPSR {
    pub fn new() -> CPSR {
        CPSR { value: 0x00000010 }
    }

    pub fn reset(&mut self) {
        self.value = 0x00000010;
    }

    #[inline]
    pub fn n(&self) -> bool {
        self.value & N != 0
    }

    #[inline]
    pub fn z(&self) -> bool {
        self.value & Z != 0
    }

    #[inline]
    pub fn c(&self) -> bool {
        self.value & C != 0
    }

    #[inline]
    pub fn v(&self) -> bool {
        self.value & V != 0
    }

    #[inline]
    pub fn set_n(&mut self, n: bool) {
        if n { self.value |= N } else { self.value &= !N }
    }

    #[inline]
    pub fn set_z(&mut self, z: bool) {
        if z { self.value |= Z } else { self.value &= !Z }
    }

    #[inline]
    pub fn set_c(&mut self, c: bool) {
        if c { self.value |= C } else { self.value &= !C }
    }

    #[inline]
    pub fn set_v(&mut self, v: bool) {
        if v { self.value |= V } else { self.value &= !V }
    }

    #[inline]
    pub fn irq_disabled(&self) -> bool {
        self.value & I != 0
    }

    #[inline]
    pub fn fiq_disabled(&self) -> bool {
        self.value & F != 0
    }

    #[inline]
    pub fn disable_irq(&mut self, disable: bool) {
        if disable {
            self.value |= I
        } else {
            self.value &= !I
        }
    }

    #[inline]
    pub fn disable_fiq(&mut self, disable: bool) {
        if disable {
            self.value |= F
        } else {
            self.value &= !F
        }
    }

    #[inline]
    pub fn operating_state(&self) -> OpState {
        if self.value & T == 0 {
            OpState::ARM
        } else {
            OpState::THUMB
        }
    }

    #[inline]
    pub fn set_state(&mut self, thumb: bool) {
        if thumb {
            self.value |= T
        } else {
            self.value &= !T
        }
    }

    #[inline]
    pub fn operating_mode(&self) -> OpMode {
        match self.value & MODE {
            0b10000 => OpMode::User,
            0b10001 => OpMode::FIQ,
            0b10010 => OpMode::IRQ,
            0b10011 => OpMode::Supervisor,
            0b10111 => OpMode::Abort,
            0b11011 => OpMode::Undefined,
            0b11111 => OpMode::System,
            _ => panic!("CPSR mode bits in illegal state"),
        }
    }

    #[inline]
    pub fn set_mode(&mut self, mode: OpMode) {
        self.value &= !MODE;
        self.value |= u32::from(mode);
    }
}
