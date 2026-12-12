# Integration guide

A Rust library that turns application concepts into desktop and phone interfaces. One session owns the records, selection, filters, sorting and open form. Both hosts paint through egui and eframe on wgpu. The browser runs the same Rust renderer through WebAssembly and WebGPU. The native example runs in a winit window.

## Try it

Run the [quick start](../README.md#quick-start), then use the platform picker in a wide window. Press the arrow keys to select records and / to focus search. See the [theme guide](themes.md) for the native shortcuts. The examples are in memory and reset on reload.

## Describe the work

See the [shared control reference](controls.md) for chart metrics, editable grids, drag-and-drop, clipboard operations, typed fields, motion and host events.

[Mail](../web/mail.json) and [Projects](../web/projects.json) are complete specifications. The renderer has no knowledge of their action IDs or example data. Specification fields are defined in [Rust](../crates/core/src/model.rs) and [TypeScript](../web/dualui.d.ts).

| Concept | Desktop | iOS | Android |
| --- | --- | --- | --- |
| Destinations | Grouped sidebar or a menu | Tab bar with overflow | Menu in the search bar |
| Create command | Primary sidebar button or compact action | Top navigation action | Floating action button |
| Collection | Virtualised list or sortable grid | Touch list with segmented filters | Touch list with tabs |
| Selection | Reading pane beside the collection | Detail screen with back navigation | Detail screen with back navigation |
| Structured properties | Columns and labelled values | Compact facts and grouped detail rows | Compact facts and grouped detail rows |
| Form | Centred dialog | Touch dialog with scrolling fields | Touch dialog with scrolling fields |

The default planner uses three panes at 1080 logical points and above, two at 760–1079, then a stack. The browser adapter keeps iPhone and Android phone user agents in a stack in landscape. Narrow windows default to Android unless the phone preference is iOS. Explicit platform overrides are supported. The demo's simulated phone frame is opt-in through `preview`.

- A view matches records by bucket, tag, star or all records. Bucket and tag names refer to view IDs. The first view opens initially.
- Each item has a stable ID and title. Optional lead, byline, text, tags, presentation and property data drive richer layouts. Property values can be text, integers with a prefix or suffix, coloured badges or percentages. Text sorts lexically and percentages sort numerically.
- A command can emit an event, toggle read or star state, move an item with optional property updates, or open a form. Fields may use the selection as their initial value. Required fields block empty submissions.
- The host handles persistence and external operations through events. Navigation and item events include stable IDs. Command events include the action ID, an optional item ID and submitted values. Use `upsert` to insert or replace a complete item.
- Opening an unread item updates its count immediately. The unread list remains navigable until the filter is reapplied or data is rebuilt.

## JavaScript and TypeScript

Copy `web/dualui.js`, `web/dualui.d.ts` and `web/pkg/` together. Give the canvas a CSS width and height independent of its drawing buffer. Serve the module over localhost or HTTPS with the WASM content type `application/wasm`.

```js
import { mount } from "./dualui.js";

const host = await mount(document.querySelector("canvas"), {
  name: "Library",
  views: [{ id: "books", label: "Books", icon: "book", filter: "all" }],
  items: [{ id: "book-1", title: "First book", body: "Available today" }],
  commands: [{ id: "reserve", label: "Reserve", icon: "bookmark" }]
}, {
  onEvent(event, app) {
    if (event.kind === "command" && event.action === "reserve") {
      app.notify("Reservation requested");
    }
  }
});

host.upsert({ id: "book-2", title: "Second book", body: "On loan" });
// Call host.destroy() when the canvas is removed.
```

To overlap streaming WASM compilation with a data request, start `preload()` from `dualui.js` alongside the request with `Promise.all`. The following `mount` reuses the module.

See [the JS host](../web/demo.js) for a self-contained callback. `host.setPlatform("auto" | "desktop" | "ios" | "android")` changes presentation. `host.snapshot()` returns selection, view, sort and rendering diagnostics. Event handlers run in a microtask after the renderer releases its frame borrow.

## Native Rust

Add `dualui = { path = "../DualUI" }` to your application's dependencies. The crate re-exports the typed concept model. You can build an `AppSpec` directly in Rust or load JSON.

```rust
use dualui::{AppSpec, Options, run};

fn main() -> Result<(), String> {
    let spec = AppSpec::from_json(include_str!("projects.json"))?;
    run(spec, Options::default(), |_app, event| {
        println!("{event:?}");
    })
}
```

Use [the native example](../examples/mail.rs) for form submission. Existing egui hosts can create `DualUi::new` once, call `show(ui)` per frame and consume the returned event. The renderer installs the selected theme and font definitions in that egui context. For custom renderers, `crates/core` provides the UI-independent state and planner without any windowing or GPU dependencies.

## C and C++

Build the library with `cargo build --release --lib`. On Windows, link `target/release/dualui.dll.lib`, include [dualui.h](../include/dualui.h) and place `dualui.dll` beside your executable. See [host.c](../examples/host.c). Call `dualui_run` on the main thread with UTF-8 JSON and a callback. The call blocks until window close. Copy any callback bytes you need to retain. The C entry point supports event delivery. Runtime item updates are currently available in Rust and JavaScript.

## Live changes and inspection

Use `app.upsertMany(items)` or Rust `DualUi::upsert_many` for a batch. All items must have distinct IDs. The library validates and recalculates the batch before mutating rows and rebuilds the current sort and filter projection once. The [throughput example](../web/workflows.js) simulates a feed on demand.

Use `app.load(spec)` to replace a whole model in the existing browser host. This resets selection and local UI state. Rejected models leave the previous one mounted. [Account explorer](../web/accounts-worker.js) searches a synthetic directory in a worker and passes pages of at most 100 matches to the renderer. The initial page expands 12 templates into the first 100 accounts. The search bar filters loaded records.

[Studio](https://samg-coder.github.io/DualUI/studio.html) uses the same mount and load paths. Start with a template, edit the controls and drag labels to change their order. Arrow buttons provide a keyboard alternative. The JSON pane validates with Rust when you apply it. Save JSON writes the design. Actions in the preview are local and the preview omits the sample-specific JavaScript handlers.

The browser adapter exposes drag state, tooltip text, inspection, column ordering, filters and selection in `snapshot()`. Enable optional vibration for committed commands, edits and reorders with `haptics: true`. Support depends on device and browser. The adapter adds a polite status region for event announcements. It does not supply a complete accessible DOM representation of the canvas.

## Build and verify

The checkout uses Rust 1.95, the wasm32-unknown-unknown target, wasm-bindgen CLI 0.2.130 and Node.js. The test runner uses installed Microsoft Edge by default. Set `BROWSER_CHANNEL` to another installed Playwright Chromium channel if needed.

```powershell
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
npm.cmd ci
npm.cmd run build
cargo test --workspace --release
cargo clippy --workspace --all-targets --release -- -D warnings
npm.cmd test
cargo run --release --example native_probe
cargo run --release --example bench
node scripts/bench.mjs
```

The build also creates Brotli companions for the generated WASM and JS. The supplied development server negotiates them when available. The raw files work with a standard static server. See [performance notes](../PERFORMANCE.md) for the scope and limits of the measurements.

## Scope

This first implementation covers collection, detail, property, command and form workflows. Presentation is GPU-drawn. Phone styles are emulated within the renderer. No native iOS or Android packages are included. The web host requires WebGPU. The custom canvas still needs full screen-reader validation, wider font coverage and real phone testing, including software keyboards. The examples do not store edits across launches.

The bundled Inter typefaces are from `@expo-google-fonts/inter`. Lucide glyphs come from `lucide-icons`. See the [Inter](../assets/Inter-LICENSE.txt) and [Lucide](../assets/Lucide-LICENSE.txt) notices.
