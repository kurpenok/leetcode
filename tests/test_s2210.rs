#[cfg(test)]
mod test_s2210 {
    use leetcode::s2210_count_hills_and_valleys_in_an_array::count_hill_valley;

    #[test]
    fn test_case_1() {
        assert_eq!(count_hill_valley(vec![2, 4, 1, 1, 6, 5]), 3);
    }

    #[test]
    fn test_case_2() {
        assert_eq!(count_hill_valley(vec![6, 6, 5, 5, 4, 1]), 0);
    }
}
