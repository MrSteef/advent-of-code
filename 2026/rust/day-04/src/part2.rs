use crate::part1;

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let single_line = input.lines().collect::<String>();
    let result = part1::process_line(&single_line)?;
    Ok(result.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore]
    fn test_process() -> miette::Result<()> {
        todo!("haven't built test yet");
        let input = "";
        assert_eq!("", process(input)?);
        Ok(())
    }
}
