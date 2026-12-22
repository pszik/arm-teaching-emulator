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

use crate::Spanned;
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
    ParseErrors { errors: Vec<String> },
    /// Returned when a label is defined twice.
    DuplicateLabel { name: String },
    /// Returned if an instruction references a label that hasn't been defined.
    UndefinedLabel { name: String },
    /// Returned when the encoder encounters an instruction form it can't encode.
    EncodingError(String),
    /// Returned when the assembled program becomes too large for the emulator's memory.
    ProgramTooLarge,
}

impl Display for AsmErr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AsmErr::UnknownMnemonic {
                mnemonic,
                suggestions,
            } => {
                if suggestions.is_empty() {
                    write!(f, "'{mnemonic}' is not a recognised instruction")
                } else {
                    write!(
                        f,
                        "'{mnemonic}' is not a recognised instruction, did you mean '{}'?",
                        suggestions[0]
                    )
                }
            }
            AsmErr::ParseErrors { errors } => {
                for err in errors {
                    writeln!(f, "{err}")?;
                }
                write!(f, "{} errors", errors.len())
            }
            AsmErr::DuplicateLabel { name } => write!(f, "label '{name}' was already defined"),
            AsmErr::UndefinedLabel { name } => write!(f, "label '{name}' has not been defined"),
            AsmErr::EncodingError(err) => write!(f, "{err}"),
            AsmErr::ProgramTooLarge => write!(f, "program is too large to fit in memory"),
        }
    }
}

impl Error for AsmErr {}
