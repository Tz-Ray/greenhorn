//! Landings on the lander itself, that is, in whole numbers and with its own estimate of where it is

use lander::{Brain, Flight, Outcome, storm};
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

/// Flies the landings after `first`. `team`: who flies. Nobody: escapement's own guidance; several: they vote. `rate`: how many of 1000 bits flip
/// on the way
pub fn exam(team: &[Vec<i8>], flights: u32, threads: u32, first: u32, rate: f64) -> Exam {
    let bits = team.iter().map(|w| 8 * w.len()).sum();
    let ends = all(flights, threads, |i| {
        let mut flight = Flight::new(first + 1 + i, team.iter().cloned().map(Brain::new).collect());
        let landed = flight.finish(&storm(first + 1 + i, bits, rate)) == Outcome::Landed;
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
        write!(f, "{:.2} % land, with {fuel:.0} m/s of fuel, after {time:.0} s, at {speed:.2} m/s, {away:.1} m away", 100.0 * landed)
    }
}
