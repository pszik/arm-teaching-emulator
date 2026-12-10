pub fn lsl(n: u32, size: u8, carry_in: bool) -> (u32, bool) {
    if size == 0 {
        return (n, false);
    }

    let (out, carry_out) = n.overflowing_shl(size as u32);
    if carry_in {
        let (out, carry_out_1) = out.overflowing_shl(1);
        return (out, carry_out || carry_out_1);
    }
    (out, carry_out)
}

pub fn lsr(n: u32, size: u8, carry_in: bool) -> (u32, bool) {
    if size == 0 {
        return (n, carry_in);
    }

    let (out, carry_out) = n.overflowing_shr(size as u32);
    if carry_in {
        let (out, carry_out_1) = out.overflowing_shr(1);
        return (out, carry_out || carry_out_1);
    }
    (out, carry_out)
}
