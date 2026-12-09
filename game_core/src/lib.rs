//! Falling-block rules shared by the browser and the native test suite.
//!
//! Board is 10 x 20 (visible). Coordinates: (x,y), x:0..10, y:0..20 (0 at top).

use rand::{rng, seq::SliceRandom};

/// Number of columns in the board.
pub const W: usize = 10;
/// Number of visible rows in the board.
pub const H: usize = 20;

/// A board cell is empty or contains part of a locked piece.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cell {
    Empty,
    Solid(PieceKind),
}

/// The seven piece shapes. Each shape occupies four cells.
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

/// Orientation relative to the starting position.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rot {
    R0,
    R90,
    R180,
    R270,
}

impl Rot {
    /// Takes the current orientation and returns one clockwise quarter-turn.
    pub fn cw(self) -> Self {
        match self {
            Rot::R0 => Rot::R90,
            Rot::R90 => Rot::R180,
            Rot::R180 => Rot::R270,
            Rot::R270 => Rot::R0,
        }
    }
    /// Returns one counterclockwise quarter-turn by turning clockwise three times.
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
    /// Takes a shape and returns a new unrotated piece near the top of the board.
    /// It can start partly above the visible area.
    pub fn spawn(kind: PieceKind) -> Self {
        // Spawn near the top; x so that 4x4 fits centered-ish
        Self {
            kind,
            rot: Rot::R0,
            x: 3,
            y: -1,
        }
    }

    /// Borrows the piece and returns its four `(column, row)` coordinates on the board.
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
        // Rotate each local offset, then add the piece's board position.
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
    /// Locked cells, indexed as `cells[row][column]`.
    pub cells: [[Cell; W]; H],
    /// The piece currently controlled by the player.
    pub active: Piece,
    /// Shapes left in the current shuffled bag.
    pub bag: Vec<PieceKind>,
    /// The shape previewed for the next turn.
    pub next: PieceKind,
    pub score: u32,
    pub lines_cleared: u32,
    pub game_over: bool,
}

impl Default for Board {
    /// Returns an empty board with a shuffled first piece and next-piece preview.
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
    /// Refills and shuffles the bag when the last shape has been drawn.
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

    /// Removes and returns the next shape. Refilling guarantees a nonempty bag.
    fn draw_from_bag(&mut self) -> PieceKind {
        self.refill_bag();
        self.bag.pop().unwrap()
    }

    /// Moves the preview into play, draws a new preview and checks for game over.
    fn spawn_new_active(&mut self) {
        self.active = Piece::spawn(self.next);
        self.next = self.draw_from_bag();
        // If it collides immediately -> game over
        if self.collides(&self.active) {
            self.game_over = true;
        }
    }

    /// Takes a borrowed candidate piece and returns true if any block hits a wall,
    /// the floor or a locked cell. Negative rows are legal while spawning.
    pub fn collides(&self, piece: &Piece) -> bool {
        piece.blocks().into_iter().any(|(column, row)| {
            !(0..W as i32).contains(&column)
                || row >= H as i32
                || (row >= 0 && self.cells[row as usize][column as usize] != Cell::Empty)
        })
    }

    /// Tries to move the active piece by `dx` columns (negative means left).
    /// Updates the board in place if the new position is valid.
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

    /// Changes the active piece in place if it can rotate clockwise.
    /// Tries its current position first, then one cell left and one cell right.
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

    /// Returns true if the active piece moved down one row.
    /// Returns false if the piece locks or the game is already over.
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

    /// Moves the active piece to the ghost position and locks it in place.
    /// Returns no value because the board is updated directly.
    pub fn hard_drop(&mut self) {
        if self.game_over {
            return;
        }
        self.active = self.ghost_piece();
        self.lock_active();
    }

    /// Returns a copy of the active piece at its lowest valid position.
    /// Borrows the board without changing it, so drawing the ghost has no side effects.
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

    /// Writes the active blocks to the grid, updates the totals and spawns the next piece.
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
        // Clearing several rows in a single drop is worth more than clearing them separately.
        self.score += 100 * cleared * cleared;
        self.spawn_new_active();
    }

    /// Moves incomplete rows towards the floor and returns the number of full rows removed.
    /// The counter `write_row` ends at the number of rows to clear at the top.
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
