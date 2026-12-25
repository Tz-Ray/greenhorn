//! Trains pilots, lets them fly the lander of escapement, and flips bits in their weights.

mod exam;
mod harm;
mod law;

use exam::{Team, exam};
use lander::Vote;
use school::school::School;
use std::path::Path;

const HELP: &str = "greenhorn train NEURONS [--seeds N] [--lessons N] [--flips P] [--thrift T] [--threads N] [--out FOLDER]
    Trains a pilot for each seed and writes it to FOLDER/SEED.txt. --flips: in half of the flights of a lesson, each bit of the
    weights is flipped with this probability.
greenhorn exam WHO... [--flights N] [--skip N]   lets them fly the lander as it is on the kernel, in whole numbers. --skip: not the
    first N landings, for example because they were used to choose a pilot
greenhorn bits FILE [--flights N]            flips each bit of the weights, one after the other
greenhorn harm WHO... [--flights N]          flips more and more bits, and compares pilots
greenhorn law WHO... [--flights N]           reads what they have learned as two formulas, and flies those

WHO is the file of a pilot, or a folder: then all pilots in it, of which `harm` prints the mean. For `exam` and `harm` there can be
several brains instead of one:
acts:WHO  three copies that vote on each decision
3x:WHO    three copies that vote on each bit
top3:WHO  one, with two more copies of the upper three bits of each weight, which vote";

pub struct Options {
    pub words: Vec<String>,
    pub skip: u32,
    pub seeds: u64,
    pub lessons: u64,
    pub flips: f64,
    pub thrift: f64,
    pub threads: u32,
    pub flights: u32,
    pub out: Option<String>,
}

fn options() -> Option<Options> {
    let mut o = Options { words: vec![], skip: 0, seeds: 1, lessons: 1500, flips: 0.0, thrift: 1.0, threads: 4, flights: 2000, out: None };
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--skip" => o.skip = args.next()?.parse().ok()?,
            "--seeds" => o.seeds = args.next()?.parse().ok()?,
            "--lessons" => o.lessons = args.next()?.parse().ok()?,
            "--flips" => o.flips = args.next()?.parse().ok()?,
            "--thrift" => o.thrift = args.next()?.parse().ok()?,
            "--threads" => o.threads = args.next()?.parse().ok()?,
            "--flights" => o.flights = args.next()?.parse().ok()?,
            "--out" => o.out = Some(args.next()?),
            other if other.starts_with('-') => return None,
            _ => o.words.push(arg),
        }
    }
    (o.words.len() >= 2 && o.threads > 0 && o.flights > 0).then_some(o)
}

/// A file has the weights of a pilot in 32nds, one neuron on each line.
pub fn read(path: &str) -> Result<Vec<i8>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    parse(&text).map_err(|e| format!("{path}: {e}"))
}

fn parse(text: &str) -> Result<Vec<i8>, String> {
    let words = text.lines().filter(|l| !l.starts_with('#')).flat_map(str::split_whitespace);
    let weights = words.map(|w| w.parse().map_err(|e| format!("{w}: {e}"))).collect::<Result<Vec<i8>, _>>()?;
    if !(10..=8 * 64 + 2).contains(&weights.len()) || weights.len() % 8 != 2 {
        Err(format!("no pilot has {} weights", weights.len()))
    } else {
        Ok(weights)
    }
}

fn format(weights: &[i8], about: &str) -> String {
    let neurons = weights.len() / 8;
    let (inner, outer) = weights.split_at(neurons * 6);
    let line = |w: &[i8]| w.iter().map(|w| format!("{w:5}")).collect::<String>() + "\n";
    let rows: String = inner.chunks(6).chain(outer.chunks(neurons + 1)).map(line).collect();
    format!("# {about}\n{rows}")
}

fn write(path: &str, text: &str) -> std::io::Result<()> {
    if let Some(folder) = Path::new(path).parent() {
        std::fs::create_dir_all(folder)?;
    }
    std::fs::write(path, text)
}

