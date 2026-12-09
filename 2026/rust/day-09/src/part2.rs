use std::collections::HashSet;

use itertools::Itertools;

use crate::part1::*;

impl std::fmt::Display for TileType {
    fn fmt(
        &self,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        use TileType::*;

        f.write_str(match self {
            Obstruction => "█",
            Damaged => "·",
            Vertical => "│",
            Horizontal => "─",
            DownRight => "┌",
            DownLeft => "┐",
            UpRight => "└",
            UpLeft => "┘",
        })
    }
}

impl std::fmt::Display for Mainboard {
    fn fmt(
        &self,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        for (y, row) in
            self.tiles.chunks(self.width.max(1)).enumerate()
        {
            if y > 0 {
                writeln!(f)?;
            }

            for tile in row {
                write!(f, "{tile}")?;
            }
        }

        Ok(())
    }
}

impl Mainboard {
    pub fn get_loop_length(
        &self,
        starting_position: Position,
    ) -> (Option<usize>, HashSet<Position>) {
        let mut visited = HashSet::new();
        let length = self
            .trace_loop(starting_position, &mut visited);

        (length, visited)
    }

    fn trace_loop(
        &self,
        starting_position: Position,
        visited: &mut HashSet<Position>,
    ) -> Option<usize> {
        let mut active_position = starting_position;
        visited.insert(active_position);

        let mut active_direction = self
            .get_tile(active_position)?
            .connections()?[0];

        loop {
            active_position = self.get_neighbour_position(
                active_position,
                active_direction,
            )?;

            if active_position == starting_position {
                return Some(visited.len());
            }

            visited.insert(active_position);

            let connections = self
                .get_tile(active_position)?
                .connections()?;

            let incoming = active_direction.opposite();

            active_direction = connections
                .into_iter()
                .find(|direction| *direction != incoming)?;
        }
    }

    pub fn differences<'a>(
        &'a self,
        other: &'a Self,
    ) -> impl Iterator<Item = Position> + 'a {
        assert_eq!(self.width, other.width);
        assert_eq!(self.height, other.height);

        self.tiles
            .iter()
            .zip(other.tiles.iter())
            .enumerate()
            .filter(|&(_index, (a, b))| a != b)
            .map(|(index, (_a, _b))| {
                self.get_position(index)
            })
    }

    pub fn has_contradictions(&self) -> bool {
        self.iter_tiles()
            .filter(|tile| {
                tile.tile_type == TileType::Damaged
            })
            .any(|tile| {
                self.get_valid_tile_types(tile.position)
                    .next()
                    .is_none()
            })
    }

    /// Given a position with more than one valid tile types remaining
    /// Create n clones of the board, one for each remaining valid tile types
    /// Then resolve each of those possibilites
    /// Check whether there are any closed loops in the resolved board
    /// Discard all the explorations where closed loops do exist
    /// If exactly one possibility remains, that must be the tile type for that position
    pub fn explore_possibilities(
        &self,
        position: Position,
    ) -> Option<TileType> {
        let position_index = self.get_index(position)?;

        let required_loop_length = self
            .tiles
            .iter()
            .filter(|&&tile| tile != TileType::Obstruction)
            .count();

        self.get_valid_tile_types(position)
            .filter(|&possible_tile_type| {
                let mut clone = self.clone();
                clone.tiles[position_index] =
                    possible_tile_type;
                clone.resolve();

                if clone.has_contradictions() {
                    return false;
                }

                let mut differences: HashSet<Position> =
                    self.differences(&clone).collect();

                while let Some(position) =
                    differences.iter().next().copied()
                {
                    let (length, visited) =
                        clone.get_loop_length(position);

                    if let Some(length) = length {
                        return length
                            == required_loop_length;
                    }

                    for position in &visited {
                        differences.remove(position);
                    }
                }

                true
            })
            .exactly_one()
            .ok()
    }
}

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let mut mainboard = parse_input(input);
    mainboard.resolve();

    // println!("{}", mainboard);

    loop {
        let mut changed = false;

        for index in 0..mainboard.tiles.len() {
            if mainboard.tiles[index] != TileType::Damaged {
                continue;
            }

            let position = mainboard.get_position(index);

            if let Some(tile_type) =
                mainboard.explore_possibilities(position)
            {
                mainboard.tiles[index] = tile_type;
                mainboard.resolve();
                changed = true;
            }
        }

        if !changed {
            break;
        }
    }

    // println!();
    // println!("{}", mainboard);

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
        let input = "F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ";
        assert_eq!("662985", process(input)?);
        Ok(())
    }
}
