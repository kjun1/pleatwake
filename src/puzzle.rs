//! Board geometry, placement and simultaneous connected clears.
use crate::model::{Action, HEIGHT, Piece, Shape, WIDTH};
#[derive(Default)]
pub(crate) struct Board(pub [[u8; WIDTH]; HEIGHT]);

pub(crate) struct ClearedWave {
    pub cells: Vec<[usize; 2]>,
    pub tiles: Vec<u8>,
    pub corners: Vec<u8>,
    pub verticals: Vec<u8>,
    pub horizontals: Vec<u8>,
}

impl Board {
    pub fn rows(&self) -> Vec<Vec<u8>> {
        self.0.iter().map(|r| r.to_vec()).collect()
    }

    pub fn fits(&self, x: i32, y: i32, shape: Shape) -> bool {
        let (dx, dy) = shape.offset();
        [(x, y), (x + dx, y + dy)].into_iter().all(|(x, y)| {
            (0..WIDTH as i32).contains(&x)
                && (0..HEIGHT as i32).contains(&y)
                && self.0[y as usize][x as usize] == 0
        })
    }

    pub fn landing(&self, piece: Piece) -> i32 {
        let mut y = piece.y;
        while self.fits(piece.x, y + 1, piece.shape) {
            y += 1;
        }
        y
    }

    pub fn legal(&self, piece: Piece, action: Action) -> bool {
        match action {
            Action::Left => self.fits(piece.x - 1, piece.y, piece.shape),
            Action::Right => self.fits(piece.x + 1, piece.y, piece.shape),
            Action::Flip => piece.tiles[0] != piece.tiles[1],
            _ => true,
        }
    }

    pub fn lock(&mut self, piece: Piece) {
        debug_assert!(self.fits(piece.x, piece.y, piece.shape));
        let (dx, dy) = piece.shape.offset();
        self.0[piece.y as usize][piece.x as usize] = piece.tiles[0];
        self.0[(piece.y + dy) as usize][(piece.x + dx) as usize] = piece.tiles[1];
        // A row straddling an uneven stack splits on lock, before the first match.
        if piece.shape == Shape::Row {
            self.compact();
        }
    }

    /// Mark connected components before clearing anything. Output is row-major so
    /// multiple components and branching groups have a stable, unique cell order.
    fn clearable(&self, match_size: u8) -> Vec<[usize; 2]> {
        let mut seen = [[false; WIDTH]; HEIGHT];
        let mut marked = [[false; WIDTH]; HEIGHT];
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                let tile = self.0[y][x];
                if tile == 0 || seen[y][x] {
                    continue;
                }
                seen[y][x] = true;
                let mut group = vec![[x, y]];
                let mut index = 0;
                while index < group.len() {
                    let [cx, cy] = group[index];
                    index += 1;
                    for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                        let nx = cx as i32 + dx;
                        let ny = cy as i32 + dy;
                        if !(0..WIDTH as i32).contains(&nx) || !(0..HEIGHT as i32).contains(&ny) {
                            continue;
                        }
                        let (nx, ny) = (nx as usize, ny as usize);
                        if !seen[ny][nx] && self.0[ny][nx] == tile {
                            seen[ny][nx] = true;
                            group.push([nx, ny]);
                        }
                    }
                }
                if group.len() >= usize::from(match_size) {
                    for [gx, gy] in group {
                        marked[gy][gx] = true;
                    }
                }
            }
        }
        let mut result = Vec::new();
        for (y, row) in marked.iter().enumerate() {
            for (x, &clear) in row.iter().enumerate() {
                if clear {
                    result.push([x, y]);
                }
            }
        }
        result
    }

    fn compact(&mut self) {
        for x in 0..WIDTH {
            let mut dest = HEIGHT;
            for y in (0..HEIGHT).rev() {
                let tile = self.0[y][x];
                if tile != 0 {
                    dest -= 1;
                    self.0[dest][x] = tile;
                }
            }
            for row in &mut self.0[..dest] {
                row[x] = 0;
            }
        }
    }

    /// Consume one wave; resolution terminates because it adds no tiles and
    /// every nonempty wave removes tiles.
    pub fn clear_wave(&mut self, match_size: u8) -> Option<ClearedWave> {
        let cells = self.clearable(match_size);
        if cells.is_empty() {
            return None;
        }
        // Inspect the intact board: after compaction these coordinates can refer to other tiles.
        let mut corners = Vec::new();
        let mut verticals = Vec::new();
        let mut horizontals = Vec::new();
        for &[x, y] in &cells {
            let code = self.0[y][x];
            let left = x > 0 && self.0[y][x - 1] == code;
            let right = x + 1 < WIDTH && self.0[y][x + 1] == code;
            let up = y > 0 && self.0[y - 1][x] == code;
            let down = y + 1 < HEIGHT && self.0[y + 1][x] == code;
            if (left || right) && (up || down) {
                corners.push(code);
            }
            if left && right {
                horizontals.push(code);
            }
            if up && down {
                verticals.push(code);
            }
        }
        let tiles = cells
            .iter()
            .map(|&[x, y]| std::mem::take(&mut self.0[y][x]))
            .collect();
        self.compact();
        Some(ClearedWave {
            cells,
            tiles,
            corners,
            verticals,
            horizontals,
        })
    }
}
