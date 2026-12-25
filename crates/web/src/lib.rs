//! Teaches and flies pilots for a web page. Each question is a list of numbers, and so is each answer.

use lander::{Brain, Flight, Outcome, real};
use school::flight::End;
use school::school::{Plan, School, Sum, practise};

/// What lasts from one question to the next
#[derive(Default)]
pub struct Desk {
    school: Option<School>,
    flight: Option<Flight>,
}

/// Numbers for each end of a flight in an answer to `PRACTISE`
const END: usize = 8;

fn whole(numbers: &[f64]) -> Vec<i8> {
    numbers.iter().map(|n| *n as i8).collect()
}

/// `members` brains, one after the other
fn team(members: usize, numbers: &[f64]) -> Vec<Brain> {
    let weights = whole(numbers);
    let size = weights.len().checked_div(members).unwrap_or(1).max(1);
    weights.chunks_exact(size).map(|w| Brain::new(w.to_vec())).collect()
}

impl Desk {
    /// Enrols a pilot that knows nothing: neurons, seed, and how likely each bit is flipped in every other flight
    pub fn enrol(&mut self, ask: &[f64]) -> Vec<f64> {
        let mut school = School::new(ask[0] as usize, ask[1] as u64);
        school.flips = ask[2];
        self.school = Some(school);
        vec![]
    }

    /// What the next lesson is: neurons, height, thrift, flips, seed, weights
    pub fn plan(&self) -> Vec<f64> {
        let Some(school) = &self.school else { return vec![] };
        let p = school.plan();
        let mut plan = vec![p.neurons as f64, p.height, p.thrift, p.flips, p.seed as f64];
        plan.extend(p.weights.iter().map(|w| f64::from(*w)));
        plan
    }

    /// Flies a part of a lesson: from, to, for how many flights the way is wanted, and the plan. Returns what `conclude` needs, and then those ways:
    /// whether it landed, how many places, and x and y of each.
    pub fn practise(ask: &[f64]) -> Vec<f64> {
        let (from, to, ways, plan) = (ask[0] as usize, ask[1] as usize, ask[2] as usize, &ask[3..]);
        let plan =
            Plan { neurons: plan[0] as usize, height: plan[1], thrift: plan[2], flips: plan[3], seed: plan[4] as u64, weights: whole(&plan[5..]) };
        let mut shown = Vec::new();
        let sum = practise(&plan, from..to, &mut |i, end, moments| {
            // Those that begin highest and had no bit flipped
            if i % 4 == 0 && (i - from) / 4 < ways {
                let places = moments.iter().step_by(6).map(|m| &m.state).chain([&end.state]);
                shown.extend([f64::from(u8::from(end.landed())), places.clone().count() as f64]);
                shown.extend(places.flat_map(|s| [s[0], s[1]]));
            }
        });
        let mut answer = vec![sum.ends.len() as f64, sum.loss];
        answer.extend(&sum.slopes);
        for e in &sum.ends {
            answer.extend(&e.state[..5]);
            answer.extend([e.time, e.fuel, f64::from(u8::from(e.down))]);
        }
        answer.extend(shown);
        answer
    }

    /// Learns from the answers to `practise`, each after its length. Returns the number of the lesson, the height, the loss, and of those that
    /// began highest the share that landed, fuel and time.
    pub fn conclude(&mut self, mut ask: &[f64]) -> Vec<f64> {
        let Some(school) = &mut self.school else { return vec![] };
        let size = school.pilot.weights.len();
        let mut sums = Vec::new();
        while let [length, rest @ ..] = ask {
            let (part, next) = rest.split_at(*length as usize);
            let (count, ends) = (part[0] as usize, &part[2 + size..]);
            let ends = ends.as_chunks::<END>().0.iter().take(count).map(|e| {
                let mut end = End { time: e[5], fuel: e[6], down: e[7] > 0.5, ..End::default() };
                end.state[..5].copy_from_slice(&e[..5]);
                end
            });
            sums.push(Sum { loss: part[1], slopes: part[2..2 + size].to_vec(), ends: ends.collect() });
            ask = next;
        }
        let l = school.conclude(&sums);
        vec![school.lessons as f64, l.height, l.loss, l.landed, l.fuel, l.time]
    }

    /// Begins a landing on the lander itself: seed, how many brains, their weights
    pub fn launch(&mut self, ask: &[f64]) -> Vec<f64> {
        self.flight = Some(Flight::new(ask[0] as u32, team(ask[1] as usize, &ask[2..])));
        self.fly(&[0.0])
    }

