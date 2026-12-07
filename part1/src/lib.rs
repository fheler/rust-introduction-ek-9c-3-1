//! Small examples of ownership, borrowing, traits, error handling and iteration.

use rand::Rng;
use std::{f64::consts::PI, fmt};

/// Builds an owned greeting while borrowing the name.
pub fn greet(name: &str) -> String {
    format!("Hello, {name}!")
}

/// Sums a borrowed slice without modifying it.
pub fn sum(nums: &[i32]) -> i32 {
    nums.iter().sum()
}

/// Returns the logical opposite.
pub fn flip(value: bool) -> bool {
    !value
}

/// Consumes the owned string and returns its UTF-8 length in bytes.
pub fn take_ownership(value: String) -> usize {
    value.len()
}

/// Borrows the string and returns its first Unicode scalar, if present.
pub fn borrow_first_char(value: &str) -> Option<char> {
    value.chars().next()
}

/// Uses an exclusive borrow to append one exclamation mark in place.
pub fn push_exclamation(value: &mut String) {
    value.push('!');
}

/// A point with two Cartesian coordinates.
///
/// The derives provide debug formatting, explicit cloning, implicit copying
/// and field-by-field equality. Floating-point coordinates do not support Eq.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    /// Returns the Euclidean distance between two borrowed points.
    pub fn distance_to(&self, other: &Self) -> f64 {
        (self.x - other.x).hypot(self.y - other.y)
    }

    /// Creates a point at coordinates (0, 0).
    pub fn origin() -> Self {
        Self { x: 0.0, y: 0.0 }
    }
}

impl fmt::Display for Point {
    /// Writes the point in coordinate notation for end users.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "({}, {})", self.x, self.y)
    }
}

/// A shape contains only the data that its particular variant needs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape {
    Circle { center: Point, radius: f64 },
    Rect { top_left: Point, w: f64, h: f64 },
    Triangle { a: Point, b: Point, c: Point },
}

impl Shape {
    /// Computes the area by matching the shape variant.
    pub fn area(&self) -> f64 {
        match self {
            Self::Circle { radius, .. } => PI * radius.powi(2),
            Self::Rect { w, h, .. } => w * h,
            Self::Triangle { a, b, c } => {
                // The absolute value makes the shoelace formula orientation independent.
                (a.x * (b.y - c.y) + b.x * (c.y - a.y) + c.x * (a.y - b.y)).abs() / 2.0
            }
        }
    }
}

/// A shared coordinate interface for otherwise unrelated types.
pub trait Plottable {
    fn x(&self) -> f64;
    fn y(&self) -> f64;
}

impl Plottable for Point {
    fn x(&self) -> f64 {
        self.x
    }

    fn y(&self) -> f64 {
        self.y
    }
}

impl Plottable for (f64, f64) {
    fn x(&self) -> f64 {
        self.0
    }

    fn y(&self) -> f64 {
        self.1
    }
}

/// Borrows the farthest item, or returns None for an empty slice.
///
/// Lifetime elision ties the returned reference to the input slice.
pub fn furthest_from_origin<T: Plottable>(items: &[T]) -> Option<&T> {
    // Ordering squared distances avoids doing a square root per item.
    let distance_squared = |item: &T| item.x().powi(2) + item.y().powi(2);
    items
        .iter()
        .max_by(|left, right| distance_squared(left).total_cmp(&distance_squared(right)))
}

/// Borrows the first item with the smallest key, or returns None for no items.
pub fn min_by_key<T, K: Ord>(items: &[T], mut key: impl FnMut(&T) -> K) -> Option<&T> {
    items.iter().min_by_key(|item| key(item))
}

/// Parses an unsigned 16-bit port number with a readable error.
pub fn parse_port(value: &str) -> Result<u16, String> {
    value
        .parse::<u16>()
        .map_err(|error| format!("Invalid port {value:?}: {error}"))
}

/// Collects the squares of the even numbers through the given limit.
///
/// Iteration stops when the next square no longer fits into u32.
pub fn even_squares(limit: u32) -> Vec<u32> {
    (0..=limit)
        .step_by(2)
        .map_while(|number| number.checked_mul(number))
        .collect()
}

/// Rolls a die with at least one side, using the inclusive range 1..=sides.
pub fn roll_dice(sides: u8) -> u8 {
    rand::rng().random_range(1..=sides)
}
