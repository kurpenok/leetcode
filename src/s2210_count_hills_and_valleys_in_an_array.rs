pub fn count_hill_valley(nums: Vec<i32>) -> i32 {
    let mut compressed_nums = vec![nums[0]];
    for &n in &nums {
        if n != *compressed_nums.last().unwrap() {
            compressed_nums.push(n);
        }
    }

    (1..compressed_nums.len() - 1)
        .filter(|&i| {
            (compressed_nums[i - 1] < compressed_nums[i])
                == (compressed_nums[i] > compressed_nums[i + 1])
        })
        .count() as i32
}
