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
use clap::Parser;
use std::process::exit;

#[derive(Parser, Debug)]
struct Args {
    #[arg(short, long, default_value_t = String::from("4m"))]
    memsize: String,
    asm_file: String,
}

const KB: u32 = 1024;
const MB: u32 = 1024 * KB;
const GB: u32 = 1024 * MB;

fn parse_memsize(arg: &str) -> Option<u32> {
    if let Some(ns) = arg.strip_suffix("k") {
        let n = u32::from_str_radix(ns, 10).ok()?;
        Some(n * KB)
    } else if let Some(ns) = arg.strip_suffix("m") {
        let n = u32::from_str_radix(ns, 10).ok()?;
        Some(n * MB)
    } else if let Some(ns) = arg.strip_suffix("g") {
        let n = u32::from_str_radix(ns, 10).ok()?;
        Some(n * GB)
    } else {
        None
    }
}

fn main() -> std::io::Result<()> {
    let args = Args::parse();
    let Some(_memsize) = parse_memsize(&args.memsize) else {
        println!("'{}' is not a valid memory size", args.memsize);
        exit(1);
    };

    ratatui::run(|terminal| UnarmedApp::default().run(terminal))
}
