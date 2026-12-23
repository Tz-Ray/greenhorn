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

/** The bits in which two pilots differ */
export function difference(a: Weights, b: Weights): number[] {
    const bits = [];
    for (let i = 0; i < a.length; i++) {
        for (let bit = 0; bit < 8; bit++) if ((((a[i]! ^ b[i]!) >> bit) & 1) === 1) bits.push(8 * i + bit);
    }
    return bits;
}
