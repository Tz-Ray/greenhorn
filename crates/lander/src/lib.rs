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
use fixed::Fix;

/// A craft with its computer
#[derive(Clone, Debug)]
pub struct Flight {
    pub craft: Craft,
    /// Who decides. Nobody: escapement's own guidance. Several: for each act, what the one in the middle wants.
    pub team: Vec<Brain>,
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
            sensors: Sensors::default(),
            actuators: Actuators::default(),
            state: State::default(),
            command: Command { thrust: craft::GRAVITY, tilt: 0 },
            fuel: 0,
        }
    }

    /// One millisecond
    pub fn step(&mut self) {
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
            match &self.team[..] {
                [] => guide(&mut self.command, &self.state),
                [brain] => brain.decide(&mut self.command, &self.state),
                team => {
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

    /// To the end. `flips`: at which millisecond which bit flips, in this order. The bits of the second pilot follow those of the first.
    pub fn finish(&mut self, flips: &[(u32, usize)]) -> Outcome {
        let mut next = flips.iter().peekable();
        while self.craft.outcome == Outcome::Flying {
            while let Some((_, bit)) = next.next_if(|(at, _)| *at <= self.craft.steps) {
                let mut bit = *bit;
                for brain in &mut self.team {
                    if bit < brain.bits() {
                        brain.flip(bit);
                        break;
                    }
                    bit -= brain.bits();
                }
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

/// From whole numbers with 16 bits after the point
pub fn real(x: Fix) -> f64 {
    f64::from(x) / 65536.0
}
