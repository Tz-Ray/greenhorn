# greenhorn

**[Watch one learn to land, in the browser](https://tz-ray.github.io/greenhorn/)**

A neural network of 18 bytes that lands on Mars. Then radiation flips its bits, and the question is how much of a brain has to be right.

It learns from nothing in simulated landings, flies in whole numbers only, and is so small that its page shows every single bit. You can teach
one in the browser, click a bit to flip it, and watch what that does to the landing.

The lander, its engine, wind and sensors come from [escapement](https://github.com/Tz-Ray/escapement/tree/main/demo/lander), a real-time kernel,
where the same C code flies as a task on a RISC-V processor.

## How small can a pilot be?

Eight pilots of each size, each from its own random start, 4,000 landings each. A landing counts if it is slow, upright and within 20 m.

| Pilot | Memory | Landings that succeed | Fuel |
| --- | ---: | ---: | ---: |
| 2 neurons | 18 bytes | 99.96 % | 265 m/s |
| 3 neurons | 26 bytes | 99.93 % | 231 m/s |
| 4 neurons | 34 bytes | 99.95 % | 225 m/s |
| 8 neurons | 66 bytes | 99.83 % | 178 m/s |
| 24 neurons | 194 bytes | 99.97 % | 165 m/s |
| Formulas written by hand | | 100.00 % | 203 m/s |

Fuel counts as the speed it could have given. More neurons do not land more often, but they save fuel. Without wind or drift, and with an engine that
reacts at once, the least that is possible is 146 m/s on average.

The pilots in `pilots/` were picked from these courses, so their scores there are flattering. On 20,000 other landings, the one with 2 neurons
landed every time, the one with 8 neurons 99.99 %, the hardened one with 8 neurons 99.95 %, and the one with 24 neurons 100.00 %.

**What has it learned?** With two neurons one can read it. In 88 of 100 decisions no neuron is at its limit, and then the whole network is one line
for thrust and one for tilt: fall at 1.6 times the root of the height and, within 64 m, drift so fast that home is always about 6 seconds away. That is
how the formulas of an engineer brake, too. It was given the root of the height as a hint, but not what to do with it.

## How much of it has to be right?

During the first 40 seconds, bits in the weights flip at random and stay flipped. In percent, how many landings succeed, as the mean over eight pilots
with 300 landings each (standard errors are 2.7 at most). They have 8 neurons, except in the last two rows. Plain pilots
with 8 neurons have mostly landed after 32 seconds, so about a fifth of their flips comes too late to matter:

| Flips per 1000 bits | Memory | 1 | 5 | 10 | 20 | 50 | 100 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| As it is | 66 bytes | 91 | 64 | 41 | 16 | 2 | 0 |
| Hardened | 66 bytes | 96 | 84 | 67 | 45 | 10 | 1 |
| Three copies that vote on each decision | 198 bytes | 99 | 86 | 62 | 29 | 3 | 0 |
| Three copies that vote on each bit | 198 bytes | 100 | 100 | 98 | 92 | 61 | 14 |
| Three copies of the upper three bits only | 116 bytes | 98 | 91 | 81 | 67 | 32 | 7 |
| Hardened, three copies of the upper three bits | 116 bytes | 100 | 99 | 96 | 91 | 64 | 23 |
| Hardened, three copies that vote on each bit | 198 bytes | 100 | 100 | 99 | 96 | 77 | 30 |
| 2 neurons, as they are | 18 bytes | 96 | 79 | 63 | 40 | 11 | 2 |
| 2 neurons, three copies that vote on each bit | 54 bytes | 100 | 100 | 99 | 95 | 70 | 28 |

- **Hardened** means that 1 % of its bits were flipped in half of its practice flights. It costs no memory and helps at every rate. It costs fuel:
  227 m/s instead of 178.
- **Hardening also helps without any damage.** On 10,000 landings, all eight hardened pilots land 99.94 % or more, while the others vary from
  99.57 to 100.00 %.
- **Let the bits vote, not the pilots.** Three copies that vote on what to do are three brains that are all slightly wrong. Voting on each bit repairs them.
- **The upper bits are what matters.** A hardened pilot with copies of three bits in eight does about as well as a plain one with everything three times,
  in 116 bytes instead of 198.

- **The smallest brain is also a sturdy one.** At the same rate, fewer bits means fewer flips. Without any hardening, 2 neurons take about as much as 8
  hardened ones, and three copies of them do nearly as well as the best row above them, in 54 bytes instead of 198. The price is fuel: 265 m/s.

None of these ways is new. What is new to me is that they add up, in a controller small enough to look at every bit.

In the pilot with 2 neurons, 74 of the 144 bits can be flipped, one at a time, without a single failed landing in 100. The lowest bit of a weight almost
never matters and the highest almost always does. With 8 neurons it is 306 of 528 bits, and 410 in the hardened one (60 landings each).

## Try it

You need Rust 1.88 or newer, and Node 24 or newer for the page.

```sh
cargo run --release -- train 8 --flips 0.01 --out my-pilots    # teach a hardened pilot; about a minute
cargo run --release -- exam pilots/2.txt                       # let one fly 2,000 landings
cargo run --release -- bits pilots/2.txt                       # which bits matter?
cargo run --release -- harm pilots/8.txt 3x:pilots/8.txt       # more and more flips
cargo run --release -- law pilots/2.txt                        # what has it learned?

rustup target add wasm32-unknown-unknown
cd web && npm ci && npm run engine && npm run build            # the page, in web/dist/index.html
```

[docs/method.md](docs/method.md) tells how it learns, what was checked against what, and what to know before believing any of this.

## What is where

| | |
| --- | --- |
| `c/` | the pilot itself, in C, as it flies on the kernel |
| `crates/lander` | the lander in Rust, equal to the one in C to the last bit |
| `crates/school` | practice flights, and the slopes worked out by hand |
| `crates/cli` | the commands above |
| `crates/web`, `web/` | the engine for the browser, and the page |
| `pilots/` | pilots that have learned |
| `train/` | the same slopes with PyTorch, as a check |

MIT licence.
