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
mod encoder_tests;

use crate::encoder::Encodable;
use common::{asm_errors::*, ast::*, isa::*, *};
use parser::ParseResult;
use std::collections::{BTreeMap, HashMap};

struct LayoutData {
    symbols: HashMap<String, u32>,
    items: BTreeMap<u32, Vec<Spanned<ParsedItem>>>,
    byte_map: ByteMap,
}

#[inline]
fn advance_address(current_address: u32, step: u32, memsize: u32) -> SpannedAsmResult<u32> {
    let (addr, overflow) = current_address.overflowing_add(step);
    if overflow || addr > memsize {
        return Err(Spanned {
            span: (0, 0),
            inner: AsmErr::ProgramTooLarge,
        });
    }
    Ok(addr)
}

fn compute_layout(
    parsed_items: Vec<Spanned<ParsedItem>>,
    memsize: u32,
    line_index: &LineIndex,
) -> Result<LayoutData, AsmErrors> {
    let mut symbols = HashMap::new();
    let mut items = Vec::new();

    let mut current_address: u32 = 0;
    for item in parsed_items {
        items.push((current_address, item.clone()));
        match item.inner {
            ParsedItem::Label(lbl) => {
                if symbols.contains_key(&lbl) {
                    let prev_char_index = items
                        .iter()
                        .find_map(|(_, item)| match &item.inner {
                            ParsedItem::Label(lbl1) if lbl == *lbl1 => Some(item.span.0 as u32),
                            _ => None,
                        })
                        .expect("previous definition must exist");
                    let (prev_line, _) = line_index.line_col(prev_char_index);
                    return Err(vec![Spanned {
                        span: item.span,
                        inner: AsmErr::DuplicateLabel {
                            name: lbl,
                            previous_def: prev_line,
                        },
                    }]);
                }
                symbols.insert(lbl, current_address);
            }
            ParsedItem::Instr(_) => {
                current_address =
                    advance_address(current_address, 4, memsize).map_err(|e| vec![e])?;
            }
            ParsedItem::Directive(Directive::LabelPlaceholder(_)) => {
                current_address =
                    advance_address(current_address, 4, memsize).map_err(|e| vec![e])?;
            }
            ParsedItem::Directive(Directive::Defb(bytes)) => {
                current_address = advance_address(current_address, bytes.len() as u32, memsize)
                    .map_err(|e| vec![e])?;
            }
            ParsedItem::Directive(Directive::Defw(words)) => {
                current_address = advance_address(current_address, words.len() as u32 * 4, memsize)
                    .map_err(|e| vec![e])?;
            }
            ParsedItem::Directive(Directive::Defs(n)) => {
                current_address =
                    advance_address(current_address, n, memsize).map_err(|e| vec![e])?;
            }
            ParsedItem::Directive(Directive::Origin(addr)) => {
                current_address = addr;
                if current_address > memsize {
                    return Err(vec![Spanned {
                        span: (0, 0),
                        inner: AsmErr::ProgramTooLarge,
                    }]);
                }
            }
            ParsedItem::Directive(Directive::Align) => {
                while !current_address.is_multiple_of(4) {
                    current_address =
                        advance_address(current_address, 1, memsize).map_err(|e| vec![e])?;
                }
            }
            ParsedItem::PseudoInstr(PseudoInstr {
                cc: _,
                op: PseudoOp::Nop,
            }) => (),
            ParsedItem::PseudoInstr(_) => {
                current_address =
                    advance_address(current_address, 4, memsize).map_err(|e| vec![e])?;
            }
            _ => (),
        }
    }

    let mut item_map: BTreeMap<u32, Vec<Spanned<ParsedItem>>> = BTreeMap::new();
    for (addr, item) in items {
        item_map.entry(addr).or_default().push(item);
    }
    let byte_map = ByteMap::new(&item_map, line_index);
    Ok(LayoutData {
        symbols,
        items: item_map,
        byte_map,
    })
}

