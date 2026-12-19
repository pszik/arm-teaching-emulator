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

use std::{error::Error, fmt::Display};

/// A [`std::result::Result`] using [`EmuError`] as the error type.
pub type EmuResult<T> = Result<T, EmuError>;

/// Represents a specific kind of emulator error.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EmuError {
    /// Returned when attempting to address memory outside the addressable range.
    AddrOutOfRange { addr: u32, memsize: u32 },
    /// Returned when the program counter is misaligned.
    Misaligned { addr: u32, align: u8 },
    /// Returned when trying to decode a 32-bit value that does not represent a valid instruction.
    UndefinedInstr { code: u32 },
    /// Returned when decoding or executing an instruction that is deliberately not supported by the
    /// emulator.
    UnsupportedInstr { code: u32, reason: String },
    /// Returned when an instruction has a set of parameters that the manual forbids.
    InvalidParams { reason: String },
    /// Returned when SWI is used with an unrecognised number.
    InvalidSwi { code: u32 },
    /// An internal emulator error, typically returned from locations that should be unreachable.
    Internal(String),
}

impl Display for EmuError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "error: ")?;
        match self {
            EmuError::AddrOutOfRange {
                addr: _,
                memsize: 0,
            } => {
                write!(f, "memory has size 0, no valid addresses")
            }
            EmuError::AddrOutOfRange { addr, memsize } => write!(
                f,
                "address {addr:#010x} out of range (max address is {:#010x})",
                memsize - 1
            ),
            EmuError::Misaligned { addr, align } => {
                write!(f, "address {addr:#010x} was not on a {align}-byte boundary")
            }
            EmuError::UndefinedInstr { code } => {
                write!(f, "{code:#010x} is not a valid instruction")
            }
            EmuError::UnsupportedInstr { code, reason } => {
                write!(f, "instruction {code:#010x} not supported: {reason}")
            }
            EmuError::InvalidParams { reason } => write!(f, "{reason}"),
            EmuError::InvalidSwi { code } => write!(f, "{code} is not a valid SWI code"),
            EmuError::Internal(msg) => write!(f, "internal error: {msg}"),
        }
    }
}

impl Error for EmuError {}
