# Instant Label Printer

A compact, portable Windows app written in Rust for printing labels on **DYMO LabelWriter printers** and **regular printers** (laser, inkjet, PDF, etc.), plus a cross-platform **Blood** edition for macOS, Linux, Windows, and the web.

**Zero bloat. No ads. No tracking. Does not require internet.**

[GitHub](https://github.com/designlook/Instant-Label-Printer-Rust-Blood) · [Support on Buy Me a Coffee](https://buymeacoffee.com/3ubdnxapag)

![Instant Label Printer main window](rust/screenshots/main-window-v221.png)

## Editions

| Edition | Executable / entry | Source |
|---|---|---|
| **Rust (Windows)** | `dist\InstantLabelPrinter.exe` | `rust/src/` |
| **Blood (Windows)** | `dist\InstantLabelPrinter-Blood.exe` | `blood/app.blood`, `blood/frame.blood`, `blood/win_print.c` |
| **Blood (Web)** | `blood\web\index.html` | `blood/web/` (built with `blood/web/surface.wasm`) |

The Rust edition is the recommended production Windows app, including the DYMO driver printer/paper-size integration and native print path. The Blood edition is the cross-platform native-UI experiment; its Windows build includes a C Win32 printer bridge, printer selection, driver-provided label sizes, system-font selection, live preview, image insertion, and native multiline text editing. See `blood/package.blood` for the Blood build manifest.

## Screenshots

### Three-section template with QR code, borders, and per-section fonts

![Main window with three sections and QR code](rust/screenshots/main-window-v221.png)

### Single-body template with date position

![Single body template with date](rust/screenshots/single-body-v221.png)

### About dialog

![About Instant Label Printer](rust/screenshots/about-dialog-v221.png)

Screenshots use demo text (`ACME SUPPLY CO.`, `123 Main Street`, `Springfield, IL 62704`).

## Features

- **Portable Windows app** — one small executable, no installer, no runtime dependency, no background service.
- **One app for label and normal printers** — detect installed Windows printers automatically, prefer DYMO queues, and choose any installed printer from the **Printer** list. Label/paper sizes are read from the selected driver.
- **DYMO LabelWriter support** — tested with DYMO LabelWriter 400 Turbo; the same generic driver path supports other installed DYMO LabelWriter models that expose paper sizes through their Windows driver.
- **Normal printer support** — select a regular laser/inkjet/PDF printer and an 8.5×11 or other Page size; the label layout is rendered across the selected page size. Printing runs in the background so the UI stays responsive if a driver stalls.
- **No-printer safety** — if no printer is installed or the saved printer is no longer available, the app opens without hanging, shows a clear message, and falls back to another available printer while keeping your saved preference.
- **Grouped settings layout** — labeled cards for **Label setup**, **Template and page**, and **Label text** with aligned fields, modern themed Windows controls, and the **Print label** action next to the live preview.
- **Template thumbnails** — choose a three-section split, a full-label body, or a top/footer split. The section fields shown below the templates match the number of sections in the selected template.
- **Per-section fonts** — each section has its own font family, size, weight, italic style, and script. Font settings are retained between launches.
- **Per-section vertical alignment** — Top / Middle / Bottom per section. Defaults: 3-section templates use Top/Middle/Bottom for their three sections; 2-section templates default both sections to Middle; single-body defaults to Middle. Alignment is remembered per template across restarts.
- **Auto-fit text** — if the selected font size is too large for a section, the text is rendered at the largest size (down to 6 pt) that fits all of the section's wrapped text.
- **Sharp monochrome output** — text is rendered non-antialiased in pure black, print jobs request monochrome output (avoiding color/grayscale dithering), and paper/label dimensions come from the selected driver at its native DPI.
- **Live preview** — approximate label rendering updates as settings and text change.
- **QR codes** — tick **QR code** beside a section to print that section's text as a QR code instead of text. QR size follows the section font size (clamped to the available section area) and follows alignment. QR text is limited to 213 bytes.
- **Multiple images** — add PNG, JPG/JPEG, or GIF images to the label in both editions. Click an image to select it, drag it to move it anywhere on the label, and drag its corner handle to resize while keeping its aspect ratio. Images print on top of the label and are included in Blood's SVG export; **Remove image** deletes the selected image. Rust remembers inserted images and their positions across restarts.
- **Label size sorting** — the Rust label-size list keeps frequently printed sizes at the top and sorts the rest by width, then height by default; the `⇅ Size` button cycles the remaining sizes between Size and Name ordering.
- **Borders and padding** — optional border around each non-empty section, with padding in inches and border thickness in points.
- **Page margins and date** — margins in inches from the printer's printable area edge; optional local date in a selectable position.
- **Experimental V offset** — optional vertical offset in inches next to Page margins (negative moves up, positive moves down), persisted across restarts. It shifts the whole layout and preview. Note: the DYMO driver clips output above its printable origin, so negative offsets are cut off there; the preview reflects that clipping.
- **Frequent label sizes at the top** — after a label/paper size has been printed 5 or more times, it appears at the top of the size list, marked with `★`, ordered by frequency, followed by the remaining sizes.
- **Remembers your settings** — printer, label size, orientation, alignment, per-section fonts, vertical alignment, template, borders/padding, margins, date position, QR options, and the Top/Body/Footer text inputs persist across restarts. If the saved printer is unavailable, another printer is used and the saved preference is kept for when it returns.
- **Ctrl+A select-all** — Ctrl+A selects all text inside the Top, Body, and Footer inputs (and the small numeric fields).
- **Accurate preview margins** — the preview includes the printer driver's physical/unprintable margins, so it matches printed output more closely.
- **About dialog** — the **About** button at the top-right of the window shows app/version/author/year plus clickable GitHub and donation links.
- **Zero bloat / privacy** — no ads, no telemetry, no tracking, no background updater, and no internet access required by the app. External links only open in your browser when you click them.

## Compatibility

- **OS:** 64-bit Windows (developed and tested on Windows 11 Home x64).
- **Label printers:** DYMO LabelWriter 400 Turbo tested. Other DYMO LabelWriter models are supported through the printer list when their Windows driver exposes paper sizes; not every model has been tested.
- **Normal printers:** Any installed Windows printer (laser, inkjet, PDF, etc.) whose driver exposes paper sizes can be selected. The layout is rendered on the selected paper size (for example, Letter 8.5×11).
- **DYMO software:** The DYMO desktop label app and SDK are **not required at runtime**. The app only needs the installed DYMO printer driver and Windows print queue. On the test setup, DYMO Label Software for Desktop Windows v8.7.4 (installer `DLS8Setup8.7.4.exe`) was used to install the DYMO LabelWriter 400 Turbo driver and queue; the DYMO Label app does not need to be open or used by this app.
- **Driver interface:** Reads paper sizes using the Windows printer driver (`DeviceCapabilities`) and prints through the Windows print spooler / GDI. No exact queue name is required; installed printers are detected automatically.
- **Rust:** Requires a 64-bit Rust toolchain with the MSVC target to rebuild (tested with `rustc 1.101.0`).

## Size and Memory

Measured on Windows 11 Home x64 with the live preview running:

- **Executable size:** 449.5 KB (`460,288` bytes) — statically linked with the C runtime; no separate runtime redistributable.
- **Runtime memory:** approximately **17.7 MB working set** and **3.2 MB private memory** (peak working set ~17.9 MB).
- **Process details:** about 8 threads and 194 handles at idle with preview active.
- Actual figures vary with Windows version, loaded fonts, label complexity, and system-managed shared libraries.

## Memory Comparison vs DYMO Desktop Apps

Measured on the same Windows 11 Home x64 machine with DYMO Label Software v8.7.4 installed. Values are approximate and include shared Windows DLL pages. DYMO apps were launched and measured at idle; no DYMO desktop app is required by Instant Label Printer.

| Application | Install footprint | Executable(s) | Working set | Private memory | Notes |
|---|---|---:|---:|---:|---|
| **Instant Label Printer (this app)** | 449.5 KB portable exe, no installer | `dist\InstantLabelPrinter.exe` — 449.5 KB | **~17.7 MB** | **~3.2 MB** | 8 threads, 194 handles; no background service |
| DYMO QuickPrint (from DYMO Label v8.7.4) | Part of ~99.2 MB DYMO Label install | `DymoQuickPrint.exe` — 1.94 MB | ~55.3 MB | ~33.4 MB | 13 threads, 486 handles |
| DYMO Label v8.7.4 (`DLS.exe`) | ~99.2 MB estimated (82.7 MB program folder) | `DLS.exe` — 136 KB launcher + libraries | ~136.5 MB | ~101.7 MB | 27 threads, 1,778 handles |
| DYMO PnP Service (installed with DYMO software) | Included in DYMO install | `DymoPnpService.exe` — 27 KB | ~23.5 MB | ~21.5 MB | Always-on background Windows service |

The DYMO installation also requires the Windows DYMO printer driver/queue, which this app uses but does not bundle. DYMO and LabelWriter are trademarks of their respective owners; this project is independent and not affiliated with DYMO/Newell.

## How to Run

1. Download or clone this repository.
2. Install the needed printer driver:
   - For a DYMO LabelWriter, install the official DYMO driver/queue (DYMO Label Software for Desktop Windows v8.7.4, `DLS8Setup8.7.4.exe`, provides the tested driver/queue; the DYMO label app is not needed at runtime).
   - For a normal printer, use its existing Windows driver/queue.
3. Load the label roll or paper and switch the printer on.
4. Run:

   ```text
   dist\InstantLabelPrinter.exe
   ```

5. Choose the **Printer**, then choose the **Label size** (or page size) reported by that driver.

No installer is required.

## How to Install

Instant Label Printer is portable:

1. Copy `dist\InstantLabelPrinter.exe` to any folder you like (for example, `C:\Tools\InstantLabelPrinter\`).
2. Optionally create a desktop shortcut:
   - Right-click `InstantLabelPrinter.exe` → **Show more options** → **Send to** → **Desktop (create shortcut)**.
   - Or create a shortcut with **Target:** `...\InstantLabelPrinter.exe` and **Start in:** the containing folder.
3. Run it from the shortcut. Settings are stored under `%LOCALAPPDATA%\DymoLabel` (kept for compatibility with earlier versions) and reused on the next launch.

If Windows shows an unknown-publisher warning for a downloaded copy, use **More info** → **Run anyway** (the executable is built locally from the source in `rust/src/`).

## Build from Source

Requirements:

- 64-bit Rust (`rustc`) with the MSVC linker/toolchain.
- Windows PowerShell to run the helper script (or invoke `rustc` directly).

From the repository root:

```powershell
powershell -ExecutionPolicy Bypass -File .\rust\build.ps1
```

This builds:

```text
dist\InstantLabelPrinter.exe
```

Or run `rustc` directly from the repository root:

```powershell
rustc --edition 2021 -C opt-level=z -C panic=abort -C target-feature=+crt-static -C strip=symbols -C link-arg=/MANIFEST:EMBED -C "link-arg=/MANIFESTINPUT:rust\src\app.manifest" rust\src\main.rs -o dist\InstantLabelPrinter.exe
```

Blood builds from the `blood/` directory using the Blood toolchain:

```powershell
cd blood
blood build instantlabelprinter.main -o ..\dist\InstantLabelPrinter-Blood.exe
```

The app uses `include!` to assemble the Rust source modules into one crate; no Cargo project or external crates are required.

## Project Structure

```text
.
├─ rust/
│  ├─ src/                        Rust source files
│  │  ├─ main.rs                  Win32 window, message loop, app metadata
│  │  ├─ app.manifest             Common Controls v6 theme manifest
│  │  ├─ direct.rs                Async background print job + DEVMODE handling
│  │  ├─ extras.rs                Printer detection, paper sizes, fonts, frequent sizes
│  │  ├─ render.rs                Rendering, text auto-fit, snapshot config
│  │  ├─ sections.rs              Section controls and templates
│  │  ├─ gallery.rs               Template thumbnails and commands
│  │  ├─ ui.rs                    Layout, About dialog, settings button
│  │  ├─ live.rs                  Live preview generation/refresh
│  │  ├─ preview.rs               Enhanced-metafile preview window
│  │  ├─ qr.rs                    QR code encoder
│  │  ├─ qr_controls.rs           QR checkbox state
│  │  ├─ margins.rs               Page margin and V offset controls
│  │  ├─ image.rs                 Image picker, preview overlay, drag/resize, printing
│  │  ├─ date.rs                  Local date text and position
│  │  └─ section_fonts.rs         Per-section font persistence
│  ├─ screenshots/                Rust README screenshots
│  └─ build.ps1                   Rust build script
├─ blood/
│  ├─ app.blood                   Blood UI, state, preview, print spec
│  ├─ frame.blood                 Web/wasm frame entry points
│  ├─ win_print.c                 Win32 printer/font/text-edit bridge
│  ├─ package.blood, package.lock Blood package manifest and lockfile
│  └─ web/                        Prebuilt Blood web bundle (index.html + surface.wasm)
├─ dist/
│  ├─ InstantLabelPrinter.exe     Prebuilt Rust Windows executable
│  └─ InstantLabelPrinter-Blood.exe Prebuilt Blood Windows executable
├─ README.md
└─ .gitignore
```

## Data and Settings

Settings are stored per Windows user in:

```text
%LOCALAPPDATA%\DymoLabel
```

| File | Contents |
|---|---|
| `printer.txt` | Selected printer (falls back safely if unavailable) |
| `settings.bin` | Saved Windows printer DEVMODE (orientation/size) |
| `settings_printer.txt` | Printer associated with `settings.bin` |
| `layout.txt` | Template selection, border, padding, border width |
| `appearance.txt` | Default font appearance and alignment |
| `section_fonts.txt` | Per-section font family, size, weight, italic, script |
| `margins.txt` | Page margins |
| `v_offset.txt` | Experimental vertical offset (inches) |
| `date.txt` | Date position |
| `qr-modes.txt` | QR enabled state for each section |
| `image.txt` | Inserted image paths, positions, and sizes |
| `label_sort.txt` | Label-size sort mode (Size or Name) |
| `label_counts.txt` | Print count per size (drives frequent sizes) |
| `vertical.txt` | Per-template vertical alignment (Top/Middle/Bottom) for each section |
| `text_top.txt`, `text_body.txt`, `text_foot.txt` | Saved Top/Body/Footer text inputs |

All of the above are kept across restarts, including the Top/Body/Footer text inputs. If the saved printer is no longer installed, another installed printer is used automatically and the saved preference is retained. QR content is stored in the text files (trimmed and encoded when QR is enabled).

## Troubleshooting

- **No printers found:** Install a printer driver. The app still opens and remains usable; the Printer list shows `No printers found` and the size list shows `No paper sizes available`.
- **Previously selected printer disappeared:** The app falls back to the default/first available printer and keeps your saved preference for when it returns.
- **Preview unavailable / selected printer not found:** Confirm the driver is installed and pick the printer in the **Printer** list.
- **Print job stays in the Windows queue:** Check that the printer is powered on, connected, and loaded. Clear stuck jobs from the Windows print queue and try again. Printing runs in the background, so the app does not freeze while a driver waits.
- **Using a normal printer:** Choose the printer and an appropriate Paper size (such as Letter 8.5×11). The layout is printed across the full selected page size, not on a label roll.
- **Printed text looks broken, gray, or borders are misaligned:** these are usually driver scaling/DPI or dithering issues. Select the exact label/paper size in the app and in the printer's advanced preferences, disable any "fit to page" scaling, set resolution/paper dimensions explicitly, and disable dithering or grayscale smoothing if the driver offers it. Instant Label Printer already renders text non-antialiased in pure black and requests monochrome output; larger or heavier fonts print more solidly on thermal labels. If blacks are still weak, clean the print head per DYMO guidance and check the label stock and print density.
- **Extra blank margin at the top of a portrait DYMO label:** the Windows DYMO LabelWriter 400 Turbo driver reserves a physical top offset (measured about 0.23 in / 70 px at 300 dpi) that is outside the printable area. The app no longer adds its own minimum inset and shows the printer's physical margins in the preview, so preview matches print. Use the per-section **Vertical** alignment (Top/Middle/Bottom) and Page margins to balance content inside the printable area; regular printers (for example 8.5×11 laser) do not have this label-feed offset. The experimental **V offset** can shift content vertically, but the DYMO driver clips anything above the printable origin and the preview shows the same clipping.
- **Text is too small or wraps:** Reduce the amount of text, reduce padding, change the template, or choose a larger section.
- **Label dimensions look wrong:** Dimensions come from the selected printer driver. Compare the selected size against the loaded roll or paper.
- **QR code will not fit:** Use a larger section, reduce padding, or shorten the QR text (maximum 213 bytes).
- **Shortcut opens the wrong copy:** Point the shortcut at `dist\InstantLabelPrinter.exe` (Rust edition) or `dist\InstantLabelPrinter-Blood.exe` (Blood edition) and set **Start in** to the folder containing it.

## Support

If Instant Label Printer is useful to you, you can support development:

**[Buy Me a Coffee](https://buymeacoffee.com/3ubdnxapag)**

- GitHub: https://github.com/designlook/Instant-Label-Printer-Rust-Blood
- Donation: https://buymeacoffee.com/3ubdnxapag
