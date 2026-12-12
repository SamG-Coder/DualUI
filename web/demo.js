import { mount } from "./dualui.js";

const status = document.querySelector("output");
const params = new URLSearchParams(location.search);
const projects = params.get("example") === "projects";
let serial = 0;
try {
  const spec = await (await fetch(projects ? "./projects.json" : "./mail.json")).json();
  window.demo = await mount(document.querySelector("canvas"), spec, {
    platform: params.get("platform") ?? "auto",
    preview: params.get("preview") !== "off",
    onEvent(event, app) {
      if (event.kind !== "command") return;
      const { action, values } = event;
      if (["compose", "reply", "forward"].includes(action)) {
        app.upsert({
          id: "local-" + ++serial, title: values.subject, body: values.body,
          byline: "To " + values.to, lead: spec.account, bucket: "sent", meta: "Now"
        });
        app.notify("Saved to Sent in this demo");
      }
      if (action === "add") {
        app.upsert({id: "task-" + ++serial, title: values.title, body: values.notes,
          byline: spec.account, bucket: "active", values: {status:{label:"New",tone:"blue"}, progress:{percent:0}}, tone: "teal"});
        app.notify("Task created");
      }
      if (action === "delete") app.notify("Moved to Trash");
      if (action === "archive") app.notify("Moved to Archive");
      if (action === "complete") app.notify("Task completed");
    }
  });
  status.remove();
} catch (e) {
  status.textContent = "Dual UI couldn't start.\n" + String(e);
  console.error(e);
}
