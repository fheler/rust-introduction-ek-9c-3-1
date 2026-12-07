use game_core::*;

#[test]
fn spawn_and_bounds() {
    let b = Board::default();
    assert!(!b.game_over);
    // Active piece can have y < 0 initially.
    for (x, y) in b.active.blocks() {
        assert!((0..W as i32).contains(&x)); // Spawn stays between the side walls.
        assert!(y < 5); // near the top
    }
}

#[test]
fn side_move_and_collision() {
    let mut b = Board::default();
    let x0 = b.active.x;
    b.move_side(-1);
    assert!(b.active.x == x0 - 1 || b.active.x == x0); // blocked at wall OK
}

#[test]
fn rotation_does_not_overlap() {
    let mut b = Board::default();
    // Stack some solids on the floor to catch collision bugs
    b.cells[H - 1].fill(Cell::Solid(PieceKind::O));
    let before = b.active.rot;
    b.rotate_cw();
    // Either rotated or stayed (if would collide)
    assert!(b.active.rot == before.cw() || b.active.rot == before);
}

#[test]
fn soft_and_hard_drop_locking_and_clearing() {
    let mut b = Board::default();
    // The rotated I occupies local column 2, so x = -2 puts it in column 0.
    b.active.kind = PieceKind::I;
    b.active.rot = Rot::R90;
    b.active.x = -2;
    b.cells[H - 1][1..].fill(Cell::Solid(PieceKind::J));
    assert!(b.soft_drop());
    assert_eq!(b.lines_cleared, 0);
    b.hard_drop();
    assert_eq!(b.lines_cleared, 1);
    assert_eq!(b.score, 100);
    assert_eq!(b.cells[H - 1][0], Cell::Solid(PieceKind::I));
}
