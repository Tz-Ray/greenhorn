/** Makes a canvas as sharp as the screen, and returns its size in CSS pixels. */
export function fit(canvas: HTMLCanvasElement): { ink: CanvasRenderingContext2D; width: number; height: number } {
    const { clientWidth: width, clientHeight: height } = canvas;
    const sharp = Math.min(3, devicePixelRatio || 1);
    const [w, h] = [Math.max(1, Math.round(width * sharp)), Math.max(1, Math.round(height * sharp))];
    if (canvas.width !== w || canvas.height !== h) {
        canvas.width = w;
        canvas.height = h;
    }
    const ink = canvas.getContext('2d')!;
    ink.setTransform(sharp, 0, 0, sharp, 0, 0);
    ink.clearRect(0, 0, width, height);
    return { ink, width, height };
}
