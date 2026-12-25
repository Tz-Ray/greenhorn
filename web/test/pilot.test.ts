import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { test } from 'node:test';
import { summary } from '../src/bits.ts';
import { Ask, Engine } from '../src/engine.ts';
import { difference, flipped, law, neuronsOf, place, read, weightAt } from '../src/pilot.ts';

const ROOT = new URL('../../', import.meta.url);
const engine = new Engine(new WebAssembly.Module(readFileSync(new URL('target/wasm32-unknown-unknown/wasm/web.wasm', ROOT))));

test('every weight has a place of its own', () => {
    for (const neurons of [2, 8, 24]) {
        const places = new Set<string>();
        for (let i = 0; i < 8 * neurons + 2; i++) {
            const { row, column } = place(i, neurons);
            assert.equal(weightAt(row, column, neurons), i);
            places.add(`${row} ${column}`);
        }
        assert.equal(places.size, 8 * neurons + 2);
        assert.equal(weightAt(neurons, 0, neurons), -1);
        assert.equal(weightAt(0, 8, neurons), -1);
    }
});

test('flipping a bit twice changes nothing', () => {
    for (let value = -128; value < 128; value++) {
        for (let bit = 0; bit < 8; bit++) {
            const other = flipped(value, bit);
            assert.ok(other >= -128 && other < 128 && other !== value);
            assert.equal(flipped(other, bit), value);
            assert.deepEqual(difference(Int8Array.of(3, value), Int8Array.of(3, other)), [8 + bit]);
        }
    }
});

test('a pilot can be read', () => {
    // The first neuron feels only how fast it falls, the second one place and drift.
    const weights = Int8Array.of(0, 0, -32, -64, 0, 8, 32, 32, 0, 0, 0, 0, 32, 0, 16, 0, -32, 64);
    const read = law(weights);
    assert.equal(read.push, 0.5);
    assert.equal(read.fall, 1);
    assert.equal(read.more, 4 * (0.25 + 0.5));
    assert.ok(Math.abs(read.lean - 180 / Math.PI) < 1e-12);
    assert.ok(Math.abs(read.side - ((0.5 / 32) * 180) / Math.PI) < 1e-12);
    assert.ok(Math.abs(read.drift - ((0.5 / 8) * 180) / Math.PI) < 1e-12);
});

test('the map of weak spots does not blame a bit for what others have done', () => {
    const failed = Int16Array.of(0, 20, 0, -1);
    assert.match(summary({ failed, of: 20 }, false), /if only it flips\. 2 of 3 tried so far leave all 20 landings safe\.$/);
    assert.match(summary({ failed: failed.subarray(0, 3), of: 20 }, true), /if it flips too\. 2 of 3 leave all 20 landings safe\.$/);
});

test('the pilots land, also when a bit flips and is put right before it is used', () => {
    for (const file of readdirSync(new URL('pilots', ROOT)).filter((f) => f.endsWith('.txt'))) {
        const weights = read(readFileSync(new URL(`pilots/${file}`, ROOT), 'utf8'));
        const [landed] = engine.ask(Ask.exam, [1, 100, 0, 1, ...weights]);
        assert.ok(landed! >= 98, `${file}: ${landed} of 100`);
        assert.ok(Number.isInteger(neuronsOf(weights)));
        // The same landing twice: as the exam flies it, and step by step
        engine.ask(Ask.launch, [5, 1, ...weights]);
        engine.ask(Ask.fly, [30, 9]);
        let state = engine.ask(Ask.fly, [5, 9]);
        while (state[0] === 0) state = engine.ask(Ask.fly, [16]);
        const [alone, fuel] = engine.ask(Ask.exam, [5, 1, 0, 1, ...weights]);
        assert.equal(state[0] === 1, alone === 1);
        assert.ok(Math.abs(state[9]! - fuel!) < 1e-9);
    }
});

test('the bit that flips in flight is the one that the page shows', () => {
    const weights = read(readFileSync(new URL('pilots/8.txt', ROOT), 'utf8'));
    // The highest, the lowest and one in between, and the lowest of the last weight
    for (const bit of [7, 0, 8 * 12 + 2, 8 * 65]) {
        const hurt = weights.slice();
        hurt[bit >> 3] = flipped(hurt[bit >> 3]!, bit & 7);
        engine.ask(Ask.launch, [5, 1, ...weights]);
        const flying = engine.ask(Ask.fly, [20_000, bit]);
        engine.ask(Ask.launch, [5, 1, ...hurt]);
        assert.deepEqual(flying, engine.ask(Ask.fly, [20_000]), `bit ${bit}`);
    }
});

test('the page also works as a file: browsers start no module worker there', () => {
    const page = readFileSync(new URL('../dist/index.html', import.meta.url), 'utf8');
    assert.match(page, /new Worker\(/);
    assert.doesNotMatch(page, /new Worker\([^)]*\{\s*type:\s*[`'"]module/);
});
