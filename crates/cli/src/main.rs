//! Trains pilots, lets them fly the lander of escapement, and flips bits in their weights.

mod exam;
mod harm;

use exam::exam;
use school::school::School;
use std::path::Path;

const HELP: &str = "greenhorn train NEURONS [--seeds N] [--lessons N] [--flips P] [--thrift T] [--threads N] [--out FILE]
    Trains a pilot for each seed and keeps the one that lands most often. --flips: in every other lesson flight, each bit of the weights
    is flipped with this probability.
greenhorn exam FILE [--flights N]            lets it fly the lander as it is on the kernel, in whole numbers
greenhorn bits FILE [--flights N]            flips each bit of its weights, one after the other
greenhorn harm FILE... [--flights N]         flips more and more bits, and compares pilots. FILE,FILE,FILE is one that votes.";

pub struct Options {
    pub words: Vec<String>,
    pub seeds: u64,
    pub lessons: u64,
    pub flips: f64,
    pub thrift: f64,
    pub threads: u32,
    pub flights: u32,
    pub out: Option<String>,
}

fn options() -> Option<Options> {
    let mut o = Options { words: vec![], seeds: 1, lessons: 1500, flips: 0.0, thrift: 1.0, threads: 4, flights: 2000, out: None };
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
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
    if weights.len() < 10 || weights.len() % 8 != 2 { Err(format!("no pilot has {} weights", weights.len())) } else { Ok(weights) }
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
        let e = exam(&[weights.to_vec()], flights, o.threads, 0x1000_0000, 1000.0 * o.flips);
        // 10 m/s of fuel are worth as much as one landing in 1000.
        e.landed - 1e-4 * e.fuel
    };
    let mut best = (f64::MIN, 0, vec![]);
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
            if i == o.lessons || i % 25 == 0 && ready.is_some() && l.landed > 0.95 {
                let weights = school.pilot.whole();
                if score(&weights, 200) > own.0 - 0.005 {
                    let s = score(&weights, 2000);
                    if s > own.0 {
                        own = (s, i, weights);
                    }
                }
            }
        }
        let e = exam(std::slice::from_ref(&own.2), o.flights, o.threads, 0, 0.0);
        let ready = ready.map_or("never ready".into(), |n| format!("ready after {n} lessons"));
        println!("{neurons} neurons, seed {seed}, {ready}, best after {}: {e}", own.1);
        if own.0 > best.0 {
            best = (own.0, seed, own.2);
        }
    }
    let about = format!("{neurons} neurons, seed {} of {}, {} lessons, flips {}, thrift {}", best.1, o.seeds, o.lessons, o.flips, o.thrift);
    if let Some(out) = &o.out {
        write(out, &format(&best.2, &about)).map_err(|e| format!("{out}: {e}"))?;
    }
    Ok(())
}

fn run() -> Result<(), String> {
    let o = options().ok_or(HELP)?;
    let team = |word: &String| word.split(',').map(read).collect::<Result<Vec<_>, _>>();
    match o.words[0].as_str() {
        "train" => train(&o),
        "exam" => {
            println!("escapement: {}", exam(&[], o.flights, o.threads, 0, 0.0));
            for word in &o.words[1..] {
                println!("{word}: {}", exam(&team(word)?, o.flights, o.threads, 0, 0.0));
            }
            Ok(())
        }
        "bits" => harm::bits(&read(&o.words[1])?, &o),
        "harm" => harm::harm(&o.words[1..].iter().map(|w| Ok((w.as_str(), team(w)?))).collect::<Result<Vec<_>, String>>()?, &o),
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
    }
}
