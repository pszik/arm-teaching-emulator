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

mod app;

use app::UnarmedApp;
use ariadne::{Label, Report, ReportKind, Source};
use clap::Parser;
use common::{Spanned, asm_errors::*, isa::Shift};
use emulator::ArmEmulator;
use regex::Regex;
use std::{io::ErrorKind, process::exit};

#[derive(Parser, Debug)]
struct Args {
    /// Amount of memory to allocate (e.g. 10k = 10kB, 1G = 1GB).
    ///
    /// The maximum addressable memory in 32 bits is 4GB, so the requested memory
    /// is capped at this value.
    #[arg(short, long, default_value_t = String::from("4M"))]
    memsize: String,

    /// Approximate clock speed of the emulated CPU (e.g. 100Hz, 1kHz, 5MHz).
    #[arg(short, long, default_value_t = String::from("33MHz"))]
    clock_speed: String,

    /// If set, assemble the source file but don't run the emulator.
    #[arg(long)]
    check: bool,

    /// Path of assembly file to run.
    asm_file: String,
}

const KB: u32 = 1024;
const MB: u32 = 1024 * KB;
const GB: u32 = 1024 * MB;

fn parse_memsize(arg: &str) -> Option<u32> {
    let pattern = Regex::new(r"(\d+)([kMG])").ok()?;
    let groups = pattern.captures(arg)?;

    let size = groups.get(1)?.as_str().parse::<u32>().ok()?;
    if size == 0 {
        return None;
    }

    let unit = match groups.get(2)?.as_str() {
        "k" => KB,
        "M" => MB,
        "G" => GB,
        _ => unreachable!(),
    };

    let (memsize, carry) = size.carrying_mul(unit, 0);
    if carry == 0 {
        Some(memsize)
    } else {
        Some(u32::MAX)
    }
}

#[cfg(test)]
mod parse_memsize_tests {
    use super::*;
    use rstest::*;

    #[rstest]
    #[case("1k", 1024)]
    #[case("1M", 1_048_576)]
    #[case("1G", 1_073_741_824)]
    fn test_parse_memsize(#[case] input: &str, #[case] expected: u32) {
        let actual = parse_memsize(input).expect("parse should succeed");
        assert_eq!(expected, actual);
    }

    #[rstest]
    #[case("")]
    #[case("0k")]
    #[case("0m")]
    #[case("0g")]
    fn test_parse_memsize_failures(#[case] input: &str) {
        assert!(parse_memsize(input).is_none());
    }
}

fn parse_clock_speed(arg: &str) -> Option<u64> {
    let pattern = Regex::new(r"(\d+)([kM]?)Hz").ok()?;
    let groups = pattern.captures(arg)?;

    let n = groups.get(1)?.as_str().parse::<u64>().ok()?;
    if n == 0 {
        return None;
    }

    let magnitute = match groups.get(2)?.as_str() {
        "" => 1,
        "k" => 1000,
        "M" => 1000000,
        _ => unreachable!(),
    };

    let f = n * magnitute;
    Some(1_000_000_000u64 / f)
}

#[cfg(test)]
mod parse_clock_speed_tests {
    use super::*;
    use rstest::*;

    #[rstest]
    #[case("1500Hz", 666_666)]
    #[case("5kHz", 200_000)]
    #[case("33MHz", 30)]
    fn test_parse_clock_speed(#[case] input: &str, #[case] expected: u64) {
        let actual = parse_clock_speed(input);
        assert_eq!(Some(expected), actual);
    }
}

fn main() -> std::io::Result<()> {
    let args = Args::parse();

    let Some(memsize) = parse_memsize(&args.memsize) else {
        println!("'{}' is not a valid memory size", args.memsize);
        exit(1);
    };

    let Some(clock_speed) = parse_clock_speed(&args.clock_speed) else {
        println!("'{}' is not a valid clock speed", args.clock_speed);
        exit(1);
    };

    let program_text = std::fs::read_to_string(&args.asm_file)?;
    let program_data = match assembler::assemble_program(&program_text, memsize) {
        Ok(program_data) => program_data,
        Err(errors) => {
            for error in errors {
                report_error(&args.asm_file, &program_text, error)?;
            }
            exit(1);
        }
    };

    if args.check {
        return Ok(());
    }

    let mut emulator = ArmEmulator::new(memsize);
    if let Err(e) = emulator.load(program_data) {
        println!("{e}");
        exit(1);
    }

    ratatui::run(|terminal| UnarmedApp::new(emulator, clock_speed).run(terminal))
}

fn report_error(filename: &str, program_text: &str, error: Spanned<AsmErr>) -> std::io::Result<()> {
    let span = error.span.0..error.span.1;
    let mut report = Report::build(ReportKind::Error, (filename, span.clone()));
    match error.inner {
        AsmErr::UnknownMnemonic {
            mnemonic,
            suggestions,
        } => {
            report = report.with_message(format!("'{mnemonic}' is not a recognised mnemonic"));
            if !suggestions.is_empty() {
                report = report.with_help(format!("Did you mean '{}'?", suggestions[0]));
            }
        }
        AsmErr::DuplicateLabel { name, previous_def } => {
            let Some((_, line, _)) = Source::from(filename).get_byte_line(previous_def as usize)
            else {
                return Err(std::io::Error::new(
                    ErrorKind::InvalidData,
                    "could not read line number",
                ));
            };
            report = report
                .with_message(format!("Label '{name}' was already defined"))
                .with_label(Label::new((filename, span)))
                .with_note(format!("Previous definition on line {line}"))
        }
        AsmErr::UndefinedLabel { name } => {
            report = report
                .with_message(format!("Undefined label '{name}'"))
                .with_label(Label::new((filename, span)))
        }
        AsmErr::ProgramTooLarge => {
            report = report.with_message("Assembled program would be too large to fit in memory")
        }
        AsmErr::SyntaxError { error: error_txt } => {
            report = report.with_message("Syntax error");
            report = report.with_label(Label::new((filename, span)).with_message(error_txt));
        }
        AsmErr::UnencodableImmediate { imm } => {
            report = report
                .with_message(format!("Unencodable immediate value {imm}"))
                .with_label(Label::new((filename, span)))
                .with_help(format!("Replace with LDR Rd, ={imm}"));
        }
        AsmErr::ShiftTooLarge { shift } => {
            let max_size = match shift {
                Shift::lsl(_) => 31,
                Shift::lsr(_) => 32,
                Shift::asr(_) => 32,
                Shift::ror(_) => 31,
                Shift::rrx => 0,
            };
            report = report.with_message("Shift size too large").with_label(
                Label::new((filename, span)).with_message(format!("max shift size is {max_size}")),
            );
        }
        AsmErr::EncodingError(txt) => {
            report = report.with_message("Encoding error");
            report = report.with_note(txt);
        }
    }

    report
        .finish()
        .eprint((filename, Source::from(program_text)))
}
