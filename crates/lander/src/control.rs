//! How escapement flies the lander

use crate::craft::{Actuators, GRAVITY, Sensors, THRUST_LEAST, THRUST_MOST, TURN_MOST};
use crate::fixed::{Fix, cosine, fix, root, sine, times};

/// Where the craft is thought to be
#[derive(Clone, Copy, Debug, Default)]
pub struct State {
    pub x: Fix,
    pub y: Fix,
    pub vx: Fix,
    pub vy: Fix,
    pub place_count: u32,
    pub time: u32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Command {
    pub thrust: Fix,
    pub tilt: Fix,
}

fn falling(height: Fix) -> Fix {
    root(times((height - fix(2.0)).clamp(0, fix(4000.0)), fix(3.2))).clamp(0, fix(70.0)) + fix(1.0)
}

pub fn estimate(state: &mut State, sensors: &Sensors, now: u32) {
    let passed = now.wrapping_sub(state.time).min(200_000);
    let dt = ((u64::from(passed) * 4295) >> 16) as Fix;
    if state.place_count == 0 {
        if sensors.place_count != 0 {
            *state = State { x: sensors.x, y: sensors.height, vx: 0, vy: -falling(sensors.height), place_count: sensors.place_count, time: now };
        }
        return;
    }
    state.time = now;
    let (s, c) = (sine(sensors.tilt), cosine(sensors.tilt));
    state.vx += times(times(sensors.along, c) + times(sensors.up, s), dt);
    state.vy += times(times(sensors.up, c) - times(sensors.along, s) - GRAVITY, dt);
    state.x += times(state.vx, dt);
    state.y += times(state.vy, dt);
    if sensors.place_count != state.place_count {
        state.place_count = sensors.place_count;
        let (dx, dy) = (sensors.x - state.x, sensors.height - state.y);
        state.x += times(dx, fix(0.15));
        state.y += times(dy, fix(0.15));
        state.vx += times(dx, fix(0.25));
        state.vy += times(dy, fix(0.25));
    }
}

pub fn guide(command: &mut Command, state: &State) {
    let (height, speed) = ((state.y - fix(2.0)).clamp(0, fix(4000.0)), falling(state.y));
    let up = GRAVITY + if speed > fix(2.0) { fix(1.6) } else { 0 } + times(-speed - state.vy, fix(0.8));
    let far = (height / 3).clamp(fix(8.0), fix(90.0));
    let sideways = times(-state.x.clamp(-far, far), fix(0.12)) - times(state.vx, fix(0.65));
    let most = if height > fix(30.0) {
        fix(0.45)
    } else if height > fix(8.0) {
        fix(0.25)
    } else {
        fix(0.12)
    };
    command.tilt = times(sideways, fix(0.2)).clamp(-most, most);
    let up = up.clamp(THRUST_LEAST, THRUST_MOST);
    command.thrust = (up + times(up, times(command.tilt, command.tilt)) / 2).clamp(THRUST_LEAST, THRUST_MOST);
}

pub fn steer(actuators: &mut Actuators, command: &Command, sensors: &Sensors) {
    actuators.thrust = command.thrust.clamp(THRUST_LEAST, THRUST_MOST);
    let wrong = command.tilt.clamp(fix(-0.5), fix(0.5)) - sensors.tilt;
    actuators.turn = (times(wrong, fix(6.0)) - times(sensors.rate, fix(4.0))).clamp(-TURN_MOST, TURN_MOST);
}
