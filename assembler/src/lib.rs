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
use std::collections::{BTreeMap, HashMap, HashSet};

struct LayoutData {
    symbols: HashMap<String, u32>,
    items: BTreeMap<u32, Vec<ParsedItem>>,
}

fn compute_layout(parsed_items: Vec<ParsedItem>, memsize: u32) -> AsmResult<LayoutData> {
    let mut symbols = HashMap::new();
    let mut items = Vec::new();

    let mut current_address: u32 = 0;
    let mut overflow: bool;
    for item in parsed_items {
        items.push((current_address, item.clone()));
        match item {
            ParsedItem::Label(lbl) => {
                if symbols.contains_key(&lbl) {
                    return Err(AsmErr::DuplicateLabel { name: lbl });
                }
                symbols.insert(lbl, current_address);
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

    let addrs: HashSet<u32> = HashSet::from_iter(items.iter().map(|(addr, _)| *addr));
    let mut item_map = BTreeMap::new();
    for addr in addrs {
        let addr_items = items
            .iter()
            .filter(|(addr1, _)| addr == *addr1)
            .map(|(_, item)| item.clone())
            .collect();
        item_map.insert(addr, addr_items);
    }
    Ok(LayoutData {
        symbols,
        items: item_map,
    })
}

fn replace_label(symbols: &HashMap<String, u32>, addr: u32, instr: &Instr) -> AsmResult<Instr> {
    let op = match &instr.op {
        Op::Mem {
            op,
            rd,
            addr: Address::Label(lbl),
        } => {
            let Some(label_addr) = symbols.get(lbl) else {
                return Err(AsmErr::UndefinedLabel { name: lbl.clone() });
            };
            let pc = addr.wrapping_add(8);
            let offset = pc.abs_diff(*label_addr);
            let add = *label_addr >= pc;
            Op::Mem {
                op: *op,
                rd: *rd,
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
            let Some(label_addr) = symbols.get(lbl) else {
                return Err(AsmErr::UndefinedLabel { name: lbl.clone() });
            };
            let offset = addr as i32 - *label_addr as i32;
            Op::Branch {
                link: *link,
                target: BranchTarget::Offset(offset),
            }
        }
        _ => instr.op.clone(),
    };
    Ok(Instr { cc: instr.cc, op })
}

fn replace_labels(
    symbols: &HashMap<String, u32>,
    addr: u32,
    items: &[ParsedItem],
) -> AsmResult<Vec<ParsedItem>> {
    let mut new_items = Vec::new();
    for item in items {
        if let ParsedItem::Instr(instr) = item {
            let replaced_item = replace_label(symbols, addr, instr)?;
            new_items.push(ParsedItem::Instr(replaced_item));
        } else {
            new_items.push(item.clone());
        }
    }

    Ok(new_items)
}

fn produce_code(layout: LayoutData) -> AsmResult<Image> {
    // replace labels with computed addresses
    let (new_items, errors): (Vec<_>, Vec<_>) = layout
        .items
        .clone()
        .into_iter()
        .map(|(addr, items)| {
            let new_items = replace_labels(&layout.symbols, addr, &items[..])?;
            Ok((addr, new_items))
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
        let (addr, items) = addr_item.unwrap();
        for item in items {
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
    }

    Ok(image)
}

pub fn assemble_program(program_text: &str, memsize: u32) -> AsmResult<Image> {
    let items = parser::parse_program(program_text)?;
    let layout = compute_layout(items, memsize)?;
    produce_code(layout)
}
