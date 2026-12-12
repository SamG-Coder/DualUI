# Enterprise example guide

[Browse the interactive gallery](https://samg-coder.github.io/DualUI/) · [Integration guide](integration.md) · [Theme guide](themes.md)

The examples exercise application design with fictional in-memory data. Each row links to a working WebGPU example and its complete JSON specification. Use **Try it** for the exercise, **Reset** to restore the starting data and the platform picker to compare presentations. On phones, open the first record to see its actions.

## Controls & analytics

[Control reference](controls.md)

| Example | Challenge | Exercise | Model |
| --- | --- | --- | --- |
| [Revenue forecast](https://samg-coder.github.io/DualUI/app.html?example=forecast) | Model monthly revenue with live chart updates and undo across a pasted range. | Select the first Forecast cell and paste two columns of whole numbers from a spreadsheet. Try Undo, switch metrics and open Details. On a phone tap a bar to inspect the month. | [Editable chart](../web/examples/forecast.json) |
| [Production worksheet](https://samg-coder.github.io/DualUI/app.html?example=production) | Reorder columns, resize a work queue and paste batches into typed cells. | Drag a header or its divider. Shift-click checkboxes for a range. Copy rows as TSV, or double-click Units. Right-click a cell to paste and use Ctrl+Z to undo. | [Worksheet](../web/examples/production.json) |
| [Demand trends](https://samg-coder.github.io/DualUI/app.html?example=traffic) | Compare volume and returns by month and drill into the records behind a spike. | Select a point to inspect the month. Click Orders to cycle to Returns or Delivery, then try bar and donut views. Choose a channel to filter the series. | [Line chart](../web/examples/traffic.json) |
| [Cost allocation](https://samg-coder.github.io/DualUI/app.html?example=mix) | Inspect the share of spending assigned to each service and compare usage. | Select a slice or legend entry to inspect ownership. Cycle from Spend to Seats and switch to bars to compare values. The centre total covers the displayed slices. | [Donut chart](../web/examples/mix.json) |
| [Password field](https://samg-coder.github.io/DualUI/app.html?example=credential) | Try masking, press-to-reveal and required acknowledgement with fictional input. | Choose Test field. Enter a made-up password only. Hold the eye to reveal it, tick the acknowledgement and apply. This sample does not sign in, save or send the text. | [Password](../web/examples/credential.json) |
| [Alert preferences](https://samg-coder.github.io/DualUI/app.html?example=automation) | Set a threshold, delivery route, frequency and quiet hours in one validated form. | Open Configure. Drag the threshold, choose a delivery route and scroll the form to change frequency, start date and time. Apply to update this rule locally. | [Form controls](../web/examples/automation.json) |

## Workplace

| Example | Challenge | Exercise | Model |
| --- | --- | --- | --- |
| [Mail](https://samg-coder.github.io/DualUI/app.html?example=mail&theme=light) | Triage unread conversations, open a presentation and send a local reply. | Open the roadmap, browse its slides, then reply and check Sent. | [Inbox](../web/mail.json) |
| [Project tracker](https://samg-coder.github.io/DualUI/app.html?example=projects&theme=light) | Sort work by progress and keep the selected task visible during updates. | Sort by Progress. Complete a task, then reopen it from Completed. | [Data grid](../web/projects.json) |
| [Team calendar](https://samg-coder.github.io/DualUI/app.html?example=calendar&theme=forest) | Reschedule appointments between days without losing context. | Collapse a day, pick a meeting, then move it to another day. | [Agenda](../web/examples/calendar.json) |
| [Document library](https://samg-coder.github.io/DualUI/app.html?example=documents&theme=plum) | Organise files in expandable folders and publish reviewed versions. | Expand Drafts, submit a document for review and publish it. | [Folders](../web/examples/documents.json) |

## Sales & service

| Example | Challenge | Exercise | Model |
| --- | --- | --- | --- |
| [Sales pipeline](https://samg-coder.github.io/DualUI/app.html?example=pipeline) | Drag opportunities between permitted sales stages or use a contextual action. | Drag Northwind into Proposal and then Won. Try dropping another qualified deal straight into Won. On phones open a deal and use its stage action. | [Board](../web/examples/pipeline.json) |
| [Support desk](https://samg-coder.github.io/DualUI/app.html?example=support&theme=light) | Spot overloaded queues and escalate high-priority tickets. | Select Open in the summary, escalate a ticket and resolve it in Escalated. | [Dashboard](../web/examples/support.json) |
| [Subscriptions](https://samg-coder.github.io/DualUI/app.html?example=renewals&theme=plum) | Review expiring contracts and route exceptions to an account owner. | Sort by Seats and move a large renewal into negotiation. | [Data grid](../web/examples/renewals.json) |
| [Customer directory](https://samg-coder.github.io/DualUI/app.html?example=contacts&theme=forest) | Validate contact changes and update a searchable account record. | Edit an email address. An invalid address blocks Save. Search for the new value. | [Data grid](../web/examples/contacts.json) |

## Finance

| Example | Challenge | Exercise | Model |
| --- | --- | --- | --- |
| [Expense approvals](https://samg-coder.github.io/DualUI/app.html?example=expenses&theme=forest) | Approve claims or return them for clarification. | Return the travel claim, then resubmit it. Compare the totals across queues. | [Dashboard](../web/examples/expenses.json) |
| [Invoice matching](https://samg-coder.github.io/DualUI/app.html?example=invoices&theme=forest) | Compare billed and expected amounts before posting. | Flag a mismatch, open the Disputed queue and match the corrected invoice. | [Data grid](../web/examples/invoices.json) |
| [Budget monitor](https://samg-coder.github.io/DualUI/app.html?example=budgets&theme=plum) | Compare utilisation and investigate cost centres near their limit. | Sort by Used, select a cost centre and record another expense. | [Dashboard](../web/examples/budgets.json) |
| [Purchase orders](https://samg-coder.github.io/DualUI/app.html?example=purchase&theme=light) | Route requisitions through approval and goods receipt. | Approve a requisition and receive the order from the Ordered lane. | [Board](../web/examples/purchase.json) |

## Operations

| Example | Challenge | Exercise | Model |
| --- | --- | --- | --- |
| [Inventory control](https://samg-coder.github.io/DualUI/app.html?example=stock&theme=dark) | Receive stock and recalculate reorder alerts. | Receive 20 units of packing tape and check that it moves out of Low. | [Dashboard](../web/examples/stock.json) |
| [Order fulfilment](https://samg-coder.github.io/DualUI/app.html?example=orders&theme=forest) | Track each order from picking to delivery. | Pack an order, then dispatch it and check Shipped. | [Board](../web/examples/orders.json) |
| [Field dispatch](https://samg-coder.github.io/DualUI/app.html?example=dispatch&theme=plum) | Reassign service appointments between crews. | Move a morning call to Crew B, then inspect the new schedule. | [Agenda](../web/examples/dispatch.json) |
| [Quality inspections](https://samg-coder.github.io/DualUI/app.html?example=quality&theme=light) | Separate failed checks from batches ready for release. | Send an inspection for rework, request another check and release the batch. | [Data grid](../web/examples/quality.json) |

## People

| Example | Challenge | Exercise | Model |
| --- | --- | --- | --- |
| [Recruitment](https://samg-coder.github.io/DualUI/app.html?example=hiring&theme=plum) | Coordinate candidates across interview stages. | Move a candidate to interview and then issue an offer. | [Board](../web/examples/hiring.json) |
| [Leave requests](https://samg-coder.github.io/DualUI/app.html?example=leave&theme=forest) | Review overlapping absences against a team calendar. | Open a request, move it to Approved or Declined and review the decision. | [Agenda](../web/examples/leave.json) |
| [Onboarding](https://samg-coder.github.io/DualUI/app.html?example=onboarding&theme=dark) | Track outstanding induction work across departments. | Finish a checklist and watch the employee move to Ready. | [Dashboard](../web/examples/onboarding.json) |
| [Timesheets](https://samg-coder.github.io/DualUI/app.html?example=time&theme=light) | Enter hours, submit a weekly total and sign it off. | Log three hours against a draft, submit the week and approve it. | [Data grid](../web/examples/time.json) |

## IT & governance

| Example | Challenge | Exercise | Model |
| --- | --- | --- | --- |
| [Incident response](https://samg-coder.github.io/DualUI/app.html?example=incidents&theme=dark) | Assign service interruptions and follow work through recovery. | Start an investigation, then resolve the incident. | [Board](../web/examples/incidents.json) |
| [Asset register](https://samg-coder.github.io/DualUI/app.html?example=assets&theme=plum) | Manage asset custody across stock, loans and repairs. | Issue a device, flag it for service and return it to stock. | [Folders](../web/examples/assets.json) |
| [Access reviews](https://samg-coder.github.io/DualUI/app.html?example=access&theme=contrast) | Review simulated role requests and record a decision. | Grant a request, inspect Granted and revoke it. This changes demo data only. | [Data grid](../web/examples/access.json) |
| [Audit review](https://samg-coder.github.io/DualUI/app.html?example=audit&theme=light) | Inspect an event history and mark entries for follow-up. | Flag an event, filter to Flagged and add a review note. | [Agenda](../web/examples/audit.json) |

## Data management

| Example | Challenge | Exercise | Model |
| --- | --- | --- | --- |
| [100,000 records](https://samg-coder.github.io/DualUI/app.html?example=scale&theme=dark) | Explore a virtualised directory with six figures of searchable records. | Search for #99999, clear the query and sort by Score. | [Data grid](../web/examples/scale.json) |
| [Import review](https://samg-coder.github.io/DualUI/app.html?example=import&theme=forest) | Stage pasted rows and quarantine duplicate codes or missing values. | Choose Import rows. Paste one code,name pair per line, then review duplicate and incomplete rows. | [Dashboard](../web/examples/import.json) |
| [Report export](https://samg-coder.github.io/DualUI/app.html?example=report&theme=light) | Export the visible result set in the current filter and sort order. | Search for East, sort by Revenue and download the matching rows as CSV. | [Data grid](../web/examples/report.json) |
| [Sync conflicts](https://samg-coder.github.io/DualUI/app.html?example=conflicts&theme=plum) | Compare two versions of a record and choose the value to keep. | Read the local and remote values. Choose one and review the resolution in the detail pane. | [Dashboard](../web/examples/conflicts.json) |

## Where the examples stop

The renderer provides selection, stage transitions, sorting, lane grouping, form input and validation. [The example host](../web/workflows.js) supplies the business rules for computed values, matching, importing, export and resolving competing edits. The native viewer demonstrates built-in actions and emits the host events. The browser exercises include the extra JavaScript business rules.

- Access reviews illustrate a decision flow. They never provision accounts or enforce permissions.
- Conflict resolution compares supplied versions locally. It has no network transport, durable queue or shared editing server.
- The audit example appends session notes. It does not implement a tamper-resistant audit store.
- Import accepts simple unquoted code and name pairs, up to 500 lines per operation. Export downloads a local CSV of the filtered records.
- Calendar and dispatch demonstrate grouped scheduling. They do not send invitations or resolve time zones.

## Remaining engineering work

Server authentication and authorisation, transactional persistence, collaboration, offline transport, internationalisation and right-to-left layouts, screen-reader support, keyboard-only audits, printing, native mobile packaging and physical-device validation remain open. The current catalogue groups files one level deep. Large nested trees, dockable workspaces, spreadsheet formulas, cross-sheet references and server-backed batch operations need additional patterns. The editable grid supports local selection, summaries, rectangular paste and single-step undo.
