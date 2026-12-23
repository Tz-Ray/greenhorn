//! The craft and the world around it: a lander in a vertical plane above Mars, seen from the side

use crate::fixed::{Fix, cosine, fix, noise, random_bits, sine, times};

pub const GRAVITY: Fix = fix(3.71);
pub const THRUST_LEAST: Fix = fix(1.0);
pub const THRUST_MOST: Fix = fix(9.0);
pub const TURN_MOST: Fix = fix(1.5);

#[derive(Clone, Copy, Debug, Default)]
pub struct Sensors {
    pub tilt: Fix,
    pub rate: Fix,
    pub along: Fix,
    pub up: Fix,
    pub x: Fix,
    pub height: Fix,
    pub place_count: u32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Actuators {
    pub thrust: Fix,
    pub turn: Fix,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Flying,
    Landed,
    Crashed,
    Lost,
}

/// Places and speeds have 32 bits after the point.
#[derive(Clone, Debug)]
pub struct Craft {
    pub x: i64,
    pub y: i64,
    pub vx: i64,
    pub vy: i64,
    pub tilt: i64,
    pub rate: i64,
    pub thrust: Fix,
    pub turn: Fix,
    pub wind: Fix,
    random: u32,
    pub steps: u32,
    pub outcome: Outcome,
}

fn over_step(x: Fix) -> i64 {
    (i64::from(x) * 67109) >> 10
}

pub fn rounded(x: i64) -> Fix {
    (x >> 16) as Fix
}

impl Craft {
    pub fn new(seed: u32) -> Craft {
        let mut random = seed.wrapping_mul(2_654_435_769) ^ 0x5bd1_e995;
        if random == 0 {
            random = 1;
        }
        for _ in 0..8 {
            random_bits(&mut random);
        }
        let mut even = |least: f64, most: f64| {
            let (least, most) = (fix(least), fix(most));
            (i64::from(least) << 16) + i64::from(random_bits(&mut random) >> 16) * i64::from(most - least)
        };
        let (x, y, vx, vy, tilt) = (even(-150.0, 150.0), even(1200.0, 1500.0), even(-15.0, 15.0), even(-65.0, -45.0), even(-0.3, 0.3));
        Craft { x, y, vx, vy, tilt, rate: 0, thrust: 0, turn: 0, wind: 0, random, steps: 0, outcome: Outcome::Flying }
    }

    pub fn step(&mut self, actuators: &Actuators, sensors: &mut Sensors) {
        if self.outcome != Outcome::Flying {
            return;
        }
        self.steps += 1;
        let thrust = actuators.thrust.clamp(THRUST_LEAST, THRUST_MOST);
        let turn = actuators.turn.clamp(-TURN_MOST, TURN_MOST);
        self.thrust += (thrust - self.thrust) / 64;
        self.turn += (turn - self.turn) / 16;
        if self.steps.is_multiple_of(64) {
            self.wind += noise(&mut self.random, fix(0.06)) - self.wind / 32;
        }
        let tilt = rounded(self.tilt);
        let (s, c) = (sine(tilt), cosine(tilt));
        let (ax, ay) = (times(self.thrust, s) + self.wind, times(self.thrust, c));
        self.vx += over_step(ax);
        self.vy += over_step(ay - GRAVITY);
        self.x += over_step(rounded(self.vx));
        self.y += over_step(rounded(self.vy));
        self.rate += over_step(self.turn + self.wind / 8);
        self.tilt += over_step(rounded(self.rate));

        sensors.tilt = tilt + noise(&mut self.random, fix(0.004));
        sensors.rate = rounded(self.rate) + noise(&mut self.random, fix(0.01));
        sensors.along = times(ax, c) - times(ay, s) + noise(&mut self.random, fix(0.05));
        sensors.up = times(ax, s) + times(ay, c) + noise(&mut self.random, fix(0.05));
        if self.steps.is_multiple_of(50) {
            sensors.x = rounded(self.x) + noise(&mut self.random, fix(0.8));
            sensors.height = rounded(self.y) + noise(&mut self.random, fix(0.4));
            sensors.place_count += 1;
        }
        if self.y <= 0 {
            let (vx, vy, x) = (rounded(self.vx), rounded(self.vy), rounded(self.x));
            let good = vx.abs() < fix(1.5) && vy > fix(-3.0) && tilt.abs() < fix(0.2) && x.abs() < fix(20.0);
            self.outcome = if good { Outcome::Landed } else { Outcome::Crashed };
        } else if self.steps > 120_000 || rounded(self.x).abs() > fix(3000.0) || rounded(self.y) > fix(3000.0) {
            self.outcome = Outcome::Lost;
        }
    }
}
