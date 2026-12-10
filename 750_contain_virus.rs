const NONE: u32 = u32::MAX;
const HEALTHY: i8 = 0;
const INFECTED: i8 = 1;
const WALLED: i8 = -1;

impl Solution {
    pub fn contain_virus(grid: Vec<Vec<i32>>) -> i32 {
        let n = grid.len();
        let m = grid[0].len();
        let size = n * m;

        let mut g: Vec<i8> = grid.iter().flatten().map(|&v| v as i8).collect();
        let mut adj = vec![[NONE; 4]; size];
        
        for r in 0..n {
            for c in 0..m {
                let i = r * m + c;
                
                if r > 0     { adj[i][0] = (i - m) as u32; }
                if r + 1 < n { adj[i][1] = (i + m) as u32; }
                if c > 0     { adj[i][2] = (i - 1) as u32; }
                if c + 1 < m { adj[i][3] = (i + 1) as u32; }
            }
        }

        let mut visited = vec![0u32; size];
        let mut seen = vec![0u32; size];
        let (mut round, mut region_stamp) = (0u32, 0u32);

        let mut stack: Vec<usize> = Vec::with_capacity(size);
        let mut cells: Vec<usize> = Vec::with_capacity(size);
        let mut frontier: Vec<usize> = Vec::with_capacity(size);
        let mut regions: Vec<(usize, usize, usize, usize, i32)> = Vec::new();

        let mut total_walls = 0;

        loop {
            round += 1;
            cells.clear();
            frontier.clear();
            regions.clear();
            let mut worst: Option<usize> = None;

            for s in 0..size {
                if g[s] != INFECTED || visited[s] == round {
                    continue;
                }

                region_stamp += 1;
                let (cs, fs) = (cells.len(), frontier.len());
                let mut walls = 0;

                visited[s] = round;
                stack.push(s);
                
                while let Some(u) = stack.pop() {
                    cells.push(u);
                    
                    for &v in &adj[u] {
                        if v == NONE { continue; }
                        
                        let v = v as usize;
                        
                        match g[v] {
                            HEALTHY => {
                                walls += 1;
                                
                                if seen[v] != region_stamp {
                                    seen[v] = region_stamp;
                                    frontier.push(v);
                                }
                            }
                            INFECTED if visited[v] != round => {
                                visited[v] = round;
                                stack.push(v);
                            }
                            _ => {}
                        }
                    }
                }

                if frontier.len() == fs {
                    cells.truncate(cs);
                    continue;
                }

                regions.push((cs, cells.len(), fs, frontier.len(), walls));
                let k = regions.len() - 1;
                
                if worst.map_or(true, |w| (frontier.len() - fs) > (regions[w].3 - regions[w].2)) {
                    worst = Some(k);
                }
            }

            let Some(w) = worst else { break };

            let (cs, ce, _, _, walls) = regions[w];
            
            for &c in &cells[cs..ce] {
                g[c] = WALLED;
            }
            
            for (k, &(_, _, fs, fe, _)) in regions.iter().enumerate() {
                if k != w {
                    for &f in &frontier[fs..fe] {
                        g[f] = INFECTED;
                    }
                }
            }
            
            total_walls += walls;
        }

        total_walls
    }
}