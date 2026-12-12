import {test} from "node:test";
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {workflow,prepare,csv} from "../web/workflows.js";
const sample=id=>JSON.parse(readFileSync(new URL("../web/examples/"+id+".json",import.meta.url)));

function setup(id) {
  const spec=sample(id), handler=workflow(id,spec);
  const store=new Map(spec.items.map(x=>[x.id,x]));
  const host={
    item:key=>structuredClone(store.get(key)),
    upsert:x=>store.set(x.id,x),
    notify:()=>{}
  };
  const key=spec.items[0].id;
  return {
    act:(action,values={})=>{
      handler({kind:"command",item:key,action,values},host);
      return host.item(key);
    },
    store
  };
}

test("stock receipts, budget limits and timesheet bounds",()=>{
  const stock=setup("stock").act("receive",{units:"20"});
  assert.equal(stock.bucket,"b");
  assert.equal(stock.values.metric.number,28);
  const budget=setup("budgets");
  assert.equal(budget.act("spend",{amount:"2600"}).bucket,"b");
  assert.equal(budget.act("spend",{amount:"4000"}).values.spent.number,20200);
  assert.equal(budget.act("spend",{amount:"20"}).bucket,"c");
  const hours=setup("time");
  assert.equal(hours.act("hours",{units:"3"}).values.metric.number,35);
  assert.equal(hours.act("hours",{units:"160"}).values.metric.number,35);
});

test("matching requires equal amounts",()=>{
  const finance=setup("invoices");
  assert.equal(finance.act("verify").bucket,"a");
  finance.act("correct",{amount:"7200"});
  assert.equal(finance.act("verify").bucket,"c");
});

test("import classifies incomplete and duplicate rows across batches",()=>{
  const {act,store}=setup("import");
  act("import",{rows:"P01,Duplicate\nS11,New\n,Missing"});
  act("import",{rows:"S11,Already added"});
  assert.deepEqual([1,2,3,4].map(n=>store.get("batch-"+n).bucket),["b","a","c","b"]);
});

test("report exports preserve provided order and quote unsafe cell values",()=>{
  const rows=sample("report").items.slice(0,2).reverse();
  rows[1].title='=1,"two"';
  const lines=csv(rows).split("\r\n");
  assert.equal(lines.length,3);
  assert.match(lines[1],/East direct/);
  assert.ok(lines[2].startsWith('"\'=1,""two"""'));
});

test("local conflict resolutions, review notes and corrected contact data",()=>{
  const conflict=setup("conflicts");
  assert.match(conflict.act("local").body,/local value\n12/);
  assert.match(conflict.act("remote").body,/remote value\n16/);
  const audit=setup("audit");
  audit.act("note",{note:"Start review"});
  assert.match(audit.act("note",{note:"Finish"}).body,/Start review[\s\S]+Finish/);
  assert.equal(setup("contacts").act("contact",{title:"Sofia Chen",byline:"new@example.com"}).byline,"new@example.com");
});

test("large dataset generation keeps stable IDs",()=>{
  const spec=prepare("scale",sample("scale"));
  assert.equal(spec.items.length,100000);
  assert.equal(new Set(spec.items.map(x=>x.id)).size,100000);
  assert.equal(spec.items.at(-1).title,"Account #99999");
});
