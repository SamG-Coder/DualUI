import init, { WebHost } from "./pkg/dualui.js";

// Share the streaming compilation promise between preload and mount.
export function preload() { return init(); }

/** Mount one application on a canvas. Event handlers may call back into the host. */
export async function mount(canvas, spec, options = {}) {
  if (!(canvas instanceof HTMLCanvasElement)) throw new TypeError("Expected a canvas");
  if (!navigator.gpu) throw new Error("WebGPU is unavailable. Use a WebGPU browser on localhost or HTTPS.");
  await preload();
  let alive = true;
  // A wide landscape phone still uses a navigation stack. Laptops and tablets
  // adapt to available width. The host can always override the default.
  const phone = /iPhone|iPod/.test(navigator.userAgent) ? "ios" :
    /Android.*Mobile/.test(navigator.userAgent) ? "android" : null;
  const resolve = mode => mode === "auto" ? (phone ?? mode) : mode;
  const host = await WebHost.mount(canvas, JSON.stringify({ ...spec,
    theme: options.theme ?? spec.theme, density: options.density ?? spec.density
  }), resolve(options.platform ?? "auto"),
    !phone && (options.preview ?? false), json => {
      queueMicrotask(() => {
        if (alive) options.onEvent?.(JSON.parse(json), app);
      });
    });
  // Some embedded browsers report CSS pixels for devicePixelContentBoxSize.
  // Keep eframe's backing store in physical pixels in that case. Ignore rounding.
  const resize = new ResizeObserver(([entry]) => {
    const { width, height } = entry.contentRect;
    if (!alive || !width || !height) return;
    const w = Math.round(width * devicePixelRatio);
    const h = Math.round(height * devicePixelRatio);
    if (Math.abs(canvas.width - w) > 1 || Math.abs(canvas.height - h) > 1) {
      canvas.width = w;
      canvas.height = h;
      host.repaint();
    }
  });
  resize.observe(canvas);
  const media = matchMedia("(prefers-reduced-motion: reduce)");
  let preference = options.reducedMotion;
  const syncMotion = () => host.reduced_motion(preference ?? media.matches);
  media.addEventListener("change", syncMotion);
  syncMotion();
  const app = {
    setReducedMotion(value) { preference = value; syncMotion(); },
    setPlatform(platform) { host.platform(resolve(platform)); },
    setTheme(theme) { host.theme(theme); },
    setDensity(density) { host.density(density); },
    item(id) { return JSON.parse(host.item(id)); },
    rows() { return JSON.parse(host.rows()); },
    upsert(item) { host.upsert(JSON.stringify(item)); },
    notify(message) { host.notify(message); },
    snapshot() { return JSON.parse(host.snapshot()); },
    destroy() {
      if (!alive) return;
      alive = false;
      resize.disconnect();
      media.removeEventListener("change", syncMotion);
      host.destroy();
      host.free();
    }
  };
  return app;
}
