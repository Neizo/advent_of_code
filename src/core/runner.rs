use crate::core::puzzle::Puzzle;
use std::{
    fmt, io,
    panic::{catch_unwind, AssertUnwindSafe},
    time::{Duration, Instant},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Both,
    One,
    Two,
}

#[derive(Debug)]
pub struct Answer {
    pub value: String,
    pub elapsed: Duration,
}
#[derive(Debug)]
pub struct RunOutput {
    pub part1: Option<Answer>,
    pub part2: Option<Answer>,
    pub parsing: Duration,
}

#[derive(Debug)]
pub struct RunError {
    pub year: u16,
    pub day: u8,
    pub stage: &'static str,
    pub source: io::Error,
}
impl fmt::Display for RunError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} jour {} — {} : {}",
            self.year, self.day, self.stage, self.source
        )
    }
}
impl std::error::Error for RunError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.source)
    }
}

// Legacy algorithms use unwrap/indexing for malformed input. Preserve their
// semantics, but attach the same context to a panic as to a returned error.
fn stage<T>(
    year: u16,
    day: u8,
    name: &'static str,
    f: impl FnOnce() -> io::Result<T>,
) -> Result<T, RunError> {
    catch_unwind(AssertUnwindSafe(f))
        .unwrap_or_else(|payload| {
            let message = payload
                .downcast_ref::<String>()
                .map(String::as_str)
                .or_else(|| payload.downcast_ref::<&str>().copied())
                .unwrap_or("échec du calcul");
            Err(io::Error::new(
                io::ErrorKind::InvalidData,
                message.to_owned(),
            ))
        })
        .map_err(|source| RunError {
            year,
            day,
            stage: name,
            source,
        })
}

pub fn run_puzzle<P: Puzzle>(
    year: u16,
    day: u8,
    input: &str,
    part: Part,
) -> Result<RunOutput, RunError> {
    let selected = match part {
        Part::Both => P::AVAILABLE,
        Part::One => [true, false],
        Part::Two => [false, true],
    };
    for (i, chosen) in selected.iter().enumerate() {
        if *chosen && !P::AVAILABLE[i] {
            return stage(
                year,
                day,
                if i == 0 { "partie 1" } else { "partie 2" },
                crate::core::puzzle::unavailable,
            );
        }
    }
    if selected == [false, false] {
        return stage(year, day, "sélection", crate::core::puzzle::unavailable);
    }
    let start = Instant::now();
    let parsed = stage(year, day, "parsing", || P::parse(input))?;
    let parsing = start.elapsed();
    let part1 = if selected[0] {
        let start = Instant::now();
        let value = stage(year, day, "partie 1", || P::part1(&parsed))?;
        Some(Answer {
            value: value.to_string(),
            elapsed: start.elapsed(),
        })
    } else {
        None
    };
    let part2 = if selected[1] {
        let start = Instant::now();
        let value = stage(year, day, "partie 2", || P::part2(&parsed))?;
        Some(Answer {
            value: value.to_string(),
            elapsed: start.elapsed(),
        })
    } else {
        None
    };
    Ok(RunOutput {
        part1,
        part2,
        parsing,
    })
}
