use std::collections::{HashMap, HashSet, VecDeque};

advent_of_code::solution!(6);

// pub struct Node {
//     value: u64,
//     edges: HashSet<u64>,
// }

pub fn part_one(input: &str) -> Option<u64> {
    let mut graph = parse_graph(input);
    while graph.len() > 1 {
        let cloned = graph.clone();
        let outside = cloned.iter().filter(|x| x.1.len() < 4).map(|x| x.0);
        for x in outside {
            graph.remove(&x);
            graph.iter_mut().for_each(|node| node.1.retain(|v| v != x));
        }
    }

    Some(*graph.keys().next().unwrap())
}

pub fn part_two(input: &str) -> Option<String> {
    part_two_sub(
        input,
        vec![(1, (47, 30)), (2, (29, 59)), (3, (56, 35))],
        2026,
    )
}

pub fn part_two_sub(input: &str, known_loc: Vec<(u64, (i64, i64))>, target: u64) -> Option<String> {
    let graph = parse_graph(input);
    let mut hash: HashSet<(i64, i64)> = HashSet::new();
    for (id, loc) in known_loc {
        //perform BFS
        let mut visited: HashSet<u64> = HashSet::from([id]);
        let mut states = VecDeque::from([(id, 0)]);
        let mut distance = 0;
        let mut circle: HashSet<(i64, i64)> = HashSet::new();

        while let Some(state) = states.pop_front() {
            let edges = graph.get(&state.0).unwrap();
            if edges.contains(&target) {
                distance = state.1 + 1;
                break;
            }
            for e in edges {
                if !visited.contains(e) {
                    visited.insert(*e);
                    states.push_back((*e, state.1 + 1));
                }
            }
        }
        for x in 0..distance + 1 {
            let y = distance - x;
            circle.insert((loc.0 + x, loc.1 + y));
            circle.insert((loc.0 + x, loc.1 - y));
            circle.insert((loc.0 - x, loc.1 + y));
            circle.insert((loc.0 - x, loc.1 - y));
        }
        if hash.is_empty() {
            hash = circle;
        } else {
            hash = hash.intersection(&circle).copied().collect();
        }
    }
    let loc = hash.iter().next().unwrap();
    Some(format!("{},{}", loc.0, loc.1))
}

pub fn parse_graph(input: &str) -> HashMap<u64, HashSet<u64>> {
    let mut graph: HashMap<u64, HashSet<u64>> = HashMap::new();
    for line in input.lines() {
        let mut def = line.split("-");
        let base_node = def.next().unwrap().parse::<u64>().unwrap();
        let edges_list = def.next().unwrap();
        let edges: Vec<u64> = edges_list
            .split(",")
            .map(|x| x.parse::<u64>().unwrap())
            .collect();
        graph
            .entry(base_node)
            .and_modify(|x| x.extend(&edges))
            .or_insert(edges.iter().copied().collect());

        for edge in edges {
            graph
                .entry(edge)
                .and_modify(|x| {
                    x.insert(base_node);
                })
                .or_insert(HashSet::from([base_node]));
        }
    }
    graph
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let result = part_two_sub(
            &advent_of_code::template::read_file("examples", DAY),
            vec![(1, (11, 20)), (2, (10, 22)), (3, (12, 20))],
            7,
        );
        assert_eq!(result, Some("12,22".to_string()));
    }
}
