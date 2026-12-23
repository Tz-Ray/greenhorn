declare module 'virtual:engine' {
    /** The compiled engine, compressed, as base64 */
    const base64: string;
    export default base64;
}

declare module 'virtual:pilots' {
    /** Pilots that have learned: the text of each file in pilots/ */
    const pilots: { name: string; text: string }[];
    export default pilots;
}
