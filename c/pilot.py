#!/usr/bin/env python3
"""Turns a pilot into C: pilot.py ../pilots/8.txt >pilot.c"""

import sys
from pathlib import Path

lines = Path(sys.argv[1]).read_text().splitlines()
rows = [[int(w) for w in line.split()] for line in lines if not line.startswith("#")]
neurons = len(rows) - 2
if any(len(r) != 6 for r in rows[:neurons]) or any(len(r) != neurons + 1 for r in rows[neurons:]):
    sys.exit("this is not a pilot")


def table(rows):
    return "\n".join("        {" + ", ".join(str(w) for w in r) + "}," for r in rows)


print(f"""/* {lines[0].removeprefix("# ")}. Made by c/pilot.py of https://github.com/Tz-Ray/greenhorn. */
#include "brain.h"

_Static_assert(NEURONS == {neurons}, "brain.h is for another size");

const struct brain learned = {{
    .inner = {{
{table(rows[:neurons])}
    }},
    .outer = {{
{table(rows[neurons:])}
    }},
}};""")
