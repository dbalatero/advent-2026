const ROBOT_PROGRAM: &str = "vygyrrvgvggvyogooyvgrygvygyyyygvyyvgogyyrgvrggoyyvgvgvrovvygoyrygroggyvgvoyyorggoygovgygvgygvyrvyrryyvyvgyyorvvyyvrygvvvvyggvggygvovygogyvyvovyoyggvrvgvvggyogvvooyryyggyvyygrgygvgvgryyyyvvvyogrvyyoggyyvvovrvygrvyvgrgrvvovvygrrvogrgggryyvggvyggogyoryvgyyvovvggyvgvyoogygroyvvggyoyvgvoogvgyyygrgyvvrrgoovgyggogryryvgygvyrgvorygyyogggovyyyyvyvgyvgyvygoovgvooryroyygvvvvovgoyyygvyrovrvggovvgooyygovyovgyrgyyvygyovoygvyvggoyrygrygoryrvryvvyrryoygggovvyyvgogyyyovvygvygggyoyyvvryyvyggvrygyvgoyygvvgogvvooyvyyygyvvvvoovvvgrvgvgyvgvygvyyvvvgoyyoygovgvrgygggroygyoooyvrggvoyggyvrvvyryyoyygvyvgroyvyvoyovrvvvvvyygyvvrvyygrvvryvrovvoyoyyooyygggvvrrgygvvvygyoyyyyovggyvyyyvvvryogyygyvggvgoyrggyyyoorvygyvgogyrggggggyroogvgygvgggyyyyrovoygovrrrggggyyvvrvgygyyvvvvvyoggryrogyvrgvygrggrryyrvvogvgggyvvygoryygogovgyyyooyvvyggyrgryogvoyvryggovvvrrrgyggvrrgryyoryvgryoyyvyvvoovygvrgvooygyvyyryvgvvyrvvyygrrrygoryrvgvorvroyrvygggyygyvyyyrygyrvgyoyyyvgvyyvyvgryygvoggyyrygyoryroyyygvgyggovyyvgvvyvygvroyyygggvgvrygrrvrgyogyogvygroyvgy";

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

fn main() {
    let total: i32 = program_distance(ROBOT_PROGRAM);
    println!("total: {total}");
}

mod tests {
    use super::*;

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
