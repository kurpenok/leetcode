#[cfg(test)]
mod test_s2206 {
    use leetcode::s2206_divide_array_into_equal_pairs::divide_array;

    #[test]
    fn test_case_1() {
        assert_eq!(divide_array(vec![3, 2, 3, 2, 2, 2]), true);
    }

    #[test]
    fn test_case_2() {
        assert_eq!(divide_array(vec![1, 2, 3, 4]), false);
    }
}
