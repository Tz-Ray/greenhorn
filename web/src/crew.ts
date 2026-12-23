import Hand from './worker.ts?worker&inline';

interface Job {
    what: number;
    numbers: Float64Array;
    signal: AbortSignal | undefined;
    done: (answer: Float64Array) => void;
    failed: (why: unknown) => void;
}

/** Workers that share the jobs. */
export class Crew {
    private readonly free: Worker[] = [];
    private readonly jobs: Job[] = [];
    readonly size: number;

    constructor(module: WebAssembly.Module) {
        this.size = Math.min(8, Math.max(1, (navigator.hardwareConcurrency || 2) - 1));
        for (let i = 0; i < this.size; i++) {
            const worker = new Hand();
            worker.postMessage({ module });
            this.free.push(worker);
        }
    }

    /** Fails with the reason of the signal if that comes before the job has begun. */
    ask(what: number, numbers: ArrayLike<number>, signal?: AbortSignal): Promise<Float64Array> {
        return new Promise((done, failed) => {
            this.jobs.push({ what, numbers: Float64Array.from(numbers), signal, done, failed });
            this.go();
        });
    }

    private go(): void {
        while (this.jobs.length > 0 && this.free.length > 0) {
            const job = this.jobs.shift()!;
            if (job.signal?.aborted) {
                job.failed(job.signal.reason);
                continue;
            }
            const worker = this.free.pop()!;
            const next = (): void => {
                this.free.push(worker);
                this.go();
            };
            worker.onmessage = ({ data }: MessageEvent<Float64Array>) => {
                job.done(data);
                next();
            };
            worker.onerror = (e) => {
                e.preventDefault();
                job.failed(new Error(e.message || 'a worker stopped'));
                next();
            };
            worker.postMessage({ what: job.what, numbers: job.numbers }, [job.numbers.buffer]);
        }
    }
}
