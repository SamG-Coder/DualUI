# Controls in one model

[Edit a live forecast](https://samg-coder.github.io/DualUI/app.html?example=forecast) · [Open the worksheet](https://samg-coder.github.io/DualUI/app.html?example=production) · [View the Rust types](../crates/core/src/model.rs)

Charts and worksheets read the same filtered rows, properties and selection. This specification runs in either host. Try changing the first value to 120, then select the other bar.

```json
{
  "name": "Planning",
  "views": [{ "id": "all", "label": "Forecast", "filter": "all" }],
  "properties": [{ "id": "units", "label": "Units" }],
  "chart": { "kind": "bar", "metric": "units" },
  "grid": { "editable": ["units"] },
  "items": [
    { "id": "jan", "title": "January", "values": { "units": { "number": 80 } } },
    { "id": "feb", "title": "February", "values": { "units": { "number": 95 } } }
  ]
}
```

On a phone, the grid becomes touch-sized records with a detail screen. Selection and edited values follow the record when the platform changes. Use the table icon to work directly with the phone worksheet. Tap a cell to activate it, then tap it again to edit or drag from the active cell to select a range. An inactive cell leaves swiping available for scrolling.

## Worksheet

| Action | Result |
| --- | --- |
| Click a heading | Sort numerically for numbers and progress. Click again to reverse. |
| Shift-click another heading | Add a secondary sort. Repeat to change its direction. |
| Right-click a heading | Filter by text or a comparison such as `>=70`, group by the column, adjust sorting or reset the width. The toolbar reset clears the entire projection. |
| Drag a cell range or Shift-click a second cell | Copy a rectangle as tab-separated text with the copy shortcut or **Copy cells**. |
| Drag the small square on an editable cell vertically | Fill the column with that value. An invalid destination rejects the entire change. |
| Drag a heading or divider | Move or resize a column. The title stays pinned during horizontal scrolling. |
| Double-click an editable cell or press F2 | Edit in place. Enter commits and Escape cancels. Pencil icons mark editable columns. |
| Check rows or Shift-click a second checkbox | Select a range. The footer shows sums for up to three numeric columns. The header checkbox selects all filtered rows. |
| Copy rows | Copy the checked records or the current record, including titles, in display order as tab-separated text. |
| Right-click a cell | Copy a value or rows, edit, paste a rectangle at this cell or undo the last change. |
| Paste a spreadsheet range | Use the system paste shortcut with an editable starting cell selected. The range follows the current sort and column order. Read-only and invalid cells reject the entire edit. |
| Ctrl+Z or Command+Z | Undo the last edit or paste. A host replacement or command clears undo. |
| Details | Toggle the record inspector on a wide desktop. |

Set `grid.editable` explicitly. Editable types are text, integer and percentage. Badges remain read-only. A paste accepts up to 10,000 cells, tab separators and one record per line. Copying rows includes read-only fields, so use an editable subset when pasting back. Clipboard text is plain data. A browser may require clipboard permission for menu paste. The keyboard shortcut uses the browser paste event.

An edit produces `{ "kind": "edit", "items": ["jan"] }` with the changed IDs. Read fresh records with `app.item(id)` in JS or `ui.session.item(id)` in Rust. The C event callback receives these IDs. Use Rust or JS when your host needs to query the updated records. The session validates changes as a batch, updates its search index and rebuilds the projection once. Storage and server reconciliation belong to the host.

## Charts and motion

[Demand trends](https://samg-coder.github.io/DualUI/app.html?example=traffic) and [cost allocation](https://samg-coder.github.io/DualUI/app.html?example=mix) use the same chart control.

- Add `chart` to a records or dashboard specification. Use a numeric or percentage property for the metric. Click the metric name to cycle numeric columns and choose a line, bar or donut from the chart toolbar.
- The plot follows filtering and sort order. Click a bar, line point, slice or legend to select its record. Hover over a Cartesian point for the exact value. Donut shares use the displayed page of nonnegative values with a positive total.
- Line and bar charts show up to 12 records per page. Donuts show up to six. Use the page arrows for the next group. Use the overflow menu to zoom, reset, compare two lines, stack bars or plot paired values as a scatter plot. Two-series modes pair the current metric with another numeric property in declaration order. See [Live throughput](../web/examples/comparison.json).
- Move the pointer or slide a finger around a ring or across the plot to inspect exact values. Scrubbing stays in the chart. Drag outside it to pick up the record where the gesture began. Donut legend entries are separate grab targets. A chart with keyboard focus accepts Left and Right.
- The browser follows the system reduced-motion preference. Use `host.setReducedMotion(true)` to reduce motion or omit its argument to resume following the system. Rust hosts call `ui.set_reduced_motion(true)`. Chart entry, board drops, switch movement and mobile page transitions settle without a permanent render loop.

## Boards and menus

On a wide [sales board](https://samg-coder.github.io/DualUI/app.html?example=pipeline), drag a card to a highlighted lane. A drop invokes the first available move command targeting that bucket, including its property changes. The source restrictions apply to dragging, context menus and toolbar actions. Narrow layouts use grouped lists and the same commands. Right-click a record to open it, copy its title or details, or invoke an available command on that record.

## Mouse, keyboard and touch

- Hover, focus or hold a control to show its tooltip. Set `tooltips` on the spec to customise the detail by item, field, column, command or view ID. Use help text only. Never supply confidential values.
- On touch layouts, drag the six-dot grip so the rest of a row can still scroll. Tap the grip or swipe a row left to open its actions. Use Shift+F10 for the selected record. Swipe from the left edge of details to go back. Pull down from the list header to emit a `refresh` event with the view ID.
- The floating preview follows the mouse or finger. Release over an allowed lane, navigation entry, action or insertion line. Escape, losing focus or a cancelled gesture abandons the drag. The bottom tray includes available moves, **Open** and **Copy title**. Set `drop_target: true` on an item command to add it to the tray. [Event editor](../web/examples/editors.json) opens a form for the dropped record.
- Set `reorderable: true` to enable manual placement. Use Alt+Up or Alt+Down for the selected record. An explicit sort or grouping disables manual placement. Moving within a board, agenda or tree respects bucket boundaries. A successful move within the order emits `{ "kind": "reorder", "item": "a", "target": "b", "after": true }`. A workflow transition emits the normal command instead.
- Integrators drawing custom egui widgets can use [DragSession, DragObject and hint](../src/interaction.rs). Call `begin` once per frame, register each `source` with a click-and-drag response, and register `target` rectangles with permission checks. Apply the operation only when `target` returns true. Call `finish` after drawing all targets. Use the stable source ID to resolve current data.

## Workspace, schedule and workbook

[Document workspace](../web/examples/workspace.json) enables `workspace`. Opening documents adds tabs up to the available width. Drag the divider to resize, double-click it to reset, and choose a docking button to position the inspector on the left, right or in a movable window. Phones use the detail stack.

[Resource planner](../web/examples/planner.json) maps `schedule` to four columns. Date and time are ISO date and 24-hour text. Duration is a whole number of days from 1 through 366. Resource is a nonempty name. Include date, time and duration in `grid.editable`. Drag an assignment across the week, month or Gantt chart to change its start. Drag the end handle on a wide bar to resize. Day view snaps to hours. Use Table for exact values, short bars and resource changes. Each change uses the worksheet edit event and single-step undo. The examples operate on local calendar dates without timezone conversion, conflict detection or automatic dependency scheduling.

[Pricing workbook](../web/examples/workbook.json) has a sheet tab for each view. Formula definitions are evaluated in order on each row. Use `add`, `subtract`, `multiply` or integer `divide` with named numeric properties. Computed columns are read-only. Overflow, invalid operands and division by zero reject the batch. Rules compare values with strict `above` and `below` thresholds.

```json
{
  "editable": ["qty", "rate"],
  "formulas": [{"column":"gross", "left":"qty", "op":"multiply", "right":"rate", "prefix":"$"}],
  "rules": [{"column":"gross", "above":500, "tone":"teal"}]
}
```

The example's [XLSX writer](../web/xlsx.js) exports both pricing groups, including their current values and Excel formulas. It targets this specific schema. Arbitrary formula parsing, cross-sheet references and XLSX import are outside this sample.

## Form fields

[Alert preferences](../web/examples/automation.json) demonstrates binding a field to an item property. The field's `property` supplies its initial value, with `prefix` as a fallback. Submitted values are strings. The host decides how to apply them.

| Input | Configuration and submitted value |
| --- | --- |
| `text`, `email`, `positive` | Text, an email-shaped address or a positive whole number. Set `multiline` on text for a larger editor. |
| `password` | Masked single line with press-and-hold reveal. Always starts empty. No property, prefix, source or multiline initialisation. |
| `checkbox`, `switch` | `"true"` or `"false"`. Required means the user must enable it. |
| `radio`, `select` | One string from the nonempty `options` array. |
| `slider`, `stepper` | An integer in the inclusive `min` to `max` range, defaulting to 0 through 100. |
| `date`, `time` | Type a date or time, choose a day on a calendar or pick hours and minutes. Stored as YYYY-MM-DD and HH:MM. |
| `color` | Colour picker or six-digit hex text with a leading #. |
| `autocomplete` | Filter suggestions from `options` as you type. Accepts free text. |
| `masked` | Set a mask such as `AA-###` with A for ASCII letters, # for digits and punctuation for separators. |
| `richtext` | Toolbar and preview for bold, italic and code spans. Stores plain text with inline markers. A field bound to `source: "body"` also enables formatted display in the detail pane. |

Use fictional text in the [password field demo](https://samg-coder.github.io/DualUI/app.html?example=credential). A password is passed to the host in the submit event. The sample discards it without writing it to a record, logs, network or storage. Masking protects the display only. Avoid logging command payloads. The library provides no credential vault, memory-zeroisation guarantee or authentication service.
