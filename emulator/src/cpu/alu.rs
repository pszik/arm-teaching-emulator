#[derive(Debug, Copy, Clone)]
pub struct AluOut {
    pub result: u32,
    pub carry: bool,
    pub overflow: Option<bool>,
}

pub fn logic_op(result: u32, shifter_carry: bool) -> AluOut {
    AluOut {
        result,
        carry: shifter_carry,
        overflow: None,
    }
}

pub fn arith_op(x: u32, y: u32, carry_in: bool) -> AluOut {
    let unsigned = x as u64 + y as u64 + carry_in as u64;
    let signed = x as i32 as i64 + y as i32 as i64 + carry_in as i64;
    let result = unsigned as u32;
    AluOut {
        result,
        carry: unsigned > u32::MAX as u64,
        overflow: Some(signed != result as i32 as i64),
    }
}
