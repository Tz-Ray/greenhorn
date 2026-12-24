/** Weights of 8 bits each. There are 6 for each neuron, then for each of the 2 acts one per neuron and one more. */
export type Weights = Int8Array<ArrayBuffer>;

export const neuronsOf = (weights: ArrayLike<number>): number => (weights.length - 2) / 8;

/** Reads a file of pilots/: whole numbers, and lines of remarks that begin with #. */
export function read(text: string): Weights {
    const lines = text.split('\n').filter((l) => !l.startsWith('#'));
    const weights = Int8Array.from(lines.join(' ').trim().split(/\s+/), Number);
    if (weights.length < 10 || !Number.isInteger(neuronsOf(weights))) throw new Error(`no pilot has ${weights.length} weights`);
    return weights;
}

/** Where in the table a weight is shown: a row for each neuron, with what it senses and what it does; the last row has what is done without any. */
export function place(weight: number, neurons: number): { row: number; column: number } {
    if (weight < 6 * neurons) return { row: Math.floor(weight / 6), column: weight % 6 };
    const rest = weight - 6 * neurons;
    return { row: rest % (neurons + 1), column: 6 + Math.floor(rest / (neurons + 1)) };
}

/** The weight at a place of the table, or -1 */
export function weightAt(row: number, column: number, neurons: number): number {
    if (row < 0 || row > neurons || column < 0 || column > 7) return -1;
    if (column < 6) return row < neurons ? 6 * row + column : -1;
    return 6 * neurons + (column - 6) * (neurons + 1) + row;
}

export const flipped = (value: number, bit: number): number => ((value ^ (1 << bit)) << 24) >> 24;

/** What a pilot does while none of its neurons is at its limit: then it is a weighted sum of what it senses. */
export interface Law {
    /** It wants to fall at so many times the root of the height, in m/s. */
    fall: number;
    /** How much more it pushes for each m/s too fast, in m/s² */
    push: number;
    /** Degrees it leans back for each metre to the side, and for each m/s of drift */
    side: number;
    drift: number;
    /** What it adds always, without any reason: thrust in m/s², and degrees to the right */
    more: number;
    lean: number;
}

export function law(weights: Weights): Law {
    const n = neuronsOf(weights);
    /** How much of a sense gets to an act, over all neurons. Acts: 0 thrust, 1 tilt */
    const path = (sense: number, act: number): number => {
        let sum = 0;
        for (let i = 0; i < n; i++) sum += weights[6 * i + sense]! * weights[6 * n + act * (n + 1) + i]!;
        return sum / 1024;
    };
    const always = (act: number): number => path(5, act) + weights[6 * n + act * (n + 1) + n]! / 32;
    const degrees = 180 / Math.PI;
    const push = (-4 * path(3, 0)) / 16;
    return {
        fall: (-4 * path(2, 0)) / 8 / push,
        push,
        side: ((-0.5 * path(0, 1)) / 32) * degrees,
        drift: ((-0.5 * path(1, 1)) / 8) * degrees,
        more: 4 * always(0),
        lean: 0.5 * always(1) * degrees,
    };
}

/** The bits in which two pilots differ */
export function difference(a: Weights, b: Weights): number[] {
    const bits = [];
    for (let i = 0; i < a.length; i++) {
        for (let bit = 0; bit < 8; bit++) if ((((a[i]! ^ b[i]!) >> bit) & 1) === 1) bits.push(8 * i + bit);
    }
    return bits;
}
