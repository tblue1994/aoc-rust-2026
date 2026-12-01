use std::collections::HashMap;

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    let map = parse(input);

    let mut counts = map.iter().collect::<Vec<(&u64, &u64)>>();
    counts.sort_by(|a, b| b.1.cmp(a.1));
    Some(counts[..3].iter().map(|x| x.0).into_iter().product())
}

pub fn part_two(input: &str) -> Option<u64> {
    let map = parse(input);

    let mut counts = map.iter().collect::<Vec<(&u64, &u64)>>();
    counts.sort_by(|a, b| a.1.cmp(b.1));
    Some(counts[..3].iter().map(|x| x.0).into_iter().product())
}

pub fn parse(input: &str) -> HashMap<u64, u64> {
    let lines = input.lines();
    let mut map: HashMap<u64, u64> = HashMap::new();
    for l in lines {
        let id = l.parse::<u64>().unwrap();
        if let Some(x) = map.get_mut(&id) {
            *x += 1;
        } else {
            map.insert(id, 1);
        }
    }

    return map;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