    /// Goes on for some milliseconds, after flipping bits: milliseconds, bits. Returns the outcome, the time, x, y, vx, vy, tilt, thrust, wind and
    /// fuel.
    pub fn fly(&mut self, ask: &[f64]) -> Vec<f64> {
        let Some(flight) = &mut self.flight else { return vec![] };
        for bit in &ask[1..] {
            // The page counts the bits of a weight from the lowest, and `flip` from the highest.
            flight.flip(*bit as usize ^ 7);
        }
        for _ in 0..ask[0] as usize {
            flight.step();
        }
        let (c, far) = (&flight.craft, |x: i64| x as f64 / 4_294_967_296.0);
        vec![
            f64::from(c.outcome as u8),
            f64::from(c.steps) / 1000.0,
            far(c.x),
            far(c.y),
            far(c.vx),
            far(c.vy),
            far(c.tilt),
            real(c.thrust),
            real(c.wind),
            flight.fuel(),
        ]
    }

    /// Lets a team fly landings on the lander itself: the first seed, how many, flips in 1000 bits during the first 40 seconds, how many brains, their
    /// weights. Returns how many landed, and the sums of their fuel, time and speed at the end.
    pub fn exam(ask: &[f64]) -> Vec<f64> {
        let (first, count, rate, members, weights) = (ask[0] as u32, ask[1] as u32, ask[2], ask[3] as usize, &ask[4..]);
        let mut sums = vec![0.0; 4];
        for seed in first..first + count {
            let mut flight = Flight::new(seed, team(members, weights));
            let flips = lander::storm(seed, 8 * weights.len(), rate);
            if flight.finish(&flips) == Outcome::Landed {
                let c = &flight.craft;
                let numbers = [1.0, flight.fuel(), f64::from(c.steps) / 1000.0, -real((c.vy >> 16) as i32)];
                sums.iter_mut().zip(numbers).for_each(|(a, b)| *a += b);
            }
        }
        sums
    }

    pub fn answer(&mut self, what: u32, ask: &[f64]) -> Vec<f64> {
        match what {
            0 => self.enrol(ask),
            1 => self.plan(),
            2 => Desk::practise(ask),
            3 => self.conclude(ask),
            4 => self.launch(ask),
            5 => self.fly(ask),
            6 => Desk::exam(ask),
            _ => vec![],
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod page {
    use super::*;
    use std::cell::RefCell;

    thread_local! {
        static DESK: RefCell<(Desk, Vec<f64>, Vec<f64>)> = RefCell::default();
    }

    /// Where the page may write a question of so many numbers
    #[unsafe(no_mangle)]
    extern "C" fn room(length: usize) -> *mut f64 {
        DESK.with_borrow_mut(|(_, ask, _)| {
            ask.clear();
            ask.resize(length, 0.0);
            ask.as_mut_ptr()
        })
    }

    /// Answers the question that was written there. Returns how many numbers the answer has.
    #[unsafe(no_mangle)]
    extern "C" fn ask(what: u32) -> usize {
        DESK.with_borrow_mut(|(desk, ask, answer)| {
            *answer = desk.answer(what, ask);
            answer.len()
        })
    }

    #[unsafe(no_mangle)]
    extern "C" fn answer() -> *const f64 {
        DESK.with_borrow(|(_, _, answer)| answer.as_ptr())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn learns_as_at_home_and_flies() {
        let mut desk = Desk::default();
        desk.answer(0, &[4.0, 2.0, 0.01]);
        let mut school = School::new(4, 2);
        school.flips = 0.01;
        for _ in 0..30 {
            let plan = desk.answer(1, &[]);
            let mut parts = Vec::new();
            for (from, to) in [(0.0, 100.0), (100.0, 256.0)] {
                let mut ask = vec![from, to, 3.0];
                ask.extend(&plan);
                let part = desk.answer(2, &ask);
                parts.push(part.len() as f64);
                parts.extend(part);
            }
            let lesson = desk.answer(3, &parts);
            let home = school.lesson(1);
            assert!((lesson[2] - home.loss).abs() < 1e-9 && lesson[3] == home.landed && lesson[1] == home.height);
        }
        assert_eq!(desk.school.as_ref().map(|s| s.pilot.whole()), Some(school.pilot.whole()));
        let weights: Vec<f64> = school.pilot.whole().iter().map(|w| f64::from(*w)).collect();
        let mut ask = vec![7.0, 1.0];
        ask.extend(&weights);
        desk.answer(4, &ask);
        while desk.answer(5, &[100.0])[0] == 0.0 {}
        let outcome = desk.answer(5, &[1.0])[0];
        let mut ask = vec![7.0, 1.0, 0.0, 1.0];
        ask.extend(&weights);
        assert_eq!(desk.answer(6, &ask)[0] == 1.0, outcome == 1.0);
        let old = desk.answer(6, &[1.0, 20.0, 0.0, 0.0]);
        assert!(old[0] == 20.0 && old[1] > 3000.0 && old[1] < 5000.0, "{old:?}");
    }
}
