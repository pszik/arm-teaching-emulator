use common::*;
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
            op2: Operand::Imm(5),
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
            op2: Operand::Imm(0),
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
        Ok(items) => assert_eq!(expected, items),
    }
}
