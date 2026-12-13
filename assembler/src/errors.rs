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

/// A [std::result::Result] with [AsmErr] as the error type.
pub type AsmResult<T> = Result<T, AsmErr>;

/// Categories of error that can be raised by the assembler.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AsmErr {
    /// Returned when something is in the location of a mnemonic, but isn't.
    UnknownMnemonic {
        mnemonic: String,
        suggestions: Vec<String>,
    },
}
