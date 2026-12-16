//! The assembler turns an assembly file into an ARM binary suitable for loading
//! into the emulator.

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

pub mod encoder;

use crate::encoder::Encodable;
use common::{Directive, Image, ParsedItem, asm_errors::*};
use std::collections::{BTreeMap, HashMap};

pub fn assemble_program(program_text: &str, memsize: u32) -> AsmResult<Image> {
    let items = parser::parse_program(program_text)?;
    let mut image = Image {
        bytes: BTreeMap::new(),
        code: BTreeMap::new(),
        symbols: HashMap::new(),
        entry: 0,
    };
    let mut current_address = 0;

    for item in items {
        match item {
            ParsedItem::Label(lbl) => {
                image.symbols.insert(lbl, current_address);
            }
            ParsedItem::Instr(instr) => {
                let encoded_instr = instr.encode()?;
                image.code.insert(current_address, encoded_instr);
                let (addr, overflow) = current_address.overflowing_add(4);
                if overflow || addr > memsize {
                    return Err(AsmErr::ProgramTooLarge);
                }
                current_address = addr;
            }
            ParsedItem::Directive(Directive::Align) => {
                while !current_address.is_multiple_of(4) {
                    let (addr, overflow) = current_address.overflowing_add(1);
                    if overflow || addr > memsize {
                        return Err(AsmErr::ProgramTooLarge);
                    }
                    current_address = addr;
                }
            }
            ParsedItem::Directive(Directive::Defb(bytes)) => {
                let bytes_len = bytes.len();
                image.bytes.insert(current_address, bytes);
                let (addr, overflow) = current_address.overflowing_add(bytes_len as u32);
                if overflow || addr > memsize {
                    return Err(AsmErr::ProgramTooLarge);
                }
                current_address = addr;
            }
            ParsedItem::Directive(Directive::Defw(words)) => {
                let mut bytes = Vec::new();
                for w in words {
                    bytes.extend(w.to_le_bytes());
                }
                let bytes_len = bytes.len();
                image.bytes.insert(current_address, bytes);
                let (addr, overflow) = current_address.overflowing_add(bytes_len as u32);
                if overflow || addr > memsize {
                    return Err(AsmErr::ProgramTooLarge);
                }
                current_address = addr;
            }
            ParsedItem::Directive(Directive::Defs(size)) => {
                let (addr, overflow) = current_address.overflowing_add(size);
                if overflow || addr > memsize {
                    return Err(AsmErr::ProgramTooLarge);
                }
                current_address = addr;
            }
            ParsedItem::Directive(Directive::Entry) => image.entry = current_address,
            ParsedItem::Directive(Directive::Origin(addr)) => current_address = addr,
            _ => todo!(),
        }
    }

    Ok(image)
}
