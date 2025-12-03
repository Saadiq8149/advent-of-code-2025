use std::fs::read_to_string;

fn main() {
    let content = read_to_string("input.txt").unwrap();

    let mut ans: i128 = 0;

    for line in content.lines() {
        let chr_array = line.chars().collect::<Vec<char>>();
        
        let mut max_combination: [i128; 12] = [-1; 12];

        for i in 0..chr_array.len() {
            let num = chr_array[i].to_digit(10).unwrap() as i128;
            for j in 0..12 {
                println!("{:?}", max_combination);
                if num > max_combination[j] &&  12 - j  <= chr_array.len() - i {
                    max_combination[j] = num;

                    for k in j+1..12 {
                        max_combination[k] = -1;
                    }

                    break;
                } else if 12 - j > chr_array.len() - i && max_combination[j] == -1 {
                    max_combination[j] = num;
                    break;
                }
            }
        }
        for i in 0..12 {
            if max_combination[i] > -1 {
                ans += max_combination[i] * 10_i128.pow(11 - i as u32);
            }
        }

    }
    println!("Ans: {}", ans);
    
}