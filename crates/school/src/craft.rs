//! The lander of [escapement](https://github.com/Tz-Ray/escapement/blob/main/demo/lander/craft.c), once more in floating point, and backwards.
//!
//! There the world moves on once a millisecond. Here it does so every 40 ms, which is how often the pilot decides. [`back`] tells how the end of a
//! flight depends on everything before.

use crate::random::Random;

pub const GRAVITY: f64 = 3.71;
pub const THRUST: (f64, f64) = (1.0, 9.0);
pub const TURN: f64 = 1.5;
/// Seconds between two decisions
pub const STEP: f64 = 0.04;
/// The attitude needs shorter steps.
const PARTS: usize = 2;
const DT: f64 = STEP / PARTS as f64;

/// x, y, vx, vy, tilt, how fast that changes, thrust, wind
pub type State = [f64; 8];
pub const Y: usize = 1;
pub const PUSH: usize = 6;

/// The share of a change that the engine makes in one part of a step, and how much of the wind is left after a step
fn lags() -> (f64, f64) {
    (1.0 - (-DT / 0.064_f64).exp(), (-STEP / 2.048_f64).exp())
}

/// All that a step goes through, for going back: the state before each part, and the sine and the cosine of the tilt after it
#[derive(Clone, Default)]
pub struct Path([(State, f64, f64); PARTS]);

/// What stays the same during a flight
#[derive(Clone, Copy)]
pub struct World {
    lag: f64,
    keep: f64,
    gust: f64,
}

impl Default for World {
    fn default() -> World {
        let (lag, keep) = lags();
        // Twice the wind of the lander itself, which has a standard deviation of 0.121 m/s²: `noise` there gives half of what it is asked for.
        World { lag, keep, gust: 0.242 * (1.0 - keep * keep).sqrt() }
    }
}

/// Begins at up to `height` metres, as fast as one is there on the way down from 1200 to 1500 m
pub fn begin(height: f64, random: &mut Random) -> State {
    let share = (height / 1500.0).sqrt();
    let y = height * random.even(0.8, 1.0);
    let vy = -share * random.even(45.0, 65.0);
    [share * random.even(-150.0, 150.0), y, share * random.even(-15.0, 15.0), vy, random.even(-0.3, 0.3), 0.0, 0.0, 0.0]
}

impl World {
    /// `thrust` and `tilt` are what the pilot asks for, and `gust` is a random number. The attitude control is that of escapement.
    pub fn step(&self, s: &State, thrust: f64, tilt: f64, gust: f64, path: &mut Path) -> State {
        let mut s = *s;
        s[7] = self.keep * s[7] + self.gust * gust;
        for part in &mut path.0 {
            s = self.part(&s, thrust, tilt, part);
        }
        s
    }

    fn part(&self, s: &State, thrust: f64, tilt: f64, path: &mut (State, f64, f64)) -> State {
        let [x, y, vx, vy, angle, rate, push, wind] = *s;
        let push = push + self.lag * (thrust - push);
        let turn = (6.0 * (tilt - angle) - 4.0 * rate).clamp(-TURN, TURN);
        let rate = rate + DT * (turn + wind / 8.0);
        let angle = angle + DT * rate;
        let (sin, cos) = angle.sin_cos();
        *path = (*s, sin, cos);
        let vx = vx + DT * (push * sin + wind);
        let vy = vy + DT * (push * cos - GRAVITY);
        [x + DT * vx, y + DT * vy, vx, vy, angle, rate, push, wind]
    }

    /// `after`: how much something changes if the state after the step changes. Returns the same for the state before, for the thrust and the tilt.
    pub fn back(&self, path: &Path, thrust: f64, tilt: f64, after: &State) -> (State, f64, f64) {
        let (mut b, mut by_thrust, mut by_tilt) = (*after, 0.0, 0.0);
        for (before, sin, cos) in path.0.iter().rev() {
            let push = before[6] + self.lag * (thrust - before[6]);
            b[3] += DT * b[1];
            b[2] += DT * b[0];
            b[6] += DT * (sin * b[2] + cos * b[3]);
            b[4] += DT * push * (cos * b[2] - sin * b[3]);
            b[7] += DT * b[2];
            b[5] += DT * b[4];
            b[7] += DT / 8.0 * b[5];
            if (6.0 * (tilt - before[4]) - 4.0 * before[5]).abs() < TURN {
                let turn = DT * b[5];
                by_tilt += 6.0 * turn;
                b[4] -= 6.0 * turn;
                b[5] -= 4.0 * turn;
            }
            by_thrust += self.lag * b[6];
            b[6] *= 1.0 - self.lag;
        }
        b[7] *= self.keep;
        (b, by_thrust, by_tilt)
    }
}

/// Whether escapement would call this a landing
pub fn landed(s: &State) -> bool {
    s[0].abs() < 20.0 && s[2].abs() < 1.5 && s[3] > -3.0 && s[4].abs() < 0.2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backwards_is_the_slope_of_forwards() {
        let (world, mut random) = (World::default(), Random::new(5));
        for _ in 0..500 {
            let mut s = begin(100.0, &mut random);
            (s[5], s[6], s[7]) = (random.even(-0.2, 0.2), random.even(1.0, 9.0), random.even(-0.5, 0.5));
            let (thrust, tilt, gust) = (random.even(1.0, 9.0), random.even(-0.1, 0.1), random.bell());
            let weights: State = std::array::from_fn(|_| random.bell());
            let value = |s: &State, thrust: f64, tilt: f64| -> f64 {
                world.step(s, thrust, tilt, gust, &mut Path::default()).iter().zip(&weights).map(|(a, w)| a * w).sum()
            };
            let mut path = Path::default();
            world.step(&s, thrust, tilt, gust, &mut path);
            let (by_state, by_thrust, by_tilt) = world.back(&path, thrust, tilt, &weights);
            let h = 1e-6;
            for i in 0..8 {
                let moved = |by: f64| {
                    let mut s = s;
                    s[i] += by;
                    value(&s, thrust, tilt)
                };
                let slope = (moved(h) - moved(-h)) / (2.0 * h);
                assert!((slope - by_state[i]).abs() < 1e-5 * (1.0 + slope.abs()), "{i}: {slope} {}", by_state[i]);
            }
            let slope = (value(&s, thrust + h, tilt) - value(&s, thrust - h, tilt)) / (2.0 * h);
            assert!((slope - by_thrust).abs() < 1e-6);
            let slope = (value(&s, thrust, tilt + h) - value(&s, thrust, tilt - h)) / (2.0 * h);
            assert!((slope - by_tilt).abs() < 1e-6);
        }
    }
}
