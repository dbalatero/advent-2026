use std::cmp::{max, min};
use std::fs;

/// Converts a map to a row/col 2d matrix
fn map_to_vec_grid(map: &str) -> Vec<Vec<char>> {
    map.split("\n").map(|item| item.chars().collect()).collect()
}

fn count_squares_from(grid: &Vec<Vec<char>>, row: usize, col: usize) -> usize {
    let rows = grid.len();
    let cols = grid[0].len();

    // Figure out how many squares are even possible in the horizontal or
    // vertical direction
    let max_horizontal = cols - col - 1;
    let max_vertical = rows - row - 1;
    let max_checks = max(0, min(max_horizontal, max_vertical));

    if max_checks == 0 {
        return 0;
    }

    let mut total: usize = 0;

    for offset in 1..(max_checks + 1) {
        let squares = [
            grid[row][col],
            grid[row][col + offset],
            grid[row + offset][col],
            grid[row + offset][col + offset],
        ];

        if squares.iter().all(|c| *c == '#') {
            total = total.checked_add(1).unwrap();
        }
    }

    total
}

fn count_squares_in_board(map: &str) -> usize {
    let grid = map_to_vec_grid(map);
    let mut count: usize = 0;

    for row in 0..grid.len() {
        for col in 0..grid[row].len() {
            count = count
                .checked_add(count_squares_from(&grid, row, col))
                .unwrap();
        }
    }

    count
}

fn main() {
    let contents = fs::read_to_string("./input.txt").expect("file is there");
    let map: &str = contents.trim();

    let count = count_squares_in_board(map);

    println!("Squares: {count}");
}

#[cfg(test)]
mod tests {
    use super::*;

    mod map_to_grid {
        use super::*;

        #[test]
        fn converts_grid_ok() {
            let map = concat!("#...#\n", ".....\n", ".....\n", ".....\n", "#...#",);
            let grid = map_to_vec_grid(map);

            assert_eq!(
                grid,
                vec![
                    vec!['#', '.', '.', '.', '#'],
                    vec!['.', '.', '.', '.', '.'],
                    vec!['.', '.', '.', '.', '.'],
                    vec!['.', '.', '.', '.', '.'],
                    vec!['#', '.', '.', '.', '#'],
                ]
            );
        }
    }

    mod count_squares_in_board {
        use super::*;

        #[test]
        fn counts_simple_grid() {
            let map = concat!("#...#\n", ".....\n", ".....\n", ".....\n", "#...#",);
            assert_eq!(count_squares_in_board(map), 1);
        }

        #[test]
        fn counts_complex_single_square_grid() {
            let map = concat!("#.###\n", ".##.#\n", "##.##\n", ".#.#.\n", ".##.#",);
            assert_eq!(count_squares_in_board(map), 1);
        }

        #[test]
        fn counts_two_squares() {
            let map = concat!(
                "#...#..\n",
                ".......\n",
                "..#...#\n",
                ".......\n",
                "#...#..\n",
                ".......\n",
                "..#...#",
            );
            assert_eq!(count_squares_in_board(map), 2);
        }
    }

    mod count_squares_from {
        use super::*;

        #[test]
        fn counts_simple_grid() {
            let map = concat!("#...#\n", ".....\n", ".....\n", ".....\n", "#...#",);
            let grid = map_to_vec_grid(map);

            assert_eq!(count_squares_from(&grid, 0, 0), 1);
            assert_eq!(count_squares_from(&grid, 1, 0), 0);
            assert_eq!(count_squares_from(&grid, 0, 4), 0);
        }
    }
}
