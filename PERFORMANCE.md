# Dual UI performance

Measured on this Windows machine with an AMD Ryzen 7 9800X3D and an NVIDIA GeForce RTX 5080. The sample sizes below describe one run and will vary with the browser, adapter, fonts, workload and power state.

## CPU preparation

Run `cargo run --release --example bench`. The benchmark generates 100,000 mail items with unique IDs and titles. It feeds scrolling input to the real layout and tessellation code, warms up for 50 passes, then measures 1,000 passes per presentation. The default viewport scale is 1. Indexing took 37.91 ms and one substring search took 3.17 ms.

| Presentation | Logical viewport | Median | p95 | Maximum rows prepared per pass |
| --- | --- | --- | --- | --- |
| Desktop | 1440 × 900 | 0.086 ms | 0.126 ms | 10 |
| iOS | 390 × 844 | 0.039 ms | 0.079 ms | 9 |
| Android | 390 × 844 | 0.041 ms | 0.078 ms | 9 |

This measures CPU work through mesh creation. GPU submission, presentation, vsync and OS input latency are excluded. The phone measurements run on the desktop CPU.

## Browser WebGPU

Run `npm.cmd run build` and `node scripts/bench.mjs`. This test uses headless Edge with a 1440 × 900 canvas, the JavaScript adapter, a local server and 100,000 records generated before mount. The browser reported an NVIDIA Blackwell adapter. In the initial mail benchmark, time from calling the JS mount function to observing the first UI pass was 448 ms in one run. A prior run took 1,117 ms. These times include WASM initialisation and JSON transfer. Cache and system load can affect the result.

After 30 warmup callbacks, 240 synthetic wheel inputs produced 240 UI passes. The median animation callback interval was 4.8 ms and the 95th percentile was 4.9 ms. At most 10 list rows were prepared per pass. Clicking after scrolling selected record 103. Callback intervals include browser scheduling and cannot establish GPU execution time or displayed FPS.

The built WASM is 7,804,002 bytes and its Brotli companion is 2,374,837 bytes. The JavaScript glue is another 156,592 bytes raw or 22,162 bytes with Brotli. The built-in server supports either encoding. In a separate idle browser check, the number of UI passes was stable over 300 ms after startup.

## Validation and trade-offs

The native probe captured a 1366 × 860 frame through wgpu on Vulkan. The integration tests exercise mail, form events, navigation, high-DPI touch emulation, landscape, switching platforms, task sorting and JS updates. Physical iOS and Android hardware and sustained GPU timings remain untested.

Only the visible collection range and a small overscan are laid out. Navigation counts are cached and updated when individual records change. Lowercased search text is cached per record. This trades extra memory for simpler queries. A search still scans the collection. Changing a sort key orders the filtered result, and an upsert rebuilds that projection. Bulk-initialise the app with a single specification for large data sets. A single long detail document is laid out in full.
