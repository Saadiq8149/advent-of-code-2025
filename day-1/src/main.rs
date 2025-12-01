use std::fs::File;
use std::io::Read;
use std::path::Path;

fn main() {
    let input_path = Path::new("input.txt");
    let display = input_path.display();

    let mut file = match File::open(input_path) {
        Ok(file) => file,
        Err(error) => panic!("Failed to open {}: {}",display, error),
    };
    
    let mut file_contents = String::new();
    match file.read_to_string(&mut file_contents) {
        Err(error) => panic!("Failed to read {}: {}", display, error),
        Ok(_) => {}
    };

    let mut dial_position:i32 = 50;
    let mut password:i32 = 0;
    let actions: Vec<&str> = file_contents.split("\n").collect();
    for action in actions {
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
        if direction == 'L' && *dial_position > 0 {
            *dial_position -= 1;
        } else if direction == 'R' && *dial_position < 99 {
            *dial_position += 1;
        } else if *dial_position == 0 {
            *dial_position = 99;
        } else if *dial_position == 99 {
            *dial_position = 0;
        }

        if *dial_position == 0 {
            *password += 1;
        }
    }
}