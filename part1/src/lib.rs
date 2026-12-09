//! Small examples of ownership, borrowing, traits, error handling and iteration.

use rand::Rng;
use std::{f64::consts::PI, fmt};

/// Takes a borrowed name and returns a new owned `String`, e.g. `Hello, Ada!`.
pub fn greet(name: &str) -> String {
    format!("Hello, {name}!")
}

/// Takes a borrowed slice of integers and returns their sum (zero for an empty slice).
pub fn sum(nums: &[i32]) -> i32 {
    nums.iter().sum()
}

/// Takes a boolean and returns its opposite: true becomes false and vice versa.
pub fn flip(value: bool) -> bool {
    !value
}

/// Consumes the owned string and returns its UTF-8 length in bytes.
/// After the call, the caller can no longer use the moved `String`.
pub fn take_ownership(value: String) -> usize {
    value.len()
}

/// Borrows `value` for reading and returns its first Unicode scalar as `Some(char)`.
/// An empty string returns `None`. The caller keeps ownership of the string.
pub fn borrow_first_char(value: &str) -> Option<char> {
    value.chars().next()
}

/// Takes an exclusive mutable borrow of `value` and appends `!` in place.
/// Returns `()` because the modified string is already available to the caller.
pub fn push_exclamation(value: &mut String) {
    value.push('!');
}

/// A point with two Cartesian coordinates.
///
/// The derives provide debug formatting, explicit cloning, implicit copying
/// and field-by-field equality. Floating-point coordinates do not support Eq.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    /// Horizontal coordinate.
    pub x: f64,
    /// Vertical coordinate.
    pub y: f64,
}

impl Point {
    /// Returns the straight-line distance from this point to the borrowed `other` point.
    /// `hypot` computes the square root of the sum of the two squared differences.
    pub fn distance_to(&self, other: &Self) -> f64 {
        (self.x - other.x).hypot(self.y - other.y)
    }

    /// Creates a point at coordinates (0, 0).
    pub fn origin() -> Self {
        Self { x: 0.0, y: 0.0 }
    }
}

impl fmt::Display for Point {
    /// Writes `(x, y)` to `formatter` and returns whether writing succeeded.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "({}, {})", self.x, self.y)
    }
}

/// A shape contains only the data that its particular variant needs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape {
    /// A center point and radius.
    Circle { center: Point, radius: f64 },
    /// A top-left point, width and height.
    Rect { top_left: Point, w: f64, h: f64 },
    /// Three vertices, in either clockwise or counterclockwise order.
    Triangle { a: Point, b: Point, c: Point },
}

impl Shape {
    /// Borrows the shape and returns its area in square units.
    /// `match` selects the formula and extracts the data stored in the variant.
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
    /// Returns the horizontal coordinate.
    fn x(&self) -> f64;
    /// Returns the vertical coordinate.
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

/// Takes a slice of items that implement `Plottable`.
/// Returns a reference to the farthest item, or `None` if the slice is empty.
///
/// Lifetime elision ties the returned reference to the input slice.
pub fn furthest_from_origin<T: Plottable>(items: &[T]) -> Option<&T> {
    // Ordering squared distances avoids doing a square root per item.
    let distance_squared = |item: &T| item.x().powi(2) + item.y().powi(2);
    items
        .iter()
        .max_by(|left, right| distance_squared(left).total_cmp(&distance_squared(right)))
}

/// Applies the `key` closure to the items in the borrowed slice.
/// Returns a reference to the first item with the smallest key, or `None` if empty.
pub fn min_by_key<T, K: Ord>(items: &[T], mut key: impl FnMut(&T) -> K) -> Option<&T> {
    items.iter().min_by_key(|item| key(item))
}

/// Parses the input text as a port number from 0 to 65535.
/// Returns `Ok(port)` for valid input or `Err(message)` for an invalid number.
pub fn parse_port(value: &str) -> Result<u16, String> {
    value
        .parse::<u16>()
        .map_err(|error| format!("Invalid port {value:?}: {error}"))
}

/// Returns an owned vector of squared even numbers from 0 through `limit`.
///
/// Iteration stops when the next square no longer fits into u32.
pub fn even_squares(limit: u32) -> Vec<u32> {
    (0..=limit)
        .step_by(2)
        .map_while(|number| number.checked_mul(number))
        .collect()
}

/// Takes the number of die sides and returns a random roll in `1..=sides`.
///
/// # Panics
/// Panics if `sides` is zero because the range is empty.
pub fn roll_dice(sides: u8) -> u8 {
    rand::rng().random_range(1..=sides)
}
