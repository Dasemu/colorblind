# Colour vision simulator

A `raster.filter@1.0` effect for EffectCraft and PhotoCraft, for the Craft plug-in platform. It shows
how an image looks to someone with a colour vision deficiency, so you can check that a design still
works without telling red from green.

- **Simulate**: Protanopia (no red cones), Deuteranopia (no green cones), Tritanopia (no blue cones)
  or Achromatopsia (no colour).
- **Severity** (0–100 %, default 100).

## How it works

Protanopia, deuteranopia and tritanopia use the full-severity matrices from Machado, Oliveira and
Fernandes, "A Physiologically-based Model for Simulation of Color Vision Deficiency", IEEE
Transactions on Visualization and Computer Graphics 15(6), 2009. They are applied to linear-light
RGB: sRGB documents are decoded first and encoded again after. Achromatopsia keeps only relative
luminance (Rec. 709 weights).

Severities below 100 % blend the full matrix with the unchanged image. The paper gives a separate
matrix for each severity, so this is an approximation for milder forms.

Each pixel depends only on itself, so the result is the same whether the app renders a frame whole
or in tiles. The effect asks for no permissions.

A simulation is a guide, not a diagnosis: people with the same deficiency see differently, and the
result also depends on the screen.

In PhotoCraft it is applied destructively to the active RGB layer, so use it on a copy, or undo after
looking. In EffectCraft it is an ordinary effect you can switch off.

## Build

```sh
cargo build --target wasm32-unknown-unknown --release
cp target/wasm32-unknown-unknown/release/colorblind.wasm .
craft-ext check .
craft-ext test . --size 256x256
craft-ext pack . --out colorblind-0.1.0.craftplugin
```

`cargo test` runs the unit tests natively.

## Licence

MIT OR Apache-2.0.
