use Direction::*;
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TileType {
    Path,
    Crystal,
    Shelter,
}

impl From<u8> for TileType {
    fn from(value: u8) -> Self {
        use TileType::*;

        match value {
            b'.' | b'@' => Path,
            b'#' => Crystal,
            b'S' => Shelter,
            byte => panic!("{byte} is not a valid tile"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

pub const DIRECTIONS: [Direction; 4] = [Up, Down, Left, Right];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Position {
    pub x: usize,
    pub y: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Labyrinth {
    pub width: usize,
    pub height: usize,
    pub tiles: Vec<TileType>,
    pub robot: Position,
}

impl Labyrinth {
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

    pub fn tile_at(
        &self,
        position: Position,
    ) -> Option<TileType> {
        let idx = self.get_index(position)?;
        self.tiles.get(idx).copied()
    }

    pub fn is_crystal_at(
        &self,
        position: Position,
    ) -> bool {
        matches!(
            self.tile_at(position),
            Some(TileType::Crystal) | None
        )
    }

    /// returns None if the position will not change
    /// due to stepping into a crystal
    pub fn can_step(
        &self,
        direction: Direction,
    ) -> Option<Position> {
        let Position { x, y } = self.robot;

        let (wall_pos, target_pos) = match direction {
            Left if x >= 2 => (
                Position { x: x - 1, y },
                Position { x: x - 2, y },
            ),
            Right if x + 2 < self.width => (
                Position { x: x + 1, y },
                Position { x: x + 2, y },
            ),
            Up if y >= 2 => (
                Position { x, y: y - 1 },
                Position { x, y: y - 2 },
            ),
            Down if y + 2 < self.height => (
                Position { x, y: y + 1 },
                Position { x, y: y + 2 },
            ),
            _ => return None,
        };

        (!self.is_crystal_at(wall_pos)
            && !self.is_crystal_at(target_pos))
        .then_some(target_pos)
    }

    pub fn take_step(&mut self, direction: Direction) {
        if let Some(target) = self.can_step(direction) {
            self.robot = target;
        }
    }

    pub fn get_free_directions(
        &self,
    ) -> impl Iterator<Item = Direction> + '_ {
        DIRECTIONS.into_iter().filter(move |direction| {
            self.can_step(*direction).is_some()
        })
    }

    pub fn steps_to_exit(&self) -> Option<usize> {
        let mut visited = HashSet::new();
        self.steps_to_exit_inner(&mut visited)
    }

    fn steps_to_exit_inner(
        &self,
        visited: &mut HashSet<Position>,
    ) -> Option<usize> {
        if self.tile_at(self.robot)
            == Some(TileType::Shelter)
        {
            return Some(0);
        }

        if !visited.insert(self.robot) {
            return None;
        }

        let best = self
            .get_free_directions()
            .filter_map(|direction| {
                let mut next = self.clone();
                next.take_step(direction);
                next.steps_to_exit_inner(visited)
            })
            .min()
            .map(|steps| steps + 2);

        visited.remove(&self.robot);
        best
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Region<T = Labyrinth>(pub Vec<T>);

fn labyrinth_width(
    lines: &[&str],
    total_width: usize,
) -> usize {
    let wall_x = (1..total_width)
        .find(|&x| {
            lines.iter().all(|line| {
                line.as_bytes().get(x) == Some(&b'#')
            })
        })
        .filter(|&step| {
            step > 0
                && (total_width - 1).is_multiple_of(step)
        });

    match wall_x {
        Some(step) => step + 1,
        None => total_width,
    }
}

fn extract_labyrinth(
    lines: &[&str],
    start_x: usize,
    width: usize,
    height: usize,
) -> Labyrinth {
    let mut tiles = Vec::with_capacity(width * height);
    let mut robot = None;

    for (y, line) in lines.iter().enumerate() {
        let bytes = line.as_bytes();
        for local_x in 0..width {
            let b = bytes[start_x + local_x];
            if b == b'@' {
                robot = Some(Position { x: local_x, y });
            }
            tiles.push(TileType::from(b));
        }
    }

    Labyrinth {
        width,
        height,
        tiles,
        robot: robot
            .expect("labyrinth should contain a robot '@'"),
    }
}

fn split_region_lines(lines: &[&str]) -> Region {
    let height = lines.len();
    let total_width = lines.first().map_or(0, |l| l.len());
    let width = labyrinth_width(lines, total_width);
    let step = width.saturating_sub(1).max(1);
    let count = if total_width >= width && step > 0 {
        (total_width.saturating_sub(1)) / step
    } else {
        1
    };

    let labyrinths = (0..count)
        .map(|idx| {
            extract_labyrinth(
                lines,
                idx * step,
                width,
                height,
            )
        })
        .collect();

    Region(labyrinths)
}

pub fn parse_input(input: &str) -> Vec<Region> {
    let mut regions = Vec::new();
    let mut current_lines: Vec<&str> = Vec::new();

    for line in input.lines() {
        if line.is_empty() {
            if !current_lines.is_empty() {
                regions.push(split_region_lines(
                    &current_lines,
                ));
                current_lines.clear();
            }
            continue;
        }
        current_lines.push(line);
    }

    if !current_lines.is_empty() {
        regions.push(split_region_lines(&current_lines));
    }

    regions
}

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let regions = parse_input(input);

    let product: usize = regions
        .iter()
        .map(|region| {
            region.0
                .iter()
                .map(|labyrinth| {
                    labyrinth.steps_to_exit()
                        .expect("robot should have a path to shelter")
                })
                .sum::<usize>()
        })
        .product();

    Ok(product.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";
        assert_eq!("48384", process(input)?);
        Ok(())
    }
}

mod display {
    use super::TileType::*;
    use super::*;

    impl Labyrinth {
        fn write_cell(
            &self,
            f: &mut std::fmt::Formatter<'_>,
            x: usize,
            y: usize,
            tile: TileType,
        ) -> std::fmt::Result {
            if self.robot == (Position { x, y }) {
                match tile {
                    TileType::Shelter => write!(f, "[]"),
                    _ => write!(f, "<>"),
                }
            } else {
                write!(f, "{tile}")
            }
        }
    }

    impl std::fmt::Display for TileType {
        fn fmt(
            &self,
            f: &mut std::fmt::Formatter<'_>,
        ) -> std::fmt::Result {
            f.write_str(match self {
                Path => "  ",
                Crystal => "██",
                Shelter => "/\\",
            })
        }
    }

    impl std::fmt::Display for Region {
        fn fmt(
            &self,
            f: &mut std::fmt::Formatter<'_>,
        ) -> std::fmt::Result {
            let Some(first) = self.0.first() else {
                return Ok(());
            };

            for y in 0..first.height {
                if y > 0 {
                    writeln!(f)?;
                }

                for (lab_idx, lab) in
                    self.0.iter().enumerate()
                {
                    let row_start = y * lab.width;
                    let row_end = (row_start + lab.width)
                        .min(lab.tiles.len());
                    let row =
                        &lab.tiles[row_start..row_end];

                    // Skip column 0 on subsequent labyrinths to fuse the shared wall
                    let start_x =
                        if lab_idx == 0 { 0 } else { 1 };
                    for (x, tile) in
                        row.iter().enumerate().skip(start_x)
                    {
                        lab.write_cell(f, x, y, *tile)?;
                    }
                }
            }

            Ok(())
        }
    }

    impl std::fmt::Display for Labyrinth {
        fn fmt(
            &self,
            f: &mut std::fmt::Formatter<'_>,
        ) -> std::fmt::Result {
            for (y, row) in self
                .tiles
                .chunks(self.width.max(1))
                .enumerate()
            {
                if y > 0 {
                    writeln!(f)?;
                }

                for (x, tile) in row.iter().enumerate() {
                    self.write_cell(f, x, y, *tile)?;
                }
            }

            Ok(())
        }
    }
}
