import engineText from 'virtual:engine';
import pilotTexts from 'virtual:pilots';
import { Bits, type Weak } from './bits.ts';
import { fit } from './canvas.ts';
import { Crew } from './crew.ts';
import { Ask, Engine } from './engine.ts';
import { difference, flipped, law, neuronsOf, read, type Weights } from './pilot.ts';
import { GOOD, Scene, type Craft, type Way } from './scene.ts';

const get = <T extends HTMLElement>(id: string): T => document.getElementById(id) as T;
const [who, neurons, harden, go, stage] = [get<HTMLSelectElement>('who'), get<HTMLSelectElement>('neurons'), get<HTMLInputElement>('harden'), get<HTMLButtonElement>('go'), get('stage')];
const [verdict, fate, heal, weakButton, shoot, rays] = [get('verdict'), get('fate'), get<HTMLButtonElement>('heal'), get<HTMLButtonElement>('weak'), get<HTMLButtonElement>('shoot'), get<HTMLInputElement>('rays')];
const count = (n: number, one: string): string => `${n.toLocaleString('en')} ${one}${n === 1 ? '' : 's'}`;

/** Flips a second of flight, for each place of the slider */
const RAYS = [0, 0.2, 0.5, 1, 3, 10];
const EXAM = 400;
const WEAK = 20;
const FLIGHTS = 256;
const PARTS = 8;
const LESSONS = 2000;

interface Pilot {
    name: string;
    /** Empty for the program without a brain */
    weights: Weights;
}

const module = await (async () => {
    const packed = Uint8Array.from(atob(engineText), (c) => c.charCodeAt(0));
    const stream = new Blob([packed]).stream().pipeThrough(new DecompressionStream('deflate-raw'));
    return WebAssembly.compile(await new Response(stream).arrayBuffer());
})();
const engine = new Engine(module);
const crew = new Crew(module);
const scene = new Scene(get<HTMLCanvasElement>('scene'));

const pilots: Pilot[] = pilotTexts
    .map(({ name, text }) => ({ weights: read(text), hard: name.endsWith('-hard') }))
    .sort((a, b) => a.weights.length - b.weights.length || Number(a.hard) - Number(b.hard))
    .map(({ weights, hard }) => ({ name: `${neuronsOf(weights)} neurons, ${weights.length} bytes${hard ? ', hardened' : ''}`, weights }));
pilots.push({ name: 'Formulas, no brain', weights: new Int8Array(0) });

let pilot = pilots[0]!;
/** The brain as it is now, with all flipped bits */
let weights: Weights = pilot.weights.slice();
let weak: Weak | undefined;
/** Fuel of the formulas */
let usual = 0;

// ---- The brain

const bits = new Bits(get<HTMLCanvasElement>('bits'), get('about'), (bit) => {
    // The next lesson would undo it.
    if (!teaching) flip([bit]);
});

/** Flips bits here and in the craft that flies. */
function flip(which: number[]): void {
    for (const bit of which) weights[bit >> 3] = flipped(weights[bit >> 3]!, bit & 7);
    pending.push(...which);
    forget();
    look();
    void examine();
}

function look(): void {
    const has = weights.length > 0;
    for (const id of ['heads', 'bits', 'law', 'reading']) get(id).hidden = !has;
    if (has) readLaw();
    get('size').textContent = has ? `${count(weights.length, 'byte')}, ${count(neuronsOf(weights), 'neuron')}` : 'none';
    if (has) bits.show(weights, pilot.weights, !teaching, weak);
    else {
        get('about').ariaBusy = 'false';
        get('about').textContent = 'This one follows fixed formulas and never learned anything. There are no weights to hit.';
    }
    heal.disabled = teaching !== undefined || difference(weights, pilot.weights).length === 0;
    shoot.disabled = weakButton.disabled = rays.disabled = teaching !== undefined || !has;
}

/** The weights in plain words, and what has changed since they were learned */
function readLaw(): void {
    const [now, learned] = [law(weights), law(pilot.weights)];
    const number = (x: number, digits: number): string => (Number.isFinite(x) && Math.abs(x) < 1000 ? x.toFixed(digits).replace('-', '−') : '?');
    const line = (id: string, key: keyof typeof now, digits: number, unit: string): void => {
        const [is, was] = [number(now[key], digits), number(learned[key], digits)];
        const old = document.createElement('small');
        old.textContent = is === was ? '' : ` was ${was}`;
        get(id).replaceChildren(is + unit, old);
        get(id).classList.toggle('hurt', is !== was);
    };
    line('law-fall', 'fall', 2, ' × √height');
    line('law-push', 'push', 1, ' m/s²');
    line('law-side', 'side', 1, '°');
    line('law-drift', 'drift', 1, '°');
    line('law-more', 'more', 1, ' m/s²');
    line('law-lean', 'lean', 1, '°');
}

