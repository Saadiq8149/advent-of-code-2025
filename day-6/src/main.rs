use std::fs::read_to_string;
use regex::Regex;

fn main() {
    let input = read_to_string("input.txt").unwrap();
    let lines: Vec<&str> = input.lines().collect();

    let re = Regex::new(r"(\+|\*)").unwrap();
    let ops: Vec<char> = re.find_iter(&lines[lines.len()-1]).map(|c| c.as_str().chars().next().unwrap()).collect();

    let mut ans: i128 = 0;

    let mut grid: Vec<Vec<char>> = vec![];
    let mut index = 0;

    for line in lines[0..lines.len()-1].iter() {
        grid.push(line.chars().collect());
    }

    let mut temp_result = if ops[index] == '+' { 0 } else { 1 };

    for col in 0..grid[0].len() {
        let mut num_str = String::from("");
        
        for row in 0..grid.len() {
            num_str += grid[row][col].to_string().as_str();
        }

        num_str = num_str.trim().to_string();
        if num_str.is_empty() {
            ans += temp_result;
            index += 1;
            temp_result = if ops[index] == '+' { 0 } else { 1 };
            continue;
        }

        // println!("{}", num_str);


        let num = num_str.parse::<i128>().unwrap();

        if ops[index] == '+' { 
            temp_result += num;
        } else {
            temp_result *= num;
        }
    }

    ans += temp_result;

    // println!("{:?}", grid);
    println!("{}", ans);

}