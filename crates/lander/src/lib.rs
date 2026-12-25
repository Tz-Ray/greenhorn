//! The lander of [escapement](https://github.com/Tz-Ray/escapement/tree/main/demo/lander), number for number as there, and a neural network that
//! flies it in whole numbers. The same in C is in `c/`, and a test compares the two.

pub mod brain;
pub mod control;
pub mod craft;
pub mod fixed;

pub use brain::Brain;
pub use craft::{Craft, Outcome};

use control::{Command, State, estimate, guide, steer};
use craft::{Actuators, Sensors};
use fixed::{Fix, random_bits};

/// How several brains agree
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vote {
    /// All of them decide, and for each act the one in the middle gets its way.
    Acts,
    /// They are copies. Before each decision, so many upper bits of each weight are taken as most of them have it. Of the lower bits there is only
    /// the one of the first copy; the others do not exist.
    Bits(u8),
}

/// A craft with its computer
#[derive(Clone, Debug)]
pub struct Flight {
    pub craft: Craft,
    /// Who decides. Nobody: escapement's own guidance. Several: see `vote`
    pub team: Vec<Brain>,
    pub vote: Vote,
    pub sensors: Sensors,
    pub actuators: Actuators,
    pub state: State,
    pub command: Command,
    /// The thrust so far, summed over milliseconds
    pub fuel: i64,
}

impl Flight {
    pub fn new(seed: u32, team: Vec<Brain>) -> Flight {
        Flight {
            craft: Craft::new(seed),
            team,
            vote: Vote::Acts,
            sensors: Sensors::default(),
            actuators: Actuators::default(),
            state: State::default(),
            command: Command { thrust: craft::GRAVITY, tilt: 0 },
            fuel: 0,
        }
    }

    /// One millisecond
    pub fn step(&mut self) {
        if self.craft.outcome != Outcome::Flying {
            return;
        }
        self.craft.step(&self.actuators, &mut self.sensors);
        self.fuel += i64::from(self.craft.thrust);
        let steps = self.craft.steps;
        if steps.is_multiple_of(5) {
            steer(&mut self.actuators, &self.command, &self.sensors);
        }
        if steps.is_multiple_of(10) {
            estimate(&mut self.state, &self.sensors, steps * 1000);
        }
        if steps.is_multiple_of(40) && self.state.place_count != 0 {
            match (&self.team[..], self.vote) {
                ([], _) => guide(&mut self.command, &self.state),
                ([brain], _) => brain.decide(&mut self.command, &self.state),
                (team, Vote::Bits(top)) => Brain::majority(team, top).decide(&mut self.command, &self.state),
                (team, Vote::Acts) => {
                    let mut wishes = vec![Command::default(); team.len()];
                    team.iter().zip(&mut wishes).for_each(|(brain, wish)| brain.decide(wish, &self.state));
                    wishes.sort_unstable_by_key(|w| w.thrust);
                    self.command.thrust = wishes[team.len() / 2].thrust;
                    wishes.sort_unstable_by_key(|w| w.tilt);
                    self.command.tilt = wishes[team.len() / 2].tilt;
                }
            }
        }
    }

    /// How many bits the team has in memory
    pub fn bits(&self) -> usize {
        match (&self.team[..], self.vote) {
            ([first, copies @ ..], Vote::Bits(top)) => first.bits() + copies.len() * first.weights.len() * usize::from(top),
            (team, _) => team.iter().map(Brain::bits).sum(),
        }
    }

    /// Flips a bit of the team. Those of the second brain follow those of the first. Bit 0 of a weight is its highest here, while [`Brain::flip`]
    /// counts from its lowest.
    pub fn flip(&mut self, mut bit: usize) {
        for i in 0..self.team.len() {
            let brain = &mut self.team[i];
            let top = match self.vote {
                Vote::Bits(top) if i > 0 => usize::from(top),
                _ => 8,
            };
            let size = brain.weights.len() * top;
            if bit < size {
                return brain.flip(8 * (bit / top) + 7 - bit % top);
            }
            bit -= size;
        }
    }

    /// To the end. `flips`: at which millisecond which bit flips, in this order.
    pub fn finish(&mut self, flips: &[(u32, usize)]) -> Outcome {
        let mut next = flips.iter().peekable();
        while self.craft.outcome == Outcome::Flying {
            while let Some((_, bit)) = next.next_if(|(at, _)| *at <= self.craft.steps) {
                self.flip(*bit);
            }
            self.step();
        }
        self.craft.outcome
    }

    /// What the fuel used would have been good for, in m/s
    pub fn fuel(&self) -> f64 {
        self.fuel as f64 / 65_536_000.0
    }
}

/// The least fuel with which this craft can come down at no more than 3 m/s, if it had no drift and no wind and an engine without delay: with the
/// least thrust for as long as possible, and then with all of it
pub fn least_fuel(craft: &Craft) -> f64 {
    let far = |x: i64| x as f64 / 4_294_967_296.0;
    let (gravity, least, most, end) = (real(craft::GRAVITY), real(craft::THRUST_LEAST), real(craft::THRUST_MOST), 3.0_f64);
    let (height, begin) = (far(craft.y), -far(craft.vy));
    let (faster, slower) = (gravity - least, most - gravity);
    let coast = (2.0 * slower * height + end * end - begin * begin) / (2.0 * (faster + slower));
    let speed = (begin * begin + 2.0 * faster * coast).sqrt();
    least * (speed - begin) / faster + most * (speed - end) / slower
}

/// From whole numbers with 16 bits after the point
pub fn real(x: Fix) -> f64 {
    f64::from(x) / 65536.0
}

/// Which of so many bits flip, and at which millisecond of the first 40 seconds: `rate` of 1000 on average
pub fn storm(seed: u32, bits: usize, rate: f64) -> Vec<(u32, usize)> {
    let mut random = seed.wrapping_mul(2_654_435_769) | 1;
    (0..4).for_each(|_| _ = random_bits(&mut random));
    let chance = (rate / 1000.0 * 4_294_967_296.0) as u32;
    let mut flips = Vec::new();
    for bit in 0..bits {
        if random_bits(&mut random) < chance {
            flips.push((random_bits(&mut random) % 40_000, bit));
        }
    }
    flips.sort_unstable();
    flips
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nobody_needs_less_than_the_least() {
        for seed in 1..200 {
            let mut flight = Flight::new(seed, vec![]);
            let least = least_fuel(&flight.craft);
            assert_eq!(flight.finish(&[]), Outcome::Landed);
            assert!(least > 100.0 && least < flight.fuel(), "{least} {}", flight.fuel());
        }
    }
}