/** The map of weak spots is only true for the brain it was made of. */
function forget(): void {
    seeking?.abort();
    seeking = undefined;
    weak = undefined;
    weakButton.textContent = 'Find weak spots';
}

let examining = false;
let again = false;

/** Lets the brain as it is now fly many landings, and once more if it has changed meanwhile. */
async function examine(): Promise<void> {
    again = true;
    if (examining || teaching) return;
    examining = true;
    try {
        while (again && !teaching) {
            again = false;
            const [brain, of] = [weights.slice(), pilot];
            const sum = await exam(brain);
            if (teaching || of !== pilot) continue;
            const hurt = difference(brain, of.weights).length;
            const landed = `${sum[0]} of ${EXAM} landings succeed`;
            const fuel = sum[0]! > 0 ? sum[1]! / sum[0]! : 0;
            verdict.textContent = hurt > 0 ? `With ${count(hurt, 'bit')} flipped, ${landed}.` : `${landed}.`;
            get('thrift').textContent = `${fuel.toFixed(0)} m/s of fuel each${brain.length > 0 && usual > 0 ? `; the formulas need ${usual.toFixed(0)}` : ''}.`;
            if (sum[0] === 0) get('thrift').textContent = 'Nobody gets down in one piece.';
            get('bar').hidden = false;
            const part = sum[0]! / EXAM;
            get('share').style.transform = `scaleX(${part})`;
            get('share').style.background = part > 0.5 ? 'var(--good)' : 'var(--bad)';
        }
    } finally {
        examining = false;
    }
}

async function exam(brain: Weights): Promise<number[]> {
    const each = EXAM / PARTS;
    const jobs = Array.from({ length: PARTS }, (_, i) => crew.ask(Ask.exam, [1 + i * each, each, 0, brain.length > 0 ? 1 : 0, ...brain]));
    return (await Promise.all(jobs)).reduce<number[]>((a, b) => a.map((x, i) => x + b[i]!), [0, 0, 0, 0]);
}

let seeking: AbortController | undefined;

/** Flips every bit in turn and counts the landings that fail. */
async function seek(): Promise<void> {
    const mine = (seeking = new AbortController());
    const map: Weak = { failed: new Int16Array(8 * weights.length).fill(-1), of: WEAK };
    weak = map;
    weakButton.textContent = 'Back to the bits';
    look();
    let drawn = 0;
    // From everywhere at once, so that the picture forms early
    const all = Array.from(map.failed, (_, i) => i).sort((a, b) => ((a * 7919) % map.failed.length) - ((b * 7919) % map.failed.length));
    await Promise.all(
        all.map(async (bit) => {
            const brain = weights.slice();
            brain[bit >> 3] = flipped(brain[bit >> 3]!, bit & 7);
            const sum = await crew.ask(Ask.exam, [1, WEAK, 0, 1, ...brain], mine.signal);
            map.failed[bit] = WEAK - sum[0]!;
            if (weak === map && performance.now() - drawn > 100) {
                drawn = performance.now();
                look();
            }
        }),
    ).catch((why: unknown) => {
        if (!mine.signal.aborted) throw why;
    });
    if (weak === map) look();
}

// ---- Flying

let craft: Craft | undefined;
let trail: number[] = [];
let ended = 0;
let pending: number[] = [];
let seed = 1000 + Math.floor(Math.random() * 1e6);
let paused = matchMedia('(prefers-reduced-motion: reduce)').matches;
let speed = 4;

function tell(n: Float64Array): Craft {
    const [outcome, time, x, y, vx, vy, tilt, thrust, wind, fuel] = n as unknown as number[];
    return { outcome: outcome!, time: time!, x: x!, y: y!, vx: vx!, vy: vy!, tilt: tilt!, thrust: thrust!, wind: wind!, fuel: fuel! };
}

function launch(): void {
    pending = [];
    trail = [];
    ended = 0;
    fate.textContent = '';
    craft = tell(engine.ask(Ask.launch, [seed++, weights.length > 0 ? 1 : 0, ...weights]));
    scene.far();
}

