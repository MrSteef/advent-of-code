#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let (mut seed, password_start, password_length) =
        parse_input(input);
    let required_length = password_start + password_length;

    let mut n = 1;
    while seed.len() < required_length {
        let substring = &seed[n - 1..2 * n - 1];
        let extension =
            substring.chars().rev().collect::<String>();
        seed.push_str(&extension);
        n += 1;
    }
    Ok(seed[password_start - 1
        ..password_start + password_length - 1]
        .to_string())
}

pub fn parse_input(input: &str) -> (String, usize, usize) {
    let mut lines = input.lines();
    let seed = lines
        .next()
        .expect("first line must exist")
        .replace("Seed: ", "");
    let start = lines
        .next()
        .expect("second line must exist")
        .replace("Password start: ", "")
        .parse()
        .expect("password start must be a number");
    let length = lines
        .next()
        .expect("third line must exist")
        .replace("Password length: ", "")
        .parse()
        .expect("password length must be a number");
    (seed, start, length)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = "Seed: abcde
Password start: 60
Password length: 8";
        assert_eq!("dceacbed", process(input)?);
        Ok(())
    }
}
