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

use common::DataAluOp;

/// Encapsulates the return data needed from an ALU operation.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct AluOut {
    /// Result of the computation.
    pub result: u32,
    /// Set to `true` if the operation caused a carry out.
    pub carry: bool,
    /// Set to `None` if the operation should not modify the CPU's overflow flag, otherwise
    /// indicates if the operation overflowed.
    pub overflow: Option<bool>,
}

/// Executes a single ALU operation.
pub fn execute(op: DataAluOp, x: u32, y: u32, shifter_carry: bool) -> AluOut {
    match op {
        DataAluOp::add => arith_op(x, y, false),
        DataAluOp::sub => arith_op(x, !y, true),
        DataAluOp::rsb => arith_op(y, !x, true),
        DataAluOp::and => logic_op(x & y, shifter_carry),
        DataAluOp::orr => logic_op(x | y, shifter_carry),
        DataAluOp::eor => logic_op(x ^ y, shifter_carry),
        DataAluOp::bic => logic_op(x & !y, shifter_carry),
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

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;

    #[rstest]
    #[case::add_0_0(DataAluOp::add, 0, 0, false, AluOut{result:0, carry:false, overflow:Some(false)})]
    #[case::sub_0_0(DataAluOp::sub, 0, 0, false, AluOut{result:0, carry:false, overflow:Some(false)})]
    #[case::rsb_0_0(DataAluOp::rsb, 0, 0, false, AluOut{result:0, carry:false, overflow:Some(false)})]
    fn test_execute_arith_op(
        #[case] op: DataAluOp,
        #[case] x: u32,
        #[case] y: u32,
        #[case] shifter_carry: bool,
        #[case] expected: AluOut,
    ) {
        assert_eq!(expected, execute(op, x, y, shifter_carry));
    }

    #[rstest]
    #[case::and_0_0(DataAluOp::and, 0, 0, false, 0)]
    #[case::orr_0_0(DataAluOp::orr, 0, 0, false, 0)]
    #[case::eor_0_0(DataAluOp::eor, 0, 0, false, 0)]
    #[case::bic_0_0(DataAluOp::bic, 0, 0, false, 0)]
    fn test_execute_logic_op(
        #[case] op: DataAluOp,
        #[case] x: u32,
        #[case] y: u32,
        #[case] shifter_carry: bool,
        #[case] expected: u32,
    ) {
        assert_eq!(expected, execute(op, x, y, shifter_carry).result);
    }
}