function fly(seconds: number): void {
    if (!craft) return;
    if (craft.outcome === 0) {
        const hits = RAYS[Number(rays.value)]! * seconds;
        const some = Math.floor(hits) + (Math.random() < hits % 1 ? 1 : 0);
        if (some > 0 && weights.length > 0) flip(Array.from({ length: some }, () => Math.floor(Math.random() * 8 * weights.length)));
        craft = tell(engine.ask(Ask.fly, [Math.round(seconds * 1000), ...pending.splice(0)]));
        trail.push(craft.x, Math.max(0, craft.y));
        if (craft.outcome !== 0) {
            const words = [
                '',
                ['Landed', `${Math.abs(craft.vy).toFixed(1)} m/s, ${Math.abs(craft.x).toFixed(1)} m from the middle`],
                ['Crashed', `${Math.abs(craft.vy).toFixed(1)} m/s down, ${Math.abs(craft.vx).toFixed(1)} m/s sideways, ${Math.abs(craft.x).toFixed(0)} m away`],
                ['Lost', craft.time > 119 ? 'two minutes, and still not down' : 'it flew away'],
            ][craft.outcome] as string[];
            const small = document.createElement('small');
            small.textContent = words[1]!;
            fate.replaceChildren(words[0]!, small);
        }
    }
    get('height').textContent = `${Math.max(0, craft.y).toFixed(craft.y < 20 ? 1 : 0)} m`;
    get('falling').textContent = `${(-craft.vy).toFixed(1)} m/s`;
    get('sideways').textContent = `${Math.abs(craft.vx).toFixed(1)} m/s`;
    get('fuel').textContent = `${craft.fuel.toFixed(0)} m/s`;
}

let last = performance.now();
function frame(now: number): void {
    requestAnimationFrame(frame);
    const passed = Math.min(0.05, (now - last) / 1000);
    last = now;
    if (teaching || !craft) return;
    if (!paused) {
        if (craft.outcome === 0) fly(passed * speed);
        else if ((ended += passed) > 2.2) launch();
    }
    scene.flight(craft, trail, ended, paused);
}

// ---- Teaching

let teaching: AbortController | undefined;
let lessons: { landed: number }[] = [];
let shown: { ways: Way[]; height: number } | undefined;

function ways(answer: Float64Array, size: number): Way[] {
    const found: Way[] = [];
    for (let at = 2 + size + 8 * answer[0]!; at < answer.length; ) {
        const places = answer.subarray(at + 2, at + 2 + 2 * answer[at + 1]!);
        found.push({ landed: answer[at] === 1, places });
        at += 2 + places.length;
    }
    return found;
}

async function teach(): Promise<void> {
    const mine = (teaching = new AbortController());
    forget();
    const size = Number(neurons.value);
    const hard = harden.checked;
    engine.ask(Ask.enrol, [size, 1 + Math.floor(Math.random() * 1e6), hard ? 0.005 : 0]);
    lessons = [];
    neurons.disabled = harden.disabled = who.disabled = true;
    go.textContent = 'Let it fly';
    get('course').hidden = false;
    get('dials').hidden = get('pace').hidden = true;
    fate.textContent = '';
    verdict.textContent = 'It is still learning.';
    get('thrift').textContent = 'These are its weights. Each lesson changes them a little.';
    get('bar').hidden = true;
    scene.far();
    let ready = 0;
    pilot = { name: '', weights: Int8Array.from(engine.ask(Ask.plan).subarray(5)) };
    // The last lesson is not always the best: of the last ones, the pilot that landed most often, then the thriftiest
    let latest: { weights: Weights; score: number }[] = [];
    while (!mine.signal.aborted && lessons.length < LESSONS) {
        const began = performance.now();
        const plan = engine.ask(Ask.plan);
        const each = FLIGHTS / PARTS;
        const answers = await Promise.all(Array.from({ length: PARTS }, (_, i) => crew.ask(Ask.practise, [i * each, (i + 1) * each, 4, ...plan])));
        const all = new Float64Array(answers.reduce((n, a) => n + 1 + a.length, 0));
        let at = 0;
        for (const a of answers) {
            all[at] = a.length;
            all.set(a, at + 1);
            at += 1 + a.length;
        }
        const [, height, , landed, fuel] = engine.ask(Ask.conclude, all);
        lessons.push({ landed: landed! });
        latest = [...latest.slice(-19), { weights: Int8Array.from(plan.subarray(5)), score: height! < 1500 ? 0 : 1000 * landed! - 0.1 * fuel! }];
        if (ready === 0 && height! >= 1500 && landed! > 0.95) ready = lessons.length;
        pilot.weights = Int8Array.from(engine.ask(Ask.plan).subarray(5));
        weights = pilot.weights.slice();
        shown = { ways: answers.flatMap((a) => ways(a, weights.length)), height: height! };
        scene.lesson(shown.ways, shown.height);
        curve();
        look();
        get('lesson').textContent =
            `Lesson ${lessons.length}, from ${height!.toFixed(0)} m: ${(100 * landed!).toFixed(0)} % land. ` +
            (ready > 0 ? `It could do it after ${ready} lessons; more save fuel (${fuel!.toFixed(0)} m/s now).` : 'It starts from higher up once most of them land.');
        // Slow enough to be watched
        await new Promise((done) => setTimeout(done, Math.max(0, 70 - (performance.now() - began))));
    }
    if (ready > 0) pilot.weights = latest.reduce((a, b) => (b.score > a.score ? b : a)).weights;
    pilot.name = `Yours${hard ? ', hardened' : ''}: ${size} neurons, ${count(lessons.length, 'lesson')}`;
    pilots.unshift(pilot);
    teaching = undefined;
    list();
    neurons.disabled = harden.disabled = who.disabled = false;
    go.textContent = 'Start from nothing';
    choose(pilot);
}

