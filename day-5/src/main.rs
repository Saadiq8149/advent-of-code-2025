use std::fs::read_to_string;
use std::cmp::max;

fn main() {
    let input = read_to_string("input.txt").unwrap();
    
    let mut ranges: Vec<(i128, i128)> = Vec::new();
    let mut ans = 0;

    for line in input.lines() {
        if line.is_empty() {
            break;
        }

        let parts: Vec<&str> = line.split("-").collect();

        let start = parts[0].parse::<i128>().unwrap();
        let end = parts[1].parse::<i128>().unwrap();
        
        ranges.push((start, end));
    }

    ranges.sort();

    while true {
        let mut changed = false;
        for i in 0..ranges.len()-1 {
            let (start, end) = ranges[i];
            let (next_start, next_end) = ranges[i+1];

            if next_start <= end {
                ranges[i] = (start, max(end, next_end));
                ranges.remove(i+1);
                changed = true;
                break;
            }
        }

        if !changed {
            break;
        }
    }


    for (start, end) in ranges {
        ans += end - start + 1;
    }


    println!("{}", ans);

}