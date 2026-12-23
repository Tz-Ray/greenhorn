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

    pub fn bits(&self) -> usize {
        8 * self.weights.len()
    }

    pub fn flip(&mut self, bit: usize) {
        self.weights[bit / 8] ^= 1 << (bit % 8);
    }

    pub fn decide(&self, command: &mut Command, state: &State) {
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
        let (inner, outer) = self.weights.split_at(self.neurons * (SENSES + 1));
        let sum = |weights: &[i8], values: &mut dyn Iterator<Item = Fix>| -> Fix {
            weights.iter().zip(values).map(|(w, v)| i32::from(*w) * v).sum::<i32>() / 32
        };
        let mut neurons = [0; 65];
        for (n, w) in neurons.iter_mut().zip(inner.as_chunks::<{ SENSES + 1 }>().0) {
            *n = sum(w, &mut senses.iter().copied()).clamp(-ONE, ONE);
        }
        neurons[self.neurons] = ONE;
        let (up, tilt) = outer.split_at(self.neurons + 1);
        command.thrust = (GRAVITY + 4 * sum(up, &mut neurons.iter().copied())).clamp(THRUST_LEAST, THRUST_MOST);
        command.tilt = (sum(tilt, &mut neurons.iter().copied()) / 2).clamp(fix(-0.45), fix(0.45));
    }
}
