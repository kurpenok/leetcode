use std::collections::HashSet;

pub fn divide_array(nums: Vec<i32>) -> bool {
    let mut odd = HashSet::new();

    for &n in &nums {
        if !odd.remove(&n) {
            odd.insert(n);
        }
    }

    odd.is_empty()
}
