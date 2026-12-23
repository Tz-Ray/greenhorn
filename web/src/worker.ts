/// <reference lib="webworker" />
import { Engine } from './engine.ts';

const page = self as unknown as DedicatedWorkerGlobalScope;
let engine: Engine | undefined;

page.onmessage = ({ data }: MessageEvent<{ module: WebAssembly.Module } | { what: number; numbers: Float64Array }>) => {
    if ('module' in data) {
        engine = new Engine(data.module);
    } else {
        const answer = engine!.ask(data.what, data.numbers);
        page.postMessage(answer, [answer.buffer]);
    }
};
