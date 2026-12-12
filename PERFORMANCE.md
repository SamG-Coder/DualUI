# Dual UI performance

Measured on this Windows machine with an AMD Ryzen 7 9800X3D and an NVIDIA GeForce RTX 5080. The sample sizes below describe one run and will vary with the browser, adapter, fonts, workload and power state.

## CPU preparation

Run `cargo run --release --example bench`. The benchmark generates 100,000 mail items with unique IDs and titles. It feeds scrolling input to the real layout and tessellation code, warms up for 50 passes, then measures 1,000 passes per presentation. The default viewport scale is 1. Indexing took 38.91 ms and one substring search took 3.45 ms.

| Presentation | Logical viewport | Median | p95 | Maximum rows prepared per pass |
| --- | --- | --- | --- | --- |
| Desktop | 1440 × 900 | 0.087 ms | 0.128 ms | 10 |
| iOS | 390 × 844 | 0.041 ms | 0.084 ms | 9 |
| Android | 390 × 844 | 0.043 ms | 0.081 ms | 9 |

This measures CPU work through mesh creation. GPU submission, presentation, vsync and OS input latency are excluded. The phone measurements run on the desktop CPU.

## Startup and WebGPU

Run `npm.cmd run build` followed by `node scripts/startup.mjs`. The test navigates to the local mail demo in seven new browser contexts in one headless Edge process. It measures elapsed time from navigation until a UI pass is observed. This includes loading, streaming compilation, data parsing and renderer setup. It excludes browser launch and external network latency. Contexts share the browser process, driver and OS caches.

The median was **200 ms** with a range of 194 to 445 ms. The preceding version measured 205 ms median. The difference is small relative to run-to-run variation. A separate run during a native release build reached 323 ms median. The example page starts fetching the module in the document head and overlaps compilation with fetching records. The gallery itself uses static previews.

| Asset | Raw bytes | Brotli bytes on the local server |
| --- | ---: | ---: |
| WASM | 7,989,876 | 2,425,973 |
| JS glue | 156,967 | 22,211 |

GitHub Pages negotiates its own transfer encoding. The local server serves the Brotli companions when supported. The new controls added 51,136 bytes to the compressed WASM compared with the previous 2,374,837-byte build.

### Scrolling through 100,000 rows

Run `node scripts/bench.mjs` and `node scripts/bench.mjs --worksheet`. Both use headless Edge, WebGPU, a 1440 × 900 canvas and generated records. Mount timing starts after the JS objects have been generated. It includes serialisation, WASM loading, indexing and the first UI pass. The worksheet includes eight typed properties per record. Loading every row up front has a measurable cost.

| Workload | Mount | Median callback | p95 callback | Maximum rows prepared | Record clicked after scrolling |
| --- | ---: | ---: | ---: | ---: | ---: |
| Mail | 451 ms | 4.8 ms | 4.9 ms | 10 | 103 |
| Editable worksheet | 1,177 ms | 4.8 ms | 4.9 ms | 17 | 220 |

Each run issued 30 warmup wheel inputs followed by 240 measured callbacks and 240 UI passes. Callback intervals include browser scheduling. They do not establish GPU execution time or displayed FPS. The idle tests check that mail and the chart stop repainting after motion settles.

## Validation and trade-offs

The native probe captured a 1366 × 860 revenue worksheet through wgpu on Vulkan. Reproduce with `cargo run --release --example native_probe -- web/examples/forecast.json`. The integration tests exercise mail, form events, navigation, high-DPI touch emulation, landscape, switching platforms, task sorting and JS updates. Physical iOS and Android hardware and sustained GPU timings remain untested.

Only the visible collection range and a small overscan are laid out. Navigation counts are cached and updated when individual records change. Lowercased search text is cached per record. This trades extra memory for simpler queries. A search still scans the collection. Changing a sort key orders the filtered result, and an upsert rebuilds that projection. Bulk-initialise the app with a single specification for large data sets. A single long detail document is laid out in full.
