import { fit } from './canvas.ts';
import { difference, flipped, neuronsOf, place, weightAt, type Weights } from './pilot.ts';

const GAP = 8;
const SENSES = ['how far to the side it is', 'how fast it drifts sideways', 'the root of its height', 'how fast it falls', 'how near the ground is'];
const ACTS = ['the thrust', 'the tilt'];
const NONE = [42, 35, 32];
const ALL = [255, 122, 61];

export interface Weak {
    /** How many of `of` landings fail with each bit flipped; -1 where that is not known */
    failed: Int16Array;
    of: number;
}

/** The map of weak spots in words. `hurt`: other bits were flipped before. */
export function summary({ failed, of }: Weak, hurt: boolean): string {
    const number = (n: number): string => n.toLocaleString('en');
    const known = failed.filter((f) => f >= 0);
    const [harmless, tried] = [known.filter((f) => f === 0).length, known.length < failed.length ? ' tried so far' : ''];
    return `The brighter a bit, the more landings fail if ${hurt ? 'it flips too' : 'only it flips'}. ${number(harmless)} of ${number(known.length)}${tried} leave all ${of} landings safe.`;
}

/** All bits of a brain as a table one can click on */
export class Bits {
    private weights: Weights = new Int8Array(0);
    private healthy: Weights = new Int8Array(0);
    private weak: Weak | undefined;
    /** Whether a click flips a bit */
    private open = true;
    private at = -1;
    private readonly canvas: HTMLCanvasElement;
    private readonly about: HTMLElement;

    constructor(canvas: HTMLCanvasElement, about: HTMLElement, flip: (bit: number) => void) {
        this.canvas = canvas;
        this.about = about;
        canvas.addEventListener('pointermove', (e) => this.point(this.find(e.offsetX, e.offsetY)));
        canvas.addEventListener('pointerleave', () => this.point(-1));
        canvas.addEventListener('click', (e) => {
            const bit = this.find(e.offsetX, e.offsetY);
            if (bit < 0) return;
            flip(bit);
            this.point(bit);
        });
        canvas.addEventListener('keydown', (e) => {
            const move = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }[e.key];
            if (move) this.point(this.at < 0 ? 7 : this.beside(move[0]!, move[1]!));
            else if ((e.key === ' ' || e.key === 'Enter') && this.at >= 0) {
                flip(this.at);
                this.point(this.at);
            } else return;
            e.preventDefault();
        });
        new ResizeObserver(() => this.draw()).observe(canvas);
    }

    show(weights: Weights, healthy: Weights, open: boolean, weak?: Weak): void {
        this.weights = weights;
        this.healthy = healthy;
        this.open = open;
        this.weak = weak;
        this.canvas.ariaDisabled = String(!open);
        if (this.at >= 8 * weights.length) this.at = -1;
        const rows = neuronsOf(weights) + 1;
        this.canvas.style.height = `${rows * this.row(rows) + 6}px`;
        this.draw();
        this.say();
    }

    private row(rows: number): number {
        return rows > 17 ? 13 : rows > 9 ? 16 : 20;
    }

    private cell(): number {
        return (this.canvas.clientWidth - 7 * GAP) / 64;
    }

    /** Left and top of a bit. The one that is worth most is on the left. */
    private corner(bit: number): [number, number] {
        const neurons = neuronsOf(this.weights);
        const { row, column } = place(Math.floor(bit / 8), neurons);
        return [column * (8 * this.cell() + GAP) + (7 - (bit % 8)) * this.cell(), row * this.row(neurons + 1) + (row === neurons ? 6 : 0)];
    }

    private find(x: number, y: number): number {
        const neurons = neuronsOf(this.weights);
        const wide = 8 * this.cell() + GAP;
        const column = Math.floor(x / wide);
        const inside = Math.min(7, Math.floor((x - column * wide) / this.cell()));
        const high = this.row(neurons + 1);
        const weight = weightAt(y >= neurons * high ? neurons : Math.floor(y / high), column, neurons);
        return weight < 0 ? -1 : 8 * weight + 7 - inside;
    }

    private beside(dx: number, dy: number): number {
        const neurons = neuronsOf(this.weights);
        const { row, column } = place(Math.floor(this.at / 8), neurons);
        const along = column * 8 + 7 - (this.at % 8) + dx;
        const weight = weightAt(row + dy, Math.floor(along / 8), neurons);
        return weight < 0 ? this.at : 8 * weight + 7 - (along % 8);
    }

    private point(bit: number): void {
        if (bit === this.at) return;
        this.at = bit;
        this.draw();
        this.say();
    }

    /** Screen readers read this out whenever it changes, but not while a pilot learns or the bits are still being tried. */
    private say(): void {
        const text = this.words();
        this.about.ariaBusy = String(!this.open || (this.at < 0 && this.weak !== undefined && this.weak.failed.includes(-1)));
        if (this.about.textContent !== text) this.about.textContent = text;
    }

    private words(): string {
        const { at, weights, weak } = this;
        if (at < 0) {
            if (weak) return summary(weak, difference(weights, this.healthy).length > 0);
            return `One row for each neuron: what it listens to, and what it does. Each square is a bit in memory.${this.open ? ' Click one to flip it.' : ''}`;
        }
        const [weight, bit] = [Math.floor(at / 8), at % 8];
        const neurons = neuronsOf(weights);
        const { row, column } = place(weight, neurons);
        const [now, then] = [weights[weight]!, flipped(weights[weight]!, bit)];
        const what =
            column === 5
                ? `What neuron ${row + 1} gets without any input`
                : column < 6
                ? `How much neuron ${row + 1} listens to ${SENSES[column]}`
                : row < neurons
                  ? `How much neuron ${row + 1} changes ${ACTS[column - 6]}`
                  : `What ${ACTS[column - 6]} is without any neuron`;
        const harm = weak && weak.failed[at]! >= 0 ? ` Then ${weak.failed[at]} of ${weak.of} landings fail.` : '';
        return `${what}: ${(now / 32).toFixed(2)}. Flipping this bit makes it ${(then / 32).toFixed(2)}.${harm}`;
    }

    private draw(): void {
        if (this.weights.length === 0 || this.canvas.clientWidth === 0) return;
        const { ink } = fit(this.canvas);
        const { weights, healthy, weak, at } = this;
        const [w, h] = [this.cell(), this.row(neuronsOf(weights) + 1)];
        for (let i = 0; i < 8 * weights.length; i++) {
            const [x, y] = this.corner(i);
            const [weight, bit] = [i >> 3, i & 7];
            const set = ((weights[weight]! >> bit) & 1) === 1;
            const hit = ((weights[weight]! ^ healthy[weight]!) >> bit) & 1;
            if (weak) {
                const failed = weak.failed[i]!;
                const part = failed < 0 ? 0 : Math.sqrt(failed / weak.of);
                ink.fillStyle = `rgb(${NONE.map((c, k) => Math.round(c + (ALL[k]! - c) * part)).join(' ')})`;
            } else ink.fillStyle = hit ? (set ? '#ffc83d' : '#8a6a1c') : set ? '#cfc4b8' : '#3a302b';
            ink.fillRect(x + 0.5, y + 0.5, w - 1, h - 2);
        }
        if (at >= 0) {
            const [x, y] = this.corner(at);
            ink.strokeStyle = '#fff';
            ink.lineWidth = 2;
            ink.strokeRect(x, y, w, h - 1);
        }
    }
}
