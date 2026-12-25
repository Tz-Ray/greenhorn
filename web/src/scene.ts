import { fit } from './canvas.ts';

export const GOOD = '#35b8a6';
export const BAD = '#f0703a';

/** The craft as `fly` in crates/web tells it */
export interface Craft {
    outcome: number;
    time: number;
    x: number;
    y: number;
    vx: number;
    vy: number;
    tilt: number;
    thrust: number;
    wind: number;
    fuel: number;
}

export interface Way {
    landed: boolean;
    /** x and y, one after the other */
    places: Float64Array;
}

const smooth = (a: number, b: number, t: number): number => a + (b - a) * t;

/** Hills far away: a sum of waves */
const hill = (x: number, k: number): number => Math.sin(x * 0.011 + k) * 0.5 + Math.sin(x * 0.027 + 2 * k) * 0.3 + Math.sin(x * 0.063 + 5 * k) * 0.12;

export class Scene {
    private tall = 1700;
    private middle = 0;
    private readonly canvas: HTMLCanvasElement;
    constructor(canvas: HTMLCanvasElement) {
        this.canvas = canvas;
    }

    /** Looks at the whole sky at once from the next picture on. */
    far(): void {
        this.tall = 1700;
        this.middle = 0;
    }

    /** Sky, hills and ground. `tall`: how many metres the picture is high */
    private world(tall: number, middle: number) {
        const { ink, width, height } = fit(this.canvas);
        const ground = height * 0.88;
        const scale = ground / tall;
        const at = (x: number, y: number): [number, number] => [width / 2 + (x - middle) * scale, ground - y * scale];
        // On Mars the sky is blue where the sun sets.
        const sky = ink.createLinearGradient(0, 0, 0, ground);
        sky.addColorStop(0, '#14100f');
        sky.addColorStop(0.55, '#2b211f');
        sky.addColorStop(1, '#6b5a52');
        ink.fillStyle = sky;
        ink.fillRect(0, 0, width, height);
        const sun = ink.createRadialGradient(width * 0.74, ground - 26, 2, width * 0.74, ground - 26, Math.max(width, height) * 0.5);
        sun.addColorStop(0, '#dcebf2');
        sun.addColorStop(0.02, '#a9cde0');
        sun.addColorStop(0.25, 'rgb(96 136 158 / 45%)');
        sun.addColorStop(1, 'rgb(96 136 158 / 0%)');
        ink.fillStyle = sun;
        ink.fillRect(0, 0, width, ground);
        [
            ['#4a3a35', 34, 0.3, 1],
            ['#3a2a25', 18, 0.6, 2],
        ].forEach(([colour, high, near, k]) => {
            ink.fillStyle = colour as string;
            ink.beginPath();
            ink.moveTo(0, height);
            for (let px = 0; px <= width + 6; px += 6) ink.lineTo(px, ground - (high as number) * (0.7 + hill(px + middle * scale * (near as number), k as number) * 0.6));
            ink.lineTo(width, height);
            ink.fill();
        });
        const soil = ink.createLinearGradient(0, ground, 0, height);
        soil.addColorStop(0, '#8a4629');
        soil.addColorStop(1, '#4a2618');
        ink.fillStyle = soil;
        ink.fillRect(0, ground, width, height - ground);
        // Heights
        ink.font = '11px system-ui, sans-serif';
        ink.textAlign = 'right';
        ink.textBaseline = 'middle';
        const every = [1, 2, 5, 10, 20, 50, 100, 200, 500].find((e) => e * scale > 58) ?? 1000;
        for (let y = every; y * scale < ground - 12; y += every) {
            const [, py] = at(0, y);
            ink.fillStyle = 'rgb(240 231 220 / 22%)';
            ink.fillRect(width - 92, Math.round(py), 36, 1);
            ink.fillStyle = '#f0e7dc';
            ink.fillText(`${y} m`, width - 12, py);
        }
        // Where to land
        const [[left], [right]] = [at(-20, 0), at(20, 0)];
        ink.fillStyle = '#f0e7dc';
        ink.fillRect(left, ground, Math.max(3, right - left), 3);
        for (const [px, way] of [[left, 1], [right, -1]] as const) {
            ink.fillRect(px - 0.75, ground - 15, 1.5, 15);
            ink.beginPath();
            ink.moveTo(px, ground - 15);
            ink.lineTo(px + 9 * way, ground - 11.5);
            ink.lineTo(px, ground - 8);
            ink.fill();
        }
        return { ink, at, scale };
    }

    /** All ways of a lesson */
    lesson(ways: Way[], height: number): void {
        this.tall = smooth(this.tall, height * 1.12 + 10, 0.2);
        this.middle = 0;
        const { ink, at } = this.world(this.tall, 0);
        ink.lineWidth = 1.5;
        ink.lineJoin = 'round';
        for (const { landed, places } of ways.toSorted((a, b) => Number(a.landed) - Number(b.landed))) {
            ink.strokeStyle = ink.fillStyle = landed ? GOOD : BAD;
            ink.globalAlpha = 0.6;
            ink.beginPath();
            for (let i = 0; i < places.length; i += 2) ink.lineTo(...at(places[i]!, Math.max(0, places[i + 1]!)));
            ink.stroke();
            ink.globalAlpha = 1;
            const [x, y] = at(places.at(-2)!, Math.max(0, places.at(-1)!));
            if (landed) {
                ink.beginPath();
                ink.arc(x, y, 3.5, 0, 7);
                ink.fill();
            } else {
                ink.beginPath();
                for (const s of [-1, 1]) {
                    ink.moveTo(x - 4, y - 4 * s);
                    ink.lineTo(x + 4, y + 4 * s);
                }
                ink.stroke();
            }
        }
    }

