use Direction::*;
use itertools::Itertools;

use crate::part1::TileType::Damaged;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TileType {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    DownRight,
    DownLeft,
    UpRight,
    UpLeft,
}

const TRACES: [TileType; 6] = [
    TileType::Vertical,
    TileType::Horizontal,
    TileType::DownRight,
    TileType::DownLeft,
    TileType::UpRight,
    TileType::UpLeft,
];

impl From<u8> for TileType {
    fn from(value: u8) -> Self {
        use TileType::*;

        match value {
            b'#' => Obstruction,
            b'.' => Damaged,
            b'|' => Vertical,
            b'-' => Horizontal,
            b'F' => DownRight,
            b'7' => DownLeft,
            b'L' => UpRight,
            b'J' => UpLeft,
            byte => panic!("{byte} is not a valid tile"),
        }
    }
}

impl TileType {
    pub fn connects_to(
        &self,
        direction: Direction,
    ) -> Option<bool> {
        use TileType::*;

        Some(match self {
            Obstruction => false,
            Damaged => return None,
            Vertical => matches!(direction, Up | Down),
            Horizontal => matches!(direction, Left | Right),
            DownRight => matches!(direction, Down | Right),
            DownLeft => matches!(direction, Down | Left),
            UpRight => matches!(direction, Up | Right),
            UpLeft => matches!(direction, Up | Left),
        })
    }

    pub fn connections(
        &self
    ) -> Option<[Direction; 2]> {
        use TileType::*;

        Some(match self {
            Obstruction => return None,
            Damaged => return None,
            Vertical => [Up, Down],
            Horizontal => [Left, Right],
            DownRight => [Down, Right],
            DownLeft => [Down, Left],
            UpRight => [Up, Right],
            UpLeft => [Up, Left],
        })
    }

    pub fn is_compatible_with(
        &self,
        other: TileType,
        direction: Direction,
    ) -> bool {
        match (
            self.connects_to(direction),
            other.connects_to(direction.opposite()),
        ) {
            (None, _) | (_, None) => true,
            (Some(a), Some(b)) => a == b,
        }
    }

    pub fn base_print_time(&self) -> usize {
        use TileType::*;

        match self {
            Vertical => 2,
            Horizontal => 3,
            DownRight => 5,
            DownLeft => 7,
            UpRight => 11,
            UpLeft => 13,
            _ => 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    pub fn opposite(&self) -> Self {
        match self {
            Up => Down,
            Down => Up,
            Left => Right,
            Right => Left,
        }
    }
}
const DIRECTIONS: [Direction; 4] = [Up, Down, Left, Right];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Position {
    pub x: usize,
    pub y: usize,
}

impl Position {
    pub fn print_time_position_factor(&self) -> usize {
        1 + self.y + 1000 * self.x
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Tile {
    pub position: Position,
    pub tile_type: TileType,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mainboard {
    pub width: usize,
    pub height: usize,
    pub tiles: Vec<TileType>,
}

impl Mainboard {
    pub fn get_position(&self, index: usize) -> Position {
        Position {
            x: index % self.width,
            y: index / self.width,
        }
    }

    pub fn get_index(
        &self,
        position: Position,
    ) -> Option<usize> {
        if position.x >= self.width
            || position.y >= self.height
        {
            return None;
        }

        Some(position.y * self.width + position.x)
    }

    pub fn iter_tiles(
        &self,
    ) -> impl Iterator<Item = Tile> + '_ {
        self.tiles.iter().copied().enumerate().map(
            |(index, tile_type)| Tile {
                position: self.get_position(index),
                tile_type,
            },
        )
    }

    pub fn get_neighbour_position(
        &self,
        position: Position,
        direction: Direction,
    ) -> Option<Position> {
        let Position { x, y } = position;

        Some(match direction {
            Left if x > 0 => Position { x: x - 1, y },
            Right if x + 1 < self.width => {
                Position { x: x + 1, y }
            }
            Up if y > 0 => Position { x, y: y - 1 },
            Down if y + 1 < self.height => {
                Position { x, y: y + 1 }
            }
            _ => return None,
        })
    }

    pub fn get_tile(
        &self,
        position: Position,
    ) -> Option<TileType> {
        let index = self.get_index(position)?;
        self.tiles.get(index).copied()
    }

    pub fn get_neighbour(
        &self,
        position: Position,
        direction: Direction,
    ) -> Option<TileType> {
        self.get_tile(
            self.get_neighbour_position(
                position, direction,
            )?,
        )
    }

    pub fn get_valid_tile_types(
        &self,
        position: Position,
    ) -> impl Iterator<Item = TileType> + '_ {
        TRACES.into_iter().filter(move |trace| {
            DIRECTIONS.into_iter().all(|direction| {
                let neighbour = self
                    .get_neighbour(position, direction)
                    .unwrap_or(TileType::Obstruction);

                trace.is_compatible_with(
                    neighbour, direction,
                )
            })
        })
    }

    pub fn is_forced(&self, position: Position) -> bool {
        self.get_valid_tile_types(position)
            .count()
            .eq(&1)
    }

    pub fn resolve(&mut self) {
        loop {
            let updates: Vec<_> = self
                .iter_tiles()
                .filter(|tile| tile.tile_type == Damaged)
                .filter_map(|tile| {
                    let tile_type = self
                        .get_valid_tile_types(tile.position)
                        .exactly_one()
                        .ok()?;

                    Some((tile.position, tile_type))
                })
                .collect();

            if updates.is_empty() {
                break;
            }

            for (position, tile_type) in updates {
                let index =
                    self.get_index(position).unwrap();
                self.tiles[index] = tile_type;
            }
        }
    }
}

pub fn parse_input(input: &str) -> Mainboard {
    let height = input
        .lines()
        .count();
    let mut width = 0;
    let mut tiles: Vec<TileType> = Vec::new();
    for line in input.lines() {
        width = line.len();
        for byte in line.bytes() {
            tiles.push(TileType::from(byte));
        }
    }
    Mainboard {
        width,
        height,
        tiles,
    }
}

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let mut mainboard = parse_input(input);
    mainboard.resolve();
    let answer: usize = mainboard
        .iter_tiles()
        .map(
            |Tile {
                 position,
                 tile_type,
             }| {
                tile_type.base_print_time()
                    * position.print_time_position_factor()
            },
        )
        .sum();
    Ok(answer.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";
        assert_eq!("1853455", process(input)?);
        Ok(())
    }
}

// test counting microseconds:
// F-7
// |#|
// L-J
// 50104ms
//
// F7F-.....7
// |||F..|L..
// ..||FJL-..
// ...LJF-..J
// L..7#L..-7
// F..JF-.F7|
// |F7#L..|||
// |||F...JLJ
// ||||..---7
// LJLJL----J
// 1853455ms
//
// test deducing traces:
// ..........
// .|.F..|...
// ..|....-..
// ...L.F-..J
// L...#...-.
// .....-...|
// ..7#L..|..
// |.........
// ..||..-.-.
// ..........
//
// F7F-.....7
// |||F..|L..
// ..||FJL-..
// ...LJF-..J
// L..7#L..-7
// F..JF-.F7|
// |F7#L..|||
// |||F...JLJ
// ||||..---7
// LJLJL----J
