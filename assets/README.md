# Luma assets

Created with the **imagegen skill**, using its built-in image generation mode. The original outputs are preserved; smaller PNG and multi-resolution ICO files are packaging derivatives.

| Asset | Usage |
| --- | --- |
| `luma-icon-original.png` | Full-resolution generated icon, with alpha |
| `luma-icon.png` | 256 px brand image |
| `luma.ico` | Windows executable, tray, installer and shortcut icon |
| `luma-artwork-original.png` | Full-resolution generated illustration |
| `luma-artwork.png` | 256 px music placeholder, embedded in the Rust executable |

## Final prompts

Icon:

> Use case: logo-brand. Asset type: production Windows desktop application icon for a new independent brand named Luma, a small calm desktop notch companion for music and focus. Generate one centered icon, not a presentation sheet. Subject: a distinctive luminous folded ribbon forming a simple lowercase-inspired L / comet curve, with a small warm pearl of light floating just above its short foot. Style: polished minimal dimensional app icon, extremely clear silhouette at 16 and 32 pixels; broad rounded shapes, smooth satin glass, restrained soft light, mint-teal ribbon transitioning to pale lavender on one fold. Backdrop: deep midnight-indigo rounded-square tile, generous rounded corners, subtle inset depth. Composition: square straight-on view, tile fills 90 percent of canvas with transparent space outside its corners, symbol fills about 65 percent of tile. No text, no letters rendered as typography, no wordmark, no watermark, no extra icons, no device mockup. Keep the silhouette distinct from any existing Nusa icon. Deliver actual transparent background outside the rounded square.

Music artwork:

> Use case: stylized-concept. Asset type: square in-app music placeholder artwork for the Luma Windows desktop companion, shown in a small 62-pixel album tile when no album artwork is available. Create one polished abstract artwork. Subject: three broad flowing satin-glass ribbons that curve like a calm sound wave, with one small warm pearl of light nestled between them. Midnight-indigo background, luminous mint-teal, soft lavender highlights, a tiny warm cream accent. Bold simple sculptural silhouette readable as a tiny thumbnail. Subtle soft light and depth, uncluttered, refined calm mood. Full bleed square artwork, straight-on, no outer border, no text, no typography, no logos or letters, no watermark, no player controls, no mockup, no equalizer bars.

## Installer artwork

- `luma-setup-original.png`: original illustration generated with the imagegen skill, built-in tool mode.
- `luma-setup-sidebar.png`: 656×1256 packaging derivative for the welcome/completion sidebar.
- [Final prompt and generation details](luma-setup-prompt.md).

## Theme preview vectors

`luma-theme-eyes.svg` is a hand-authored, scalable two-oval look/blink animation using `currentColor`. The Windows preview draws the same visual form with the native renderer and shared idle eye poses, so no SVG engine or browser runtime is required. Its color follows the unsaved Appearance draft.
