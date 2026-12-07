use miette::{Result, miette};

use crate::part1::{State, parse_input, resolve};

#[tracing::instrument]
pub fn process(input: &str) -> Result<String> {
    let parsed = parse_input(input)?;
    let states = resolve(parsed, "X")?;

    match states.get("X") {
        Some(State::Resolved(target)) => {
            Ok(format!("{},{}", target.x, target.y))
        }
        Some(State::Unresolved(_)) => {
            Err(miette!("the target was never resolved"))
        }
        None => Err(miette!("the target went missing")),
    }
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
