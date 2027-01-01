#[cfg(test)]
mod test_s2220 {
    use leetcode::s2220_minimum_bit_flips_to_convert_number::min_bit_flips;

    #[test]
    fn test_case_1() {
        assert_eq!(min_bit_flips(10, 7), 3);
    }

    #[test]
    fn test_case_2() {
        assert_eq!(min_bit_flips(3, 4), 3);
    }
}
