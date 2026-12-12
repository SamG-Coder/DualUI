// Index a synthetic directory once, then send only one result page to the UI.
let index, matches;
self.onmessage=({data:{query,page,templates,serial}})=>{
  const entry=i=>templates[i%templates.length];
  const title=i=>entry(i).title.split(" #")[0]+" #"+String(i).padStart(5,"0");
  index??=Array.from({length:100000},(_,i)=>{
    const {region,owner}=entry(i).values;
    return (title(i)+" "+region+" "+owner).toLowerCase();
  });
  if(query!==null || !matches){
    const needle=(query??"").trim().toLowerCase();
    matches=[];
    for(let i=0;i<index.length;i++) if(index[i].includes(needle)) matches.push(i);
  }
  const size=100, pages=Math.ceil(matches.length/size);
  const current=Math.max(0,Math.min(pages-1,page));
  const items=matches.slice(current*size,(current+1)*size).map(i=>{
    const row=entry(i);
    return {...row,id:"account-"+i,title:title(i),values:{...row.values,orders:{number:i*43%197}}};
  });
  self.postMessage({items,current,pages,total:matches.length,serial});
};
