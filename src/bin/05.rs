use std::collections::{HashSet, VecDeque};

advent_of_code::solution!(5);

pub fn part_one(input: &str) -> Option<u64> {
    let buttons = parse(input);
    let mut visited: HashSet<u64> = HashSet::new();
    let mut states = VecDeque::from([(0, 0)]);

    while let Some(state) = states.pop_front() {
        if state.1 >= 3 {
            continue;
        }
        for button in buttons.clone() {
            let value = push_button(state.0.to_string(), button);
            if visited.insert(value) {
                states.push_back((value, state.1 + 1));
            }
        }
    }
    Some(visited.into_iter().sum())
}

pub fn part_two(input: &str) -> Option<u64> {
    let buttons = parse(input);
    let mut visited: HashSet<u64> = HashSet::new();
    let mut states = VecDeque::from([0]);

    while let Some(state) = states.pop_front() {
        for button in buttons.clone() {
            let value = push_button(state.to_string(), button);
            if visited.insert(value) {
                states.push_back(value);
            }
        }
    }
    Some(visited.into_iter().sum())
}

pub fn push_button(current: String, pushed: String) -> u64 {
    let mut output = current.clone();
    if pushed.contains("->") {
        output = output.replace(
            pushed.chars().nth(0).unwrap(),
            &pushed.chars().nth(pushed.len() - 1).unwrap().to_string(),
        )
    } else if pushed.contains("*") {
        let output_num = output.parse::<u64>().unwrap();
        let pushed_num = pushed[1..].parse::<u64>().unwrap();
        output = (output_num * pushed_num).to_string();
    } else if pushed.contains("/") {
        let output_num = output.parse::<u64>().unwrap();
        let pushed_num = pushed[1..].parse::<u64>().unwrap();
        output = (output_num / pushed_num).to_string();
    } else if pushed == "oct" {
        let output_num = output.parse::<u64>().unwrap();
        output = format!("{output_num:o}")
    } else if pushed == "bksp" {
        output.pop();
    } else {
        output += &pushed;
    }

    if output.is_empty() || output.len() > 4 {
        return 0;
    }
    output.parse().unwrap()
}

pub fn push_buttons(
    current: String,
    pushed: String,
    buttons: &[String],
    mut pushes: u64,
    max_pushes: u64,
    visited: &mut HashSet<u64>,
) {
    if pushes >= max_pushes {
        return;
    }
    let mut output = current.clone();
    if pushed.contains("->") {
        output = output.replace(
            pushed.chars().nth(0).unwrap(),
            &pushed.chars().nth(pushed.len() - 1).unwrap().to_string(),
        )
    } else if pushed.contains("*") {
        let output_num = output.parse::<u64>().unwrap();
        let pushed_num = pushed[1..].parse::<u64>().unwrap();
        output = (output_num * pushed_num).to_string();
    } else if pushed.contains("/") {
        let output_num = output.parse::<u64>().unwrap();
        let pushed_num = pushed[1..].parse::<u64>().unwrap();
        output = (output_num / pushed_num).to_string();
    } else if pushed == "oct" {
        let output_num = output.parse::<u64>().unwrap();
        output = format!("{output_num:o}")
    } else if pushed == "bksp" {
        output.pop();
    } else {
        output += &pushed;
    }

    if output.is_empty() || !visited.insert(output.parse::<u64>().unwrap()) {
        return;
    }
    pushes += 1;
    for button in buttons {
        push_buttons(
            output.parse::<u64>().unwrap().to_string(),
            button.to_string(),
            buttons,
            pushes,
            max_pushes,
            visited,
        );
    }
}

pub fn parse(input: &str) -> Vec<String> {
    input
        .lines()
        .next()
        .unwrap()
        .split(" ")
        .collect::<Vec<&str>>()
        .into_iter()
        .map(|x| x.replace("[", "").replace("]", ""))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}
