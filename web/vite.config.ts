import { createHash } from 'node:crypto';
import { readdirSync, readFileSync } from 'node:fs';
import { deflateRawSync } from 'node:zlib';
import { defineConfig, type Plugin } from 'vite';

const hash = (text: string): string => `'sha256-${createHash('sha256').update(text).digest('base64')}'`;
const ROOT = new URL('../', import.meta.url);

/** `import engine from 'virtual:engine'` gives the compiled engine, and `virtual:pilots` those who can fly. */
function data(): Plugin {
    const engine = (): string => deflateRawSync(readFileSync(new URL('target/wasm32-unknown-unknown/wasm/web.wasm', ROOT)), { level: 9 }).toString('base64');
    const pilots = (): object[] =>
        readdirSync(new URL('pilots', ROOT))
            .filter((f) => f.endsWith('.txt'))
            .map((f) => ({ name: f.slice(0, -4), text: readFileSync(new URL(`pilots/${f}`, ROOT), 'utf8') }));
    const make: Record<string, () => unknown> = { 'virtual:engine': engine, 'virtual:pilots': pilots };
    return {
        name: 'data',
        resolveId: (id) => (id in make ? `\0${id}` : undefined),
        load: (id) => (id.startsWith('\0virtual:') ? `export default ${JSON.stringify(make[id.slice(1)]!())}` : undefined),
    };
}

/** Puts script and style into the page, which then needs no other file, and may not fetch any. */
function single(): Plugin {
    return {
        name: 'single-file',
        enforce: 'post',
        generateBundle(_, bundle) {
            const files = Object.values(bundle);
            const page = files.find((f) => f.fileName === 'index.html');
            const script = files.find((f) => f.type === 'chunk');
            const style = files.find((f) => f.fileName.endsWith('.css'));
            if (page?.type !== 'asset' || script?.type !== 'chunk' || style?.type !== 'asset') throw new Error('expected one page, one script and one style');
            const code = script.code.trim().replaceAll('</script', '<\\/script').replaceAll('<!--', '<\\!--');
            const css = String(style.source).trim();
            const policy = `default-src 'none'; script-src ${hash(code)} 'wasm-unsafe-eval'; worker-src blob: data:; style-src ${hash(css)}; base-uri 'none'; form-action 'none'`;
            page.source = String(page.source)
                .replace(/\s*<script type="module"[^>]*><\/script>/, '')
                .replace(/\s*<link rel="stylesheet"[^>]*>/, '')
                .replace('<meta name="viewport"', () => `<meta http-equiv="Content-Security-Policy" content="${policy}">\n<meta name="viewport"`)
                .replace('</head>', () => `<style>${css}</style>\n</head>`)
                .replace('</body>', () => `<script type="module">${code}</script>\n</body>`);
            for (const f of [script, style]) delete bundle[f.fileName];
        },
    };
}

export default defineConfig({
    worker: { format: 'iife' }, // a module cannot start from a page that was opened as a file
    base: './',
    build: { target: 'es2023', modulePreload: false, assetsInlineLimit: 1e6 },
    plugins: [data(), single()],
});
