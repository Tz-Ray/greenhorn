# How a pilot learns, and how it is tested

## The task

The lander is the one of [escapement](https://github.com/Tz-Ray/escapement/tree/main/demo/lander): it begins 1,200 to 1,500 m above Mars, up
to 150 m to the side, falling at 45 to 65 m/s and drifting at up to 15 m/s. There are gusts of wind, noisy sensors and an engine that reacts
with a delay. It has landed if it touches the ground within 20 m of the middle, at less than 3 m/s down and 1.5 m/s sideways, and upright to
0.2 radians, within two minutes.

Escapement estimates place and speed, and a fast loop keeps the attitude that is asked for. In between, 25 times a second, somebody has to
decide on **thrust and tilt**. There that is `guide()`, a handful of formulas. Here it is a network.

## The pilot

One layer of neurons between five senses and two acts:

| Sense | Scaled as |
|---|---|
| how far to the side | x / 32, held to ±64 m |
| drift | vx / 8 |
| root of the height | √h / 8 |
| speed of falling | vy / 16 |
| how near the ground is | h / 8, held to 16 m |

A neuron adds up its weighted senses and holds the sum between −1 and 1. That is all the arithmetic there is: multiply, add, clamp.
The weights are whole numbers of 8 bits, counted in 32nds, so a pilot of N neurons is 8N + 2 bytes.
[c/brain.c](../c/brain.c) is all of it, about 30 lines.

The root of the height is a hint. Braking evenly, a craft may be as fast as the root of the height it has left. Without this sense the
pilot would have to bend that curve together from straight pieces.

## Learning

No rewards, no trial and error: the physics are a formula, so one can work out how the end of a flight depends on every weight.

1. **Fly** a landing in a simulation with 40 ms steps, and keep every moment.
2. **Judge** the end: speed, tilt and distance at touchdown; the height left if the time is up; and a little for fuel.
3. **Go back** through the flight from the last step to the first and add up what each weight had to do with it. The backward steps in
   [craft.rs](../crates/school/src/craft.rs), [pilot.rs](../crates/school/src/pilot.rs) and [flight.rs](../crates/school/src/flight.rs)
   are worked out by hand.
4. After 256 flights, change all weights a little (Adam).

Four things turned out to be necessary, each because a pilot did something clever or silly without it:

- **Begin low.** From 1,500 m nobody lands by accident, and a crash at 200 m/s teaches little. Lessons begin 10 m up, and go higher once
  most landings succeed. Half of the flights still begin lower, or the last metres are forgotten.
- **Do not say when the time is up.** With a fixed limit, a pilot learned to hang in the air and to be on its way down at a gentle 1 m/s
  just when the flight ended. So the limit is random.
- **Fly with whole numbers from the start.** The weights are rounded for every flight, and only the changes are added up in fractions.
- **Keep the best moment of the course,** not the last. Every 50 lessons a pilot flies the real thing, and the best one is kept. Some
  pilots that could land lost it again for a while.

## Learning with a damaged head

With `--flips 0.01`, half of the flights of a lesson are flown by a copy of the pilot in which each bit is flipped with a probability of 1 %. It
learns from those flights too, as if the damaged weights were its own. That this makes networks sturdier is
[known](https://arxiv.org/abs/2104.08323), for much larger ones that recognise pictures.

## What is checked, and against what

| Claim | Checked by |
|---|---|
| The gradients are right | finite differences (`cargo test`), and [PyTorch](../train/check.py), which works them out by itself: at most 5 · 10⁻¹⁵ apart, over whole flights of up to 559 steps, one of which runs out of time |
| The lander here is escapement's | [a test](../crates/lander/tests/same_as_c.rs) flies 1,050 landings in Rust and with escapement's own C, 450 of them with nonsense brains and 450 with pilots that miss by a little, and compares the last bit of place, speed and tilt |
| A pilot can land | landings on that lander, in whole numbers, not on the simulation it learned in; none of them was used to choose the pilot |
| It can on a kernel | the same C as a task in QEMU, see [escapement](https://github.com/Tz-Ray/escapement/tree/main/demo/lander) |

## What to know before believing this

- **The physics are simple:** a rigid craft in a vertical plane over flat ground, without air resistance.
- **The senses are good.** The estimator is escapement's, and it never fails here.
- **Nothing here is a proof.** 20,000 landings without a failure say that failures are rare, not that there are none. Even for the pilot with 2
  neurons, whose rule can be written down, I could not prove that it always lands: with the worst errors its sensors allow, it could lean far too much.
- **Radiation only hits the weights** in the tables of the README. On the kernel it hits everything a task has in memory.
- **The rates are absurd.** Ordinary memory flown at 10 km altitude had
  [4.8 · 10⁻⁸ flips a day for each bit](https://www.osti.gov/biblio/6535585). For the 528 bits of a pilot with 8 neurons that would be one
  flip in a hundred years. The question is not whether this happens, but how much of a small network has to be right.
