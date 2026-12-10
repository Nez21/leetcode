impl Solution {
    pub fn maximum_possible_size(nums: Vec<i32>) -> i32 {
        let mut count = 1;
        let mut last = nums[0];

        for i in 1..nums.len() {
            if nums[i] >= last {
                count += 1;
                last = nums[i];
            }
        }

        count
    }
}