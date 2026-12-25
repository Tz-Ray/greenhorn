//! Landings on the lander itself, that is, in whole numbers and with its own estimate of where it is

use lander::{Brain, Flight, Outcome, Vote, storm};
use std::fmt;

/// Means over the flights that landed
#[derive(Clone, Copy, Debug, Default)]
pub struct Exam {
    pub landed: f64,
    pub fuel: f64,
    pub time: f64,
    pub speed: f64,
    pub away: f64,
}

/// Does something for each number below `count`, on several threads, and returns the results in their order.
pub fn all<T: Send>(count: u32, threads: u32, f: impl Fn(u32) -> T + Sync) -> Vec<T> {
    let mut parts: Vec<Vec<T>> = std::thread::scope(|s| {
        let f = &f;
        let work: Vec<_> = (0..threads).map(|t| s.spawn(move || (t..count).step_by(threads as usize).map(f).collect())).collect();
        work.into_iter().map(|t| t.join().expect("a flight failed")).collect()
    });
    parts.iter_mut().for_each(|p| p.reverse());
    (0..count as usize).filter_map(|i| parts[i % threads as usize].pop()).collect()
}

/// Who flies: nobody is escapement's own guidance, several agree as `vote` says.
#[derive(Clone, Debug)]
pub struct Team {
    pub brains: Vec<Vec<i8>>,
    pub vote: Vote,
}

impl Team {
    pub fn one(weights: &[i8]) -> Team {
        Team { brains: vec![weights.to_vec()], vote: Vote::Acts }
    }

    pub fn nobody() -> Team {
        Team { brains: vec![], vote: Vote::Acts }
    }

    pub fn flight(&self, seed: u32) -> Flight {
        let mut flight = Flight::new(seed, self.brains.iter().cloned().map(Brain::new).collect());
        flight.vote = self.vote;
        flight
    }
}

/// Flies the landings after `first`. `rate`: how many of 1000 bits flip
/// on the way
pub fn exam(team: &Team, flights: u32, threads: u32, first: u32, rate: f64) -> Exam {
    let ends = all(flights, threads, |i| {
        let mut flight = team.flight(first + 1 + i);
        let flips = storm(first + 1 + i, flight.bits(), rate);
        let landed = flight.finish(&flips) == Outcome::Landed;
        let meter = |x: i64| x as f64 / 4_294_967_296.0;
        let c = &flight.craft;
        landed.then(|| [flight.fuel(), f64::from(c.steps) / 1000.0, -meter(c.vy), meter(c.x).abs()])
    });
    let good: Vec<&[f64; 4]> = ends.iter().flatten().collect();
    let mean = |i: usize| good.iter().map(|e| e[i]).sum::<f64>() / good.len().max(1) as f64;
    Exam { landed: good.len() as f64 / f64::from(flights), fuel: mean(0), time: mean(1), speed: mean(2), away: mean(3) }
}

impl fmt::Display for Exam {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let Exam { landed, fuel, time, speed, away } = self;
        if *landed == 0.0 {
            return write!(f, "0.00 % land");
        }
        write!(f, "{:.2} % land, with {fuel:.0} m/s of fuel, after {time:.0} s, at {speed:.2} m/s, {away:.1} m away", 100.0 * landed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nobody_lands_without_a_brain_that_knows_something() {
        assert_eq!(exam(&Team::one(&[0; 66]), 10, 2, 0, 0.0).to_string(), "0.00 % land");
    }
}
