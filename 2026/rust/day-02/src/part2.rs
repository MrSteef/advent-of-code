use crate::part1::waypoint_index;

// #[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let wraps = input.len()-1;

    let leftover = input
            .bytes()
            .map(waypoint_index)
            .filter(|index| *index != 0)
            .min()
            .unwrap_or(6);

    let total_distance = wraps * 6 + leftover;

    Ok(total_distance.to_string())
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
        
        let input = "rr";
        assert_eq!("12", process(input)?);
        Ok(())
    }
}
