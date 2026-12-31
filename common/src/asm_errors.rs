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

use crate::{Spanned, isa::Shift};
use std::{error::Error, fmt::Display};

/// A [std::result::Result] with [AsmErr] as the error type.
pub type AsmResult<T> = Result<T, AsmErr>;

/// A [std::result::Result] with [AsmErr] as the error type, carrying its location with it.
pub type SpannedAsmResult<T> = Result<T, Spanned<AsmErr>>;

/// Categories of error that can be raised by the assembler.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AsmErr {
    /// Returned when something is in the location of a mnemonic, but isn't.
    UnknownMnemonic {
        mnemonic: String,
        suggestions: Vec<String>,
    },
    /// A list of errors returned by the parser.
    SyntaxError { error: String },
    /// Returned when a label is defined twice.
    DuplicateLabel { name: String, previous_def: u32 },
    /// Returned if an instruction references a label that hasn't been defined.
    UndefinedLabel { name: String },
    /// Returned if an immediate operand cannot be encoded properly.
    UnencodableImmediate { imm: u32 },
    /// Returned if the program requests a shift that is too large.
    ShiftTooLarge { shift: Shift },
    /// Returned when the encoder encounters an instruction form it can't encode.
    EncodingError(String),
    /// Returned when the assembled program becomes too large for the emulator's memory.
    ProgramTooLarge,
}

pub type AsmErrors = Vec<Spanned<AsmErr>>;
