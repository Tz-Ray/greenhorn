/** What can be asked. The numbers are those of `answer` in crates/web. */
export const Ask = { enrol: 0, plan: 1, practise: 2, conclude: 3, launch: 4, fly: 5, exam: 6 } as const;

interface Exports {
    memory: WebAssembly.Memory;
    room(length: number): number;
    ask(what: number): number;
    answer(): number;
}

/** The engine on this thread */
export class Engine {
    private readonly at: Exports;
    constructor(module: WebAssembly.Module) {
        this.at = new WebAssembly.Instance(module).exports as unknown as Exports;
    }

    ask(what: number, numbers: ArrayLike<number> = []): Float64Array<ArrayBuffer> {
        const { at } = this;
        const room = at.room(numbers.length);
        new Float64Array(at.memory.buffer, room, numbers.length).set(numbers);
        const length = at.ask(what);
        return new Float64Array(at.memory.buffer, at.answer(), length).slice();
    }
}
