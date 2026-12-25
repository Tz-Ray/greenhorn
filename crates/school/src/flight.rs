//! A flight from the beginning to the ground, how bad its end was, and what each weight had to do with it

use crate::craft::{GRAVITY, PUSH, Path, STEP, State, World, Y, begin, landed};
use crate::pilot::{Pilot, Thought};
use crate::random::Random;

/// How many seconds a flight from this height should not take. It ends somewhere between one and two times that. If it were always the same, a pilot
/// could learn to be on its way down at a gentle 1 m/s just when the time is up, and one did.
pub fn patience(height: f64) -> f64 {
    8.0 + 1.6 * height.sqrt()
}

/// How a flight ended
#[derive(Clone, Copy, Debug, Default)]
pub struct End {
    pub state: State,
    /// Seconds, and metres a second of change in speed that the fuel would have been good for
    pub time: f64,
    pub fuel: f64,
    pub down: bool,
}

impl End {
    pub fn landed(&self) -> bool {
        self.down && landed(&self.state)
    }

    /// The loss, how it changes with the state at the end, and with the fuel
    pub fn loss(&self, height: f64, thrift: f64) -> (f64, State, f64) {
        let [x, y, vx, vy, tilt, ..] = self.state;
        let fast = (vy + 1.0).min(0.0);
        let hard = fast * fast + 2.0 * vx * vx + 100.0 * tilt * tilt + x * x / 25.0;
        let by = 1.0 / (1.0 + hard);
        // Who hangs in the air when the time is up pays for each metre, so hovering does not pay.
        let (late, by_y) = if self.down { (0.0, 0.0) } else { (3.0 + 5.0 * y / height, 5.0 / height) };
        let slope = [by * x * 0.08, by_y, by * 4.0 * vx, by * 2.0 * fast, by * 200.0 * tilt, 0.0, 0.0, 0.0];
        // Hovering for as long as is reasonable takes this much fuel.
        let thrift = thrift / (GRAVITY * patience(height));
        (hard.ln_1p() + late + thrift * self.fuel, slope, thrift)
    }
}

/// How wrong the estimate of place and speed is that the pilot gets
const WRONG: [f64; 4] = [0.3, 0.15, 0.15, 0.1];

#[derive(Clone)]
pub struct Moment {
    pub state: State,
    thought: Thought,
    acts: (f64, f64),
    path: Path,
    pub gust: f64,
    /// How wrong the pilot's idea of place and speed was, for comparing with another program
    pub wrong: [f64; 4],
}

/// One flight after the other, with memory that is used again
#[derive(Default)]
pub struct Recorder {
    world: World,
    moments: Vec<Moment>,
    used: usize,
}

impl Recorder {
    /// The steps of the last flight
    pub fn moments(&self) -> &[Moment] {
        &self.moments[..self.used]
    }

    /// Flies one landing. All that is random follows from `random`.
    pub fn fly(&mut self, pilot: &Pilot, height: f64, random: &mut Random) -> End {
        let mut state = begin(height, random);
        let mut wrong = [0.0; 4];
        let mut end = End::default();
        self.used = 0;
        for _ in 0..(patience(height) * random.even(1.0, 2.0) / STEP) as usize {
            for w in &mut wrong {
                *w = 0.9 * *w + 0.436 * random.bell();
            }
            if self.used == self.moments.len() {
                self.moments.push(Moment { state, thought: Thought::default(), acts: (0.0, 0.0), path: Path::default(), gust: 0.0, wrong });
            }
            let m = &mut self.moments[self.used];
            self.used += 1;
            let seen = std::array::from_fn(|i| state[i] + WRONG[i] * wrong[i]);
            m.state = state;
            m.wrong = wrong;
            m.acts = pilot.act(&seen, &mut m.thought);
            m.gust = random.bell();
            let after = self.world.step(&state, m.acts.0, m.acts.1, m.gust, &mut m.path);
            if after[Y] <= 0.0 {
                let part = state[Y] / (state[Y] - after[Y]);
                end.state = std::array::from_fn(|i| state[i] + part * (after[i] - state[i]));
                end.time += part * STEP;
                end.fuel += part * STEP * after[PUSH];
                end.down = true;
                return end;
            }
            end.time += STEP;
            end.fuel += STEP * after[PUSH];
            state = after;
        }
        end.state = state;
        end
    }

    /// Goes back through the last flight and adds to `slopes` what each weight had to do with the loss.
    pub fn learn(&self, pilot: &Pilot, end: &End, height: f64, thrift: f64, slopes: &mut [f64]) -> f64 {
        let (loss, by_end, by_fuel) = end.loss(height, thrift);
        let mut by = by_end;
        let mut last = end.down;
        for m in self.moments[..self.used].iter().rev() {
            let mut before = [0.0; 8];
            if last {
                // The end lies between two steps, where the height was 0.
                let after = self.world.step(&m.state, m.acts.0, m.acts.1, m.gust, &mut Path::default());
                let fall = m.state[Y] - after[Y];
                let part = m.state[Y] / fall;
                let mut by_part = by_fuel * STEP * after[PUSH];
                for i in 0..8 {
                    by_part += by_end[i] * (after[i] - m.state[i]);
                    before[i] = (1.0 - part) * by_end[i];
                    by[i] = part * by_end[i];
                }
                by[PUSH] += by_fuel * part * STEP;
                before[Y] -= by_part * after[Y] / (fall * fall);
                by[Y] += by_part * m.state[Y] / (fall * fall);
                last = false;
            } else {
                by[PUSH] += by_fuel * STEP;
            }
            let (by_state, by_thrust, by_tilt) = self.world.back(&m.path, m.acts.0, m.acts.1, &by);
            let by_seen = pilot.back(&m.thought, by_thrust, by_tilt, slopes);
            by = std::array::from_fn(|i| by_state[i] + before[i] + if i < 4 { by_seen[i] } else { 0.0 });
        }
        loss
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn learning_is_the_slope_of_the_loss() {
        let mut random = Random::new(3);
        let mut pilot = Pilot::new(6, &mut random);
        // Small enough that nothing gets to a limit, where the slope is not the true one
        pilot.weights.iter_mut().for_each(|w| *w = 0.05 * random.bell());
        let mut recorder = Recorder::default();
        for seed in 0..6 {
            // Every other pilot pushes more than it weighs, and is still in the air when the time is up.
            let late = seed % 2 == 1;
            pilot.weights[7 * 6] = if late { 0.5 } else { 0.0 };
            let mut fly = |pilot: &Pilot| {
                let end = recorder.fly(pilot, 12.0, &mut Random::new(seed));
                let mut slopes = vec![0.0; pilot.weights.len()];
                (recorder.learn(pilot, &end, 12.0, 0.3, &mut slopes), slopes, end)
            };
            let (loss, slopes, end) = fly(&pilot);
            println!("{loss} {end:?}");
            assert_eq!(end.down, !late);
            for i in 0..slopes.len() {
                let mut moved = |by: f64| {
                    let mut p = pilot.clone();
                    p.weights[i] += by;
                    fly(&p).0
                };
                let slope = (moved(1e-6) - moved(-1e-6)) / 2e-6;
                assert!((slope - slopes[i]).abs() < 1e-4 * (1.0 + slope.abs()), "seed {seed}, weight {i}: {slope} {}", slopes[i]);
            }
        }
    }
}
