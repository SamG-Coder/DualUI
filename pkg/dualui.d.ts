/* tslint:disable */
/* eslint-disable */

/**
 * Low-level WASM adapter. The JS wrapper dispatches events outside the frame borrow.
 */
export class WebHost {
    private constructor();
    free(): void;
    [Symbol.dispose](): void;
    cancel_interaction(): void;
    density(mode: string): void;
    destroy(): void;
    item(id: string): string;
    load(json: string): void;
    static mount(canvas: HTMLCanvasElement, json: string, mode: string, preview: boolean, dispatch: Function): Promise<WebHost>;
    notify(text: string): void;
    platform(mode: string): void;
    reduced_motion(reduced: boolean): void;
    repaint(): void;
    rows(): string;
    snapshot(): string;
    theme(mode: string): void;
    upsert(json: string): void;
    upsert_many(json: string): void;
}

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly __wbg_webhost_free: (a: number, b: number) => void;
    readonly webhost_cancel_interaction: (a: number) => [number, number];
    readonly webhost_density: (a: number, b: number, c: number) => [number, number];
    readonly webhost_destroy: (a: number) => void;
    readonly webhost_item: (a: number, b: number, c: number) => [number, number, number, number];
    readonly webhost_load: (a: number, b: number, c: number) => [number, number];
    readonly webhost_mount: (a: any, b: number, c: number, d: number, e: number, f: number, g: any) => any;
    readonly webhost_notify: (a: number, b: number, c: number) => [number, number];
    readonly webhost_platform: (a: number, b: number, c: number) => [number, number];
    readonly webhost_reduced_motion: (a: number, b: number) => [number, number];
    readonly webhost_repaint: (a: number) => [number, number];
    readonly webhost_rows: (a: number) => [number, number, number, number];
    readonly webhost_snapshot: (a: number) => [number, number, number, number];
    readonly webhost_theme: (a: number, b: number, c: number) => [number, number];
    readonly webhost_upsert: (a: number, b: number, c: number) => [number, number];
    readonly webhost_upsert_many: (a: number, b: number, c: number) => [number, number];
    readonly wasm_bindgen__convert__closures_____invoke__h003d267b81e25984: (a: number, b: number, c: any) => [number, number];
    readonly wasm_bindgen__convert__closures_____invoke__h003d267b81e25984_20: (a: number, b: number, c: any) => [number, number];
    readonly wasm_bindgen__convert__closures_____invoke__h003d267b81e25984_21: (a: number, b: number, c: any) => [number, number];
    readonly wasm_bindgen__convert__closures_____invoke__h49bc15cd3ee69644: (a: number, b: number, c: any, d: any) => void;
    readonly wasm_bindgen__convert__closures_____invoke__h52c317922ed3e1ec: (a: number, b: number, c: any) => [number, number];
    readonly wasm_bindgen__convert__closures_____invoke__h00750974a4fc9d69: (a: number, b: number) => [number, number];
    readonly wasm_bindgen__convert__closures_____invoke__h40b161d359db3bb7: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen__convert__closures_____invoke__h40b161d359db3bb7_18: (a: number, b: number, c: any) => void;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __externref_table_alloc: () => number;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_exn_store: (a: number) => void;
    readonly __wbindgen_destroy_closure: (a: number, b: number) => void;
    readonly __externref_table_dealloc: (a: number) => void;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
