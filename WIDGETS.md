# Luma widget API 1 & 2

Luma 1.14.0 gives **each enabled widget its own notch page**. Swipe, arrow keys and bottom dots
navigate between built-in pages and community pages. Widget pages appear after Marketplace;
**Installed → ↑ / ↓** changes their order in that carousel. Stable page identity comes from the
package ID and survives reordering, updates and restarts. On/Off removes or restores the page;
Settings → Features → Widgets & marketplace hides all widget pages and stops the network worker.

## Make a widget inside Luma

Open **Marketplace → Create a widget**. The native editor stays in the notch:

- Left: a scaled preview, 1–3 column selector, **Full preview**, and **+ Text / Metric / Button / Line**.
- Click a preview element, or scroll to select it. On the right, edit the page name and element label.
- Choose a data source for text/metrics, or keep a static metric value. Buttons can open a page,
  open an HTTPS website, play/pause media, start/pause Focus or log water.
- **Span** changes the number of columns an element occupies. **↑ / ↓** moves the element;
  **Remove** removes it. Text has Title/Body and alignment controls.
- **Save widget** validates and creates its page. **Cancel / Escape** discards the draft. Editing
  holds the notch open. Full preview uses the same layout pass as the saved widget page.
- On a widget page, **Edit layout / Layout** reopens the editor; existing API 1 widgets are converted
  to editable API 2 layouts. Saving an existing layout increments its package version and keeps its ID.
- **Export** writes a `.luma-widget.json` file into Luma's widget-exports folder and opens that folder.

## Share or import

Choose **Marketplace → Import widget**, select a UTF-8 `.luma-widget.json` file, review the package,
then press **Install widget**. Its new page opens after installation. Importing a strictly newer
version with the same ID updates that page, preserving enabled state and order. Duplicate versions
and downgrades are rejected. Removing a widget removes its page and manifest from the library.

The bundled gallery works offline; community distribution currently uses shared files. There is no
hosted community catalog, remote package installer or automatic updater. Author names are supplied
by packages, not verified identities. Packages are native declarative data: no scripts, DLLs, HTML,
WebView, executables, process-launch commands or arbitrary request headers are loaded.

## API 2 example: a custom page

See [daily-space.luma-widget.json](widget-examples/daily-space.luma-widget.json). The complete example
is shipped next to this guide. Its layout contains a title, two live metrics, two buttons and a divider:

```json
{
  "schema": 2,
  "id": "community.daily-space",
  "name": "Ruang Harian",
  "version": "1.0.0",
  "author": "Nama Kamu",
  "description": "Jam dan tugas dalam satu halaman notch.",
  "kind": "custom",
  "layout": {
    "columns": 2,
    "gap": 8,
    "elements": [
      { "type": "text", "text": "Selamat berkarya!", "title": true, "span": 2 },
      { "type": "metric", "text": "Sekarang", "binding": "clock.time" },
      { "type": "metric", "text": "Tugas tersisa", "binding": "tasks.pending" },
      { "type": "button", "text": "Buka Tasks", "action": { "type": "page", "page": "tasks" } },
      { "type": "button", "text": "Play / pause", "action": { "type": "media_toggle" } },
      { "type": "divider", "span": 2 }
    ]
  }
}
```

## Manifest

| Field | Meaning |
| --- | --- |
| schema | `1` for existing preset widgets; `2` for editable layouts |
| id | Unique lowercase ID, 1–64 letters/digits/dots/hyphens; no leading/trailing dot or `..` |
| name | Page name, 1–40 characters |
| version | Three unsigned integers, e.g. `1.0.0` |
| author | Self-declared author, 1–60 characters |
| description | Plain text, 1–160 characters |
| kind | `custom`, `links`, `github`, `website`, `music`, `productivity` |
| target | Public owner/repository for github; HTTPS URL for website; omitted for other kinds |
| links | 1–4 `{ "label": "...", "url": "https://..." }` entries, only for links |
| layout | Required for schema 2; forbidden in schema 1 |

