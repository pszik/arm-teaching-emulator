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
mod app2;
mod widgets;

use app::UnarmedApp;
use clap::Parser;
use emulator::ArmEmulator;
use std::process::exit;

#[derive(Parser, Debug)]
struct Args {
    /// Amount of memory to allocate (e.g. 10k = 10KB, 1g = 1GB).
    ///
    /// Specified as a number of digits followed by k for KB, m for MB, or g for GB:
    ///
    ///   - 20k would allocate 20KB
    ///   - 10m would allocate 10MB
    ///   - 1g would allocate 1GB
    ///
    /// The maximum addressable memory in 32 bits is 4GB, so the requested memory
    /// is capped at this value.
    #[arg(short, long, default_value_t = String::from("4m"))]
    memsize: String,
    /// If set, assemble the source file but don't run the emulator
    #[arg(long)]
    check: bool,
    /// Path of assembly file to run
    asm_file: String,
}

const KB: u32 = 1024;
const MB: u32 = 1024 * KB;
const GB: u32 = 1024 * MB;

fn parse_memsize(arg: &str) -> Option<u32> {
    if arg.is_empty() {
        return None;
    }

    let digits = arg.get(..arg.len() - 1)?.parse::<u32>().ok()?;
    if digits == 0 {
        return None;
    }

    let suffix = match arg.get(arg.len() - 1..)? {
        "k" | "K" => KB,
        "m" | "M" => MB,
        "g" | "G" => GB,
        _ => {
            return None;
        }
    };

    let (size, carry) = digits.carrying_mul(suffix, 0);
    if carry == 0 {
        Some(size)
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
    #[case("1m", 1_048_576)]
    #[case("1g", 1_073_741_824)]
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

fn main() -> std::io::Result<()> {
    let args = Args::parse();

    let Some(memsize) = parse_memsize(&args.memsize) else {
        println!("'{}' is not a valid memory size", args.memsize);
        exit(1);
    };

    let program_text = std::fs::read_to_string(args.asm_file)?;
    let program_data = match assembler::assemble_program(&program_text, memsize) {
        Ok(program_data) => program_data,
        Err(es) => {
            println!("There were assembly errors:");
            println!();
            es.iter().for_each(|e| {
                println!("{e}");
            });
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

    ratatui::run(|terminal| app2::UnarmedApp::new(emulator).run(terminal))
}
