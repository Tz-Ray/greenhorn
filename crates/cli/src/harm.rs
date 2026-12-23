//! What flipped bits do to a pilot

use crate::Options;
use crate::exam::all;
use lander::fixed::random_bits;
use lander::{Brain, Flight, Outcome};

/// Flips each bit before the flight, one after the other, and prints how many of the landings fail.
pub fn bits(weights: &[i8], o: &Options) -> Result<(), String> {
    let count = 8 * weights.len() as u32;
    let failed = all(count, o.threads, |bit| {
        let mut brain = Brain::new(weights.to_vec());
        brain.flip(bit as usize);
        (1..=o.flights).filter(|seed| Flight::new(*seed, vec![brain.clone()]).finish(&[]) != Outcome::Landed).count()
    });
    println!("weight  value   landings of {} that fail if bit 0 to 7 is flipped", o.flights);
    for (i, row) in failed.chunks(8).enumerate() {
        println!("{i:6} {:6}   {}", weights[i], row.iter().map(|f| format!("{f:6}")).collect::<String>());
    }
    let harmless = failed.iter().filter(|f| **f == 0).count();
    let mean = failed.iter().sum::<usize>() as f64 / f64::from(count) / f64::from(o.flights);
    println!("{harmless} of {count} bits make no landing fail; one random flip makes {:.1} % of them fail", 100.0 * mean);
    Ok(())
}

/// Bits flip during the flight, at random moments. The longer the weights, the more of them are hit.
pub fn harm(teams: &[(&str, Vec<Vec<i8>>)], o: &Options) -> Result<(), String> {
    println!("Bits flip at random moments of the first 40 s. How many of {} landings succeed, for so many flips in 1000 bits:", o.flights);
    let rates = [0.0, 1.0, 2.0, 5.0, 10.0, 20.0, 50.0, 100.0];
    println!("{:>8}{}", "bits", rates.iter().map(|r| format!("{r:8}")).collect::<String>());
    for (name, team) in teams {
        let bits: usize = team.iter().map(|w| 8 * w.len()).sum();
        let landed = rates.map(|rate| {
            let good = all(o.flights, o.threads, |i| {
                let mut random = (i + 1).wrapping_mul(2_654_435_769) | 1;
                (0..4).for_each(|_| _ = random_bits(&mut random));
                let chance = (rate / 1000.0 * 4_294_967_296.0) as u32;
                let mut flips = Vec::new();
                for bit in 0..bits {
                    if random_bits(&mut random) < chance {
                        flips.push((random_bits(&mut random) % 40_000, bit));
                    }
                }
                flips.sort_unstable();
                Flight::new(i + 1, team.iter().cloned().map(Brain::new).collect()).finish(&flips) == Outcome::Landed
            });
            100.0 * good.iter().filter(|g| **g).count() as f64 / f64::from(o.flights)
        });
        println!("{bits:8}{}   {name}", landed.iter().map(|l| format!("{l:7.1}%")).collect::<String>());
    }
    Ok(())
}
