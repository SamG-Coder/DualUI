export type Platform = "auto" | "desktop" | "ios" | "android";
export type Tone = "blue" | "violet" | "teal" | "rose" | "amber" | "indigo" | "green" | "slate";
export interface View {
  id: string;
  label: string;
  icon?: string;
  group?: string;
  filter?: "bucket" | "all" | "starred" | "tag";
  count?: "none" | "total" | "unread";
  tone?: Tone;
}
export interface Field {
  id: string;
  label: string;
  required?: boolean;
  multiline?: boolean;
  source?: "empty" | "title" | "lead" | "body" | "byline";
  prefix?: string;
}
export type Value = string | { label: string; tone: Tone } | { percent: number };
export interface Command {
  id: string;
  label: string;
  icon?: string;
  placement?: "create" | "toolbar" | "detail";
  effect?: { kind: "emit" | "toggle_read" | "toggle_star" }
    | { kind: "move"; to: string; set?: Record<string,Value> }
    | { kind: "form"; fields: Field[]; submit: string };
}
export interface Item {
  id: string;
  title: string;
  lead?: string;
  meta?: string;
  byline?: string;
  preview?: string;
  body?: string;
  bucket?: string;
  tag?: string;
  starred?: boolean;
  unread?: boolean;
  tone?: Tone;
  values?: Record<string, Value>;
  deck?: {name:string; brand:string; slides: {title:string; subtitle:string}[]};
}
export interface AppSpec {
  name: string;
  account?: string;
  search_hint?: string;
  views: View[];
  properties?: {id:string; label:string}[];
  commands?: Command[];
  items?: Item[];
}
export type DualEvent = {kind:"navigate"; view:string}
  | {kind:"open"; item:string}
  | {kind:"command"; action:string; item:string|null; values:Record<string,string>};
export interface Snapshot {
  platform: Exclude<Platform,"auto">;
  layout: "ThreePane" | "Split" | "Stack";
  view: string;
  query: string;
  count: number;
  first: string|null;
  selected: string|null;
  open: boolean;
  form: string|null;
  deck: number|null;
  sort: string|null;
  reversed: boolean;
  rowsPainted: number;
  frames: number;
}
export interface Host {
  setPlatform(platform:Platform):void;
  upsert(item:Item):void;
  notify(message:string):void;
  snapshot():Snapshot;
  destroy():void;
}
export interface Options {
  platform?: Platform;
  preview?: boolean;
  onEvent?: (event:DualEvent,app:Host)=>void;
}
export function mount(canvas:HTMLCanvasElement,spec:AppSpec,options?:Options):Promise<Host>;

