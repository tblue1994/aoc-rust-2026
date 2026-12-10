use std::{char, collections::HashSet};

advent_of_code::solution!(9);

pub fn part_one(input: &str) -> Option<u64> {
    let mut grid = parse(input);
    solve_known(&mut grid);
    Some(calculate_costs(&grid))
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut grid = parse(input);
    solve_known(&mut grid);
    for inner_vec in &grid {
        for val in inner_vec {
            print!("{} ", val);
        }
        println!(); // New line after each inner vector
    }
    // let mut visited = HashSet::new();
    // let expected_size = grid
    //     .iter()
    //     .map(|r| r.iter().filter(|c| **c != '#').count())
    //     .sum();
    println!();
    solve_known_2(&mut grid);
    for inner_vec in &grid {
        for val in inner_vec {
            print!("{} ", val);
        }
        println!(); // New line after each inner vector
    }
    //None
    Some(calculate_costs(&grid))
}

pub fn get_status(
    current: (usize, usize),
    xmod: isize,
    ymod: isize,
    grid: Vec<Vec<char>>,
    required_char: &[char],
) -> Option<bool> {
    if (current.0 == 0 && xmod == -1)
        || (current.0 == grid[0].len() - 1 && xmod == 1)
        || (current.1 == 0 && ymod == -1)
        || (current.1 == grid.len() - 1 && ymod == 1)
    {
        return None;
    }
    let c = grid[(current.1 as isize + ymod) as usize][(current.0 as isize + xmod) as usize];
    if required_char.contains(&c) {
        return Some(true);
    } else if c == '.' {
        return Some(false);
    }
    None
}

// pub fn get_status_2(
//     current: (usize, usize),
//     xmod: isize,
//     ymod: isize,
//     grid: Vec<Vec<char>>,
//     last: (usize, usize),
//     visited: &mut HashSet<(usize, usize)>,
//     required_char: &[char],
// ) -> Option<bool> {
//     if (current.0 == 0 && xmod == -1)
//         || (current.0 == grid[0].len() - 1 && xmod == 1)
//         || (current.1 == 0 && ymod == -1)
//         || (current.1 == grid.len() - 1 && ymod == 1)
//     {
//         return None;
//     } else if last
//         == (
//             (current.0 as isize + xmod) as usize,
//             (current.1 as isize + ymod) as usize,
//         )
//     {
//         return Some(true);
//     } else if visited.contains(&(
//         (current.0 as isize + xmod) as usize,
//         (current.1 as isize + ymod) as usize,
//     )) {
//         return None;
//     }
//     let c = grid[(current.1 as isize + ymod) as usize][(current.0 as isize + xmod) as usize];
//     if required_char.contains(&c) {
//         return Some(true);
//     } else if c == '.' {
//         return Some(false);
//     }
//     None
// }

pub fn get_char(a: Option<bool>, b: Option<bool>, c: char) -> Option<(char, bool)> {
    if a.is_none() || b.is_none() {
        None
    } else if a.is_some_and(|x| x) && b.is_some_and(|x| x) {
        Some((c, true))
    } else {
        Some((c, false))
    }
}

pub fn get_char_2(a: Option<bool>, b: Option<bool>, c: char) -> Option<(char, bool)> {
    if a.is_none() || b.is_none() {
        return None;
    } else if a.is_some_and(|x| x) && b.is_some_and(|x| x) {
        return Some((c, true));
    } else if (a.is_some_and(|x| x) && b.is_some_and(|x| !x))
        || a.is_some_and(|x| !x) && b.is_some_and(|x| x)
    {
        return Some((c, false));
    }
    None
}

pub fn calculate_costs(grid: &Vec<Vec<char>>) -> u64 {
    let mut total = 0;
    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            let char_cost = match grid[y][x] {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                _ => 0,
            };
            total += char_cost * (1 + y + (x * 1000));
        }
    }
    total as u64
}

pub fn parse(input: &str) -> Vec<Vec<char>> {
    input.lines().map(|l| l.chars().collect()).collect()
}

