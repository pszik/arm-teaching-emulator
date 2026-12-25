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

use common::isa::DataAluOp;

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

    const OVF: Option<bool> = Some(true);
    const NOVF: Option<bool> = Some(false);
    const ALL_OPS: [DataAluOp; 7] = [
        DataAluOp::add,
        DataAluOp::sub,
        DataAluOp::rsb,
        DataAluOp::and,
        DataAluOp::orr,
        DataAluOp::eor,
        DataAluOp::bic,
    ];

    fn out(result: u32, carry: bool, overflow: Option<bool>) -> AluOut {
        AluOut {
            result,
            carry,
            overflow,
        }
    }

    // ------------------------------------------------------------------------------------------
    // 1. Hand-written tables. Expected values are written out by hand, NOT derived from a model.
    //    Arithmetic ops must ignore `shifter_carry`, so every case runs with both values.
    // ------------------------------------------------------------------------------------------

    /// ADD: result, carry out of bit 31 (unsigned overflow), V (signed overflow).
    #[rstest]
    #[case::zero_plus_zero(0, 0, out(0, false, NOVF))]
    #[case::zero_plus_one(0, 1, out(1, false, NOVF))]
    #[case::one_plus_one(1, 1, out(2, false, NOVF))]
    #[case::identity_max_pos(0x7FFF_FFFF, 0, out(0x7FFF_FFFF, false, NOVF))]
    #[case::largest_positive_sum_no_overflow(0x7FFF_FFFE, 1, out(0x7FFF_FFFF, false, NOVF))]
    #[case::signed_overflow_pos(0x7FFF_FFFF, 1, out(0x8000_0000, false, OVF))]
    #[case::signed_overflow_pos_max(0x7FFF_FFFF, 0x7FFF_FFFF, out(0xFFFF_FFFE, false, OVF))]
    #[case::int_min_plus_int_min(0x8000_0000, 0x8000_0000, out(0, true, OVF))]
    #[case::int_min_plus_minus_one(0x8000_0000, 0xFFFF_FFFF, out(0x7FFF_FFFF, true, OVF))]
    #[case::int_min_identity(0x8000_0000, 0, out(0x8000_0000, false, NOVF))]
    #[case::int_min_plus_one(0x8000_0000, 1, out(0x8000_0001, false, NOVF))]
    #[case::int_min_plus_int_max(0x8000_0000, 0x7FFF_FFFF, out(0xFFFF_FFFF, false, NOVF))]
    #[case::unsigned_wrap_to_zero(0xFFFF_FFFF, 1, out(0, true, NOVF))]
    #[case::minus_one_plus_minus_one(0xFFFF_FFFF, 0xFFFF_FFFF, out(0xFFFF_FFFE, true, NOVF))]
    #[case::minus_one_identity(0xFFFF_FFFF, 0, out(0xFFFF_FFFF, false, NOVF))]
    #[case::minus_one_plus_int_min_plus_one(0xFFFF_FFFF, 0x8000_0001, out(0x8000_0000, true, NOVF))]
    #[case::mixed_signs(0x1234_5678, 0x9ABC_DEF0, out(0xACF1_3568, false, NOVF))]
    fn add(#[case] x: u32, #[case] y: u32, #[case] expected: AluOut) {
        for sc in [false, true] {
            assert_eq!(
                expected,
                execute(DataAluOp::add, x, y, sc),
                "shifter_carry={sc}"
            );
        }
    }

    /// SUB computes x - y. C means "no borrow" (x >= y unsigned), as CMP/SUBS do on ARM.
    #[rstest]
    #[case::zero_minus_zero(0, 0, out(0, true, NOVF))]
    #[case::simple(5, 3, out(2, true, NOVF))]
    #[case::equal_values_cmp_eq(5, 5, out(0, true, NOVF))]
    #[case::borrow(3, 5, out(0xFFFF_FFFE, false, NOVF))]
    #[case::zero_minus_one(0, 1, out(0xFFFF_FFFF, false, NOVF))]
    #[case::one_minus_zero(1, 0, out(1, true, NOVF))]
    #[case::int_min_minus_one(0x8000_0000, 1, out(0x7FFF_FFFF, true, OVF))]
    #[case::int_max_minus_minus_one(0x7FFF_FFFF, 0xFFFF_FFFF, out(0x8000_0000, false, OVF))]
    #[case::zero_minus_int_min(0, 0x8000_0000, out(0x8000_0000, false, OVF))]
    #[case::int_min_minus_int_min(0x8000_0000, 0x8000_0000, out(0, true, NOVF))]
    #[case::int_min_minus_int_max(0x8000_0000, 0x7FFF_FFFF, out(1, true, OVF))]
    #[case::int_max_minus_int_min(0x7FFF_FFFF, 0x8000_0000, out(0xFFFF_FFFF, false, OVF))]
    #[case::minus_one_minus_minus_one(0xFFFF_FFFF, 0xFFFF_FFFF, out(0, true, NOVF))]
    #[case::minus_one_minus_one(0xFFFF_FFFF, 1, out(0xFFFF_FFFE, true, NOVF))]
    #[case::minus_one_minus_int_max(0xFFFF_FFFF, 0x7FFF_FFFF, out(0x8000_0000, true, NOVF))]
    #[case::int_max_minus_int_max(0x7FFF_FFFF, 0x7FFF_FFFF, out(0, true, NOVF))]
    #[case::one_minus_minus_one(1, 0xFFFF_FFFF, out(2, false, NOVF))]
    #[case::zero_minus_minus_one(0, 0xFFFF_FFFF, out(1, false, NOVF))]
    #[case::int_min_minus_minus_one(0x8000_0000, 0xFFFF_FFFF, out(0x8000_0001, false, NOVF))]
    fn sub(#[case] x: u32, #[case] y: u32, #[case] expected: AluOut) {
        for sc in [false, true] {
            assert_eq!(
                expected,
                execute(DataAluOp::sub, x, y, sc),
                "shifter_carry={sc}"
            );
        }
    }

    /// RSB computes y - x (operands reversed relative to SUB).
    #[rstest]
    #[case::simple(3, 5, out(2, true, NOVF))]
    #[case::borrow(5, 3, out(0xFFFF_FFFE, false, NOVF))]
    #[case::equal(5, 5, out(0, true, NOVF))]
    #[case::zero_zero(0, 0, out(0, true, NOVF))]
    #[case::int_min_minus_one(1, 0x8000_0000, out(0x7FFF_FFFF, true, OVF))]
    #[case::zero_minus_int_min(0x8000_0000, 0, out(0x8000_0000, false, OVF))]
    #[case::negate_zero_idiom(0, 0xFFFF_FFFF, out(0xFFFF_FFFF, true, NOVF))]
    #[case::negate_minus_one_idiom(0xFFFF_FFFF, 0, out(1, false, NOVF))]
    fn rsb(#[case] x: u32, #[case] y: u32, #[case] expected: AluOut) {
        for sc in [false, true] {
            assert_eq!(
                expected,
                execute(DataAluOp::rsb, x, y, sc),
                "shifter_carry={sc}"
            );
        }
    }

    /// Logical ops: result is bitwise, C is the shifter carry passed in, V is untouched (None).
    #[rstest]
    #[case::and_mixed(DataAluOp::and, 0xFF00_FF00, 0x0FF0_0FF0, 0x0F00_0F00)]
    #[case::and_all_ones_identity(DataAluOp::and, 0xFFFF_FFFF, 0x1234_5678, 0x1234_5678)]
    #[case::and_with_zero(DataAluOp::and, 0x1234_5678, 0, 0)]
    #[case::and_disjoint(DataAluOp::and, 0xAAAA_AAAA, 0x5555_5555, 0)]
    #[case::and_self(DataAluOp::and, 0x8000_0001, 0x8000_0001, 0x8000_0001)]
    #[case::and_msb(DataAluOp::and, 0x8000_0000, 0x8000_0000, 0x8000_0000)]
    #[case::orr_mixed(DataAluOp::orr, 0xFF00_FF00, 0x0FF0_0FF0, 0xFFF0_FFF0)]
    #[case::orr_complementary(DataAluOp::orr, 0xAAAA_AAAA, 0x5555_5555, 0xFFFF_FFFF)]
    #[case::orr_with_zero(DataAluOp::orr, 0x1234_5678, 0, 0x1234_5678)]
    #[case::orr_zero_zero(DataAluOp::orr, 0, 0, 0)]
    #[case::eor_mixed(DataAluOp::eor, 0xFF00_FF00, 0x0FF0_0FF0, 0xF0F0_F0F0)]
    #[case::eor_self_is_zero(DataAluOp::eor, 0xDEAD_BEEF, 0xDEAD_BEEF, 0)]
    #[case::eor_all_ones_is_not(DataAluOp::eor, 0x1234_5678, 0xFFFF_FFFF, 0xEDCB_A987)]
    #[case::eor_complementary(DataAluOp::eor, 0xAAAA_AAAA, 0x5555_5555, 0xFFFF_FFFF)]
    #[case::bic_low_half(DataAluOp::bic, 0xFFFF_FFFF, 0x0000_FFFF, 0xFFFF_0000)]
    #[case::bic_mixed(DataAluOp::bic, 0xFF00_FF00, 0x0FF0_0FF0, 0xF000_F000)]
    #[case::bic_self_is_zero(DataAluOp::bic, 0x1234_5678, 0x1234_5678, 0)]
    #[case::bic_zero_mask_identity(DataAluOp::bic, 0x1234_5678, 0, 0x1234_5678)]
    #[case::bic_zero_value(DataAluOp::bic, 0, 0xFFFF_FFFF, 0)]
    #[case::bic_all_ones_mask(DataAluOp::bic, 0x1234_5678, 0xFFFF_FFFF, 0)]
    fn logic(#[case] op: DataAluOp, #[case] x: u32, #[case] y: u32, #[case] result: u32) {
        for sc in [false, true] {
            assert_eq!(
                out(result, sc, None),
                execute(op, x, y, sc),
                "shifter_carry={sc}"
            );
        }
    }

    // ------------------------------------------------------------------------------------------
    // 2. Sweep against an independent model. The model uses Rust's overflowing_* methods, a
    //    different formulation from the i64 sums in `arith_op`.
    // ------------------------------------------------------------------------------------------

    fn model(op: DataAluOp, x: u32, y: u32, sc: bool) -> AluOut {
        match op {
            DataAluOp::add => {
                let (r, c) = x.overflowing_add(y);
                let (_, v) = (x as i32).overflowing_add(y as i32);
                out(r, c, Some(v))
            }
            DataAluOp::sub => {
                let (r, borrow) = x.overflowing_sub(y);
                let (_, v) = (x as i32).overflowing_sub(y as i32);
                out(r, !borrow, Some(v))
            }
            DataAluOp::rsb => model(DataAluOp::sub, y, x, sc),
            DataAluOp::and => out(x & y, sc, None),
            DataAluOp::orr => out(x | y, sc, None),
            DataAluOp::eor => out(x ^ y, sc, None),
            DataAluOp::bic => out(x & !y, sc, None),
        }
    }

    /// Values that exercise both ends of the range plus sign boundaries: every byte value at the
    /// bottom (`b`), at the top (`b << 24`) and sign-extended (`0xFFFFFF00 | b`), plus extras.
    fn domain() -> Vec<u32> {
        let mut v: Vec<u32> = Vec::new();
        for b in 0..=255u32 {
            v.push(b);
            v.push(b << 24);
            v.push(0xFFFF_FF00 | b);
        }
        v.extend([
            0x7FFF_FFFE,
            0x7FFF_FFFF,
            0x8000_0001,
            0x0000_FFFF,
            0x0001_0000,
            0x00FF_FFFF,
            0x0100_0000,
            0x1234_5678,
            0x9ABC_DEF0,
            0xAAAA_AAAA,
            0x5555_5555,
        ]);
        v.sort_unstable();
        v.dedup();
        v
    }

    #[test]
    fn matches_independent_model_over_boundary_domain() {
        let d = domain();
        for &op in &ALL_OPS {
            for &x in &d {
                for &y in &d {
                    for sc in [false, true] {
                        assert_eq!(
                            model(op, x, y, sc),
                            execute(op, x, y, sc),
                            "{op:?} x={x:#010x} y={y:#010x} shifter_carry={sc}"
                        );
                    }
                }
            }
        }
    }

    // ------------------------------------------------------------------------------------------
    // 3. Properties and algebraic identities.
    // ------------------------------------------------------------------------------------------

    #[test]
    fn arithmetic_ops_ignore_shifter_carry() {
        let d = domain();
        for op in [DataAluOp::add, DataAluOp::sub, DataAluOp::rsb] {
            for &x in &d {
                for &y in &d {
                    assert_eq!(
                        execute(op, x, y, false),
                        execute(op, x, y, true),
                        "{op:?} x={x:#010x} y={y:#010x}"
                    );
                }
            }
        }
    }

    #[test]
    fn logical_ops_never_report_overflow_and_pass_carry_through() {
        let d = domain();
        for op in [
            DataAluOp::and,
            DataAluOp::orr,
            DataAluOp::eor,
            DataAluOp::bic,
        ] {
            for &x in &d {
                for &y in &d {
                    for sc in [false, true] {
                        let r = execute(op, x, y, sc);
                        assert_eq!(None, r.overflow, "{op:?} x={x:#010x} y={y:#010x}");
                        assert_eq!(sc, r.carry, "{op:?} x={x:#010x} y={y:#010x}");
                    }
                }
            }
        }
    }

    #[test]
    fn identities() {
        let d = domain();
        for &x in &d {
            // x - x == 0, no borrow, no overflow (this is what makes CMP r, r set Z and C)
            assert_eq!(
                out(0, true, NOVF),
                execute(DataAluOp::sub, x, x, false),
                "x={x:#010x}"
            );
            // x + 0 == x with no carry or overflow
            assert_eq!(
                out(x, false, NOVF),
                execute(DataAluOp::add, x, 0, false),
                "x={x:#010x}"
            );
            // x eor x == 0, x and 0 == 0, x bic x == 0
            assert_eq!(0, execute(DataAluOp::eor, x, x, false).result);
            assert_eq!(0, execute(DataAluOp::bic, x, x, false).result);
            // rsb x, #0 is two's-complement negation
            assert_eq!(
                x.wrapping_neg(),
                execute(DataAluOp::rsb, x, 0, false).result
            );
            for &y in &d {
                let sub = execute(DataAluOp::sub, x, y, false);
                // SUB and RSB are the same operation with operands swapped
                assert_eq!(
                    sub,
                    execute(DataAluOp::rsb, y, x, false),
                    "x={x:#010x} y={y:#010x}"
                );
                // ADD is commutative, including its flags
                assert_eq!(
                    execute(DataAluOp::add, x, y, false),
                    execute(DataAluOp::add, y, x, false),
                    "x={x:#010x} y={y:#010x}"
                );
                // (x + y) - y == x modulo 2^32
                let sum = execute(DataAluOp::add, x, y, false).result;
                assert_eq!(x, execute(DataAluOp::sub, sum, y, false).result);
                // BIC is AND with the complement
                assert_eq!(
                    execute(DataAluOp::and, x, !y, false).result,
                    execute(DataAluOp::bic, x, y, false).result,
                    "x={x:#010x} y={y:#010x}"
                );
            }
        }
    }

    /// The contract programs actually depend on: after `CMP x, y` (i.e. SUBS), the condition
    /// codes in datasheet Table 4-2 must agree with real unsigned and signed comparisons.
    #[test]
    fn cmp_flags_satisfy_every_condition_code() {
        let d = domain();
        for &x in &d {
            for &y in &d {
                let r = execute(DataAluOp::sub, x, y, false);
                let n = r.result >> 31 == 1;
                let z = r.result == 0;
                let c = r.carry;
                let v = r.overflow.expect("SUB must report overflow");
                let ctx = format!("x={x:#010x} y={y:#010x}");

                assert_eq!(x == y, z, "EQ {ctx}");
                assert_eq!(x != y, !z, "NE {ctx}");
                assert_eq!(x >= y, c, "CS/HS {ctx}");
                assert_eq!(x < y, !c, "CC/LO {ctx}");
                assert_eq!(x > y, c && !z, "HI {ctx}");
                assert_eq!(x <= y, !c || z, "LS {ctx}");
                let (sx, sy) = (x as i32, y as i32);
                assert_eq!(sx >= sy, n == v, "GE {ctx}");
                assert_eq!(sx < sy, n != v, "LT {ctx}");
                assert_eq!(sx > sy, !z && n == v, "GT {ctx}");
                assert_eq!(sx <= sy, z || n != v, "LE {ctx}");
            }
        }
    }

    /// CMN x, y is ADDS: C is the unsigned carry out and V the signed overflow.
    #[test]
    fn cmn_flags_agree_with_wide_arithmetic() {
        let d = domain();
        for &x in &d {
            for &y in &d {
                let r = execute(DataAluOp::add, x, y, false);
                let wide_u = x as u64 + y as u64;
                let wide_s = x as i32 as i64 + y as i32 as i64;
                assert_eq!(wide_u > u32::MAX as u64, r.carry, "x={x:#010x} y={y:#010x}");
                assert_eq!(
                    Some(wide_s > i32::MAX as i64 || wide_s < i32::MIN as i64),
                    r.overflow,
                    "x={x:#010x} y={y:#010x}"
                );
            }
        }
    }
}