fn train(o: &Options) -> Result<(), String> {
    let neurons: usize = o.words[1].parse().map_err(|_| HELP)?;
    if !(1..=64).contains(&neurons) {
        return Err("a pilot has 1 to 64 neurons".into());
    }
    // Landings that choose the best pilot are others than those that `exam` counts.
    let score = |weights: &[i8], flights| {
        let e = exam(&Team::one(weights), flights, o.threads, 0x1000_0000, 1000.0 * o.flips);
        // 10 m/s of fuel are worth as much as one landing in 1000.
        e.landed - 1e-4 * e.fuel
    };
    for seed in 1..=o.seeds {
        let mut school = School::new(neurons, seed);
        (school.flips, school.thrift) = (o.flips, o.thrift);
        let mut ready = None;
        // The last lesson is not always the best.
        let mut own = (f64::MIN, 0, school.pilot.whole());
        for i in 1..=o.lessons {
            let l = school.lesson(o.threads as usize);
            if ready.is_none() && l.height >= 1500.0 && l.landed > 0.95 {
                ready = Some(i);
            }
            if i == o.lessons || i % 50 == 0 && ready.is_some() && l.landed > 0.95 {
                let weights = school.pilot.whole();
                if score(&weights, 100) > own.0 - 0.02 {
                    let s = score(&weights, 500);
                    if s > own.0 {
                        own = (s, i, weights);
                    }
                }
            }
        }
        let e = exam(&Team::one(&own.2), o.flights, o.threads, 0, 0.0);
        let ready = ready.map_or("never ready".into(), |n| format!("ready after {n} lessons"));
        println!("{neurons} neurons, seed {seed}, {ready}, best after {}: {e}", own.1);
        if let Some(out) = &o.out {
            let about = format!("{neurons} neurons, seed {seed}, lesson {} of {}, flips {}, thrift {}", own.1, o.lessons, o.flips, o.thrift);
            write(&format!("{out}/{seed}.txt"), &format(&own.2, &about)).map_err(|e| format!("{out}: {e}"))?;
        }
    }
    Ok(())
}

/// The teams that a word on the command line means, with their names: one for each pilot in a folder
fn teams(word: &str) -> Result<Vec<(String, Team)>, String> {
    let (way, path) = word.split_once(':').unwrap_or(("", word));
    let (copies, vote) = match way.strip_prefix("top").map(str::parse) {
        Some(Ok(top @ 1..=8)) => (3, Vote::Bits(top)),
        None if way == "3x" => (3, Vote::Bits(8)),
        None if way == "acts" => (3, Vote::Acts),
        None if way.is_empty() => (1, Vote::Acts),
        _ => return Err(HELP.into()),
    };
    let mut files = vec![path.to_owned()];
    if Path::new(path).is_dir() {
        let entries = std::fs::read_dir(path).map_err(|e| format!("{path}: {e}"))?;
        files = entries.filter_map(|e| Some(e.ok()?.path().to_str()?.to_owned())).filter(|f| f.ends_with(".txt")).collect();
        files.sort();
    }
    let way = &word[..word.len() - path.len()];
    files.iter().map(|f| Ok((format!("{way}{f}"), Team { brains: vec![read(f)?; copies], vote }))).collect()
}

fn run() -> Result<(), String> {
    let o = options().ok_or(HELP)?;
    match o.words[0].as_str() {
        "train" => train(&o),
        "exam" => {
            println!("escapement: {}", exam(&Team::nobody(), o.flights, o.threads, o.skip, 0.0));
            let least: f64 = (o.skip + 1..=o.skip + o.flights).map(|seed| lander::least_fuel(&Team::nobody().flight(seed).craft)).sum();
            println!("Nobody can do it with less than {:.0} m/s of fuel.", least / f64::from(o.flights));
            for word in &o.words[1..] {
                for (name, team) in teams(word)? {
                    println!("{name}: {}", exam(&team, o.flights, o.threads, o.skip, 0.0));
                }
            }
            Ok(())
        }
        "law" => {
            for word in &o.words[1..] {
                teams(word)?.iter().for_each(|(name, team)| law::print(name, team, &o));
            }
            Ok(())
        }
        "bits" => harm::bits(&read(&o.words[1])?, &o),
        "harm" => {
            let all: Result<Vec<_>, String> =
                o.words[1..].iter().map(|w| Ok((w.as_str(), teams(w)?.into_iter().map(|(_, team)| team).collect()))).collect();
            harm::harm(&all?, &o);
            Ok(())
        }
        _ => Err(HELP.into()),
    }
}

fn main() {
    if let Err(message) = run() {
        eprintln!("{message}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_written_can_be_read() {
        let weights: Vec<i8> = (0..66).map(|i| if i % 3 == 0 { -128 } else { (i * 37 % 256) as u8 as i8 }).collect();
        assert_eq!(parse(&format(&weights, "8 neurons")), Ok(weights));
        assert!(parse("1 2 3").is_err());
        assert!(parse(&"1 ".repeat(8 * 64 + 2)).is_ok());
        assert!(parse(&"1 ".repeat(8 * 65 + 2)).is_err());
    }
}
