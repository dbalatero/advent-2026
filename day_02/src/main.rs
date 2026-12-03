use std::collections::HashMap;

const ROBOT_PROGRAM: &str = "vygyrrvgvggvyogooyvgrygvygyyyygvyyvgogyyrgvrggoyyvgvgvrovvygoyrygroggyvgvoyyorggoygovgygvgygvyrvyrryyvyvgyyorvvyyvrygvvvvyggvggygvovygogyvyvovyoyggvrvgvvggyogvvooyryyggyvyygrgygvgvgryyyyvvvyogrvyyoggyyvvovrvygrvyvgrgrvvovvygrrvogrgggryyvggvyggogyoryvgyyvovvggyvgvyoogygroyvvggyoyvgvoogvgyyygrgyvvrrgoovgyggogryryvgygvyrgvorygyyogggovyyyyvyvgyvgyvygoovgvooryroyygvvvvovgoyyygvyrovrvggovvgooyygovyovgyrgyyvygyovoygvyvggoyrygrygoryrvryvvyrryoygggovvyyvgogyyyovvygvygggyoyyvvryyvyggvrygyvgoyygvvgogvvooyvyyygyvvvvoovvvgrvgvgyvgvygvyyvvvgoyyoygovgvrgygggroygyoooyvrggvoyggyvrvvyryyoyygvyvgroyvyvoyovrvvvvvyygyvvrvyygrvvryvrovvoyoyyooyygggvvrrgygvvvygyoyyyyovggyvyyyvvvryogyygyvggvgoyrggyyyoorvygyvgogyrggggggyroogvgygvgggyyyyrovoygovrrrggggyyvvrvgygyyvvvvvyoggryrogyvrgvygrggrryyrvvogvgggyvvygoryygogovgyyyooyvvyggyrgryogvoyvryggovvvrrrgyggvrrgryyoryvgryoyyvyvvoovygvrgvooygyvyyryvgvvyrvvyygrrrygoryrvgvorvroyrvygggyygyvyyyrygyrvgyoyyyvgvyyvyvgryygvoggyyrygyoryroyyygvgyggovyyvgvvyvygvroyyygggvgvrygrrvrgyogyogvygroyvgy";

fn furthest_chars_for(color: char) -> Vec<char> {
    let colors = vec!['r', 'o', 'y', 'g', 'b', 'v'];
    let mut distances: Vec<(char, i32)> = Vec::new();

    for current in colors {
        let value = distance(color, current);
        distances.push((current, value));
    }

    distances.sort_by_key(|a| std::cmp::Reverse(a.1));
    distances.into_iter().map(|(c, _)| c).collect()
}

fn position(color: char) -> i32 {
    match color {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("bad char"),
    }
}

fn distance(current_color: char, next_color: char) -> i32 {
    let current_position = position(current_color);
    let next_position = position(next_color);

    let diff = next_position - current_position;

    if diff <= 0 { diff + 6 } else { diff }
}

fn program_distance(input: &str) -> i32 {
    let mut current_color: char = 'r';
    let mut total: i32 = 0;

    for next_color in input.chars() {
        let computed_distance = distance(current_color, next_color);

        total = total.checked_add(computed_distance).unwrap();
        current_color = next_color;
    }

    total
}

/// Given a program string, rearrange it so it is "optimal" for part 2
fn rearrange_program(input: &str) -> String {
    let mut counts: HashMap<char, i32> = HashMap::new();
    for char in input.chars() {
        let count: i32 = counts.get(&char).copied().unwrap_or(0);
        counts.insert(char, count + 1);
    }

    let mut current_char = 'r';
    let mut new_program = String::from("");

    while !counts.is_empty() {
        let furthest_chars = furthest_chars_for(current_char);

        for char in furthest_chars {
            if counts.contains_key(&char) {
                let count = counts.get(&char).unwrap();
                new_program.extend(std::iter::repeat_n(char, *count as usize));
                counts.remove(&char);
                current_char = char;
                break;
            }
        }
    }

    new_program
}

fn main() {
    let total: i32 = program_distance(ROBOT_PROGRAM);
    println!("original total: {total}");

    let rearranged = rearrange_program(ROBOT_PROGRAM);
    let shitty_total: i32 = program_distance(&rearranged);

    println!("shitty total: {shitty_total}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn furthest_chars_for_r() {
        assert_eq!(furthest_chars_for('r'), vec!['r', 'v', 'b', 'g', 'y', 'o']);
    }

    #[test]
    fn rearrange_example_1() {
        assert_eq!(rearrange_program("rybryb"), "rrbbyy");
    }

    #[test]
    fn rearrange_example_2() {
        assert_eq!(rearrange_program("vrvbvg"), "rvvvbg");
    }

    #[test]
    fn test_example_1() {
        assert_eq!(program_distance("obbvb"), 16);
    }

    #[test]
    fn test_example_2() {
        assert_eq!(program_distance("roygbv"), 11);
    }

    #[test]
    fn distance_test_cases() {
        let cases = vec![
            ('o', 'o', 6),
            ('r', 'o', 1),
            ('o', 'b', 3),
            ('b', 'v', 1),
            ('v', 'b', 5),
        ];

        for (current_color, next_color, expected_distance) in cases {
            assert_eq!(distance(current_color, next_color), expected_distance);
        }
    }
}
