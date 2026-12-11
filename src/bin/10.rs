use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
};

advent_of_code::solution!(10);

pub fn part_one(input: &str) -> Option<u64> {
    let grid: Vec<Vec<char>> = input.lines().map(|l| l.chars().collect()).collect();
    let mut total = 1;
    let mut group_total = 0;
    for y in 0..grid.len() {
        if grid[y].len() == 0 {
            total *= group_total;
            group_total = 0;
        }
        for x in 0..grid[y].len() {
            if grid[y][x] == '@' {
                //calculate path length
                let mut visited = HashSet::new();
                group_total += find_path((x, y), 0, &grid, &mut visited).unwrap();
            }
        }
    }
    Some(total * group_total)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut grid: Vec<Vec<char>> = input.lines().map(|l| l.chars().collect()).collect();
    let mut total = 1;
    let mut bots = vec![];
    let mut shelters = vec![];
    for y in 0..grid.len() {
        if grid[y].contains(&'@') {
            for x in 0..grid[y].len() {
                if grid[y][x] == '@' {
                    bots.push((x, y));
                    grid[y][x] = '.';
                }
            }
        }
        if grid[y].contains(&'S') {
            for x in 0..grid[y].len() {
                if grid[y][x] == 'S' {
                    shelters.push((x, y));
                }
            }
            let mut min_dist: isize = 100000000000000;
            let mut known_states: HashMap<Vec<(usize, usize)>, isize> = HashMap::new();
            known_states.insert(bots.clone(), 0);
            let h = get_h_2(&bots, &grid);
            let mut q = BinaryHeap::new();
            q.push(Reverse((h, 0, bots.clone())));
            while let Some(Reverse(qwerty)) = q.pop() {
                let dist = qwerty.1;
                let state = qwerty.2;
                let previous = known_states.get(&state.clone());
                if dist > *previous.unwrap() {
                    continue;
                }

                if state.iter().all(|x| grid[x.1][x.0] == 'S') && dist < min_dist {
                    total *= dist;
                    break;
                }

                let next_states = get_next_states(state.as_slice(), &grid);
                for x in next_states {
                    let old = known_states.get(&x);
                    if old.is_none() || old.is_some_and(|q| *q > dist + 1) {
                        known_states.entry(x.clone()).or_insert(dist + 1);
                        q.push(Reverse((get_h_2(&x, &grid) + dist + 1, dist + 1, x)));
                    }
                }
            }

            shelters.clear();
            bots.clear();
        }
    }
    Some(total as u64)
}

pub fn find_path(
    node: (usize, usize),
    length: u64,
    grid: &Vec<Vec<char>>,
    visited: &mut HashSet<(usize, usize)>,
) -> Option<u64> {
    if grid[node.1][node.0] == 'S' {
        return Some(length);
    }
    if grid[node.1][node.0] == '#' || visited.contains(&node) {
        return None;
    }
    visited.insert(node);
    let neighbors = vec![
        (node.0 - 1, node.1),
        (node.0 + 1, node.1),
        (node.0, node.1 - 1),
        (node.0, node.1 + 1),
    ];
    for n in neighbors {
        let x = find_path(n, length + 1, grid, visited);
        if x.is_some() {
            return x;
        }
    }
    return None;
}

pub fn get_next_states(locs: &[(usize, usize)], grid: &Vec<Vec<char>>) -> Vec<Vec<(usize, usize)>> {
    let mut new_states = vec![];
    for x in [(-1, 0), (1, 0), (0, 1), (0, -1)] {
        let new_state = locs
            .iter()
            .map(|loc| {
                let n = (
                    (loc.0 as isize + x.0) as usize,
                    (loc.1 as isize + x.1) as usize,
                );
                if grid[n.1][n.0] == '#' {
                    return *loc;
                } else {
                    return n;
                }
            })
            .collect();
        new_states.push(new_state);
    }
    new_states
}

pub fn get_h(b: &[(usize, usize)], s: &[(usize, usize)]) -> isize {
    let mut max_manhatten = 0;
    for (i, x) in b.iter().enumerate() {
        let y = s[i];
        let mat = (x.0 as isize - y.0 as isize).abs() + (x.1 as isize - y.1 as isize).abs();
        if max_manhatten < mat {
            max_manhatten = mat
        }
    }

    max_manhatten
}

pub fn get_h_2(b: &[(usize, usize)], grid: &Vec<Vec<char>>) -> isize {
    let mut max = 0;
    for x in b {
        let mut visited = HashSet::new();
        let dist = find_path(*x, 0, grid, &mut visited).unwrap();
        if dist > max {
            max = dist;
        }
    }

    max as isize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(48384));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(11424));
    }
}
