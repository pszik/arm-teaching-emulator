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

use common::{ast::*, isa::*};
use parser;

const SAMPLE_INPUT: &str = "
; sample file 1 
data:
    defw 2, 4, 8, 16, 32
    align
    add r0, r0, #5
foo:
    subs r2, r1, r3
    mov fp, sp, lsl #5
    cmp fp, #0
; final addition
    addeq r0, r1, r2, rrx
";

#[test]
fn test_parse_program_1() {
    let instr1 = Instr {
        cc: CondCode::al,
        op: Op::DataAlu {
            op: DataAluOp::add,
            s: false,
            rd: Reg::r0,
            rn: Reg::r0,
            op2: Operand::Imm(5, None),
        },
    };
    let instr2 = Instr {
        cc: CondCode::al,
        op: Op::DataAlu {
            op: DataAluOp::sub,
            s: true,
            rd: Reg::r2,
            rn: Reg::r1,
            op2: Operand::Reg(Reg::r3),
        },
    };
    let instr3 = Instr {
        cc: CondCode::al,
        op: Op::DataMov {
            op: DataMovOp::mov,
            s: false,
            rd: Reg::fp,
            op2: Operand::RegShift(Reg::sp, Shift::lsl(ShiftSize::Imm(5))),
        },
    };
    let instr4 = Instr {
        cc: CondCode::al,
        op: Op::DataCmp {
            op: DataCmpOp::cmp,
            rn: Reg::fp,
            op2: Operand::Imm(0, None),
        },
    };
    let instr5 = Instr {
        cc: CondCode::eq,
        op: Op::DataAlu {
            op: DataAluOp::add,
            s: false,
            rd: Reg::r0,
            rn: Reg::r1,
            op2: Operand::RegShift(Reg::r2, Shift::rrx),
        },
    };
    let expected = vec![
        ParsedItem::Label(String::from("data")),
        ParsedItem::Directive(Directive::Defw(vec![2, 4, 8, 16, 32])),
        ParsedItem::Directive(Directive::Align),
        ParsedItem::Instr(instr1),
        ParsedItem::Label(String::from("foo")),
        ParsedItem::Instr(instr2),
        ParsedItem::Instr(instr3),
        ParsedItem::Instr(instr4),
        ParsedItem::Instr(instr5),
    ];

    let result = parser::parse_program(SAMPLE_INPUT);
    match result {
        Err(es) => panic!("{:?}", es),
        Ok(result) => {
            let items: Vec<ParsedItem> = result.items.into_iter().map(|it| it.inner).collect();
            assert_eq!(expected, items);
        }
    }
}

const MEMORY_INSTRS: &str = "
ldr r0, [r1]
ldr r0, [r1, #4]
ldr r0, [r1, #4]!
ldr r0, [r1], #4
";

#[test]
fn test_parse_program_2() {
    let addr1 = Address::Imm {
        rn: Reg::r1,
        offset: Operand::Imm(0, None),
        add: true,
    };
    let addr2 = Address::Imm {
        rn: Reg::r1,
        offset: Operand::Imm(4, None),
        add: true,
    };
    let addr3 = Address::PreIndex {
        rn: Reg::r1,
        offset: Operand::Imm(4, None),
        add: true,
    };
    let addr4 = Address::PostIndex {
        rn: Reg::r1,
        offset: Operand::Imm(4, None),
        add: true,
    };

    let expected = vec![
        ParsedItem::Instr(Instr {
            cc: CondCode::al,
            op: Op::Mem {
                op: MemOp::ldr,
                rd: Reg::r0,
                addr: addr1,
            },
        }),
        ParsedItem::Instr(Instr {
            cc: CondCode::al,
            op: Op::Mem {
                op: MemOp::ldr,
                rd: Reg::r0,
                addr: addr2,
            },
        }),
        ParsedItem::Instr(Instr {
            cc: CondCode::al,
            op: Op::Mem {
                op: MemOp::ldr,
                rd: Reg::r0,
                addr: addr3,
            },
        }),
        ParsedItem::Instr(Instr {
            cc: CondCode::al,
            op: Op::Mem {
                op: MemOp::ldr,
                rd: Reg::r0,
                addr: addr4,
            },
        }),
    ];

    let result = parser::parse_program(MEMORY_INSTRS);
    match result {
        Err(es) => panic!("{:?}", es),
        Ok(result) => {
            let items: Vec<ParsedItem> = result.items.into_iter().map(|it| it.inner).collect();
            assert_eq!(expected, items);
        }
    }
}
