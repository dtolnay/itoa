#![allow(non_snake_case)]

use std::hint;

macro_rules! test {
    ($($name:ident($value:expr, $expected:expr))*) => {
        $(
            #[test]
            fn $name() {
                let mut buffer = itoa::Buffer::new();
                let s = buffer.format(hint::black_box($value));
                assert_eq!(s, $expected);
            }
        )*
    }
}

test! {
    test_u64_0(0u64, "0")
    test_u64_half(u64::from(u32::MAX), "4294967295")
    test_u64_max(u64::MAX, "18446744073709551615")
    test_i64_min(i64::MIN, "-9223372036854775808")

    test_i16_0(0i16, "0")
    test_i16_min(i16::MIN, "-32768")

    test_u128_0(0u128, "0")
    test_u128_max(u128::MAX, "340282366920938463463374607431768211455")
    test_i128_min(i128::MIN, "-170141183460469231731687303715884105728")
    test_i128_max(i128::MAX, "170141183460469231731687303715884105727")
}

#[test]
fn test_max_str_len() {
    use itoa::Integer as _;

    assert_eq!(i8::MAX_STR_LEN, 4);
    assert_eq!(u8::MAX_STR_LEN, 3);
    assert_eq!(i16::MAX_STR_LEN, 6);
    assert_eq!(u16::MAX_STR_LEN, 5);
    assert_eq!(i32::MAX_STR_LEN, 11);
    assert_eq!(u32::MAX_STR_LEN, 10);
    assert_eq!(i64::MAX_STR_LEN, 20);
    assert_eq!(u64::MAX_STR_LEN, 20);
    assert_eq!(i128::MAX_STR_LEN, 40);
    assert_eq!(u128::MAX_STR_LEN, 39);
}

#[test]
fn test_four_digit_groups() {
    let mut buffer = itoa::Buffer::new();
    let step = if cfg!(miri) { 101 } else { 1 };
    for group in (0..10_000u32).step_by(step) {
        let value = 10_000 + group;
        assert_eq!(buffer.format(value), value.to_string());

        // Exercise both 16-digit blocks, with zeros before and after the group.
        let group = u128::from(group);
        let wide = 10u128.pow(32) + group * 10u128.pow(24) + group * 10u128.pow(4);
        assert_eq!(buffer.format(wide), wide.to_string());
    }
}

#[test]
fn test_reuse_across_widths() {
    let mut buffer = itoa::Buffer::new();
    for power in [10u128.pow(16), 10u128.pow(32)] {
        for value in [power - 1, power, power + 1] {
            assert_eq!(buffer.format(value), value.to_string());
            assert_eq!(buffer.format(-1i8), "-1");
            assert_eq!(buffer.format(0usize), "0");
            assert_eq!(buffer.format(isize::MIN), isize::MIN.to_string());
        }
    }
}
