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

use std::fmt::Display;

/// A [`std::result::Result`] using [`EmuError`] as the error type.
pub type EmuResult<T> = Result<T, EmuError>;

/// Represents a specific kind of emulator error.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EmuError {
    /// Returned when attempting to address memory outside the addressable range.
    AddrOutOfRange { addr: u32, memsize: u32 },
    /// Returned when the program counter is misaligned.
    Misaligned,
    /// Returned when trying to decode a 32-bit value that does not represent a valid instruction.
    UndefinedInstr { code: u32 },
    /// Returned when decoding or executing an instruction that is deliberately not supported by the
    /// emulator.
    UnsupportedInstr { code: u32, reason: String },
    /// An internal emulator error, typically returned from locations that should be unreachable.
    Internal(String),
}

impl Display for EmuError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EmuError::AddrOutOfRange { addr, memsize } => write!(
                f,
                "address {:#08x} out of range (max address is {:#08x})",
                addr,
                memsize - 1
            ),
            EmuError::Misaligned => write!(
                f,
                "program counter must be on a word boundary when fetching an instruction"
            ),
            EmuError::UndefinedInstr { code } => {
                write!(f, "{:#08x} is not a valid instruction", code)
            }
            EmuError::UnsupportedInstr { code, reason } => {
                write!(f, "instruction {:#08x} not supported: {}", code, reason)
            }
            EmuError::Internal(msg) => write!(f, "internal error: {}", msg),
        }
    }
}
