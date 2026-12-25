//! What a pilot has learned, read as two formulas
//!
//! While no neuron is at its limit, a network with one layer is a weighted sum of its senses. That sum can be read, and flown.

use crate::Options;
use crate::exam::{Team, all};
use lander::brain::{ACTS, SENSES};
use lander::craft::{GRAVITY, THRUST_LEAST, THRUST_MOST};
use lander::fixed::fix;
use lander::{Brain, Flight, Outcome, real};

/// For each act, how much of it there is for a unit of each sense: m of place, m/s, root of m, m/s, m above the ground, and always
type Law = [[f64; SENSES + 1]; ACTS];

fn law(brain: &Brain) -> Law {
    const UNIT: [f64; SENSES + 1] = [32.0, 8.0, 8.0, 16.0, 8.0, 1.0];
    const ACT: [f64; ACTS] = [4.0, 0.5];
    let (inner, outer) = brain.weights.split_at(brain.neurons * (SENSES + 1));
    let weight = |w: i8| f64::from(w) / 32.0;
    std::array::from_fn(|a| {
        let own = &outer[a * (brain.neurons + 1)..][..=brain.neurons];
        std::array::from_fn(|s| {
            let sum: f64 = (0..brain.neurons).map(|n| weight(own[n]) * weight(inner[n * (SENSES + 1) + s])).sum();
            ACT[a] * (sum + if s == SENSES { weight(own[brain.neurons]) } else { 0.0 }) / UNIT[s]
        })
    })
}

/// Only what each act is for: how fast to fall for thrust, and where to go for tilt. Everything else is taken for noise.
fn plain(law: &Law) -> Law {
    let [[_, _, root, fall, _, always], [side, drift, ..]] = *law;
    [[0.0, 0.0, root, fall, 0.0, always], [side, drift, 0.0, 0.0, 0.0, 0.0]]
}

fn lands(law: &Law, seed: u32) -> bool {
    // Escapement's guidance decides first, and is overruled before anybody has acted on it.
    let mut flight = Flight::new(seed, vec![]);
    while flight.craft.outcome == Outcome::Flying {
        flight.step();
        if flight.craft.steps.is_multiple_of(40) && flight.state.place_count != 0 {
            let s = &flight.state;
            let height = real(s.y).max(0.0);
            let senses = [real(s.x).clamp(-64.0, 64.0), real(s.vx), height.sqrt(), real(s.vy), height.min(16.0), 1.0];
            let [thrust, tilt] = law.map(|l| fix(l.iter().zip(senses).map(|(l, s)| l * s).sum::<f64>().clamp(-100.0, 100.0)));
            flight.command.thrust = (GRAVITY + thrust).clamp(THRUST_LEAST, THRUST_MOST);
            flight.command.tilt = tilt.clamp(fix(-0.45), fix(0.45));
        }
    }
    flight.craft.outcome == Outcome::Landed
}

/// Share of the decisions in which no neuron is at its limit, in the last `height` metres
fn free(brain: &Brain, o: &Options, height: f64) -> f64 {
    let counts = all(o.flights, o.threads, |i| {
        let mut flight = Flight::new(1 + i, vec![brain.clone()]);
        let (mut free, mut decisions) = (0, 0);
        while flight.craft.outcome == Outcome::Flying {
            flight.step();
            if flight.craft.steps.is_multiple_of(40) && flight.state.place_count != 0 && real(flight.state.y) < height {
                decisions += 1;
                free += u32::from(brain.neurons(&flight.state)[..brain.neurons].iter().all(|n| n.abs() < fix(1.0)));
            }
        }
        (free, decisions)
    });
    let (free, decisions) = counts.iter().fold((0, 0), |(a, b), (c, d)| (a + c, b + d));
    f64::from(free) / f64::from(decisions.max(1))
}

pub fn print(name: &str, team: &Team, o: &Options) {
    let brain = Brain::new(team.brains[0].clone());
    let all_of_it = law(&brain);
    let share = |law: &Law| 100.0 * all(o.flights, o.threads, |i| lands(law, 1 + i)).iter().filter(|l| **l).count() as f64 / f64::from(o.flights);
    println!("{name}: {} neurons. While none of them is at its limit:", brain.neurons);
    println!("{:16}{:>10}{:>10}{:>10}{:>10}{:>10}{:>10}", "", "side", "drift", "√height", "fall", "ground", "always");
    for (act, l) in ["thrust − weight", "tilt"].iter().zip(&all_of_it) {
        println!("  {act:14}{}", l.iter().map(|v| format!("{v:10.4}")).collect::<String>());
    }
    let [[_, _, root, fall, ..], [side, drift, ..]] = all_of_it;
    println!("  It wants to fall at {:.2} √height, and, within 64 m, to drift so fast that home is always {:.1} s away.", root / fall, drift / side);
    println!(
        "  No neuron is at its limit in {:.0} % of all decisions, and in {:.0} % of those below 100 m.",
        100.0 * free(&brain, o, f64::MAX),
        100.0 * free(&brain, o, 100.0)
    );
    println!(
        "  Flown as formulas, {:.1} % land; and with only √height, fall and always for thrust, side and drift for tilt, {:.1} %.",
        share(&all_of_it),
        share(&plain(&all_of_it))
    );
}
