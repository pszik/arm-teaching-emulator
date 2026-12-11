use common::DataAluOp;

#[derive(Debug, Copy, Clone)]
pub struct AluOut {
    pub result: u32,
    pub carry: bool,
    pub overflow: Option<bool>,
}

pub fn execute(op: DataAluOp, x: u32, y: u32, carry_in: bool) -> AluOut {
    match op {
        DataAluOp::add => arith_op(x, y, carry_in),
        DataAluOp::sub => arith_op(x, !y, carry_in),
        DataAluOp::rsb => arith_op(y, !x, carry_in),
        DataAluOp::and => logic_op(x & y, false),
        DataAluOp::orr => logic_op(x | y, false),
        DataAluOp::eor => logic_op(x ^ y, false),
        DataAluOp::bic => logic_op(x & !y, false),
    }
}

fn logic_op(result: u32, shifter_carry: bool) -> AluOut {
    AluOut {
        result,
        carry: shifter_carry,
        overflow: None,
    }
}

fn arith_op(x: u32, y: u32, carry_in: bool) -> AluOut {
    let unsigned = x as u64 + y as u64 + carry_in as u64;
    let signed = x as i32 as i64 + y as i32 as i64 + carry_in as i64;
    let result = unsigned as u32;
    AluOut {
        result,
        carry: unsigned > u32::MAX as u64,
        overflow: Some(signed != result as i32 as i64),
    }
}
