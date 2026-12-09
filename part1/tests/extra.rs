//! Checks the additional exercises and boundary cases with known results.

use rust_bootcamp_part1::*;

#[test]
fn distance_is_symmetric_and_zero_to_itself() {
    let first = Point { x: -3.0, y: 4.0 };
    let second = Point::origin();
    assert_eq!(first.distance_to(&first), 0.0);
    assert_eq!(first.distance_to(&second), 5.0);
    assert_eq!(second.distance_to(&first), 5.0);
}

#[test]
fn triangle_area_ignores_vertex_order_and_handles_collinearity() {
    let origin = Point::origin();
    let right = Point { x: 4.0, y: 0.0 };
    let top = Point { x: 0.0, y: 3.0 };
    let middle = Point { x: 2.0, y: 0.0 };
    assert_eq!(
        Shape::Triangle {
            a: origin,
            b: right,
            c: top
        }
        .area(),
        6.0
    );
    assert_eq!(
        Shape::Triangle {
            a: top,
            b: right,
            c: origin
        }
        .area(),
        6.0
    );
    assert_eq!(
        Shape::Triangle {
            a: origin,
            b: right,
            c: middle
        }
        .area(),
        0.0
    );
    assert_eq!(
        Shape::Circle {
            center: origin,
            radius: 0.0
        }
        .area(),
        0.0
    );
    assert_eq!(
        Shape::Rect {
            top_left: origin,
            w: 0.0,
            h: 5.0
        }
        .area(),
        0.0
    );
}

#[test]
fn display_prints_coordinates() {
    assert_eq!(Point { x: 1.5, y: -2.0 }.to_string(), "(1.5, -2)");
}

#[test]
fn minimum_borrows_the_first_matching_item() {
    let words = [String::from("rust"), String::from("go"), String::from("js")];
    let shortest = min_by_key(&words, String::len).unwrap();
    assert!(std::ptr::eq(shortest, &words[1]));
    assert_eq!(min_by_key::<i32, _>(&[], |value| *value), None);
    assert_eq!(furthest_from_origin::<Point>(&[]), None);
}

#[test]
fn unicode_and_numeric_boundaries() {
    assert_eq!(borrow_first_char("🦀Rust"), Some('🦀'));
    assert_eq!(borrow_first_char(""), None);
    assert_eq!(take_ownership("🦀".into()), 4);
    assert_eq!(parse_port("65535"), Ok(u16::MAX));
    assert!(parse_port("65536").is_err());
    assert!(parse_port("-1").is_err());
    assert_eq!(roll_dice(1), 1);
    assert_eq!(even_squares(u32::MAX).last(), Some(&65_534_u32.pow(2)));
}
