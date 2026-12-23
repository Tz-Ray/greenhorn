"""The lander of crates/school/src/craft.rs once more, in PyTorch, which finds out by itself how the end of a flight depends on everything before."""

import math

import torch

GRAVITY, STEP, PARTS = 3.71, 0.04, 2
WRONG = torch.tensor([0.3, 0.15, 0.15, 0.1], dtype=torch.float64)


def step(s, thrust, tilt, gust):
    x, y, vx, vy, angle, rate, push, wind = s.unbind()
    dt = STEP / PARTS
    lag, keep = 1 - math.exp(-dt / 0.064), math.exp(-STEP / 2.048)
    wind = keep * wind + 0.242 * math.sqrt(1 - keep * keep) * gust
    for _ in range(PARTS):
        push = push + lag * (thrust - push)
        turn = torch.clamp(6 * (tilt - angle) - 4 * rate, -1.5, 1.5)
        rate = rate + dt * (turn + wind / 8)
        angle = angle + dt * rate
        vx = vx + dt * (push * torch.sin(angle) + wind)
        vy = vy + dt * (push * torch.cos(angle) - GRAVITY)
        x, y = x + dt * vx, y + dt * vy
    return torch.stack([x, y, vx, vy, angle, rate, push, wind])


def held(x, least, most):
    """Held between limits. Beyond them the slope is taken to be a tenth."""
    inside = x.clamp(least, most)
    return inside + 0.1 * (x - inside) - (0.1 * (x - inside)).detach()


def act(weights, neurons, seen):
    x, y, vx, vy = seen
    height = y.clamp(min=0)
    one = torch.ones((), dtype=torch.float64)
    senses = torch.stack([x.clamp(-64, 64) / 32, vx / 8, torch.sqrt(height + 0.01) / 8, vy / 16, height.clamp(max=16) / 8, one])
    inner = weights[: 6 * neurons].reshape(neurons, 6)
    outer = weights[6 * neurons :].reshape(2, neurons + 1)
    up, tilt = outer @ torch.cat([(inner @ senses).clamp(-1, 1), one[None]])
    return held(GRAVITY + 4 * up, 1, 9), held(0.5 * tilt, -0.45, 0.45)


def loss(end, fuel, down, height, thrift):
    x, y, vx, vy, tilt = end[:5]
    hard = (vy + 1).clamp(max=0) ** 2 + 2 * vx**2 + 100 * tilt**2 + x**2 / 25
    late = 0 if down else 3 + 5 * y / height
    return torch.log1p(hard) + late + thrift * fuel / (GRAVITY * (8 + 1.6 * math.sqrt(height)))


def fly(weights, neurons, begin, wrong, gusts):
    """`wrong` and `gusts`: the random numbers of each step"""
    s, fuel = begin, 0
    for w, gust in zip(wrong, gusts):
        after = step(s, *act(weights, neurons, s[:4] + WRONG * w), gust)
        if after[1] <= 0:
            part = s[1] / (s[1] - after[1])
            return s + part * (after - s), fuel + part * STEP * after[6], True
        fuel = fuel + STEP * after[6]
        s = after
    return s, fuel, False
