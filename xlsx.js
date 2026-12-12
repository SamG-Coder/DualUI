// A small, uncompressed OOXML workbook for the pricing example.
// User-entered strings always remain inline text. Only the two schema formulas run.
const encoder=new TextEncoder();
function crc32(data){
  let crc=-1;
  for(const byte of data){
    crc^=byte;
    for(let n=0;n<8;n++)crc=(crc>>>1)^((crc&1)?0xedb88320:0);
  }
  return (crc^-1)>>>0;
}
function header(...fields){
  const bytes=[];
  for(const [v,n] of fields) for(let i=0;i<n;i++)bytes.push((v>>>(8*i))&255);
  return Uint8Array.from(bytes);
}
function archive(files){
  const entries=[],directory=[];
  let offset=0,count=0,centralSize=0;
  for(const [path,xml] of Object.entries(files)){
    const data=encoder.encode(xml),name=encoder.encode(path);
    const common=[[20,2],[0,2],[0,2],[0,2],[33,2],[crc32(data),4],[data.length,4],[data.length,4],[name.length,2],[0,2]];
    const local=header([0x04034b50,4],...common);
    const central=header([0x02014b50,4],[20,2],...common,[0,2],[0,2],[0,2],[0,4],[offset,4]);
    entries.push(local,name,data);
    directory.push(central,name);
    offset+=local.length+name.length+data.length;
    centralSize+=central.length+name.length;
    count++;
  }
  const end=header([0x06054b50,4],[0,4],[count,2],[count,2],[centralSize,4],[offset,4],[0,2]);
  return new Blob([...entries,...directory,end],{type:"application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"});
}
const xml=value=>String(value).replace(/[\x00-\x08\x0b\x0c\x0e-\x1f]/g,"").replaceAll("&","&amp;").replaceAll("<","&lt;").replaceAll(">","&gt;").replaceAll('"',"&quot;");
const ns="http://schemas.openxmlformats.org/";
const rel=ns+"officeDocument/2006/relationships";
const sheet=ns+"spreadsheetml/2006/main";
const relationships=inner=>'<Relationships xmlns="'+ns+'package/2006/relationships">'+inner+"</Relationships>";
const link=(i,type,path)=>'<Relationship Id="rId'+i+'" Type="'+rel+'/'+type+'" Target="'+path+'"/>';
const inline=x=>'<c t="inlineStr"><is><t xml:space="preserve">'+xml(x)+'</t></is></c>';
function number(v,formula=""){return '<c>'+(formula?'<f>'+formula+'</f>':'')+'<v>'+Number(v.number)+'</v></c>'}
export function pricingBook(spec,app){
  const sheets=spec.views.filter(v=>v.id!=="all");
  const files={};
  const part=(path,type)=>'<Override PartName="/xl/'+path+'" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.'+type+'+xml"/>';
  files["[Content_Types].xml"]='<Types xmlns="'+ns+'package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/>'+part("workbook.xml","sheet.main")+sheets.map((_,i)=>part("worksheets/sheet"+(i+1)+".xml","worksheet")).join("")+"</Types>";
  files["_rels/.rels"]=relationships(link(1,"officeDocument","xl/workbook.xml"));
  files["xl/workbook.xml"]='<workbook xmlns="'+sheet+'" xmlns:r="'+rel+'"><sheets>'+sheets.map((v,i)=>'<sheet name="'+xml(v.label)+'" sheetId="'+(i+1)+'" r:id="rId'+(i+1)+'"/>').join("")+'</sheets></workbook>';
  files["xl/_rels/workbook.xml.rels"]=relationships(sheets.map((_,i)=>link(i+1,"worksheet","worksheets/sheet"+(i+1)+".xml")).join(""));
  const items=spec.items.map(x=>app.item(x.id));
  sheets.forEach((v,i)=>{
    const headers=["Item",...spec.properties.map(p=>p.label)].map(inline).join("");
    const rows=items.filter(row=>row.bucket===v.id).map((row,j)=>{
      const n=j+2,a=row.values;
      return "<row>"+inline(row.title)+number(a.qty)+number(a.rate)+number(a.gross,"B"+n+"*C"+n)+number(a.cost)+number(a.margin,"D"+n+"-E"+n)+inline(a.owner)+"</row>";
    });
    files["xl/worksheets/sheet"+(i+1)+".xml"]='<worksheet xmlns="'+sheet+'"><cols><col min="1" max="7" width="19" customWidth="1"/></cols><sheetData><row>'+headers+'</row>'+rows.join("")+"</sheetData></worksheet>";
  });
  return archive(files);
}