pub fn solve_known(grid: &mut Vec<Vec<char>>) -> bool {
    let mut has_changed = true;
    while has_changed {
        has_changed = false;
        for y in 0..grid.len() {
            for x in 0..grid[0].len() {
                if grid[y][x] != '.' {
                    continue;
                }
                let top = get_status((x, y), 0, -1, grid.clone(), &['F', '7', '|']);
                let bottom = get_status((x, y), 0, 1, grid.clone(), &['J', 'L', '|']);
                let left = get_status((x, y), -1, 0, grid.clone(), &['F', 'L', '-']);
                let right = get_status((x, y), 1, 0, grid.clone(), &['J', '7', '-']);
                let checks = [
                    get_char(top, bottom, '|'),
                    get_char(left, right, '-'),
                    get_char(top, right, 'L'),
                    get_char(top, left, 'J'),
                    get_char(left, bottom, '7'),
                    get_char(right, bottom, 'F'),
                ];
                let required = checks
                    .iter()
                    .filter(|x| x.is_some_and(|t| t.1))
                    .map(|x| x.unwrap().0)
                    .collect::<Vec<char>>();
                let optional = checks
                    .iter()
                    .filter(|x| x.is_some_and(|t| !t.1))
                    .map(|x| x.unwrap().0)
                    .collect::<Vec<char>>();
                if required.len() > 1 || (required.len() == 0 && optional.len() == 0) {
                    return false;
                }
                if required.len() == 1 {
                    grid[y][x] = required[0];
                    has_changed = true;
                } else if optional.len() == 1 {
                    grid[y][x] = optional[0];
                    has_changed = true;
                }
            }
        }
    }
    return true;
}

pub fn solve_known_2(grid: &mut Vec<Vec<char>>) -> bool {
    let expected_size = grid
        .iter()
        .map(|r| r.iter().filter(|c| **c != '#').count())
        .sum();
    let mut has_changed = true;
    while has_changed {
        has_changed = false;
        for y in 0..grid.len() {
            for x in 0..grid[0].len() {
                if grid[y][x] != '.' {
                    continue;
                }
                let top = get_status((x, y), 0, -1, grid.clone(), &['F', '7', '|']);
                let bottom = get_status((x, y), 0, 1, grid.clone(), &['J', 'L', '|']);
                let left = get_status((x, y), -1, 0, grid.clone(), &['F', 'L', '-']);
                let right = get_status((x, y), 1, 0, grid.clone(), &['J', '7', '-']);
                let checks = [
                    get_char_2(top, bottom, '|'),
                    get_char_2(left, right, '-'),
                    get_char_2(top, right, 'L'),
                    get_char_2(top, left, 'J'),
                    get_char_2(left, bottom, '7'),
                    get_char_2(right, bottom, 'F'),
                ];
                let required = checks
                    .iter()
                    .filter(|x| x.is_some_and(|t| t.1))
                    .map(|x| x.unwrap().0)
                    .collect::<Vec<char>>();
                let optional = checks
                    .iter()
                    .filter(|x| x.is_some_and(|t| !t.1))
                    .map(|x| x.unwrap().0)
                    .collect::<Vec<char>>();
                if required.len() > 1 {
                    return false;
                }
                if required.len() == 1 {
                    grid[y][x] = required[0];
                    has_changed = true;
                } else if optional.len() == 1 {
                    grid[y][x] = optional[0];
                    has_changed = true;
                } else if optional.len() == 2 {
                    let mut grids = vec![];
                    for o in optional {
                        let mut cloned = grid.clone();
                        cloned[y][x] = o;
                        if solve_known(&mut cloned) {
                            if is_valid(&cloned, expected_size) {
                                grids.push(cloned);
                            }
                        }
                    }
                    if grids.len() == 1 {
                        *grid = grids[0].clone();
                        has_changed = true
                    }
                }
            }
        }
    }
    return true;
}

// pub fn find_path(
//     grid: &mut Vec<Vec<char>>,
//     expected_size: usize,
//     current: (usize, usize),
//     last: (usize, usize),
//     distance: usize,
//     visited: &mut HashSet<(usize, usize)>,
// ) -> bool {
//     if current == (4, 5) {
//         print!("here");
//     }
//     if current == (0, 0) {
//         if distance == expected_size {
//             return true;
//         } else {
//             return false;
//         }
//     }
//     println!("{:?}", current);

