use crate::parser::{ParsedInput, Region, parse_input};

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let parsed = parse_input(input).unwrap();
    let ParsedInput{
        shapes,
        regions
    } = parsed;
    
    let not_enough_space = regions
        .iter()
        .filter(|region| {
            let Region {
                width,
                height,
                quantities
            } = region;
            let minimal_required_space = quantities
                .iter()
                .enumerate()
                .map(|(shape_index, &quantity)| {
                    shapes.get(shape_index).unwrap().cells.len() * (quantity as usize)
                })
                .sum::<usize>();
            minimal_required_space > width * height
        })
        .count();

    let fits_without_trying = regions
        .iter()
        .filter(|region| {
            let Region {
                width,
                height,
                quantities
            } = region;
            let reduced_width = width - (width % 3);
            let reduced_height = height - (height % 3);
            let total_number_of_shapes = (quantities.iter().sum::<u32>() as usize);

            total_number_of_shapes * 9 <= reduced_width * reduced_height
        })
        .count();

    println!("packing problems that will never fit: {not_enough_space}");
    println!("packing problems that require no effort: {fits_without_trying}");
    println!("remaining problems: {}", regions.len() - not_enough_space - fits_without_trying);
    todo!();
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
