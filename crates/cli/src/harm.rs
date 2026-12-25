//! What flipped bits do to a pilot

use crate::Options;
use crate::exam::{Team, all, exam};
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

/// Percent of the landings that succeed, for each pilot. All fly others, or the standard error would leave out how much the landings differ.
fn landed(teams: &[Team], o: &Options, rate: f64) -> Vec<f64> {
    (0..).zip(teams).map(|(i, t)| 100.0 * exam(t, o.flights, o.threads, i * o.flights, rate).landed).collect()
}

/// Bits flip during the flight, at random moments. The longer the weights, the more of them are hit.
pub fn harm(who: &[(&str, Vec<Team>)], o: &Options) {
    let rates = [0.0, 1.0, 2.0, 5.0, 10.0, 20.0, 50.0, 100.0];
    println!("Bits flip at random moments of the first 40 s, so many of 1000. Percent of {} landings that succeed. If there are several", o.flights);
    println!("pilots, each flies landings of its own, and this is the mean and its standard error:");
    println!("{:>6}{}", "bits", rates.iter().map(|r| format!("{r:>12}")).collect::<String>());
    for (name, teams) in who {
        let Some(first) = teams.first() else { continue };
        let line = rates.map(|rate| {
            let landed = landed(teams, o, rate);
            let n = landed.len() as f64;
            let mean = landed.iter().sum::<f64>() / n;
            if landed.len() < 2 {
                return format!("{mean:.1}");
            }
            let spread = landed.iter().map(|l| (l - mean).powi(2)).sum::<f64>() / (n - 1.0);
            format!("{mean:.1} ±{:.1}", (spread / n).sqrt())
        });
        println!("{:6}{}   {name}", first.flight(1).bits(), line.iter().map(|l| format!("{l:>12}")).collect::<String>());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::read;

    #[test]
    fn every_pilot_flies_landings_of_its_own() {
        let o = Options { words: vec![], skip: 0, seeds: 1, lessons: 1, flips: 0.0, thrift: 1.0, threads: 2, flights: 40, out: None };
        let pilot = Team::one(&read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../pilots/8.txt")).expect("a pilot"));
        let both = landed(&[pilot.clone(), pilot.clone()], &o, 20.0);
        let after = |first| 100.0 * exam(&pilot, 40, 2, first, 20.0).landed;
        assert_eq!(both, [after(0), after(40)]);
        assert!(both[0] != both[1], "{both:?}: would look alike anyway");
    }
}
