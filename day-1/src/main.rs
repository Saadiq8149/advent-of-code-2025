use std::fs::read_to_string;

fn main() {
    let contents = read_to_string("input.txt").unwrap();

    let mut dial_position:i32 = 50;
    let mut password:i32 = 0;

    for action in contents.lines() {
        if action.is_empty() {
            continue;
        }
        update_dial_position(&mut dial_position, action, &mut password);
    }

    println!("Password: {}", password);
}

fn update_dial_position(dial_position: &mut i32, action: &str, password: &mut i32) {
    let direction = action.chars().next().unwrap();
    let distance = action[1..].parse::<i32>().unwrap();

    for _ in 0..distance {
        println!("Dial position: {}", *dial_position);
        match direction {
            'L' => *dial_position = if *dial_position == 0 {99} else {*dial_position - 1},
            'R' => *dial_position = if *dial_position == 99 {0} else {*dial_position + 1},
            _ => panic!("Invalid direction: {}", direction),
        }

        if *dial_position == 0 {
            *password += 1;
        }
    }
}