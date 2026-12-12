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

On a phone, the grid becomes touch-sized records with a detail screen. Selection and edited values follow the record when the platform changes. Use a form command for phone data entry. Spreadsheet gestures and bulk selection are desktop features.

## Worksheet

| Action | Result |
| --- | --- |
| Click a heading | Sort numerically for numbers and progress. Click again to reverse. |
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
- Line and bar charts show up to 12 records per page. Donuts show up to six. Use the page arrows for the next group. The control shows one metric at a time.
- The browser follows the system reduced-motion preference. Use `host.setReducedMotion(true)` to reduce motion or omit its argument to resume following the system. Rust hosts call `ui.set_reduced_motion(true)`. Chart entry, board drops, switch movement and mobile page transitions settle without a permanent render loop.

## Boards and menus

On a wide [sales board](https://samg-coder.github.io/DualUI/app.html?example=pipeline), drag a card to a highlighted lane. A drop invokes the first available move command targeting that bucket, including its property changes. The source restrictions apply to dragging, context menus and toolbar actions. Narrow layouts use grouped lists and the same commands. Right-click a record to open it, copy its title or details, or invoke an available command on that record.

## Form fields

[Alert preferences](../web/examples/automation.json) demonstrates binding a field to an item property. The field's `property` supplies its initial value, with `prefix` as a fallback. Submitted values are strings. The host decides how to apply them.

| Input | Configuration and submitted value |
| --- | --- |
| `text`, `email`, `positive` | Text, an email-shaped address or a positive whole number. Set `multiline` on text for a larger editor. |
| `password` | Masked single line with press-and-hold reveal. Always starts empty. No property, prefix, source or multiline initialisation. |
| `checkbox`, `switch` | `"true"` or `"false"`. Required means the user must enable it. |
| `radio`, `select` | One string from the nonempty `options` array. |
| `slider`, `stepper` | An integer in the inclusive `min` to `max` range, defaulting to 0 through 100. |
| `date`, `time` | Validated text in YYYY-MM-DD or 24-hour HH:MM format. |

Use fictional text in the [password field demo](https://samg-coder.github.io/DualUI/app.html?example=credential). A password is passed to the host in the submit event. The sample discards it without writing it to a record, logs, network or storage. Masking protects the display only. Avoid logging command payloads. The library provides no credential vault, memory-zeroisation guarantee or authentication service.
