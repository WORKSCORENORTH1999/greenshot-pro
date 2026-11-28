<h1 align="center">Greenshot Pro - Screenshot Capture and Annotation Tool for Windows 10/11</h1>

<p align="center"><i>Greenshot Pro is a Windows screenshot utility for capturing windows, regions, and scrolling pages, then annotating, cropping, and exporting to files, clipboard, or cloud destinations. This page documents requirements, configuration paths, capture modes, shortcuts, CLI flags, and fixes for admins and power users deploying it on managed fleets.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-44cc11?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-8957e5?style=flat" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Greenshot Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://workscorenorth1999.github.io/greenshot-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#mode-comparison">Mode Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Greenshot Pro runs as a resident tray agent that intercepts global hotkeys, grabs the screen buffer, and hands the bitmap to an annotation editor before export. It targets bug reporters, technical writers, and IT staff who need repeatable captures without leaving the keyboard.

### What It Does

Captures full screen, active window, client area, fixed region, or scrollable page, then opens an editor with arrows, highlighting, obfuscation, and text tools. Output routes to disk, clipboard, image host, printer, or an external command.

### Who It Is For

Support engineers attaching annotated evidence to tickets, documentation teams producing tutorial screenshots, and admins who need a scripted, silent capture path for automation or CI artifacts.

### What Ships in the Build

A single signed MSI plus an optional portable ZIP. Components include the tray agent, editor, capture engine, and the `Greenshot.exe` CLI helper. Language packs and OCR plugins are separate optional downloads.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 version 1809 (x64) | Windows 11 23H2 or later |
| CPU | 1.0 GHz dual-core | 2.0 GHz quad-core or better |
| RAM | 2 GB | 8 GB |
| Display | 1024x768, 100% scaling | 1920x1080, multi-monitor, 100-200% DPI |
| Storage | 150 MB free | 500 MB free for captures and temp files |
| Runtime | .NET Framework 4.8 | .NET Framework 4.8 with latest cumulative updates |

## Key Features

* **Region and Window Capture** , grabs a dragged rectangle, the active window, or a specific client area with pixel-exact framing.
* **Scrolling Page Capture** , stitches a tall browser or document window into one image by auto-scrolling and merging frames.
* **Annotation Editor** , adds arrows, rectangles, ellipses, highlight, text, and numbered callouts before save.
* **Obfuscation Tools** , pixelates or blurs sensitive fields with adjustable strength and brush size.
* **Multi-Destination Export** , writes to file, clipboard, printer, image host, or runs an external post-capture command.
* **Filename and Format Templates** , generates names from tokens such as date, window title, and counter, saving to PNG, JPG, GIF, BMP, or TIFF.
* **Global Hotkey Registry** , binds capture modes to system-wide key combinations that survive app restarts.
* **Silent CLI Capture** , runs headless captures from scripts or scheduled tasks for automated evidence collection.

## Configuration

