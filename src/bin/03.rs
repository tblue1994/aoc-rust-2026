use std::{
    cmp::{max, min},
    collections::HashSet,
};

advent_of_code::solution!(3);

pub fn part_one(input: &str) -> Option<u64> {
    let (trees, max_x, max_y) = parse(input);
    let mut count = 0;
    for tree in trees.clone().into_iter() {
        let max_size = min(max_x - tree.0, max_y - tree.1);
        for s in 1..max_size + 1 {
            let pts = get_square(tree.0, tree.1, s);
            if check_square(&pts, &trees) {
                count += 1;
            }
        }
    }
    Some(count)
}

pub fn part_two(input: &str) -> Option<u64> {
    let (trees, max_x, max_y) = parse(input);
    let mut count = 0;
    for tree in trees.clone().into_iter() {
        let max_size = max(max_x - tree.0, max_y - tree.1);
        for s in 1..max_size + 1 {
            let pts = get_square(tree.0, tree.1, s);
            if check_square(&pts, &trees) {
                count += 1;
            }

            for rise in 1..s {
                let run = s - rise;
                let pts = get_rot_square(tree.0, tree.1, (rise, run));
                if pts.len() > 0 && check_square(&pts, &trees) {
                    count += 1;
                }
            }
        }
    }
    Some(count)
}

pub fn get_square(x: usize, y: usize, len: usize) -> Vec<(usize, usize)> {
    vec![(x, y), (x + len, y), (x, y + len), (x + len, y + len)]
}

pub fn get_rot_square(x: usize, y: usize, slope: (usize, usize)) -> Vec<(usize, usize)> {
    if let Some(y_minus) = y.checked_sub(slope.0) {
        vec![
            (x, y),
            (x + slope.0, y + slope.1),
            (x + slope.1, y_minus),
            (x + slope.1 + slope.0, y_minus + slope.1),
        ]
    } else {
        return vec![];
    }
}

pub fn check_square(pts: &[(usize, usize)], trees: &HashSet<(usize, usize)>) -> bool {
    for pt in pts {
        if !trees.contains(pt) {
            return false;
        }
    }
    true
}

pub fn parse(input: &str) -> (HashSet<(usize, usize)>, usize, usize) {
    let mut hash = HashSet::new();
    let lines = input.lines();
    let mut max_x = 0;
    let mut max_y = 0;
    for (x, line) in lines.into_iter().enumerate() {
        for (y, c) in line.chars().into_iter().enumerate() {
            if c == '#' {
                hash.insert((x, y));
            }
            max_y = y;
        }
        max_x = x;
    }
    (hash, max_x, max_y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(5));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }
}
