<div align="center">

<img src="web/mark.svg" width="46" alt="">

# Dual UI

**Adaptive enterprise interfaces in Rust, with native wgpu and WebAssembly WebGPU hosts.**

[![CI](https://github.com/SamG-Coder/DualUI/actions/workflows/ci.yml/badge.svg)](https://github.com/SamG-Coder/DualUI/actions/workflows/ci.yml)
[![MIT](https://img.shields.io/badge/license-MIT-1d63ce)](LICENSE)
[![Examples](https://img.shields.io/badge/live_examples-40-04775c)](https://samg-coder.github.io/DualUI/)

[**Explore the portfolio**](https://samg-coder.github.io/DualUI/) · [**Open Studio**](https://samg-coder.github.io/DualUI/studio.html) · [Example guide](docs/examples.md) · [Integration](docs/integration.md) · [Controls](docs/controls.md) · [Themes](docs/themes.md) · [Performance](PERFORMANCE.md)

[![Projects on desktop and iOS](previews/portfolio.png)](https://samg-coder.github.io/DualUI/app.html?example=projects)

</div>

Define a collection, its properties, the commands people can use and the transitions between states. Dual UI chooses the presentation for the available space. Select a record in the [project tracker](https://samg-coder.github.io/DualUI/app.html?example=projects), sort by progress and switch to iOS or Android. The open task follows you into a touch-sized detail view.

## Try the shared controls

- [Inspect a donut chart](https://samg-coder.github.io/DualUI/app.html?example=mix) with a mouse or finger. Drag outside the ring to move the underlying record. On a phone, drag a row by its grip or swipe left for actions.
- [Plan a release](https://samg-coder.github.io/DualUI/app.html?example=planner) across Gantt, day, week, month and table views. Drop a bar on a new date or resize its end.
- [Try the pricing workbook](https://samg-coder.github.io/DualUI/app.html?example=workbook) for chained formulas, conditional formatting, range selection, fill handles and XLSX export.
- [Open Studio](https://samg-coder.github.io/DualUI/studio.html) to customise an example, rearrange navigation or columns, preview a phone layout, and save your model. The JSON pane uses the same Rust validator as the library.

- [Edit a forecast](https://samg-coder.github.io/DualUI/app.html?example=forecast) and watch the chart update. Switch between line, bar and donut charts, or pick a point to inspect its record.
- [Open a worksheet](https://samg-coder.github.io/DualUI/app.html?example=production), resize and reorder columns, select rows with Shift, or paste a range and undo it. The desktop grid shares data with the phone list.
- [Drag a deal](https://samg-coder.github.io/DualUI/app.html?example=pipeline) into the next permitted stage. Right-click a record to copy details or run a command.
- [Configure an alert](https://samg-coder.github.io/DualUI/app.html?example=automation) with switches, choices, a slider, a stepper and date and time validation. [Try password masking](https://samg-coder.github.io/DualUI/app.html?example=credential) using fictional text.

The [control reference](docs/controls.md) includes a complete JSON example, event shapes, limits and reduced-motion options.

## Example portfolio

The [40 live examples](docs/examples.md) use fictional data and run in memory. Each includes a short exercise, the JSON specification and controls for changing the theme. A WebGPU browser is required for interactive examples. The gallery and source files work without it.

| [Revenue forecast](https://samg-coder.github.io/DualUI/app.html?example=forecast) | [Alert preferences](https://samg-coder.github.io/DualUI/app.html?example=automation) |
| --- | --- |
| [![Interactive chart and editable worksheet](web/shots/forecast.jpg)](https://samg-coder.github.io/DualUI/app.html?example=forecast) | [![Validated configuration form](web/shots/automation.jpg)](https://samg-coder.github.io/DualUI/app.html?example=automation) |

| [Sales pipeline](https://samg-coder.github.io/DualUI/app.html?example=pipeline&theme=dark) | [Expense approvals](https://samg-coder.github.io/DualUI/app.html?example=expenses&theme=forest) |
| --- | --- |
| [![Dark sales board](web/shots/pipeline.jpg)](https://samg-coder.github.io/DualUI/app.html?example=pipeline&theme=dark) | [![Forest dashboard](web/shots/expenses.jpg)](https://samg-coder.github.io/DualUI/app.html?example=expenses&theme=forest) |
| Move deals from qualification to a proposal and a win. | Return or approve a claim and watch the queue totals change. |
| **[Team calendar](https://samg-coder.github.io/DualUI/app.html?example=calendar)** | **[Document library](https://samg-coder.github.io/DualUI/app.html?example=documents&theme=plum)** |
| [![Team agenda](web/shots/calendar.jpg)](https://samg-coder.github.io/DualUI/app.html?example=calendar) | [![Document folders](web/shots/documents.jpg)](https://samg-coder.github.io/DualUI/app.html?example=documents&theme=plum) |
| Reschedule appointments across grouped days. | Move a revision from draft through review to publication. |

| Area | Examples |
| --- | --- |
| Controls & analytics | [Revenue forecast](https://samg-coder.github.io/DualUI/app.html?example=forecast) · [Production worksheet](https://samg-coder.github.io/DualUI/app.html?example=production) · [Demand trends](https://samg-coder.github.io/DualUI/app.html?example=traffic) · [Cost allocation](https://samg-coder.github.io/DualUI/app.html?example=mix) · [Password field](https://samg-coder.github.io/DualUI/app.html?example=credential) · [Alert preferences](https://samg-coder.github.io/DualUI/app.html?example=automation) · [Event editor](https://samg-coder.github.io/DualUI/app.html?example=editors) · [Live throughput](https://samg-coder.github.io/DualUI/app.html?example=comparison) |
| Workplace | [Mail](https://samg-coder.github.io/DualUI/app.html?example=mail&theme=light) · [Project tracker](https://samg-coder.github.io/DualUI/app.html?example=projects&theme=light) · [Team calendar](https://samg-coder.github.io/DualUI/app.html?example=calendar&theme=forest) · [Document library](https://samg-coder.github.io/DualUI/app.html?example=documents&theme=plum) · [Document workspace](https://samg-coder.github.io/DualUI/app.html?example=workspace) |
| Sales & service | [Sales pipeline](https://samg-coder.github.io/DualUI/app.html?example=pipeline&theme=dark) · [Support desk](https://samg-coder.github.io/DualUI/app.html?example=support&theme=light) · [Subscriptions](https://samg-coder.github.io/DualUI/app.html?example=renewals&theme=plum) · [Customer directory](https://samg-coder.github.io/DualUI/app.html?example=contacts&theme=forest) |
| Finance | [Expense approvals](https://samg-coder.github.io/DualUI/app.html?example=expenses&theme=forest) · [Invoice matching](https://samg-coder.github.io/DualUI/app.html?example=invoices&theme=forest) · [Budget monitor](https://samg-coder.github.io/DualUI/app.html?example=budgets&theme=plum) · [Purchase orders](https://samg-coder.github.io/DualUI/app.html?example=purchase&theme=light) · [Pricing workbook](https://samg-coder.github.io/DualUI/app.html?example=workbook) |
| Operations | [Inventory control](https://samg-coder.github.io/DualUI/app.html?example=stock&theme=dark) · [Order fulfilment](https://samg-coder.github.io/DualUI/app.html?example=orders&theme=forest) · [Field dispatch](https://samg-coder.github.io/DualUI/app.html?example=dispatch&theme=plum) · [Quality inspections](https://samg-coder.github.io/DualUI/app.html?example=quality&theme=light) · [Resource planner](https://samg-coder.github.io/DualUI/app.html?example=planner) |
| People | [Recruitment](https://samg-coder.github.io/DualUI/app.html?example=hiring&theme=plum) · [Leave requests](https://samg-coder.github.io/DualUI/app.html?example=leave&theme=forest) · [Onboarding](https://samg-coder.github.io/DualUI/app.html?example=onboarding&theme=dark) · [Timesheets](https://samg-coder.github.io/DualUI/app.html?example=time&theme=light) |
| IT & governance | [Incident response](https://samg-coder.github.io/DualUI/app.html?example=incidents&theme=dark) · [Asset register](https://samg-coder.github.io/DualUI/app.html?example=assets&theme=plum) · [Access reviews](https://samg-coder.github.io/DualUI/app.html?example=access&theme=contrast) · [Audit review](https://samg-coder.github.io/DualUI/app.html?example=audit&theme=light) |
| Data management | [100,000 records](https://samg-coder.github.io/DualUI/app.html?example=scale&theme=dark) · [Import review](https://samg-coder.github.io/DualUI/app.html?example=import&theme=forest) · [Report export](https://samg-coder.github.io/DualUI/app.html?example=report&theme=light) · [Sync conflicts](https://samg-coder.github.io/DualUI/app.html?example=conflicts&theme=plum) · [Account explorer](https://samg-coder.github.io/DualUI/app.html?example=worker) |

## Quick start

### Native Rust

With Rust 1.95 or newer, run the mail app or pass any example specification to the viewer.

```sh
git clone https://github.com/SamG-Coder/DualUI.git
cd DualUI
cargo run --release --example mail
cargo run --release --example viewer -- web/examples/pipeline.json
```

Run `cargo run --release --example viewer` for the built-in revenue forecast. The native viewer implements built-in actions. Application-specific callbacks such as CSV export are implemented in the [JavaScript example host](web/workflows.js). Press **F6** to change theme or **F7** for compact rows in the native preview.

### WebGPU and JavaScript

Use Node.js 24 and the CLI version matching Cargo.lock. On Windows with restricted PowerShell scripts, use `npm.cmd` for the commands below.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
npm ci
npm run build
npm start
```

Open [the local gallery](http://127.0.0.1:4173/). To embed the library, copy `web/dualui.js`, `web/dualui.d.ts` and `web/pkg` together, then supply a canvas with an explicit CSS size.

```js
import { mount } from "./dualui.js";

const app = await mount(document.querySelector("canvas"), {
  name: "Requests",
  views: [
    { id: "open", label: "Open", icon: "inbox", count: "total" },
    { id: "done", label: "Completed", icon: "check" }
  ],
  items: [{ id: "r1", title: "Review supplier quote", bucket: "open" }],
  commands: [{
    id: "finish", label: "Complete", icon: "check",
    effect: { kind: "move", to: "done" }
  }]
}, { theme: "forest", onEvent: event => console.log(event.kind) });

app.setTheme("dark");
app.setDensity("compact");
```

## Architecture

| Layer | Responsibility |
| --- | --- |
| [dualui-core](crates/core/src) | Typed specifications, validation, adaptive planning, search, sort, grouped projections and state transitions |
| [Renderer](src) | Custom egui presentations, virtualised rows, grouped lanes, forms and palette tokens |
| [Native](src/native.rs) | eframe and wgpu, Rust embedding and a [C ABI](include/dualui.h) |
| [Web](web/dualui.js) | wasm-bindgen, typed JS bridge, WebGPU canvas, high-DPI sizing and callbacks |

[The theme guide](docs/themes.md) covers Light, Dark, Forest, Plum, High contrast and System. [The performance notes](PERFORMANCE.md) separate CPU preparation, browser scheduling and GPU validation for a 100,000-record workload.

## Status

This is an early library for desktop and phone workflows. Mobile interfaces are GPU-drawn, with iOS-style and Android-style controls. Physical-device testing, native mobile packaging and comprehensive accessibility validation are outstanding. The samples simulate enterprise decisions locally. They do not implement production identity, storage or synchronisation services. See the [coverage boundaries](docs/examples.md#where-the-examples-stop).

## Contributing and licence

See [CONTRIBUTING.md](CONTRIBUTING.md) for the example format and checks. Dual UI is released under the [MIT licence](LICENSE). Inter and Lucide retain their respective [font](assets/Inter-LICENSE.txt) and [icon](assets/Lucide-LICENSE.txt) notices.
