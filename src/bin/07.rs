use std::collections::{HashMap, VecDeque};

use regex::Regex;

advent_of_code::solution!(7);

pub fn part_one(input: &str) -> Option<String> {
    find_loc(input, "SHOVEL")
}

pub fn part_two(input: &str) -> Option<String> {
    //find_loc(input, "X")
    None
}

pub fn find_loc(input: &str, target: &str) -> Option<String> {
    let mut locations: VecDeque<String> = input.lines().map(|x| x.to_string()).collect();
    let mut location_map: HashMap<String, (i64, i64)> = HashMap::new();

    while let Some(loc_desc) = locations.pop_front() {
        if location_map.contains_key(target) {
            break;
        }
        if loc_desc.contains("is at") {
            let re_at = Regex::new(r"([A-Z]+) is at ([0-9]+),([0-9]+)").unwrap();
            let caps = re_at.captures(&loc_desc).unwrap();
            let node_name = caps.get(1).map_or("", |m| m.as_str());
            let x = caps
                .get(2)
                .map_or("", |m| m.as_str())
                .parse::<i64>()
                .unwrap();
            let y = caps
                .get(3)
                .map_or("", |m| m.as_str())
                .parse::<i64>()
                .unwrap();
            location_map.insert(node_name.to_string(), (x, y));
        } else if loc_desc.contains("is between") {
            let re_at = Regex::new(r"([A-Z]+) is between ([A-Z]+) and ([A-Z]+)").unwrap();
            let caps = re_at.captures(&loc_desc).unwrap();
            let node_name = caps.get(1).map_or("", |m| m.as_str());
            let node_1 = caps.get(2).map_or("", |m| m.as_str());
            let node_2 = caps.get(3).map_or("", |m| m.as_str());
            if location_map.contains_key(node_name)
                && (location_map.contains_key(node_1) || location_map.contains_key(node_2))
            {
                let node_loc = location_map.get(node_name).unwrap();
                let loc_1 = location_map.get(node_1);
                let loc_2 = location_map.get(node_2);
                if loc_1.is_some() {
                    location_map.insert(
                        node_2.to_string(),
                        (
                            2 * node_loc.0 - loc_1.unwrap().0,
                            2 * node_loc.1 - loc_1.unwrap().1,
                        ),
                    );
                } else {
                    location_map.insert(
                        node_1.to_string(),
                        (
                            2 * node_loc.0 - loc_2.unwrap().0,
                            2 * node_loc.1 - loc_2.unwrap().1,
                        ),
                    );
                }
                continue;
            }

            if !location_map.contains_key(node_1) || !location_map.contains_key(node_2) {
                // if location_map.contains_key(node_1) {
                //     let loc = location_map.get(node_1).unwrap();
                //     locations.push_back(format!(
                //         "{} is 2*({})-{},{}",
                //         node_2, node_name, loc.0, loc.1
                //     ));
                // }
                // if location_map.contains_key(node_2) {
                //     let loc = location_map.get(node_2).unwrap();
                //     locations.push_back(format!(
                //         "{} is 2*({})-{},{}",
                //         node_1, node_name, loc.0, loc.1
                //     ));
                // }

                locations.push_back(loc_desc);
                continue;
            }
            let loc_1 = location_map.get(node_1).unwrap();
            let loc_2 = location_map.get(node_2).unwrap();
            location_map.insert(
                node_name.to_string(),
                ((loc_1.0 + loc_2.0) / 2, (loc_1.1 + loc_2.1) / 2),
            );
        } else if loc_desc.contains("from") {
            //from case
            let re_at =
                Regex::new(r"([A-Z]+) is \+?(-?[0-9]+),\+?(-?[0-9]+) from ([A-Z]+)").unwrap();
            let caps = re_at.captures(&loc_desc).unwrap();
            let node_name = caps.get(1).map_or("", |m| m.as_str());
            let x_mod = caps
                .get(2)
                .map_or("", |m| m.as_str())
                .parse::<i64>()
                .unwrap();
            let y_mod = caps
                .get(3)
                .map_or("", |m| m.as_str())
                .parse::<i64>()
                .unwrap();
            let node_1 = caps.get(4).map_or("", |m| m.as_str());
            if location_map.contains_key(node_name) && !location_map.contains_key(node_1) {
                let loc_node = location_map.get(node_name).unwrap();
                location_map.insert(node_1.to_string(), (loc_node.0 - x_mod, loc_node.1 - y_mod));
                continue;
            }
            if !location_map.contains_key(node_1) {
                locations.push_back(loc_desc);
                continue;
            }
            let loc_1 = location_map.get(node_1).unwrap();
            location_map.insert(node_name.to_string(), (loc_1.0 + x_mod, loc_1.1 + y_mod));
        }
        //else {
        //     let re_at = Regex::new(r"([A-Z, ]+) is 2.*").unwrap();
        //     let caps = re_at.captures(&loc_desc).unwrap();
        //     let node_name = caps.get(1).map_or("", |m| m.as_str());
        //     // if !location_map.contains_key(node_name) {
        //     //     locations.push_back(loc_desc);
        //     // }
        // }
    }

    let target_loc = location_map.get(target).unwrap();
    let loc_string = format!("{},{}", target_loc.0, target_loc.1);
    Some(loc_string)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("10185,13797".to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