/** Share of the landings that succeed, lesson by lesson */
function curve(): void {
    const { ink, width, height } = fit(get<HTMLCanvasElement>('curve'));
    const [left, top, bottom] = [40, 8, height - 6];
    ink.font = '11px system-ui, sans-serif';
    ink.textAlign = 'right';
    ink.textBaseline = 'middle';
    for (const share of [0, 0.5, 1]) {
        const y = bottom - (bottom - top) * share;
        ink.fillStyle = '#3a302b';
        ink.fillRect(left, Math.round(y), width - left, 1);
        ink.fillStyle = '#a99c8f';
        ink.fillText(`${100 * share} %`, left - 6, y);
    }
    ink.strokeStyle = GOOD;
    ink.lineWidth = 2;
    ink.lineJoin = 'round';
    ink.beginPath();
    const wide = Math.max(100, lessons.length);
    lessons.forEach(({ landed }, i) => ink.lineTo(left + ((width - left - 2) * i) / (wide - 1), bottom - (bottom - top) * landed));
    ink.stroke();
}

// ---- Controls

function list(): void {
    who.replaceChildren(...pilots.map((p, i) => new Option(p.name, String(i))));
}

function choose(next: Pilot): void {
    pilot = next;
    weights = next.weights.slice();
    who.value = String(pilots.indexOf(next));
    forget();
    get('dials').hidden = get('pace').hidden = false;
    verdict.textContent = 'Counting landings…';
    get('thrift').textContent = '';
    get('share').style.transform = 'scaleX(0)';
    look();
    launch();
    fly(0.001);
    void examine();
}

who.addEventListener('change', () => choose(pilots[Number(who.value)]!));
get('teach').addEventListener('submit', (e) => {
    e.preventDefault();
    if (teaching) teaching.abort();
    else void teach();
});
heal.addEventListener('click', () => {
    flip(difference(weights, pilot.weights));
    // It is switched off now, and cannot keep the focus.
    shoot.focus();
});
// Enter may still be held down after healing. That is no wish to flip a bit.
shoot.addEventListener('keydown', (e) => {
    if (e.repeat) e.preventDefault();
});
shoot.addEventListener('click', () => {
    flip([Math.floor(Math.random() * 8 * weights.length)]);
});
weakButton.addEventListener('click', () => {
    if (!weak) return void seek();
    forget();
    look();
});
const rate = (): void => {
    const often = RAYS[Number(rays.value)]!;
    get('rate').textContent = often === 0 ? 'none' : often < 1 ? `1 bit in ${1 / often} s` : `${often} bit${often === 1 ? '' : 's'}/s`;
};
rays.addEventListener('input', rate);
get('pause').addEventListener('click', () => {
    paused = !paused;
    get('pause').textContent = paused ? 'Go on' : 'Pause';
});
get('fast').addEventListener('click', () => {
    speed = speed === 1 ? 4 : 1;
    get('fast').setAttribute('aria-pressed', String(speed === 4));
});
new ResizeObserver(() => {
    if (teaching && shown) scene.lesson(shown.ways, shown.height);
}).observe(stage);
new ResizeObserver(() => {
    if (lessons.length > 0) curve();
}).observe(get('curve'));

for (const n of [2, 3, 4, 8, 16, 24]) neurons.append(new Option(`${n} (${8 * n + 2} bytes)`, String(n), n === 8, n === 8));
const smallest = pilots[0]!.weights.length;
get('lead').textContent = `A brain of ${smallest} bytes can land on Mars. Watch one learn it, then flip bits in its memory, as radiation does.`;
get('pause').textContent = paused ? 'Go on' : 'Pause';
rate();
list();
go.disabled = false;
choose(pilots.find((p) => neuronsOf(p.weights) === 8) ?? pilots[0]!);
requestAnimationFrame(frame);
void exam(new Int8Array(0)).then((sum) => {
    usual = sum[1]! / sum[0]!;
    void examine();
});
