use std::collections::HashMap;
use std::fs;

fn read_numbers() -> Vec<i32> {
    fs::read_to_string("./input.txt")
        .expect("file is there")
        .trim()
        .split("\n")
        .map(|item| item.parse::<i32>().unwrap())
        .collect()
}

fn main() {
    let mut counts: HashMap<i32, i32> = HashMap::new();

    for num in read_numbers() {
        let count = counts.get(&num).copied().unwrap_or(0);
        counts.insert(num, count.checked_add(1).expect("no overflow"));
    }

    let mut sorted: Vec<_> = counts.iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(a.1));

    let result: i32 = sorted.iter().take(3).map(|item| item.0).product();
    println!("top 3 result: {result}");

    sorted.reverse();
    let least_result: i32 = sorted.iter().take(3).map(|item| item.0).product();
    println!("bottom 3 result: {least_result}");
}
