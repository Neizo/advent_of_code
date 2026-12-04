use std::{fmt::Display, io};

/// A day's parser and independent computations. No file I/O or display here.
pub trait Puzzle {
    type Parsed;
    type Part1: Display;
    type Part2: Display;
    const AVAILABLE: [bool; 2] = [true, true];

    fn parse(input: &str) -> io::Result<Self::Parsed>;
    fn part1(input: &Self::Parsed) -> io::Result<Self::Part1>;
    fn part2(input: &Self::Parsed) -> io::Result<Self::Part2>;
}

pub fn unavailable<T>() -> io::Result<T> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "partie indisponible",
    ))
}