    /** The craft in flight. `since`: seconds since it came to its end. `still`: nothing moves by itself */
    flight(craft: Craft, trail: number[], since: number, still: boolean): void {
        const [aim, x] = [Math.max(46, craft.y * 1.3 + 16), craft.x];
        this.tall = smooth(this.tall, aim, 0.12);
        const { clientWidth: width, clientHeight: height } = this.canvas;
        // The pad stays in sight if both fit.
        const half = (width / 2) * (this.tall / (height * 0.88));
        const reach = half * 0.7;
        this.middle = smooth(this.middle, Math.abs(x) < reach ? 0 : x - Math.sign(x) * reach, 0.12);
        const { ink, at, scale } = this.world(this.tall, this.middle);
        ink.strokeStyle = 'rgb(240 231 220 / 45%)';
        ink.lineWidth = 1.5;
        ink.beginPath();
        for (let i = 0; i < trail.length; i += 2) ink.lineTo(...at(trail[i]!, trail[i + 1]!));
        ink.stroke();
        const [px, py] = at(x, Math.max(0, craft.y));
        const size = Math.max(9, 3.2 * scale);
        ink.save();
        ink.translate(px, py - size * 0.95);
        if (craft.outcome === 2) this.wreck(ink, size, since);
        else {
            ink.rotate(craft.tilt);
            if (craft.outcome === 0) {
                const flame = size * (0.35 + craft.thrust * 0.3) * (still ? 1 : 0.92 + 0.16 * Math.random());
                const glow = ink.createLinearGradient(0, size * 0.4, 0, size * 0.4 + flame);
                glow.addColorStop(0, '#fff3d6');
                glow.addColorStop(0.35, '#ffc83d');
                glow.addColorStop(1, 'rgb(240 112 58 / 0%)');
                ink.fillStyle = glow;
                ink.beginPath();
                ink.moveTo(-size * 0.24, size * 0.4);
                ink.quadraticCurveTo(0, size * 0.4 + flame * 2, size * 0.24, size * 0.4);
                ink.fill();
            }
            this.lander(ink, size);
        }
        ink.restore();
    }

    private lander(ink: CanvasRenderingContext2D, s: number): void {
        ink.strokeStyle = '#d8cfc4';
        ink.lineWidth = Math.max(1.25, s * 0.07);
        ink.lineCap = 'round';
        ink.beginPath();
        for (const side of [-1, 1]) {
            ink.moveTo(side * s * 0.45, s * 0.2);
            ink.lineTo(side * s * 0.95, s * 0.9);
            ink.moveTo(side * s * 0.75, s * 0.92);
            ink.lineTo(side * s * 1.15, s * 0.92);
        }
        ink.stroke();
        ink.fillStyle = '#c9973b';
        ink.fillRect(-s * 0.62, -s * 0.15, s * 1.24, s * 0.5);
        ink.fillStyle = '#f0e7dc';
        ink.beginPath();
        ink.moveTo(-s * 0.5, -s * 0.15);
        ink.lineTo(-s * 0.32, -s * 0.72);
        ink.lineTo(s * 0.32, -s * 0.72);
        ink.lineTo(s * 0.5, -s * 0.15);
        ink.fill();
        ink.fillStyle = '#2a2320';
        ink.beginPath();
        ink.arc(0, -s * 0.42, s * 0.14, 0, 7);
        ink.fill();
    }

    private wreck(ink: CanvasRenderingContext2D, s: number, since: number): void {
        const t = Math.min(1.6, since);
        for (let i = 0; i < 16; i++) {
            const [angle, fast] = [Math.PI * (1.05 + (0.9 * i) / 15), s * (1.6 + ((i * 7) % 5) * 0.55)];
            const [x, y] = [Math.cos(angle) * fast * t, Math.min(s * 0.85, Math.sin(angle) * fast * t + s * 1.6 * t * t)];
            ink.save();
            ink.translate(x, y);
            ink.rotate(i + 5 * t * (i % 2 ? 1 : -1));
            ink.fillStyle = ['#c9973b', '#f0e7dc', '#a99c8f'][i % 3]!;
            ink.fillRect(-s * 0.16, -s * 0.08, s * 0.32, s * 0.16);
            ink.restore();
        }
        ink.globalAlpha = Math.max(0, 1 - t / 1.2);
        ink.fillStyle = '#ffc83d';
        ink.beginPath();
        ink.arc(0, s * 0.5, s * (0.6 + 2.4 * t), 0, 7);
        ink.fill();
        ink.globalAlpha = 1;
    }
}
