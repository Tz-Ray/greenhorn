//! The network in whole numbers, as in `c/brain.c`

use crate::control::{Command, State};
use crate::craft::{GRAVITY, THRUST_LEAST, THRUST_MOST};
use crate::fixed::{Fix, fix, root};

pub const SENSES: usize = 5;
pub const ACTS: usize = 2;
const ONE: Fix = fix(1.0);

/// Weights in 32nds: for each neuron one for each sense and what it does without any, then for each act one for each neuron and its own
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Brain {
    pub neurons: usize,
    pub weights: Vec<i8>,
}

impl Brain {
    pub fn new(weights: Vec<i8>) -> Brain {
        let neurons = (weights.len() - ACTS) / (SENSES + 1 + ACTS);
        assert_eq!(weights.len(), neurons * (SENSES + 1) + ACTS * (neurons + 1), "no network has so many weights");
        Brain { neurons, weights }
    }

    pub fn flipped(mut self, bit: usize) -> Brain {
        self.flip(bit);
        self
    }

    pub fn bits(&self) -> usize {
        8 * self.weights.len()
    }

    pub fn flip(&mut self, bit: usize) {
        self.weights[bit / 8] ^= 1 << (bit % 8);
    }

    /// The upper bits of each weight as most of the copies have them, and the others as the first one has them
    pub fn majority(copies: &[Brain], top: u8) -> Brain {
        let bit = |i: usize, bit: u8| {
            let asked = if bit + top >= 8 { copies } else { &copies[..1] };
            asked.iter().filter(|c| c.weights[i] >> bit & 1 == 1).count() * 2 > asked.len()
        };
        let weight = |i: usize| (0..8).map(|b| u8::from(bit(i, b)) << b).sum::<u8>() as i8;
        Brain::new((0..copies[0].weights.len()).map(weight).collect())
    }

    /// What each neuron says to this, and a one after the last of them
    pub fn neurons(&self, state: &State) -> [Fix; 65] {
        let height = state.y.clamp(0, fix(4000.0));
        let fast = fix(256.0);
        let senses = [
            state.x.clamp(fix(-64.0), fix(64.0)) / 32,
            state.vx.clamp(-fast, fast) / 8,
            root(height) / 8,
            state.vy.clamp(-fast, fast) / 16,
            height.clamp(0, fix(16.0)) / 8,
            ONE,
        ];
        let mut neurons = [0; 65];
        for (n, w) in neurons.iter_mut().zip(self.weights[..self.neurons * (SENSES + 1)].as_chunks::<{ SENSES + 1 }>().0) {
            *n = sum(w, &senses).clamp(-ONE, ONE);
        }
        neurons[self.neurons] = ONE;
        neurons
    }

    pub fn decide(&self, command: &mut Command, state: &State) {
        let neurons = self.neurons(state);
        let (up, tilt) = self.weights[self.neurons * (SENSES + 1)..].split_at(self.neurons + 1);
        command.thrust = (GRAVITY + 4 * sum(up, &neurons)).clamp(THRUST_LEAST, THRUST_MOST);
        command.tilt = (sum(tilt, &neurons) / 2).clamp(fix(-0.45), fix(0.45));
    }
}

fn sum(weights: &[i8], values: &[Fix]) -> Fix {
    weights.iter().zip(values).map(|(w, v)| i32::from(*w) * v).sum::<i32>() / 32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn most_copies_are_right() {
        let good = Brain::new((0..66).map(|i| (i * 53 % 256) as u8 as i8).collect());
        let mut copies = vec![good.clone(); 3];
        for bit in 0..good.bits() {
            copies[bit % 3].flip(bit);
        }
        assert_eq!(Brain::majority(&copies, 8), good);
        copies[0].flip(1);
        assert_ne!(Brain::majority(&copies, 8), good);
        // With copies of the upper three bits only
        let mut copies = vec![good.clone(); 3];
        copies[0].flip(8 * 7 + 5);
        copies[1].flip(8 * 9 + 7);
        copies[2].flip(8 * 9 + 4);
        assert_eq!(Brain::majority(&copies, 3), good);
        copies[0].flip(4);
        assert_eq!(Brain::majority(&copies, 3), copies[0].clone().flipped(8 * 7 + 5));
    }
}
