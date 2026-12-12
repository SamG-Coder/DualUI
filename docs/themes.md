# Themes and density

Use the swatches on the [portfolio](https://samg-coder.github.io/DualUI/) to compare the same model on desktop and phone. Inside a demo, the theme selector changes the running renderer. The URL records the choice. Selection, edits, search and open forms survive the switch.

| Theme | Preview | Use |
| --- | --- | --- |
| [light](https://samg-coder.github.io/DualUI/app.html?example=projects&theme=light) | [Desktop](../web/shots/wide-light.jpg) · [Phone](../web/shots/phone-light.jpg) | Default light palette |
| [dark](https://samg-coder.github.io/DualUI/app.html?example=projects&theme=dark) | [Desktop](../web/shots/wide-dark.jpg) · [Phone](../web/shots/phone-dark.jpg) | Low-light workspaces |
| [forest](https://samg-coder.github.io/DualUI/app.html?example=projects&theme=forest) | [Desktop](../web/shots/wide-forest.jpg) · [Phone](../web/shots/phone-forest.jpg) | Green accents |
| [plum](https://samg-coder.github.io/DualUI/app.html?example=projects&theme=plum) | [Desktop](../web/shots/wide-plum.jpg) · [Phone](../web/shots/phone-plum.jpg) | Violet accents |
| [contrast](https://samg-coder.github.io/DualUI/app.html?example=projects&theme=contrast) | [Desktop](../web/shots/wide-contrast.jpg) · [Phone](../web/shots/phone-contrast.jpg) | Black surfaces with bright focus indicators |
| [system](https://samg-coder.github.io/DualUI/app.html?example=projects&theme=system) | Follows system preference | Use the host appearance |

```js
const app = await mount(canvas, spec, { theme: "forest", density: "compact" });
app.setTheme("dark");
app.setDensity("comfortable");
```

```rust
use dualui::{Density, DualUi, Theme};

fn customise(app: &mut DualUi) {
    app.set_theme(Theme::Dark);
    app.set_density(Density::Compact);
}
```

Set `theme` and `density` at the root of a JSON specification for C, Rust or JS. JavaScript mount options override the corresponding JSON defaults. The native preview uses **F6** to cycle palettes and **F7** to change desktop density. Compact mode reduces desktop list, grid and board row heights. Phone rows keep their touch size.

[Palette tokens](../src/theme.rs) control surfaces, text, accents, focus, selections, headers and rules. Document artwork retains its original colours. High contrast is a visual preset. Formal accessibility certification, physical-device checks and full screen-reader integration are outstanding.
