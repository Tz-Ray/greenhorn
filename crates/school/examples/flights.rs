//! Writes flights with all their random numbers and their gradients, for train/check.py.

use school::flight::Recorder;
use school::pilot::Pilot;
use school::random::Random;

fn main() {
    let mut recorder = Recorder::default();
    for (i, (neurons, height)) in
        [(2, 10.0), (4, 12.0), (8, 30.0), (8, 100.0), (8, 400.0), (8, 1500.0), (16, 1500.0), (3, 60.0)].into_iter().enumerate()
    {
        let mut random = Random::new(100 + i as u64);
        let mut pilot = Pilot::new(neurons, &mut random);
        match i {
            // Pushes more than it weighs, and is still in the air when the time is up
            0 => pilot.weights[7 * neurons] = 0.5,
            // So wild that it asks for more than there is
            2 => pilot.weights.iter_mut().for_each(|w| *w = 4.0 * (*w + 0.1 * random.bell())),
            _ => pilot.weights.iter_mut().for_each(|w| *w += 0.1 * random.bell()),
        }
        let end = recorder.fly(&pilot, height, &mut random);
        let mut slopes = vec![0.0; pilot.weights.len()];
        let loss = recorder.learn(&pilot, &end, height, 1.0, &mut slopes);
        let moments = recorder.moments();
        let wrong: Vec<_> = moments.iter().map(|m| m.wrong).collect();
        let gusts: Vec<_> = moments.iter().map(|m| m.gust).collect();
        println!(
            "{{\"neurons\":{neurons},\"height\":{height:?},\"thrift\":1.0,\"down\":{},\"loss\":{loss:?},\"weights\":{:?},\"begin\":{:?},\"wrong\":{wrong:?},\"gusts\":{gusts:?},\"slopes\":{slopes:?}}}",
            end.down, pilot.weights, moments[0].state
        );
    }
}
