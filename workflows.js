// Example business logic lives in the consuming application. No data leaves this page.
export function prepare(id, spec) {
  if (id === "scale") {
    const seeds = spec.items;
    spec.items = Array.from({length:100000}, (_,i) => {
      const seed = seeds[i % seeds.length];
      return {...seed, id:"row-"+i, title:"Account #"+i,
        values:{ ...seed.values, metric:{number:(i*17)%101, suffix:" pts"} }};
    });
  }
  return spec;
}

function display(v) {
  if (typeof v === "string") return v;
  if (v.number !== undefined) return (v.prefix ?? "") + v.number + (v.suffix ?? "");
  return v.label ?? v.percent+"%";
}

export function csv(rows) {
  const quote = v => {
    const text = String(v).replaceAll('"','""');
    return '"' + (/^\s*[=+@-]/.test(text) ? "'" : "") + text + '"';
  };
  return [["Channel","Region","Revenue","Orders"], ...rows.map(x=>
    [x.title,x.values.state.label,x.values.metric.number,x.values.extra.number])]
    .map(line=>line.map(quote).join(",")).join("\r\n");
}

function download(rows) {
  const a = document.createElement("a");
  a.href = URL.createObjectURL(new Blob([csv(rows)],{type:"text/csv;charset=utf-8"}));
  a.download = "regional-sales.csv";
  a.click();
  setTimeout(()=>URL.revokeObjectURL(a.href),2000);
}

export function workflow(id,spec) {
  let serial = 0;
  const stage = (x,bucket) => {
    const {label,tone} = spec.views.find(v=>v.id===bucket);
    x.bucket = bucket;
    x.values.state = {label,tone};
  };
  return (event,app) => {
    if (event.kind!=="command") return;
    const {action,values:v} = event;
    if (action==="credential") {
      delete v.password;
      return app.notify("Demo input discarded");
    }
    if (action==="export") {
      download(app.rows());
      return;
    }
    if (action==="import") {
      const codes = new Set(spec.items.map(x=>x.values.metric));
      for (let i=1;i<=serial;i++) codes.add(app.item("batch-"+i).values.metric);
      const lines=v.rows.trim().split(/\r?\n/).filter(s=>s.trim());
      if (lines.length>500) return app.notify("Use up to 500 rows per import");
      for (const line of lines) {
        const [code,name,...rest]=line.split(",").map(s=>s.trim());
        const bucket=(!code || !name || rest.length)?"c":codes.has(code)?"b":"a";
        if(bucket==="a") codes.add(code);
        const x={id:"batch-"+ ++serial,title:name||"Missing name",byline:"Pasted rows",
          body:line, values:{metric:code||"Missing",extra:{a:"Valid",b:"Duplicate",c:"Invalid"}[bucket]}};
        stage(x,bucket);
        app.upsert(x);
      }
      return app.notify("Reviewed "+lines.length+" rows");
    }
    if (["compose","reply","forward"].includes(action)) {
      app.upsert({id:"local-"+ ++serial, title:v.subject, body:v.body,
        byline:"To "+v.to, lead:spec.account, bucket:"sent", meta:"Now"});
      return app.notify("Saved to Sent in this demo");
    }
    if (action==="add") {
      app.upsert({id:"task-"+ ++serial,title:v.title,body:v.notes,byline:spec.account,
        bucket:"active",values:{status:{label:"New",tone:"blue"},progress:{percent:0}},tone:"teal"});
      return app.notify("Task created");
    }
    const item=app.item(event.item);
    if (!item) return;
    const {metric,extra}=item.values;
    switch(action) {
      case "configure":
        item.values.threshold={percent:Number(v.percent)};
        item.values.channel=v.route;
        Object.assign(item.values,{mode:v.mode,start:v.start,limit:{number:Number(v.limit)},time:v.time,enabled:v.enabled});
        item.values.active=v.enabled==="true"?{label:"Active",tone:"teal"}:{label:"Paused",tone:"slate"};
        item.body=v.mode+" · "+v.route+"\nStarts "+v.start+" at "+v.time+
          "\nMaximum alerts per day "+v.limit+"\n\nThis rule runs in memory. No notifications are sent.";
        app.upsert(item);
        return app.notify("Preferences updated");
      case "contact":
        item.title=v.title.trim();
        item.byline=v.byline.trim();
        break;
      case "receive":
        metric.number+=Number(v.units);
        stage(item,metric.number>=extra.number?"b":"a");
        break;
      case "hours":
        if (metric.number+Number(v.units)>168) return app.notify("Weekly total exceeds 168 hours");
        metric.number+=Number(v.units);
        break;
      case "spend": {
        const spent=(item.values.spent?.number ?? Math.round(extra.percent*metric.number/100))+Number(v.amount);
        item.values.spent={number:spent,prefix:"$"};
        extra.percent=Math.min(100,Math.round(spent*100/metric.number));
        stage(item,spent>=metric.number?"c":spent>=0.8*metric.number?"b":"a");
        break;
      }
      case "correct":
        metric.number=Number(v.amount);
        stage(item,"a");
        break;
      case "verify":
        if(metric.number!==extra.number) return app.notify("Resolve the amount mismatch first");
        stage(item,"c");
        break;
      case "note":
        item.body+="\n\nReview note\n"+v.note;
        break;
      case "local":
      case "remote": {
        const local=action==="local";
        stage(item,local?"b":"c");
        item.body=spec.items.find(x=>x.id===item.id).body+"\n\nKept "+action+" value\n"+display(local?metric:extra);
        break;
      }
      default:
        if (action.startsWith("move-")) app.notify("Moved to "+item.values.state.label);
        if (action==="delete") app.notify("Moved to Trash");
        if (action==="archive") app.notify("Moved to Archive");
        if (action==="complete") app.notify("Task completed");
        return;
    }
    item.meta=display(metric);
    app.upsert(item);
    app.notify("Updated "+item.title);
  };
}
