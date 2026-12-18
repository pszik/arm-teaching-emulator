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
use common::{asm_errors::*, *};
use std::collections::{BTreeMap, HashMap};

struct LayoutData {
    symbols: HashMap<String, u32>,
    items: BTreeMap<u32, ParsedItem>,
}

fn compute_layout(items: Vec<ParsedItem>, memsize: u32) -> AsmResult<LayoutData> {
    let mut layout_data = LayoutData {
        symbols: HashMap::new(),
        items: BTreeMap::new(),
    };

    let mut current_address = 0;
    let mut overflow: bool;
    for item in items {
        layout_data.items.insert(current_address, item.clone());
        match item {
            ParsedItem::Label(lbl) => {
                if layout_data.symbols.contains_key(&lbl) {
                    return Err(AsmErr::DuplicateLabel { name: lbl });
                }
                layout_data.symbols.insert(lbl, current_address);
            }
            ParsedItem::Instr(_) => {
                (current_address, overflow) = current_address.overflowing_add(4);
                if overflow || current_address > memsize {
                    return Err(AsmErr::ProgramTooLarge);
                }
            }
            ParsedItem::Directive(Directive::Defb(bytes)) => {
                (current_address, overflow) = current_address.overflowing_add(bytes.len() as u32);
                if overflow || current_address > memsize {
                    return Err(AsmErr::ProgramTooLarge);
                }
            }
            ParsedItem::Directive(Directive::Defw(words)) => {
                (current_address, overflow) =
                    current_address.overflowing_add((words.len() * 4) as u32);
                if overflow || current_address > memsize {
                    return Err(AsmErr::ProgramTooLarge);
                }
            }
            ParsedItem::Directive(Directive::Defs(n)) => {
                (current_address, overflow) = current_address.overflowing_add(n);
                if overflow || current_address > memsize {
                    return Err(AsmErr::ProgramTooLarge);
                }
            }
            ParsedItem::Directive(Directive::Origin(addr)) => {
                current_address = addr;
                if current_address > memsize {
                    return Err(AsmErr::ProgramTooLarge);
                }
            }
            ParsedItem::Directive(Directive::Align) => {
                while !current_address.is_multiple_of(4) {
                    (current_address, overflow) = current_address.overflowing_add(1);
                    if overflow || current_address > memsize {
                        return Err(AsmErr::ProgramTooLarge);
                    }
                }
            }
            _ => (),
        }
    }

    Ok(layout_data)
}

fn replace_label(symbols: &HashMap<String, u32>, addr: u32, instr: Instr) -> AsmResult<Instr> {
    let op = match instr.op {
        Op::Mem {
            op,
            rd,
            addr: Address::Label(lbl),
        } => {
            let Some(label_addr) = symbols.get(&lbl) else {
                return Err(AsmErr::UndefinedLabel { name: lbl });
            };
            let offset = (addr as i32 - *label_addr as i32).unsigned_abs();
            let add = *label_addr >= addr;
            Op::Mem {
                op,
                rd,
                addr: Address::Imm {
                    rn: Reg::pc,
                    offset: Operand::Imm(offset),
                    add,
                },
            }
        }
        Op::Branch {
            link,
            target: BranchTarget::Label(lbl),
        } => {
            let Some(label_addr) = symbols.get(&lbl) else {
                return Err(AsmErr::UndefinedLabel { name: lbl });
            };
            let offset = addr as i32 - *label_addr as i32;
            Op::Branch {
                link,
                target: BranchTarget::Offset(offset),
            }
        }
        _ => instr.op,
    };
    Ok(Instr { cc: instr.cc, op })
}

fn produce_code(layout: LayoutData) -> AsmResult<Image> {
    // replace labels with computed addresses
    let (new_items, errors): (Vec<_>, Vec<_>) = layout
        .items
        .clone()
        .into_iter()
        .map(|(addr, item)| {
            if let ParsedItem::Instr(instr) = item {
                let new_instr = replace_label(&layout.symbols, addr, instr)?;
                Ok((addr, ParsedItem::Instr(new_instr)))
            } else {
                Ok((addr, item))
            }
        })
        .partition(|x| x.is_ok());

    if !errors.is_empty() {
        return Err(errors[0].clone().unwrap_err());
    }

    let mut image = Image {
        bytes: BTreeMap::new(),
        code: BTreeMap::new(),
        symbols: layout.symbols,
        entry: 0,
    };

    for addr_item in new_items {
        let (addr, item) = addr_item.unwrap();
        match item {
            ParsedItem::Instr(instr) => {
                image.code.insert(addr, instr.encode()?);
            }
            ParsedItem::Directive(Directive::Defb(bytes)) => {
                image.bytes.insert(addr, bytes);
            }
            ParsedItem::Directive(Directive::Defw(words)) => {
                let mut bytes = Vec::new();
                for word in words {
                    bytes.extend(word.to_le_bytes());
                }
                image.bytes.insert(addr, bytes);
            }
            ParsedItem::Directive(Directive::Entry) => {
                image.entry = addr;
            }
            _ => (),
        }
    }

    Ok(image)
}

pub fn assemble_program(program_text: &str, memsize: u32) -> AsmResult<Image> {
    let items = parser::parse_program(program_text)?;
    let layout = compute_layout(items, memsize)?;
    produce_code(layout)
}
