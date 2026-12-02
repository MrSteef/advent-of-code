// #[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let mut wraps = 0;
    let mut prev = 0;

    for next in input.bytes().map(waypoint_index) {
        wraps += usize::from(next <= prev);
        prev = next;
    }

    let total_distance = wraps * 6 + prev;

    Ok(total_distance.to_string())
}

// const fn waypoint_index(waypoint: char) -> Option<usize> {
//     match waypoint {
//         'r' => Some(0),
//         'o' => Some(1),
//         'y' => Some(2),
//         'g' => Some(3),
//         'b' => Some(4),
//         'v' => Some(5),
//         _ => None,
//     }
// }

// read byte | binary   | >> 2     | & 7      | * 3
// ----------+----------+----------+----------+--------
// r = 114   | 01110010 | 00011100 | 00000100 | 4 -> 12
// o = 111   | 01101111 | 00011011 | 00000011 | 3 ->  9
// y = 121   | 01111001 | 00011110 | 00000110 | 6 -> 18
// g = 103   | 01100111 | 00011001 | 00000001 | 1 ->  3
// b =  98   | 01100010 | 00011000 | 00000000 | 0 ->  0
// v = 118   | 01110110 | 00011101 | 00000101 | 5 -> 15
//
// Shift key:
// 0b000_010_101_000_001_000_011_100
//
// char | shift | shifted key                     | & 7
// -----+-------+---------------------------------+--------
// r    | >> 12 | 000 000 000 000 000 010 101 000 | 000 = 0
// o    | >>  9 | 000 000 000 000 010 101 000 001 | 001 = 1
// y    | >> 18 | 000 000 000 000 000 000 000 010 | 010 = 2
// g    | >>  3 | 000 000 010 101 000 001 000 011 | 011 = 3
// b    | >>  0 | 000 010 101 000 001 000 011 100 | 100 = 4
// v    | >> 15 | 000 000 000 000 000 000 010 101 | 101 = 5
#[inline]
pub const fn waypoint_index(waypoint: u8) -> usize {
    let hash = (waypoint as usize >> 2) & 7;

    (0b000_010_101_000_001_000_011_100 >> (hash * 3)) & 7
}

pub const fn get_step_distance(from: u8, to: u8) -> usize {
    let from_idx = waypoint_index(from);
    let to_idx = waypoint_index(to);
    let wrap = if to_idx <= from_idx { 6 } else { 0 };
    to_idx + wrap - from_idx
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = "roygbv";
        assert_eq!("11", process(input)?);

        let input = "vbgyor";
        assert_eq!("30", process(input)?);

        let input = "vvvvvv";
        assert_eq!("35", process(input)?);
        Ok(())
    }

    #[test]
    fn test_step_distance() {
        for (from, to, distance) in [
            (b'r', b'r', 6),
            (b'r', b'o', 1),
            (b'r', b'y', 2),
            (b'r', b'g', 3),
            (b'r', b'b', 4),
            (b'r', b'v', 5),
            (b'o', b'r', 5),
            (b'o', b'o', 6),
            (b'o', b'y', 1),
            (b'o', b'g', 2),
            (b'o', b'b', 3),
            (b'o', b'v', 4),
            (b'y', b'r', 4),
            (b'y', b'o', 5),
            (b'y', b'y', 6),
            (b'y', b'g', 1),
            (b'y', b'b', 2),
            (b'y', b'v', 3),
            (b'g', b'r', 3),
            (b'g', b'o', 4),
            (b'g', b'y', 5),
            (b'g', b'g', 6),
            (b'g', b'b', 1),
            (b'g', b'v', 2),
            (b'b', b'r', 2),
            (b'b', b'o', 3),
            (b'b', b'y', 4),
            (b'b', b'g', 5),
            (b'b', b'b', 6),
            (b'b', b'v', 1),
            (b'v', b'r', 1),
            (b'v', b'o', 2),
            (b'v', b'y', 3),
            (b'v', b'g', 4),
            (b'v', b'b', 5),
            (b'v', b'v', 6),
        ] {
            assert_eq!(
                distance,
                get_step_distance(from, to)
            )
        }
    }
}
