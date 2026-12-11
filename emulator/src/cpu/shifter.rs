use crate::bits;

/// Logically shift the value `n` left by `size` places.
///
/// # Example
/// ```
/// # use emulator::cpu::shifter;
/// let n = 0b00010010;
/// let size = 3;
/// assert_eq!((0b10010000, false), shifter::lsl(n, size));
/// ```
pub fn lsl(n: u32, size: u8) -> (u32, bool) {
    if size == 0 {
        return (n, false);
    }

    let carry = bits!(n, 31 - size) == 1;
    let out = n << size;
    (out, carry)
}

/// Logically shift the value `n` right by `size` places.
///
/// # Example
/// ```
/// # use emulator::cpu::shifter;
/// let n = 0b01110001;
/// let size = 5;
/// assert_eq!((0b00000011, true), shifter::lsr(n, size));
/// ```
pub fn lsr(n: u32, size: u8) -> (u32, bool) {
    if size == 0 {
        return (0, (n & 0x80000000) != 0);
    }

    let carry = bits!(n, size) == 1;
    let out = n >> size;
    (out, carry)
}
