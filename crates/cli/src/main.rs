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
    let weights: Result<Vec<i8>, _> = text.lines().filter(|l| !l.starts_with('#')).flat_map(str::split_whitespace).map(str::parse).collect();
    weights.map_err(|e| format!("{path}: {e}"))
}

fn write(path: &str, neurons: usize, weights: &[i8], about: &str) -> std::io::Result<()> {
    let (inner, outer) = weights.split_at(neurons * 6);
    let line = |w: &[i8]| w.iter().map(|w| format!("{w:4}")).collect::<String>() + "\n";
    let rows: String = inner.chunks(6).chain(outer.chunks(neurons + 1)).map(line).collect();
    if let Some(folder) = Path::new(path).parent() {
        std::fs::create_dir_all(folder)?;
    }
    std::fs::write(path, format!("# {about}\n{rows}"))
}

fn train(o: &Options) -> Result<(), String> {
    let neurons: usize = o.words[1].parse().map_err(|_| HELP)?;
    if !(1..=64).contains(&neurons) {
        return Err("a pilot has 1 to 64 neurons".into());
    }
    let mut best: Option<(f64, u64, Vec<i8>)> = None;
    for seed in 1..=o.seeds {
        let mut school = School::new(neurons, seed);
        (school.flips, school.thrift) = (o.flips, o.thrift);
        let mut ready = None;
        for i in 0..o.lessons {
            let l = school.lesson(o.threads as usize);
            if ready.is_none() && l.height >= 1500.0 && l.landed > 0.95 {
                ready = Some(i);
            }
        }
        let weights = school.pilot.whole();
        let e = exam(&[weights.clone()], o.flights, o.threads, 0x1000_0000);
        println!("{neurons} neurons, seed {seed}, {}: {e}", ready.map_or("never ready".into(), |n| format!("ready after {n} lessons")));
        // Of two that land as often, the thriftier one
        let score = e.landed - e.fuel * 1e-5;
        if best.as_ref().is_none_or(|b| score > b.0) {
            best = Some((score, seed, weights));
        }
    }
    let (_, seed, weights) = best.ok_or("nobody was trained")?;
    let about = format!("{neurons} neurons, seed {seed} of {}, {} lessons, flips {}, thrift {}", o.seeds, o.lessons, o.flips, o.thrift);
    if let Some(out) = &o.out {
        write(out, neurons, &weights, &about).map_err(|e| format!("{out}: {e}"))?;
    }
    Ok(())
}

fn run() -> Result<(), String> {
    let o = options().ok_or(HELP)?;
    let team = |word: &String| word.split(',').map(read).collect::<Result<Vec<_>, _>>();
    match o.words[0].as_str() {
        "train" => train(&o),
        "exam" => {
            println!("escapement: {}", exam(&[], o.flights, o.threads, 0));
            for word in &o.words[1..] {
                println!("{word}: {}", exam(&team(word)?, o.flights, o.threads, 0));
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
