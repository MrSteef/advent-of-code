use itertools::Itertools;

use crate::part1::get_step_distance;

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let counts = input.chars().counts();
    dbg!(&counts);
    let mut distance = 0;
    for char in "roygbv".chars() {
        let repeats = counts.get(&char).unwrap_or(&0);
        let repeat_distance =
            (repeats.saturating_sub(1)) * 6;
        distance += repeat_distance;
        dbg!(&char, repeats, repeat_distance);
    }
    let mut current = 'r';
    for next_waypoint in "rvbgyo".chars() {
        if counts.get(&next_waypoint).is_some_and(|&count| count >= 1) {
            distance += get_step_distance(&current, &next_waypoint);
            current = next_waypoint;
        }
    }

    Ok(distance.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = "vrvbvg";
        assert_eq!("33", process(input)?);

        let input = "groovyyoyo";
        assert_eq!("55", process(input)?);

        let input = "roygbvroygbvroygbv";
        assert_eq!("103", process(input)?);
        Ok(())
    }
}
