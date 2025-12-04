use std::fs::read_to_string;

fn main() {
    let input = read_to_string("input.txt").unwrap();
    
    let mut grid: Vec<Vec<char>> = Vec::new();
    let mut ans = 0;

    for line in input.lines() {
        let mut line_vec: Vec<char> = Vec::new();
        for c in line.chars() {
            line_vec.push(c);
        }
        grid.push(line_vec);
    }

    while true {
        let mut changed = false;
        for i in 0..grid.len() {
            let rows = grid[i].len();
            for j in 0..grid[0].len() {
                let cols = grid[0].len();
                let mut neighbours = 0;

                if grid[i][j] != '@' {
                    continue;
                }

                if i > 0 && grid[i - 1][j] == '@' {
                    neighbours += 1;
                }
                if i < rows - 1 && grid[i + 1][j] == '@' {
                    neighbours += 1;
                }
                if j > 0 && grid[i][j - 1] == '@' {
                    neighbours += 1;
                }
                if j < cols - 1 && grid[i][j + 1] == '@' {
                    neighbours += 1;
                }
                if i > 0 && j > 0 && grid[i - 1][j - 1] == '@' {
                    neighbours += 1;
                }
                if j > 0 && i < rows - 1 && grid[i + 1][j - 1] == '@' {
                    neighbours += 1;
                }
                if j < cols - 1 && i > 0 && grid[i - 1][j + 1] == '@' {
                    neighbours += 1;
                }
                if i < rows - 1 && j < cols - 1 && grid[i + 1][j + 1] == '@' {
                    neighbours += 1;
                }

                if neighbours < 4 {
                    ans+=1;
                    grid[i][j] = '.';
                    changed = true;
                }
            }
        }

        if !changed {
            break;
        }
    }
    println!("{}", ans);
}
