impl Solution {
    pub fn longest_cycle(edges: Vec<i32>) -> i32 {
        let n = edges.len();
        let mut visited = vec![-1; n];
        let mut steps = vec![-1; n];
        let mut res = -1;

        for i in 0..n {
            if visited[i] != -1 {
                continue;
            }

            let mut cur = i as i32;
            steps[i] = 0;

            loop {
                visited[cur as usize] = i as i32;

                let next = edges[cur as usize];

                if next == -1 {
                    break;
                }

                if visited[next as usize] == i as i32 {
                    res = res.max(steps[cur as usize] - steps[next as usize] + 1);
                    break;
                }

                if visited[next as usize] != -1 {
                    break;
                }

                steps[next as usize] = steps[cur as usize] + 1;
                cur = next;
            }
        }

        res
    }

}