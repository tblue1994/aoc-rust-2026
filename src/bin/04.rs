advent_of_code::solution!(4);

pub fn part_one(input: &str) -> Option<u64> {
    let barcodes = parse(input);
    let mut total = 0;
    for barcode in barcodes {
        total += get_min_barcode(barcode);
    }
    Some(total)
}

pub fn part_two(input: &str) -> Option<u64> {
    let barcodes = parse(input);

    Some(get_min_barcode(&barcodes.join("")))
}

pub fn parse(input: &str) -> Vec<&str> {
    input.lines().collect()
}

pub fn get_min_barcode(full_barcode: &str) -> u64 {
    let trimmed = full_barcode.trim_matches('?');
    if trimmed.len() == 0 {
        return 1;
    }
    for min in 1..trimmed.len() {
        if valid_min_len(&trimmed[..min], &trimmed[min..]) {
            return min as u64;
        }
    }
    trimmed.len() as u64
}

pub fn valid_min_len(min: &str, rest: &str) -> bool {
    if rest.len() == 0 {
        return true;
    }
    if min.len() < rest.len() {
        if matches(min, &rest[..min.len()]) {
            let filled = fill_anys(min, &rest[..min.len()]);
            return valid_min_len(&filled, &rest[min.len()..]);
        }
        return false;
    }

    if matches(rest, &min[..rest.len()]) {
        return true;
    }
    false
}
pub fn fill_anys(a: &str, b: &str) -> String {
    let mut new_str = String::from("");
    for i in 0..a.len() {
        let a_i = a.chars().nth(i).unwrap();
        let b_i = b.chars().nth(i).unwrap();
        if a_i == b_i || a_i != '?' {
            new_str.push(a_i);
        } else {
            new_str.push(b_i);
        }
    }
    new_str
}

pub fn matches(a: &str, b: &str) -> bool {
    if a.len() != b.len() {
        return false;
    }
    for i in 0..a.len() {
        let a_i = a.chars().nth(i).unwrap();
        let b_i = b.chars().nth(i).unwrap();
        if a_i == '?' || b_i == '?' || a_i == b_i {
            continue;
        }
        return false;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(29));
    }
}
