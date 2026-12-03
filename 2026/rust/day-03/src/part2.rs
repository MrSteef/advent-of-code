use std::collections::HashSet;

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let mut trees: HashSet<(isize, isize)> = HashSet::new();

    for (y, line) in input.lines().enumerate() {
        for (x, char) in line.chars().enumerate() {
            if char == '#' {
                trees.insert((x as isize, y as isize));
            }
        }
    }

    let mut count = 0;

    for &(ax, ay) in trees.iter() {
        for &(bx, by) in trees
            .iter()
            .filter(|(bx, by)| (ax, ay) != (*bx, *by))
        {
            let delta_x = bx - ax;
            let delta_y = by-ay;

            let rotated_x = -delta_y;
            let rotated_y = delta_x;

            let cx = ax + rotated_x;
            let cy = ay + rotated_y;

            let dx = bx + rotated_x;
            let dy = by + rotated_y;

            if trees.contains(&(cx, cy)) && trees.contains(&(dx, dy)) {
                count += 1;
            }
        }
    }

    Ok((count/4).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    use rstest::rstest;

    #[rstest]
    #[case(
        "#...#
.....
.....
.....
#...#",
        "1"
    )]
    #[case(
        ".#...
....#
.....
#....
...#.",
        "1"
    )]
    #[case(
        "..#..
.....
#...#
.....
..#..",
        "1"
    )]
    #[case(
        "....#..
.......
#......
.......
......#
.......
..#....",
        "1"
    )]
    #[case(
        "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#",
        "6"
    )]
    #[case(
        "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",
        "6"
    )]
    #[case(
        "#.###
.##.#
##.##
.#.#.
.##.#",
        "5"
    )]
    #[case(
        "#######
#######
#######
#######
#######
#######
#######",
        "196"
    )]
    fn test_process(
        #[case] input: &str,
        #[case] expected: &str,
    ) -> miette::Result<()> {
        assert_eq!(expected, process(input)?);
        Ok(())
    }
}
