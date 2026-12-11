/// Extracts the value of a specified bit or bit range from a 32-bit value.
///
/// # Examples
/// ```
/// # #[macro_use] extern crate emulator;
/// # fn main() {
/// let n: u32 = 0x12345678;
/// let bs = bits!(n, 4..=7);
/// assert_eq!(0x7, bs);
/// let b = bits!(n, 3);
/// assert_eq!(1, b);
/// # }
/// ```
#[macro_export]
macro_rules! bits {
    ($val:expr, $lo:literal..=$hi:literal) => {
        (($val) >> $lo) & (u32::MAX >> (31 - ($hi - $lo)))
    };
    ($val:expr, $idx:expr) => {
        (($val) >> ($idx)) & 1
    };
}

#[cfg(test)]
mod bits_tests {
    use rstest::*;

    #[rstest]
    fn test_bit_flag() {
        let n = 0b110010_u32;
        assert_eq!(1, bits!(n, 1));
        assert_eq!(0, bits!(n, 3));
    }

    #[rstest]
    fn test_bit_range() {
        let n = 0b10010110_u32;
        assert_eq!(0b110, bits!(n, 0..=2));
        assert_eq!(0b0101, bits!(n, 2..=5));
        assert_eq!(n, bits!(n, 0..=31));
        assert_eq!(0xf, bits!(0xf0000000, 28..=31))
    }
}