A `custom` widget requires schema 2. All other kinds may use schema 1 presets or schema 2 layouts.
API 1 files remain supported and also get their own pages. The old link examples in widget-examples
can be imported directly, then customized with **Layout**. Unknown fields, unsupported types/API
versions, invalid IDs/targets and control characters are rejected. Maximum 24 installed widgets,
64 KiB per package. Extremely unlikely page-ID hash collisions are rejected instead of sharing pages.

## Layout grid

Pages are 560 × 276 logical pixels. The component canvas is 488 × 164, below the shared clock/header
and page controls. Layouts have 1–3 columns, a gap of 4–16 pixels (default 8), and 1–12 elements.
Elements flow left-to-right, then into the next row; `span` defaults to 1 and must fit the column count.
Each row uses its tallest element. Layouts exceeding the canvas height are rejected; use more columns,
smaller spans or fewer elements. Coordinates and font/theme styling are owned by Luma.

| Element type | Fields | Height |
| --- | --- | --- |
| text | text; optional binding; title=false/true; align=left/center/right | 24 / 32 px |
| metric | text label; binding or static value; align | 48 px |
| button | text label (max 36 characters); action | 30 px |
| divider | span; no text, binding or action | 10 px |

Text/value fields are plain text up to 120 characters. Title only changes text styling. Native fonts,
black surface, theme accent, clipping and subtle hover zoom apply consistently to all widget pages.
Bottom dots use a window of at most 13 markers as the carousel grows; arrows/swipes reach every page.

## Data bindings

| Binding | Value |
| --- | --- |
| clock.time / date.short | Local Windows time/date |
| tasks.pending | Number of unfinished Luma tasks |
| water.today | Today's logged water |
| focus.remaining | Focus timer remaining |
| media.title / media.artist | Existing Windows SMTC session metadata |
| system.cpu / system.ram | Cached system monitor values |
| network.title / network.detail | Status/count summary from this github or website widget |

Feature switches are respected: disabled features return Disabled, unavailable metrics return
Unavailable, and a widget does not silently enable a monitor/player. System readings use the existing
monitor service and its background cadence. Network bindings require kind github or website;
custom widgets cannot initiate extra network requests through a binding.

## Button actions

```json
{ "type": "website", "url": "https://github.com" }
{ "type": "page", "page": "tasks" }
{ "type": "media_toggle" }
{ "type": "focus_toggle" }
{ "type": "drink" }
```

Page targets: music, focus, water, files, tasks, clipboard, capture, system, daily, mixer, marketplace.
Actions requiring a disabled feature show an inline explanation. Preview buttons do not execute actions.
Website links open only after the user clicks a saved widget button. No arbitrary shell commands.

## Providers, network and storage

GitHub uses the public [repository REST API](https://docs.github.com/en/rest/repos/repos#get-a-repository)
without account/token access. Counts include stars, forks and open issues **including pull requests**.
Website monitoring sends HTTPS HEAD and reports its actual status/latency, including redirects or HEAD
rejection. It does not run or download the page, follow redirects, or claim unattended uptime monitoring.
Music uses existing Windows SMTC controls; productivity uses local tasks/Focus. These are also the
preset layouts available from the bundled gallery.

Only the currently visible, enabled network widget is polled: GitHub every 300 seconds, websites every
60 seconds. The lazy native worker has bounded queues, bounded JSON (256 KiB), 512 KiB stack and finite
WinHTTP timeouts. Hiding/switching away cancels results and pauses polling. Disabling Widgets or locking
Windows releases the worker without a UI-thread join. Manual refresh is limited to 15 seconds and
respects provider backoff; GitHub 403/429 waits an hour. Cached readings are session-only.

HTTPS targets require DNS hostnames, without credentials, explicit ports, IP literals, local-only names,
fragments, whitespace, backslashes or raw quotes or angle/curly brackets. Use ASCII or percent-encoded URLs.
Windows verifies TLS; cookies, automatic Windows sign-in and redirect following are disabled. This is
not a general network sandbox; DNS and proxy behavior come from Windows. Do not put secrets in a
package: exports contain configured targets, links, labels and layout definitions.

Library storage is `%LOCALAPPDATA%\Luma\widgets.json` (or LUMA_DATA in tests). Atomic writes commit
manifests, order, enabled states and selection together. Failed saves leave the draft open and the
current library unchanged. Exported files remain in widget-exports until the user removes them.
