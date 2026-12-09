pub fn can_jump(nums: Vec<i32>) -> bool {
    let mut max = 0;
    let n = nums.len() - 1;

    for i in 0..n {
        if i <= max {
            max = max.max(nums[i] as usize + i);
        }
    }

    max >= n
}

fn main() {
    assert_eq!(can_jump(vec![2, 3, 1, 1, 4]), true);
    assert_eq!(can_jump(vec![3, 2, 1, 0, 4]), false);
    println!("All tests passed!");
}
