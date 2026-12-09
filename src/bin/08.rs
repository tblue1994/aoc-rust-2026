advent_of_code::solution!(8);

pub fn part_one(input: &str) -> Option<String> {
    let inputs = parse(input);
    let seed = inputs[0];
    let start: usize = inputs[1].parse().unwrap();
    let length: usize = inputs[2].parse().unwrap();
    generate_password(seed, start, length)
}

pub fn part_two(input: &str) -> Option<String> {
    let inputs = parse(input);
    let seed = inputs[0];
    let start: usize = inputs[1].parse::<usize>().unwrap() + 100000000000000;
    let length: usize = inputs[2].parse().unwrap();
    generate_password(seed, start, length)
}

pub fn parse(input: &str) -> Vec<&str> {
    input
        .lines()
        .map(|l| l.split(": ").last().unwrap())
        .collect()
}

pub fn generate_password(seed: &str, start: usize, length: usize) -> Option<String> {
    let mut current = seed.to_string();
    let mut index = 1;

    let mut needed_len = 1;
    for i in 1.. {
        let triang = (i * (i + 1)) / 2;
        if triang >= start + length {
            needed_len = i + 1;
            break;
        }
    }

    while current.len() < needed_len * 2 {
        let next = current[index - 1..((2 * index) - 1)].to_string();
        current.push_str(&next.chars().rev().collect::<String>());
        index += 1;
    }
    //let add_ons = &current[seed.len()..];
    let mut password = String::from("");
    let mut min_triag = 1;
    for x in start - seed.len()..start - seed.len() + length {
        for i in min_triag.. {
            let triang = (i * (i + 1)) / 2;
            if triang >= x {
                let diff = triang - x;
                password.push(current.chars().nth(i - 1 + diff).unwrap());
                min_triag = i;
                break;
            }
        }
    }

    Some(password)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("dceacbed".to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("edebcaac".to_string()));
    }
}
