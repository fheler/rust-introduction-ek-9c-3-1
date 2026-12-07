//! Falling-block rules shared by the browser and the native test suite.
//!
//! Board is 10 x 20 (visible). Coordinates: (x,y), x:0..10, y:0..20 (0 at top).

use rand::{rng, seq::SliceRandom};

pub const W: usize = 10;
pub const H: usize = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cell {
    Empty,
    Solid(PieceKind),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PieceKind {
    I,
    O,
    T,
    S,
    Z,
    J,
    L,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rot {
    R0,
    R90,
    R180,
    R270,
}

impl Rot {
    pub fn cw(self) -> Self {
        match self {
            Rot::R0 => Rot::R90,
            Rot::R90 => Rot::R180,
            Rot::R180 => Rot::R270,
            Rot::R270 => Rot::R0,
        }
    }
    pub fn ccw(self) -> Self {
        self.cw().cw().cw()
    }
}

/// The active shape and its anchor in board coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Piece {
    pub kind: PieceKind,
    pub rot: Rot,
    pub x: i32, // top-left of the 4x4 local grid
    pub y: i32,
}

impl Piece {
    /// Centers a new piece near the top, allowing it to start partly off-screen.
    pub fn spawn(kind: PieceKind) -> Self {
        // Spawn near the top; x so that 4x4 fits centered-ish
        Self {
            kind,
            rot: Rot::R0,
            x: 3,
            y: -1,
        }
    }

    /// Return the 4 blocks that make up this piece in board coords.
    pub fn blocks(&self) -> [(i32, i32); 4] {
        let offsets = match self.kind {
            PieceKind::I => [(0, 1), (1, 1), (2, 1), (3, 1)],
            PieceKind::O => [(1, 0), (2, 0), (1, 1), (2, 1)],
            PieceKind::T => [(1, 0), (0, 1), (1, 1), (2, 1)],
            PieceKind::S => [(1, 0), (2, 0), (0, 1), (1, 1)],
            PieceKind::Z => [(0, 0), (1, 0), (1, 1), (2, 1)],
            PieceKind::J => [(0, 0), (0, 1), (1, 1), (2, 1)],
            PieceKind::L => [(2, 0), (0, 1), (1, 1), (2, 1)],
        };
        // The square stays in place. Other pieces rotate inside the 4x4 grid.
        let rotation = if self.kind == PieceKind::O {
            Rot::R0
        } else {
            self.rot
        };
        offsets.map(|(column, row)| {
            let (column, row) = match rotation {
                Rot::R0 => (column, row),
                Rot::R90 => (3 - row, column),
                Rot::R180 => (3 - column, 3 - row),
                Rot::R270 => (row, 3 - column),
            };
            (self.x + column, self.y + row)
        })
    }
}

/// All gameplay state, independent of the browser and its clock.
#[derive(Debug, Clone)]
pub struct Board {
    pub cells: [[Cell; W]; H],
    pub active: Piece,
    pub bag: Vec<PieceKind>,
    pub next: PieceKind,
    pub score: u32,
    pub lines_cleared: u32,
    pub game_over: bool,
}

impl Default for Board {
    fn default() -> Self {
        let mut board = Self {
            cells: [[Cell::Empty; W]; H],
            active: Piece::spawn(PieceKind::T),
            bag: Vec::new(),
            next: PieceKind::I,
            score: 0,
            lines_cleared: 0,
            game_over: false,
        };
        board.next = board.draw_from_bag();
        board.spawn_new_active();
        board
    }
}

impl Board {
    fn refill_bag(&mut self) {
        // Each bag contains every tetromino exactly once.
        if self.bag.is_empty() {
            self.bag = vec![
                PieceKind::I,
                PieceKind::O,
                PieceKind::T,
                PieceKind::S,
                PieceKind::Z,
                PieceKind::J,
                PieceKind::L,
            ];
            self.bag.shuffle(&mut rng());
        }
    }

    fn draw_from_bag(&mut self) -> PieceKind {
        self.refill_bag();
        self.bag.pop().unwrap()
    }

    fn spawn_new_active(&mut self) {
        self.active = Piece::spawn(self.next);
        self.next = self.draw_from_bag();
        // If it collides immediately -> game over
        if self.collides(&self.active) {
            self.game_over = true;
        }
    }

    /// Checks the walls, floor and occupied cells. Negative rows are legal at spawn.
    pub fn collides(&self, piece: &Piece) -> bool {
        piece.blocks().into_iter().any(|(column, row)| {
            !(0..W as i32).contains(&column)
                || row >= H as i32
                || (row >= 0 && self.cells[row as usize][column as usize] != Cell::Empty)
        })
    }

    /// Moves horizontally if the destination is free.
    pub fn move_side(&mut self, dx: i32) {
        if self.game_over {
            return;
        }
        let candidate = Piece {
            x: self.active.x + dx,
            ..self.active
        };
        if !self.collides(&candidate) {
            self.active = candidate;
        }
    }

    /// Tries the clockwise rotation in place, then one cell left or right.
    pub fn rotate_cw(&mut self) {
        if self.game_over {
            return;
        }
        for offset in [0, -1, 1] {
            let candidate = Piece {
                x: self.active.x + offset,
                rot: self.active.rot.cw(),
                ..self.active
            };
            if !self.collides(&candidate) {
                self.active = candidate;
                break;
            }
        }
    }

    /// Advances one row, or locks the piece if it cannot move.
    pub fn soft_drop(&mut self) -> bool {
        if self.game_over {
            return false;
        }
        let candidate = Piece {
            y: self.active.y + 1,
            ..self.active
        };
        if !self.collides(&candidate) {
            self.active = candidate;
            true
        } else {
            self.lock_active();
            false
        }
    }

    /// Moves directly to the ghost position and locks the current piece.
    pub fn hard_drop(&mut self) {
        if self.game_over {
            return;
        }
        self.active = self.ghost_piece();
        self.lock_active();
    }

    /// Finds the landing position using the same collision rules as a real drop.
    pub fn ghost_piece(&self) -> Piece {
        let mut ghost = self.active;
        loop {
            let candidate = Piece {
                y: ghost.y + 1,
                ..ghost
            };
            if self.collides(&candidate) {
                return ghost;
            }
            ghost = candidate;
        }
    }

    fn lock_active(&mut self) {
        let blocks = self.active.blocks();
        // A piece still above the visible grid cannot be locked safely.
        if blocks.iter().any(|&(_, row)| row < 0) {
            self.game_over = true;
            return;
        }
        for (column, row) in blocks {
            self.cells[row as usize][column as usize] = Cell::Solid(self.active.kind);
        }
        let cleared = self.clear_lines();
        self.lines_cleared += cleared;
        self.score += 100 * cleared * cleared;
        self.spawn_new_active();
    }

    /// Compacts incomplete rows towards the floor, then empties the remaining top rows.
    pub fn clear_lines(&mut self) -> u32 {
        let mut write_row = H;
        for read_row in (0..H).rev() {
            if self.cells[read_row].contains(&Cell::Empty) {
                write_row -= 1;
                self.cells[write_row] = self.cells[read_row];
            }
        }
        self.cells[..write_row].fill([Cell::Empty; W]);
        write_row as u32
    }
}
