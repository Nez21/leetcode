impl Solution {
    pub fn asteroid_collision(mut asteroids: Vec<i32>) -> Vec<i32> {
        let mut stack: Vec<i32> = vec![];

        for asteroid in asteroids {
            let mut alive = true;

            while alive && asteroid < 0 {
                if let Some(last) = stack.last() && *last > 0 {
                    if *last < -asteroid {
                        stack.pop();
                    } else {
                        if *last == -asteroid {
                            stack.pop();
                        }

                        alive = false;

                    }
                } else {
                    break;
                }
            }

            if alive {
                stack.push(asteroid);
            }
        }
        
        stack
    }
}