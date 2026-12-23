//! Lessons: many flights, then one small change of all weights

use crate::flight::{End, Moment, Recorder};
use crate::pilot::{MOST as HEAVIEST, Pilot};
use crate::random::Random;

pub struct Lesson {
    pub height: f64,
    pub loss: f64,
    pub landed: f64,
    pub fuel: f64,
    pub time: f64,
}

/// Adam, and a height that grows as the pilot gets better
pub struct School {
    pub pilot: Pilot,
    pub height: f64,
    pub thrift: f64,
    pub rate: f64,
    pub flights: usize,
    /// In every other flight, each bit of the weights is flipped with this probability.
    pub flips: f64,
    pub lessons: u64,
    seed: u64,
    mean: Vec<f64>,
    square: Vec<f64>,
}

/// Where the first lessons begin, in metres
pub const LOW: f64 = 10.0;

/// No flight counts more than this.
const MOST: f64 = 1.0;

/// What some flights have in common
#[derive(Clone, Default)]
pub struct Sum {
    pub ends: Vec<End>,
    pub loss: f64,
    pub slopes: Vec<f64>,
}

/// What all flights of a lesson have in common
#[derive(Clone)]
pub struct Plan {
    pub neurons: usize,
    pub weights: Vec<i8>,
    pub height: f64,
    pub thrift: f64,
    pub flips: f64,
    pub seed: u64,
}

/// Flies some of the landings of a lesson and learns from them. The weights are whole numbers in flight. That is ignored when it comes to how
/// they should change, or nobody could learn: a small change of a whole number is none.
/// `watch` gets each flight: its number, its end and all of its moments.
pub fn practise(plan: &Plan, flights: std::ops::Range<usize>, watch: &mut dyn FnMut(usize, &End, &[Moment])) -> Sum {
    let mut recorder = Recorder::default();
    let size = plan.weights.len();
    let mut sum = Sum { slopes: vec![0.0; size], ..Sum::default() };
    let mut slopes = vec![0.0; size];
    let healthy = Pilot::from_whole(plan.neurons, &plan.weights);
    for i in flights {
        let mut random = Random::new(plan.seed.wrapping_mul(1_000_003).wrapping_add(i as u64));
        // Every other flight begins lower, so that nothing is forgotten.
        let from = if i % 2 == 0 { plan.height } else { random.even(LOW.ln(), plan.height.ln()).exp() };
        let hurt = (plan.flips > 0.0 && i % 4 >= 2).then(|| {
            let mut weights = plan.weights.clone();
            for w in &mut weights {
                (0..8).filter(|_| random.even(0.0, 1.0) < plan.flips).for_each(|bit| *w ^= 1 << bit);
            }
            Pilot::from_whole(plan.neurons, &weights)
        });
        let pilot = hurt.as_ref().unwrap_or(&healthy);
        let end = recorder.fly(pilot, from, &mut random);
        slopes.fill(0.0);
        sum.loss += recorder.learn(pilot, &end, from, plan.thrift, &mut slopes);
        // A few wild flights shall not drown the others.
        let size = slopes.iter().map(|s| s * s).sum::<f64>().sqrt();
        if size.is_finite() {
            let part = 1.0 / size.max(MOST);
            sum.slopes.iter_mut().zip(&slopes).for_each(|(a, b)| *a += part * b);
        }
        watch(i, &end, recorder.moments());
        sum.ends.push(end);
    }
    sum
}

impl School {
    pub fn new(neurons: usize, seed: u64) -> School {
        let pilot = Pilot::new(neurons, &mut Random::new(seed));
        let none = vec![0.0; pilot.weights.len()];
        School { pilot, height: LOW, thrift: 1.0, rate: 0.01, flights: 256, flips: 0.0, lessons: 0, seed, mean: none.clone(), square: none }
    }

    pub fn lesson(&mut self, threads: usize) -> Lesson {
        let plan = self.plan();
        let share = |t: usize| t * self.flights / threads..(t + 1) * self.flights / threads;
        let sums: Vec<Sum> = if threads == 1 {
            vec![practise(&plan, share(0), &mut |_, _, _| ())]
        } else {
            std::thread::scope(|s| {
                let plan = &plan;
                let all: Vec<_> = (0..threads).map(|t| s.spawn(move || practise(plan, share(t), &mut |_, _, _| ()))).collect();
                all.into_iter().map(|t| t.join().expect("a flight failed")).collect()
            })
        };
        self.conclude(&sums)
    }

    pub fn plan(&self) -> Plan {
        let seed = self.seed.wrapping_mul(7919).wrapping_add(self.lessons);
        Plan { neurons: self.pilot.neurons, weights: self.pilot.whole(), height: self.height, thrift: self.thrift, flips: self.flips, seed }
    }

    /// Learns from all flights of a lesson, in the order of the flights.
    pub fn conclude(&mut self, sums: &[Sum]) -> Lesson {
        let height = self.height;
        let n = self.flights as f64;
        let mut slopes = vec![0.0; self.pilot.weights.len()];
        sums.iter().for_each(|s| slopes.iter_mut().zip(&s.slopes).for_each(|(a, b)| *a += b / n));
        self.change(&slopes);
        // How it went, among those that began highest and had no bit flipped
        let highest: Vec<&End> = sums.iter().flat_map(|s| &s.ends).step_by(4).collect();
        let mean = |f: fn(&End) -> f64| highest.iter().map(|e| f(e)).sum::<f64>() / highest.len() as f64;
        let lesson = Lesson {
            height,
            loss: sums.iter().map(|s| s.loss).sum::<f64>() / n,
            landed: mean(|e| f64::from(u8::from(e.landed()))),
            fuel: mean(|e| e.fuel),
            time: mean(|e| e.time),
        };
        self.lessons += 1;
        // Harder when it goes well, and easier again when it does not
        if lesson.landed > 0.8 {
            self.height = (self.height * 1.1).min(1500.0);
        } else if lesson.landed < 0.4 {
            self.height = (self.height * 0.95).max(LOW);
        }
        lesson
    }

    fn change(&mut self, slopes: &[f64]) {
        let size = slopes.iter().map(|s| s * s).sum::<f64>().sqrt();
        if !size.is_finite() {
            return;
        }
        let part = 1.0 / size.max(1.0);
        let rate = self.rate / (1.0 + self.lessons as f64 / 500.0);
        let n = (self.lessons + 1) as i32;
        let (fix_mean, fix_square) = (1.0 - 0.9_f64.powi(n), 1.0 - 0.999_f64.powi(n));
        for (i, s) in slopes.iter().enumerate() {
            let s = s * part;
            self.mean[i] = 0.9 * self.mean[i] + 0.1 * s;
            self.square[i] = 0.999 * self.square[i] + 0.001 * s * s;
            let w = &mut self.pilot.weights[i];
            *w -= rate * (self.mean[i] / fix_mean) / ((self.square[i] / fix_square).sqrt() + 1e-8);
            *w = w.clamp(-HEAVIEST / 32.0, HEAVIEST / 32.0);
        }
    }
}
