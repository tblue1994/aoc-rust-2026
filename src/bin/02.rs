advent_of_code::solution!(2);

pub fn part_one(input: &str) -> Option<u64> {
    let path = parse(input);
    get_travel(&path)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut path = parse(input);
    let order = Vec::from(['o', 'y', 'g', 'b', 'v', 'r']);
    path.sort_by(|a, b| {
        let a_val = order.iter().position(|n| n == a).unwrap();
        let b_val = order.iter().position(|n| n == b).unwrap();
        b_val.cmp(&a_val)
    });
    get_travel(&path)
}

pub fn parse(input: &str) -> Vec<char> {
    input.lines().next().unwrap().chars().collect()
}

pub fn get_travel(path: &[char]) -> Option<u64> {
    let waypoints = Vec::from(['r', 'o', 'y', 'g', 'b', 'v']);
    let mut postion = 0;
    let mut travel: u64 = 0;
    for c in path {
        let next = waypoints.iter().position(|n| n == c).unwrap();
        if postion < next {
            travel += (next - postion) as u64;
        } else {
            travel += (next + 6 - postion) as u64;
        }
        postion = next;
    }
    Some(travel)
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
        assert_eq!(result, Some(32));
    }
}
