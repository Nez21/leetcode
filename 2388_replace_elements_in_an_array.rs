impl Solution {
    pub fn array_change(mut nums: Vec<i32>, operations: Vec<Vec<i32>>) -> Vec<i32> {
        let mut to = vec![0i32; 1_000_001];

        for op in operations.iter().rev() {
            let (a, b) = (op[0] as usize, op[1] as usize);
            to[a] = if to[b] != 0 { to[b] } else { b as i32 };
        }

        for x in nums.iter_mut() {
            let t = to[*x as usize];
            if t != 0 {
                *x = t;
            }
        }
        nums
    }
}