//! The pilot: a network with one layer of neurons between what it senses and what it does

use crate::craft::{GRAVITY, THRUST};
use crate::random::Random;

pub const SENSES: usize = 5;
pub const ACTS: usize = 2;
/// Most the craft may be asked to tilt, in radians
pub const TILT: f64 = 0.45;
/// Where a value is held at a limit, its slope is taken to be this and not 0, so that it can find its way back.
const LEAK: f64 = 0.1;

/// Weights go to the lander as so many 32nds at most.
pub const MOST: f64 = 127.0;

/// `weights`: for each neuron one for each sense and its bias, then for each act one for each neuron and its bias
#[derive(Clone, Debug)]
pub struct Pilot {
    pub neurons: usize,
    pub weights: Vec<f64>,
}

pub fn size(neurons: usize) -> usize {
    neurons * (SENSES + 1) + ACTS * (neurons + 1)
}

/// Held between two limits, and the slope there
fn held(x: f64, least: f64, most: f64) -> (f64, f64) {
    (x.clamp(least, most), if x > least && x < most { 1.0 } else { LEAK })
}

/// How a neuron answers to the sum of what it gets, and the slope there
fn neuron(x: f64) -> (f64, f64) {
    (x.clamp(-1.0, 1.0), f64::from(u8::from(x.abs() < 1.0)))
}

/// Everything that a decision went through, for going back
#[derive(Clone, Default)]
pub struct Thought {
    senses: [f64; SENSES],
    /// d senses / d what they are made of: x, vx, height, vy, height
    slopes: [f64; SENSES],
    inner: Vec<(f64, f64)>,
    acts: [f64; ACTS],
}

impl Pilot {
    /// Knows nothing and just hovers
    pub fn new(neurons: usize, random: &mut Random) -> Pilot {
        let mut weights = vec![0.0; size(neurons)];
        weights[..neurons * (SENSES + 1)].fill_with(|| 0.5 * random.bell());
        Pilot { neurons, weights }
    }

    /// The weights as the lander gets them: whole 32nds
    pub fn whole(&self) -> Vec<i8> {
        self.weights.iter().map(|w| (w * 32.0).round().clamp(-MOST, MOST) as i8).collect()
    }

    pub fn from_whole(neurons: usize, weights: &[i8]) -> Pilot {
        Pilot { neurons, weights: weights.iter().map(|w| f64::from(*w) / 32.0).collect() }
    }

    /// From x, y, vx and vy to thrust and tilt
    pub fn act(&self, seen: &[f64; 4], thought: &mut Thought) -> (f64, f64) {
        let [x, y, vx, vy] = *seen;
        let height = y.max(0.0);
        let root = (height + 0.01).sqrt();
        thought.senses = [x.clamp(-64.0, 64.0) / 32.0, vx / 8.0, root / 8.0, vy / 16.0, height.min(16.0) / 8.0];
        let above = f64::from(u8::from(y > 0.0));
        thought.slopes = [
            f64::from(u8::from(x.abs() < 64.0)) / 32.0,
            1.0 / 8.0,
            above * 0.5 / (8.0 * root),
            1.0 / 16.0,
            above * f64::from(u8::from(height < 16.0)) / 8.0,
        ];
        let (first, second) = self.weights.split_at(self.neurons * (SENSES + 1));
        thought.inner.clear();
        thought.inner.extend(first.as_chunks::<{ SENSES + 1 }>().0.iter().map(|w| {
            let sum: f64 = w.iter().zip(&thought.senses).map(|(w, s)| w * s).sum::<f64>() + w[SENSES];
            neuron(sum)
        }));
        let sums = second.chunks_exact(self.neurons + 1).map(|w| w.iter().zip(&thought.inner).map(|(w, n)| w * n.0).sum::<f64>() + w[self.neurons]);
        let mut acts = [0.0; ACTS];
        acts.iter_mut().zip(sums).for_each(|(a, s)| *a = s);
        let (up, up_slope) = held(GRAVITY + 4.0 * acts[0], THRUST.0, THRUST.1);
        let (tilt, tilt_slope) = held(0.5 * acts[1], -TILT, TILT);
        thought.acts = [4.0 * up_slope, 0.5 * tilt_slope];
        (up, tilt)
    }

    /// Adds to `slopes` how much something changes with each weight, given how much it does with thrust and tilt. Returns the same for what was seen.
    pub fn back(&self, thought: &Thought, by_thrust: f64, by_tilt: f64, slopes: &mut [f64]) -> [f64; 4] {
        let split = self.neurons * (SENSES + 1);
        let (first, second) = slopes.split_at_mut(split);
        let by_acts = [by_thrust * thought.acts[0], by_tilt * thought.acts[1]];
        let mut by_senses = [0.0; SENSES];
        for (k, by) in by_acts.iter().enumerate() {
            let row = &mut second[k * (self.neurons + 1)..][..self.neurons + 1];
            row.iter_mut().zip(&thought.inner).for_each(|(s, n)| *s += by * n.0);
            row[self.neurons] += by;
        }
        for (n, (_, slope)) in thought.inner.iter().enumerate() {
            let by: f64 = (0..ACTS).map(|k| by_acts[k] * self.weights[split + k * (self.neurons + 1) + n]).sum::<f64>() * slope;
            let at = n * (SENSES + 1);
            for i in 0..SENSES {
                first[at + i] += by * thought.senses[i];
                by_senses[i] += by * self.weights[at + i];
            }
            first[at + SENSES] += by;
        }
        let by: [f64; SENSES] = std::array::from_fn(|i| by_senses[i] * thought.slopes[i]);
        [by[0], by[2] + by[4], by[1], by[3]]
    }
}
