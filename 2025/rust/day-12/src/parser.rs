use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub struct Shape {
    pub index: usize,
    /// Raw rows like "##." (kept for convenience / debugging).
    pub rows: Vec<String>,
    /// Coordinates of all filled cells (#), with (x, y) where x is column, y is row.
    pub cells: Vec<(i32, i32)>,
    pub width: usize,
    pub height: usize,
}

#[derive(Debug, Clone)]
pub struct Region {
    pub width: usize,
    pub height: usize,
    /// quantities[i] = how many presents of shape i are required
    pub quantities: Vec<u32>,
}

#[derive(Debug, Clone)]
pub struct ParsedInput {
    pub shapes: Vec<Shape>,
    pub regions: Vec<Region>,
}

/// Parse the AoC Day 12 input format:
/// - One or more shape blocks:
///     <idx>:
///     <row>
///     <row>
///     ...
///   (blank line between blocks is allowed)
/// - Then region lines:
///     <W>x<H>: <q0> <q1> <q2> ...
pub fn parse_input(s: &str) -> Result<ParsedInput, String> {
    let mut lines = s.lines().peekable();

    // We'll collect shapes into a map first so we can validate indices and then pack into Vec.
    let mut shape_map: BTreeMap<usize, Shape> = BTreeMap::new();
    let mut regions: Vec<Region> = Vec::new();

    // Helper: is this a region header line like "46x47:"?
    let is_region_line = |line: &str| -> bool {
        let line = line.trim();
        let Some((lhs, _rhs)) = line.split_once(':') else { return false };
        let Some((w, h)) = lhs.split_once('x') else { return false };
        !w.is_empty() && !h.is_empty() && w.chars().all(|c| c.is_ascii_digit()) && h.chars().all(|c| c.is_ascii_digit())
    };

    // 1) Parse shape blocks until we hit the first region line (or EOF).
    while let Some(&line) = lines.peek() {
        let line = line.trim();
        if line.is_empty() {
            lines.next();
            continue;
        }
        if is_region_line(line) {
            break;
        }

        // Expect "<idx>:"
        let idx_line = lines.next().unwrap().trim().to_string();
        let idx_str = idx_line
            .strip_suffix(':')
            .ok_or_else(|| format!("Expected '<idx>:' line, got: '{idx_line}'"))?;
        let index: usize = idx_str
            .parse()
            .map_err(|_| format!("Invalid shape index in line: '{idx_line}'"))?;

        // Read rows until blank line or region line or EOF.
        let mut rows: Vec<String> = Vec::new();
        while let Some(&next) = lines.peek() {
            let next_trim = next.trim();
            if next_trim.is_empty() || is_region_line(next_trim) {
                break;
            }
            // Row must be composed of '.' and '#'
            if !next_trim.chars().all(|c| c == '.' || c == '#') {
                return Err(format!(
                    "Invalid shape row for shape {index}: '{next_trim}' (only '.' and '#' allowed)"
                ));
            }
            rows.push(next_trim.to_string());
            lines.next();
        }

        if rows.is_empty() {
            return Err(format!("Shape {index} has no rows"));
        }

        let width = rows[0].len();
        if width == 0 {
            return Err(format!("Shape {index} has an empty first row"));
        }
        if rows.iter().any(|r| r.len() != width) {
            return Err(format!("Shape {index} has non-rectangular rows"));
        }

        let mut cells = Vec::new();
        for (y, r) in rows.iter().enumerate() {
            for (x, ch) in r.chars().enumerate() {
                if ch == '#' {
                    cells.push((x as i32, y as i32));
                }
            }
        }
        if cells.is_empty() {
            return Err(format!("Shape {index} has no filled cells ('#')"));
        }

        let shape = Shape {
            index,
            height: rows.len(),
            rows,
            cells,
            width,
        };

        if shape_map.insert(index, shape).is_some() {
            return Err(format!("Duplicate shape index: {index}"));
        }

        // Consume optional blank line between blocks.
        while let Some(&blank) = lines.peek() {
            if blank.trim().is_empty() {
                lines.next();
            } else {
                break;
            }
        }
    }

    // Pack shapes into a Vec, requiring indices 0..=max with no gaps (common AoC style).
    let shapes = if shape_map.is_empty() {
        Vec::new()
    } else {
        let max = *shape_map.keys().max().unwrap();
        let mut v = Vec::with_capacity(max + 1);
        for i in 0..=max {
            let shape = shape_map
                .remove(&i)
                .ok_or_else(|| format!("Missing shape index {i} (shape indices must be contiguous)"))?;
            v.push(shape);
        }
        v
    };

    // 2) Parse region lines
    while let Some(line) = lines.next() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if !is_region_line(line) {
            return Err(format!("Expected region line like 'WxH: ...', got: '{line}'"));
        }

        let (lhs, rhs) = line
            .split_once(':')
            .ok_or_else(|| format!("Malformed region line (missing ':'): '{line}'"))?;
        let (w_str, h_str) = lhs
            .trim()
            .split_once('x')
            .ok_or_else(|| format!("Malformed region size (missing 'x'): '{lhs}'"))?;

        let width: usize = w_str
            .trim()
            .parse()
            .map_err(|_| format!("Invalid region width in '{lhs}'"))?;
        let height: usize = h_str
            .trim()
            .parse()
            .map_err(|_| format!("Invalid region height in '{lhs}'"))?;

        let mut quantities: Vec<u32> = Vec::new();
        let rhs = rhs.trim();
        if !rhs.is_empty() {
            for tok in rhs.split_whitespace() {
                let q: u32 = tok
                    .parse()
                    .map_err(|_| format!("Invalid quantity '{tok}' in region line: '{line}'"))?;
                quantities.push(q);
            }
        }

        // Optional validation: match number of shapes if we have shapes.
        if !shapes.is_empty() && quantities.len() != shapes.len() {
            return Err(format!(
                "Region {width}x{height} has {} quantities, but there are {} shapes",
                quantities.len(),
                shapes.len()
            ));
        }

        regions.push(Region {
            width,
            height,
            quantities,
        });
    }

    Ok(ParsedInput { shapes, regions })
}

// ---- Example main() for stdin usage ----
//
// fn main() -> Result<(), Box<dyn std::error::Error>> {
//     let input = std::io::read_to_end(std::io::stdin())?;
//     let input = String::from_utf8(input)?;
//     let parsed = parse_input(&input).map_err(|e| format!("Parse error: {e}"))?;
//     println!("shapes: {}", parsed.shapes.len());
//     println!("regions: {}", parsed.regions.len());
//     Ok(())
// }