fn replace_label(
    symbols: &HashMap<String, u32>,
    addr: u32,
    instr: &Instr,
    span: Span,
) -> SpannedAsmResult<Instr> {
    let op = match &instr.op {
        Op::Mem {
            op,
            rd,
            addr: Address::Label(lbl),
        } => {
            let Some(label_addr) = symbols.get(lbl) else {
                return Err(Spanned {
                    span,
                    inner: AsmErr::UndefinedLabel { name: lbl.clone() },
                });
            };
            let pc = addr.wrapping_add(8);
            let offset = pc.abs_diff(*label_addr);
            let add = *label_addr >= pc;
            Op::Mem {
                op: *op,
                rd: *rd,
                addr: Address::Imm {
                    rn: Reg::pc,
                    offset: Operand::Imm(offset, None),
                    add,
                },
            }
        }
        Op::Branch {
            link,
            target: BranchTarget::Label(lbl),
        } => {
            let Some(label_addr) = symbols.get(lbl) else {
                return Err(Spanned {
                    span,
                    inner: AsmErr::UndefinedLabel { name: lbl.clone() },
                });
            };
            let offset = (*label_addr).wrapping_sub(addr).wrapping_sub(8) as i32;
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
    items: &[Spanned<ParsedItem>],
) -> SpannedAsmResult<Vec<Spanned<ParsedItem>>> {
    let mut new_items = Vec::new();
    for item in items {
        match &item.inner {
            ParsedItem::Instr(instr) => {
                let replaced_item = replace_label(symbols, addr, instr, item.span)?;
                new_items.push(Spanned {
                    span: item.span,
                    inner: ParsedItem::Instr(replaced_item),
                });
            }
            ParsedItem::Directive(Directive::LabelPlaceholder(lbl)) => {
                let addr = symbols[lbl];
                new_items.push(Spanned {
                    span: item.span,
                    inner: ParsedItem::Directive(Directive::Defw(vec![addr])),
                });
            }
            _ => new_items.push(item.clone()),
        }
    }

    Ok(new_items)
}

fn produce_code(layout: &LayoutData) -> SpannedAsmResult<Image> {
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
        symbols: layout.symbols.clone(),
        entry: 0,
    };

    for addr_item in new_items {
        let (addr, items) = addr_item.unwrap();
        for item in items {
            match item.inner {
                ParsedItem::Instr(instr) => {
                    image.code.insert(
                        addr,
                        instr.encode().map_err(|e| Spanned {
                            span: item.span,
                            inner: e,
                        })?,
                    );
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

fn resolve_pseudos(parsed_items: Vec<Spanned<ParsedItem>>) -> Vec<Spanned<ParsedItem>> {
    let mut constant_pool: Vec<Spanned<ParsedItem>> = Vec::new();
    let mut resolved_items: Vec<Spanned<ParsedItem>> = Vec::new();

    let mut next_const_idx = 0;

    for item in parsed_items {
        let Spanned {
            span,
            inner: ParsedItem::PseudoInstr(pseudo),
        } = item
        else {
            resolved_items.push(item);
            continue;
        };

        match pseudo.op {
            PseudoOp::Nop => {
                let item = Spanned {
                    span,
                    inner: ParsedItem::Instr(Instr {
                        cc: CondCode::al,
                        op: Op::DataMov {
                            op: DataMovOp::mov,
                            s: false,
                            rd: Reg::r0,
                            op2: Operand::Reg(Reg::r0),
                        },
                    }),
                };
                resolved_items.push(item);
            }
            PseudoOp::LoadConst { rd, value } => {
                let label = format!("__const_{next_const_idx}");
                next_const_idx += 1;

                constant_pool.push(Spanned {
                    span: (0, 0),
                    inner: ParsedItem::Directive(Directive::Align),
                });
                constant_pool.push(Spanned {
                    span: (0, 0),
                    inner: ParsedItem::Label(label.clone()),
                });
                constant_pool.push(Spanned {
                    span: (0, 0),
                    inner: ParsedItem::Directive(Directive::Defw(vec![value])),
                });
                resolved_items.push(Spanned {
                    span,
                    inner: ParsedItem::Instr(Instr {
                        cc: pseudo.cc,
                        op: Op::Mem {
                            op: MemOp::ldr,
                            rd,
                            addr: Address::Label(label),
                        },
                    }),
                });
            }
            PseudoOp::LoadLabel { rd, label } => {
                let const_label = format!("__const_{next_const_idx}");
                next_const_idx += 1;

                constant_pool.push(Spanned {
                    span: (0, 0),
                    inner: ParsedItem::Directive(Directive::Align),
                });
                constant_pool.push(Spanned {
                    span: (0, 0),
                    inner: ParsedItem::Label(const_label.clone()),
                });
                constant_pool.push(Spanned {
                    span: (0, 0),
                    inner: ParsedItem::Directive(Directive::LabelPlaceholder(label)),
                });
                resolved_items.push(Spanned {
                    span,
                    inner: ParsedItem::Instr(Instr {
                        cc: pseudo.cc,
                        op: Op::Mem {
                            op: MemOp::ldr,
                            rd,
                            addr: Address::Label(const_label),
                        },
                    }),
                });
            }
        }
    }

    [resolved_items, constant_pool].concat()
}

/// Assemble the provided assembly program ready for loading into the emulator.
pub fn assemble_program<'src>(
    program_text: &'src str,
    memsize: u32,
) -> Result<ProgramData<'src>, AsmErrors> {
    let ParseResult { items, lines } = parser::parse_program(program_text)?;
    let items1 = resolve_pseudos(items);
    let layout = compute_layout(items1, memsize, &lines)?;
    let image = produce_code(&layout).map_err(|e| vec![e])?;
    Ok(ProgramData {
        image,
        program_text,
        byte_map: layout.byte_map,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compute_layout() {
        let item1 = ParsedItem::Label(String::from("foo")).with_span((0, 1));
        let item2 = ParsedItem::Instr(Instr {
            cc: CondCode::al,
            op: Op::DataAlu {
                op: DataAluOp::add,
                s: true,
                rd: Reg::r0,
                rn: Reg::r0,
                op2: Operand::Imm(2, None),
            },
        })
        .with_span((1, 2));
        let item3 = ParsedItem::Directive(Directive::Defb(vec![2, 4, 8, 16, 32])).with_span((2, 3));
        let item4 = ParsedItem::Directive(Directive::Align).with_span((3, 4));
        let item5 = ParsedItem::Instr(Instr {
            cc: CondCode::al,
            op: Op::DataCmp {
                op: DataCmpOp::cmp,
                rn: Reg::r1,
                op2: Operand::Reg(Reg::r0),
            },
        })
        .with_span((4, 5));

        let parsed_items = vec![
            item1.clone(),
            item2.clone(),
            item3.clone(),
            item4.clone(),
            item5.clone(),
        ];

        let lines = LineIndex::new("test");
        let Ok(LayoutData {
            symbols,
            items,
            byte_map: _,
        }) = compute_layout(parsed_items, 64, &lines)
        else {
            panic!("failed to compute layout data");
        };

        assert_eq!(symbols["foo"], 0);
        assert_eq!(items[&0], vec![item1, item2]);
        assert_eq!(items[&4], vec![item3]);
        assert_eq!(items[&9], vec![item4]);
        assert_eq!(items[&12], vec![item5]);
    }
}
