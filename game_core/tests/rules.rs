//! Uses controlled board positions to test the rules without opening a browser.

use game_core::{Board, Cell, H, Piece, PieceKind, Rot, W};

#[test]
fn all_shapes_have_four_distinct_blocks_in_each_rotation() {
    for kind in [
        PieceKind::I,
        PieceKind::O,
        PieceKind::T,
        PieceKind::S,
        PieceKind::Z,
        PieceKind::J,
        PieceKind::L,
    ] {
        let mut piece = Piece::spawn(kind);
        for _ in 0..4 {
            let blocks = piece.blocks();
            for (index, (column, row)) in blocks.into_iter().enumerate() {
                assert!((piece.x..piece.x + 4).contains(&column));
                assert!((piece.y..piece.y + 4).contains(&row));
                assert!(!blocks[..index].contains(&(column, row)));
            }
            piece.rot = piece.rot.cw();
        }
        assert_eq!(piece.rot, Rot::R0);
    }
}

#[test]
fn rotation_near_left_wall_tries_a_right_kick() {
    let active = Piece {
        kind: PieceKind::I,
        rot: Rot::R90,
        x: -1,
        y: 5,
    };
    let mut board = Board {
        active,
        ..Board::default()
    };
    assert!(!board.collides(&board.active));
    board.rotate_cw();
    assert_eq!(board.active.rot, Rot::R180);
    assert_eq!(board.active.x, 0);
    assert!(!board.collides(&board.active));
}

#[test]
fn ghost_matches_the_actual_hard_drop_and_next_piece_spawns() {
    let mut board = Board::default();
    let next = board.next;
    let ghost = board.ghost_piece();
    assert!(ghost.y > board.active.y);
    assert_eq!(board.active.y, -1);
    assert!(board.collides(&Piece {
        y: ghost.y + 1,
        ..ghost
    }));
    board.hard_drop();
    for (column, row) in ghost.blocks() {
        assert_eq!(
            board.cells[row as usize][column as usize],
            Cell::Solid(ghost.kind)
        );
    }
    assert_eq!(board.active.kind, next);
}

#[test]
fn completing_two_rows_advances_score_and_compacts_rows() {
    let mut board = Board {
        active: Piece::spawn(PieceKind::O),
        ..Board::default()
    };
    // Leave room for the square piece in the bottom two rows.
    for row in &mut board.cells[H - 2..] {
        row.fill(Cell::Solid(PieceKind::J));
        row[4..6].fill(Cell::Empty);
    }
    // The marker above those rows should end up in the bottom row.
    board.cells[H - 3][0] = Cell::Solid(PieceKind::L);
    board.hard_drop();
    assert_eq!((board.lines_cleared, board.score), (2, 400));
    assert_eq!(board.cells[H - 1][0], Cell::Solid(PieceKind::L));
    assert_eq!(board.cells[0], [Cell::Empty; W]);
}

#[test]
fn top_out_keeps_the_board_intact_and_stops_play() {
    let mut board = Board {
        active: Piece::spawn(PieceKind::O),
        ..Board::default()
    };
    board.cells[1][4] = Cell::Solid(PieceKind::T);
    let cells = board.cells;
    let active = board.active;
    assert!(!board.soft_drop());
    assert!(board.game_over);
    assert_eq!(board.cells, cells);
    board.move_side(1);
    board.rotate_cw();
    board.hard_drop();
    assert_eq!(board.active, active);
}