//     if grid[current.1][current.0] == '.' {
//         let top = get_status_2(
//             current,
//             0,
//             -1,
//             grid.clone(),
//             last,
//             visited,
//             &['F', '7', '|'],
//         );
//         let bottom = get_status_2(current, 0, 1, grid.clone(), last, visited, &['J', 'L', '|']);
//         let left = get_status_2(
//             current,
//             -1,
//             0,
//             grid.clone(),
//             last,
//             visited,
//             &['F', 'L', '-'],
//         );
//         let right = get_status_2(current, 1, 0, grid.clone(), last, visited, &['J', '7', '-']);
//         let checks = [
//             get_char(top, bottom, '|'),
//             get_char(left, right, '-'),
//             get_char(top, right, 'L'),
//             get_char(top, left, 'J'),
//             get_char(left, bottom, '7'),
//             get_char(right, bottom, 'F'),
//         ];
//         let required = checks
//             .iter()
//             .filter(|x| x.is_some_and(|t| t.1))
//             .map(|x| x.unwrap().0)
//             .collect::<Vec<char>>();
//         let optional = checks
//             .iter()
//             .filter(|x| x.is_some_and(|t| !t.1))
//             .map(|x| x.unwrap().0)
//             .collect::<Vec<char>>();
//         if required.len() > 1 || (required.len() == 0 && optional.len() == 0) {
//             return false;
//         }
//         if required.len() == 1 {
//             visited.insert(current);
//             if find_path(
//                 grid,
//                 expected_size,
//                 get_next(required[0], current, last),
//                 current,
//                 distance + 1,
//                 visited,
//             ) {
//                 grid[current.1][current.0] = required[0];
//                 return true;
//             } else {
//                 visited.remove(&current);
//                 return false;
//             }
//         } else if optional.len() == 1 {
//             visited.insert(current);
//             if find_path(
//                 grid,
//                 expected_size,
//                 get_next(optional[0], current, last),
//                 current,
//                 distance + 1,
//                 visited,
//             ) {
//                 grid[current.1][current.0] = optional[0];
//                 return true;
//             } else {
//                 visited.remove(&current);
//                 return false;
//             }
//         } else {
//             visited.insert(current);
//             for c in optional {
//                 if find_path(
//                     grid,
//                     expected_size,
//                     get_next(c, current, last),
//                     current,
//                     distance + 1,
//                     visited,
//                 ) {
//                     grid[current.1][current.0] = c;
//                     return true;
//                 }
//             }
//             visited.remove(&current);
//             return false;
//         }
//     } else {
//         let next = get_next(grid[current.1][current.0], current, last);
//         visited.insert(current);
//         if !find_path(grid, expected_size, next, current, distance + 1, visited) {
//             visited.remove(&current);
//             return false;
//         } else {
//             return true;
//         }
//     }
// }

pub fn is_valid(grid: &Vec<Vec<char>>, max_len: usize) -> bool {
    let mut visited = HashSet::new();
    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            if !visited.contains(&(x, y)) {
                if grid[y][x] == '.' || grid[y][x] == '#' {
                    continue;
                }
                visited.insert((x, y));
                let nbors = get_next(grid[y][x], (x, y));
                for n in nbors {
                    if dfs(n, (x, y), grid.clone(), &mut visited) && visited.len() < max_len {
                        return false;
                    }
                }
            }
        }
    }
    true
}

pub fn dfs(
    node: (usize, usize),
    last: (usize, usize),
    grid: Vec<Vec<char>>,
    visited: &mut HashSet<(usize, usize)>,
) -> bool {
    visited.insert(node);
    let nbors = get_next(grid[node.1][node.0], node);
    for n in nbors.iter().filter(|x| *x != &last) {
        if visited.contains(n) {
            return true;
        } else {
            return dfs(*n, node, grid, visited);
        }
    }

    false
}

pub fn get_next(c: char, current: (usize, usize)) -> Vec<(usize, usize)> {
    match c {
        '|' => vec![(current.0, current.1 - 1), (current.0, current.1 + 1)],
        '-' => vec![(current.0 - 1, current.1), (current.0 + 1, current.1)],
        'F' => vec![(current.0 + 1, current.1), (current.0, current.1 + 1)],
        '7' => vec![(current.0 - 1, current.1), (current.0, current.1 + 1)],
        'L' => vec![(current.0 + 1, current.1), (current.0, current.1 - 1)],
        'J' => vec![(current.0 - 1, current.1), (current.0, current.1 - 1)],
        _ => vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(290521));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(662985));
    }
}
