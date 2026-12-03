#![warn(clippy::all, clippy::pedantic, clippy::nursery)]

pub fn main() {
    let data = include_str!("input.txt");
    println!("Part 1: {}", part_one(data));
    println!("Part 2: {}", part_two(data));
}

fn part_one(data: &str) -> u32 {
    let mut count = 0;
    let bytes = data.as_bytes();
    let len = size(bytes);
    for row in 0..len - 1 {
        count += count_row(bytes, row, len);
    }
    count
}

fn part_two(data: &str) -> u32 {
    let mut count = 0;
    let bytes = data.as_bytes();
    let len = size(bytes);
    for row in 0..len - 1 {
        count += count_row_plus_diagonals(bytes, row, len);
    }
    count
}

fn count_row(data: &[u8], row: usize, len: usize) -> u32 {
    let mut count = 0;
    let max_search = len - row;
    for l_col in 0..len - 1 {
        if is_tree(data, row, l_col, len) {
            let search_to = (l_col + max_search).min(len);
            for r_col in l_col + 1..search_to {
                if is_tree(data, row, r_col, len) && square_at(data, row, l_col, r_col, len) {
                    count += 1;
                }
            }
        }
    }
    count
}

fn count_row_plus_diagonals(data: &[u8], row: usize, len: usize) -> u32 {
    let mut count = 0;
    for col in 0..len - 1 {
        if is_tree(data, row, col, len) {
            for d_r in 0..=col.min(len - row) {
                let lim = (len - col).min(len - row - d_r);
                for d_c in 1..lim {
                    if is_offset_square(data, row, col, d_r, d_c, len) {
                        count += 1;
                    }
                }
            }
        }
    }
    count
}

fn size(data: &[u8]) -> usize {
    data.iter().position(|&b| b != b'.' && b != b'#').unwrap()
}

const fn square_at(data: &[u8], row: usize, l_col: usize, r_col: usize, len: usize) -> bool {
    let bottom_row = row + r_col - l_col;
    is_tree(data, bottom_row, r_col, len) && is_tree(data, bottom_row, l_col, len)
}

const fn is_tree(data: &[u8], row: usize, col: usize, len: usize) -> bool {
    let idx = row * (len + 1) + col;
    data[idx] == b'#'
}

#[allow(clippy::similar_names)]
const fn is_offset_square(
    data: &[u8],
    row: usize,
    col: usize,
    d_r: usize,
    d_c: usize,
    len: usize,
) -> bool {
    let tr_row = row + d_r;
    let tr_col = col + d_c;
    let br_row = row + d_r + d_c;
    let br_col = col + d_c - d_r;
    let bl_row = row + d_c;
    let bl_col = col - d_r;
    is_tree(data, tr_row, tr_col, len)
        && is_tree(data, br_row, br_col, len)
        && is_tree(data, bl_row, bl_col, len)
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    #[allow(clippy::too_many_lines)]
    fn one() {
        assert_eq!(
            1,
            part_one(
                "#...#
.....
.....
.....
#...#"
            )
        );
        assert_eq!(
            1,
            part_one(
                ".#..#
.....
.....
.#..#
....."
            )
        );
        assert_eq!(
            1,
            part_one(
                ".....
.....
.##..
.##..
....."
            )
        );
        assert_eq!(
            1,
            part_one(
                "#.###
.##.#
##.##
.#.#.
.##.#"
            )
        );
        assert_eq!(
            2,
            part_one(
                "#..#
.##.
.##.
#..#"
            )
        );
        assert_eq!(
            2,
            part_one(
                "#...#
.....
..#.#
.....
#.#.#"
            )
        );
        assert_eq!(
            2,
            part_one(
                "#...#..
.......
..#...#
.......
#...#..
.......
..#...#"
            )
        );
        assert_eq!(
            2,
            part_one(
                ".##..
.##.#
.....
#.##.
..##."
            )
        );
        assert_eq!(
            5,
            part_one(
                "#.#.#
.....
#.#.#
.....
#.#.#"
            )
        );
        assert_eq!(
            30,
            part_one(
                "#####
#####
#####
#####
#####"
            )
        );
    }

    #[test]
    fn two() {
        assert_eq!(
            1,
            part_two(
                "#...#
.....
.....
.....
#...#"
            )
        );
        assert_eq!(
            1,
            part_two(
                ".#...
....#
.....
#....
...#."
            )
        );
        assert_eq!(
            1,
            part_two(
                "..#..
.....
#...#
.....
..#.."
            )
        );
        assert_eq!(
            1,
            part_two(
                "....#..
.......
#......
.......
......#
.......
..#...."
            )
        );
        assert_eq!(
            6,
            part_two(
                "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#"
            )
        );
        assert_eq!(
            6,
            part_two(
                "..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."
            )
        );
        assert_eq!(
            5,
            part_two(
                "#.###
.##.#
##.##
.#.#.
.##.#
"
            )
        );
        assert_eq!(
            196,
            part_two(
                "#######
#######
#######
#######
#######
#######
#######"
            )
        );
    }
}
