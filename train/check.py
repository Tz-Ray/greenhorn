"""Compares the gradients that crates/school works out by hand with those that PyTorch finds: cargo run --example flights | python check.py"""

import json
import sys

import torch

import craft

worst, ends = 0.0, []
for line in sys.stdin:
    f = json.loads(line)
    weights = torch.tensor(f["weights"], dtype=torch.float64, requires_grad=True)
    numbers = {k: torch.tensor(f[k], dtype=torch.float64) for k in ("begin", "wrong", "gusts", "slopes")}
    end, fuel, down = craft.fly(weights, f["neurons"], numbers["begin"], numbers["wrong"], numbers["gusts"])
    loss = craft.loss(end, fuel, down, f["height"], f["thrift"])
    loss.backward()
    away = ((weights.grad - numbers["slopes"]).norm() / weights.grad.norm()).item()
    assert down == f["down"] and abs(loss.item() - f["loss"]) < 1e-9 * (1 + abs(f["loss"])), (loss.item(), f["loss"])
    assert away <= 1e-7, away  # not a number is not close either
    worst = max(worst, away)
    ends.append(down)
    print(f"from {f['height']:6.0f} m, {len(f['gusts']):4} steps, {'down' if down else 'not down'}: loss {loss.item():.9f}, gradients differ by {away:.1e}")
print(f"{len(ends)} flights, at most {worst:.1e} apart")
assert True in ends and False in ends, "some have to come down, and some to run out of time"
