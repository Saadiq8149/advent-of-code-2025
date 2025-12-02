use std::fs::read_to_string;

fn is_invalid_id(id: i128) -> bool { 
    let num_str = id.to_string();
    let mut current_pattern = String::new();

    for ch in num_str.chars() {
        current_pattern.push(ch);

        if current_pattern.len() == num_str.len() {
            break;
        }

        let count = num_str.match_indices(&current_pattern).count();

        if count > 1 && count * current_pattern.len() == num_str.len() {
            return true;
        }
    }

    false
}

fn main() {
    let input = read_to_string("input.txt").unwrap();
    let id_ranges: Vec<String> = input.split(",").map(|s| s.to_string()).collect();

    let mut invalid_ids = 0;

    for range in id_ranges {
        let lower = range.split("-").collect::<Vec<&str>>()[0].parse::<i128>().unwrap();
        let upper = range.split("-").collect::<Vec<&str>>()[1].parse::<i128>().unwrap();
        
        for num in lower..=upper {
            if is_invalid_id(num) {
                invalid_ids += num;
            }
        }
    }

    println!("Invalid IDs: {}", invalid_ids);
}