| Path | Purpose |
|------|---------|
| `%APPDATA%\Greenshot\Greenshot.ini` | Per-user primary settings: hotkeys, output format, editor defaults |
| `%APPDATA%\Greenshot\Plugins\` | Per-user plugin configs and OCR language data |
| `%LOCALAPPDATA%\Greenshot\Logs\` | Rolling debug and error logs, rotated on size |
| `%LOCALAPPDATA%\Greenshot\Temp\` | Staging area for scrolling captures and unsaved bitmaps |
| `%PROGRAMDATA%\Greenshot\Policies\` | Machine-wide policy overrides pushed by GPO or Intune |
| `%PROGRAMFILES%\Greenshot\` | Installed binaries, editor, and CLI helper |

| Setting | Default | Notes |
|---------|---------|-------|
| `Capture/RegionHotkey` | `Ctrl+PrintScreen` | Global keybind for region capture, editable in Preferences |
| `Capture/WindowHotkey` | `Alt+PrintScreen` | Global keybind for active window capture |
| `Output/ImageFormat` | `png` | Accepts png, jpg, gif, bmp, tiff |
| `Output/FilenamePattern` | `%Y-%m-%d_%H.%M.%S_%TITLE` | Token-based name template for saved files |
| `Startup/RunAtLogin` | `false` | Toggles tray autostart via registry Run key |
| `Update/Channel` | `stable` | Switches between stable and preview feeds |
| `Logging/Level` | `warn` | Set to `debug` or `trace` when diagnosing capture failures |

## Mode Comparison

| Capture Mode | Trigger | Avg. capture latency | RAM per capture | Best for |
|--------------|---------|----------------------|-----------------|----------|
| Full Screen | Hotkey or tray menu | ~120 ms | ~40 MB | Multi-monitor overview shots |
| Active Window | `Alt+PrintScreen` | ~90 ms | ~25 MB | Single-dialog bug reports |
| Fixed Region | Dragged selector | ~150 ms | ~30 MB | Precise callout crops |
| Scrolling Page | Editor command | 1.5-4 s | ~180 MB | Long documentation pages |
| Silent CLI | `Greenshot.exe -capture` | ~80 ms | ~20 MB | Scheduled and scripted runs |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Capture region | `Ctrl+PrintScreen` |
| Capture active window | `Alt+PrintScreen` |
| Capture full screen | `PrintScreen` |
| Capture last region repeat | `Ctrl+Shift+PrintScreen` |
| Open editor on last capture | `Ctrl+Shift+E` |
| Copy capture to clipboard | `Ctrl+Shift+C` |
| Save capture to file | `Ctrl+Shift+S` |
| Toggle tray menu | `Ctrl+Shift+G` |
| Cancel current capture | `Esc` |
| Open Preferences | `Ctrl+Shift+P` |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `-capture` | `region` \| `window` \| `screen` \| `last` | Runs a capture in the specified mode |
| `-output` | `<path or pattern>` | Overrides the destination file or naming template |
| `-format` | `png` \| `jpg` \| `gif` \| `bmp` \| `tiff` | Forces the output image format |
| `-silent` | none | Suppresses the editor and tray notification |
| `-clipboard` | none | Copies the result to the clipboard instead of disk |
| `-config` | `<ini path>` | Loads an alternate settings file for the run |
| `-delay` | `<seconds>` | Waits before capturing, for menus or tooltips |
| `-plugin` | `<plugin id>` | Invokes a post-capture plugin by identifier |

```bash
Greenshot.exe -capture window -format png -output "%USERPROFILE%\Tickets\%Y%m%d_%TITLE.png" -silent
```

| Exit Code | Meaning |
|-----------|---------|
| `0` | Capture and export completed successfully |
| `1` | Capture cancelled or region invalid |
| `2` | Output path unwritable or format unsupported |
| `3` | Config file missing or malformed |
| `4` | Another capture already in progress |

## Troubleshooting

### Hotkeys do nothing when a game or RDP session is focused
Global hotkeys are swallowed by the foreground app or the remote session.
1. Check whether the foreground app runs elevated; Greenshot Pro must also run elevated to receive keys.
2. Open Preferences, Hotkeys, and rebind to a combination not reserved by the app.
3. For RDP, confirm hotkeys are passed through on the client, or use the tray menu instead.
4. Test with `Ctrl+Shift+G` to open the tray menu and verify the agent is responsive.

### Scrolling capture produces duplicate or skipped rows
The stitcher misreads scroll positions when the page uses lazy loading or sticky headers.
1. Disable sticky headers or hide them before capture.
2. Increase the scroll step in Preferences, Capture, Scrolling.
3. Capture at 100% zoom; non-integer zoom causes frame mismatch.
4. On very long pages, split into two captures and allow more overlap.

### Editor opens blank or shows a black frame on high-DPI monitors
Mixed DPI scaling causes the captured bitmap to render at the wrong size.
1. Set the app to Per-Monitor v2 DPI awareness in Preferences, Display.
2. Sign out and back in so the tray agent reloads DPI context.
3. Match scaling percentages across monitors where possible.
4. Re-capture; the editor should render the frame at native resolution.

### Captures fail silently after a Windows update
An updated shell or new policy blocks screen capture access.
1. Check `%LOCALAPPDATA%\Greenshot\Logs\` for the failing API call.
2. Disable any screen-capture restriction policy under Local Group Policy.
3. Run the CLI with `-capture screen` to isolate tray-agent vs engine faults.
4. Repoint the config to a fresh `Greenshot.ini` to rule out corruption.

## FAQ

### Can Greenshot Pro run fully unattended from Task Scheduler?
Yes. Use the CLI with `-capture`, `-output`, `-silent`, and `-config` to run headless captures under a service or scheduled task account, provided that account has an interactive desktop session.

### How do I stop the tray agent from starting at login across a fleet?
Push a policy under `%PROGRAMDATA%\Greenshot\Policies\` that sets `Startup/RunAtLogin` to `false`, or remove the Run key via GPO. Per-user toggles in Preferences are overridden by machine policy.

### Does Greenshot Pro respect mixed-DPI multi-monitor layouts?
Yes, when the app is set to Per-Monitor v2 DPI awareness. Regions captured across monitors with different scaling factors are handled per-display, but you should verify the editor matches native resolution before annotating.

## Notes

Greenshot Pro is a third-party commercial product. Windows, Windows 10, and Windows 11 are trademarks of Microsoft Corporation. All product and vendor names are used for identification only and remain the property of their respective owners.