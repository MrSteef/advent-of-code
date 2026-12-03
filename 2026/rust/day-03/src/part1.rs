use std::collections::HashSet;

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let mut trees: HashSet<(usize, usize)> = HashSet::new();

    for (y, line) in input.lines().enumerate() {
        for (x, char) in line.chars().enumerate() {
            if char == '#' {
                trees.insert((x, y));
            }
        }
    }

    let mut count = 0;

    for &(left, top) in trees.iter() {
        for &(right, _top) in trees.iter().filter(|(x, y)| x > &left && y == &top) {
            let width = right - left;
            let height = width;
            let bottom = top + height;
            if trees.contains(&(left, bottom)) && trees.contains(&(right, bottom)) {
                count += 1
            }
        }
    }

    Ok(count.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    use rstest::rstest;

    #[rstest]
    #[case("#...#
.....
.....
.....
#...#
", "1")]
    #[case(".#..#
.....
.....
.#..#
.....", "1")]
    #[case(".....
.....
.##..
.##..
.....", "1")]
    #[case("#.###
.##.#
##.##
.#.#.
.##.#", "1")]
    #[case("#..#
.##.
.##.
#..#", "2")]
    #[case("#...#
.....
..#.#
.....
#.#.#", "2")]
    #[case("#...#..
.......
..#...#
.......
#...#..
.......
..#...#", "2")]
    #[case(".##..
.##.#
.....
#.##.
..##.", "2")]
    #[case("#.#.#
.....
#.#.#
.....
#.#.#", "5")]
    #[case("#####
#####
#####
#####
#####", "30")]
    fn test_process(
        #[case] input: &str,
        #[case] expected: &str,
    ) -> miette::Result<()> {
        assert_eq!(expected, process(input)?);
        Ok(())
    }
}
