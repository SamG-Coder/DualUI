export type Platform = "auto" | "desktop" | "ios" | "android";
export type Theme = "light" | "dark" | "forest" | "plum" | "contrast" | "system";
export type Density = "comfortable" | "compact";
export type Presentation = "records" | "board" | "dashboard" | "agenda" | "tree";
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
  input?: "text" | "positive" | "email" | "password" | "slider" | "stepper" | "switch" | "checkbox" | "radio" | "select" | "date" | "time";
  property?: string;
  options?: string[];
  min?: number;
  max?: number;
  id: string;
  label: string;
  required?: boolean;
  multiline?: boolean;
  source?: "empty" | "title" | "lead" | "body" | "byline";
  prefix?: string;
}
export type Value = string | { label: string; tone: Tone } | { percent: number } | {number:number;prefix?:string;suffix?:string};
export interface Command {
  from?: string[];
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
export type ChartKind = "line" | "bar" | "donut";
export interface AppSpec {
  chart?: {metric:string; kind?: ChartKind};
  grid?: {editable?: string[]};
  theme?: Theme;
  density?: Density;
  presentation?: Presentation;
  name: string;
  account?: string;
  search_hint?: string;
  views: View[];
  properties?: {id:string; label:string}[];
  commands?: Command[];
  items?: Item[];
}
export type DualEvent = {kind:"edit"; items:string[]}
  | {kind:"navigate"; view:string}
  | {kind:"open"; item:string}
  | {kind:"command"; action:string; item:string|null; values:Record<string,string>};
export interface Snapshot {
  reducedMotion:boolean;
  checked:number;
  columns:string[];
  columnWidths:Record<string,number>;
  chart: ChartKind|null;
  metric: string|null;
  theme: Theme;
  density: Density;
  presentation: Presentation;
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
  setReducedMotion(value?:boolean):void;
  setTheme(theme: Theme):void;
  setDensity(density: Density):void;
  item(id:string): Item|null;
  rows(): Item[];
  setPlatform(platform:Platform):void;
  upsert(item:Item):void;
  notify(message:string):void;
  snapshot():Snapshot;
  destroy():void;
}
export interface Options {
  reducedMotion?:boolean;
  theme?: Theme;
  density?: Density;
  platform?: Platform;
  preview?: boolean;
  onEvent?: (event:DualEvent,app:Host)=>void;
}
export function preload():Promise<unknown>;
export function mount(canvas:HTMLCanvasElement,spec:AppSpec,options?:Options):Promise<Host>;

