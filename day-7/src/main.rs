use std::fs::read_to_string;

fn main() {
    let input = read_to_string("input.txt").unwrap();
    let lines: Vec<&str> = input.lines().collect();

    let mut grid: Vec<Vec<char>> = Vec::new();
    let mut ans_grid: Vec<Vec<i128>> = Vec::new();

    for line in lines[1..].iter() {
        let chars = line.chars().collect();
        grid.push(chars);
    }

    for (i, c) in lines[0].chars().enumerate() {
        if c == 'S' {
            grid[0][i] = '|';
            break;
        }
    }    

    for i in 0..grid.len() {
        let mut row: Vec<i128> = Vec::new();
        for j in 0..grid[0].len() {
            if grid[i][j] == '|' {
                row.push(1);
            } else {
                row.push(0);
            }
        }
        ans_grid.push(row);
    }

    for i in 0..grid.len()-1 {
        for j in 0..grid[0].len() {
            if grid[i][j] == '|' {
                if grid[i+1][j] == '^' {
                    grid[i+1][j+1] = '|';
                    ans_grid[i+1][j+1] = ans_grid[i+1][j+1] + ans_grid[i][j];
                    grid[i+1][j-1] = '|';
                    ans_grid[i+1][j-1] = ans_grid[i+1][j-1] + ans_grid[i][j];
                } else {
                    grid[i+1][j] = '|';
                    ans_grid[i+1][j] = ans_grid[i+1][j] + ans_grid[i][j];
                }
            }
        }
    }   

    let mut ans= 0;
    for i in 0..grid[0].len() {
        ans += ans_grid[grid.len()-1][i];
    }

    println!("{}", ans);

}