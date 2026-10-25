# Luma widget API 1

Luma 1.13.0 renders declarative JSON widgets with the native notch renderer. No JavaScript,
DLLs, executables, HTML, WebView, dependencies or shell commands are loaded by a package.
Share a `.luma-widget.json` file. Choose **Widgets → Marketplace → Import widget**, review
the author and access information, then press **Install widget**. Author names are supplied
by the package and are not verified identities. Imported packages do not install themselves.

The bundled gallery is available offline. There is currently no hosted community catalog,
account, remote package URL installer, automatic plugin updater or arbitrary-code extension API.
Community distribution works by sharing and importing files. Use **Export** to share an installed
widget, and **Create a widget** to open a starter file and this guide in Luma's `widget-dev` folder.
Do not put secrets in a package; exported packages include their configured target and links.

## Make a package

Copy `widget-examples/my-links.luma-widget.json`, edit it in a text editor and import the file.
Packages must be UTF-8 JSON, at most 64 KiB, with these fields:

| Field | Meaning |
| --- | --- |
| `schema` | Integer `1` |
| `id` | Unique lowercase ID, 1–64 characters: letters, digits, dots, hyphens. For example `alice.daily-links`. No leading/trailing dot or `..`. |
| `name` | Visible name, 1–40 characters |
| `version` | Three unsigned numbers, e.g. `1.0.0` |
| `author` | Visible author, 1–60 characters; self-declared |
| `description` | Plain text, 1–160 characters |
| `kind` | One of the five kinds below |
| `target` | Repository or HTTPS website, only for network widgets |
| `links` | 1–4 `{ "label": "…", "url": "https://…" }` entries, only for `links` |

Unknown fields, unsupported kinds/API versions, control characters, invalid targets and invalid
versions are rejected. There are at most 24 installed widgets. A duplicate ID requires a strictly
newer version; importing and reviewing an update preserves that widget's position and enabled state.
Installed widgets can be configured without changing their version. Remove widgets from **Installed**.
Up/down buttons persist their order; the arrows in an open widget follow that order and skip disabled
widgets. Order is local to the Widgets page; the standard Luma page IDs stay fixed.

## Widget kinds

- **`links`**: native buttons for 1–4 HTTPS links. Each label is 1–36 characters. Opens the default
  browser only after the user clicks. No network request is made just to render the widget.
- **`github`**: `target` is a public `owner/repository`. Shows stars, forks and the GitHub count of
  open issues **including pull requests** using `GET https://api.github.com/repos/{owner}/{repo}`.
  Refreshes every five minutes while visible, without authentication or private-repository access.
  GitHub rate-limit responses back off for at least an hour. [GitHub REST repository API](https://docs.github.com/en/rest/repos/repos#get-a-repository).
- **`website`**: `target` is a public HTTPS website. Sends a HEAD request and shows its actual status
  code and request time (including connection/TLS/proxy work). It does not download or execute the page.
  Checks once per minute while visible. Redirects are shown as redirect responses and are not followed.
  Servers that reject HEAD report their actual error status, not a claim that the entire website is down.
  This is a live check in the notch, not an unattended uptime monitoring service.
- **`music`**: uses Luma's existing Windows SMTC metadata and controls. Requires Music enabled in
  Settings. Compatible players include Spotify and supported browser media sessions. No Spotify API
  authentication or account access is added. `target` and `links` must be empty or omitted.
- **`productivity`**: unfinished Luma task count and the current focus timer, with shortcuts to their
  full pages. Data remains local. Shortcuts respect enabled features. No `target` or `links`.

Example GitHub widget:

```json
{
  "schema": 1,
  "id": "alice.my-project",
  "name": "My project",
  "version": "1.0.0",
  "author": "Alice",
  "description": "Public repository activity.",
  "kind": "github",
  "target": "rust-lang/rust"
}
```

For a website use `"kind": "website", "target": "https://example.com"` instead. Several widgets
can use the same kind with different IDs and targets. Configure their target inside the notch.

## Network and storage

Network work runs on a lazy worker with 512 KiB stack, bounded command/result queues and bounded
responses (GitHub JSON at most 256 KiB). Only the currently open, enabled network widget is polled.
Closing the notch, switching away, disabling Widgets or locking Windows cancels queued/in-flight
results. In-flight Windows calls finish within their configured timeouts; no UI-thread wait is used.
Hidden widgets do not refresh. Cached readings are session-only, timestamped and never presented as
continuous monitoring. Manual refresh is throttled to 15 seconds and respects error backoff.

Network targets and link actions require HTTPS with a DNS hostname; credentials, explicit ports,
IP literals, local-only names, fragments, whitespace and backslashes are rejected. Use ASCII or
percent-encoded URLs. Windows handles TLS certificate verification. Requests disable cookies and
automatic Windows sign-in and never follow redirects. This narrow API does not grant filesystem,
clipboard, process-launch, user-token, or arbitrary request-header access. It is not a general
network sandbox; DNS/proxy behavior is supplied by Windows.

Installed manifests, enabled states, order and the selected widget are saved in
`%LOCALAPPDATA%\Luma\widgets.json` (or `LUMA_DATA` for test profiles). Writes replace the file atomically;
failed saves do not apply changes in memory. Removing a widget removes its manifest from that library.
Exports and starter files are ordinary user-visible JSON files in `widget-exports` and `widget-dev`.
They are retained until the user removes them. Luma does not silently download plugin updates.
