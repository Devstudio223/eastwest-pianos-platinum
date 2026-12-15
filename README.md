<h1 align="center">Eastwest Pianos Platinum - Vintage Grand Piano Sample Library on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-3fb950?style=flat&labelColor=24292e" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-6f42c1?style=flat&labelColor=24292e" alt="Version 2026"></p>

<p align="center"><i>Eastwest Pianos Platinum - vintage grand piano samples, mic position mixer, tonal presets, piano VST</i></p>
​
<p align="center"><img src="./assets/cover.png" alt="Eastwest Pianos Platinum on Windows, reference page banner" width="100%"></p>

<h2 align="center">⬇️ Setup on Windows 10/11</h2>

<p align="center">
  <a href="https://devstudio223.github.io/eastwest-pianos-platinum/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a room mic balance control to the Mic Positions panel so four microphones can be mixed without leaving the main window.
* Fixed dropped notes that occurred when switching tonal presets during sustained playback in the standalone app.
* Improved sample streaming so large multi-mic instruments load from disk with lower memory use on Windows 11.
* Removed the legacy 32-bit standalone host, leaving only the 64-bit VST3 and standalone builds.
* Updated the sample engine to build 3.8.2, which corrects a rare crash on project reload with multiple instances.
​
## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.3 | 2026-02-18 | Room mic balance control, preset switch fix, 64-bit only |
| 2026.2 | 2025-12-09 | Lower memory streaming, engine 3.8.2, reload crash fix |
| 2026.1 | 2025-10-21 | Four-grand sample set update, resizable mic panel |
| 2025.4 | 2025-08-05 | Tonal preset recall fix, faster library scan |
| 2025.3 | 2025-06-17 | Velocity curve editor, pedal noise levels, VST3 fixes |

## Core features

* Samples four vintage grand piano models with multiple velocity layers and release samples.
* Mixes close, side, room, and far microphone positions per piano from the Mic Positions panel.
* Applies tonal presets that reshape EQ, mic balance, and velocity response in a single click.
* Runs as a 64-bit VST3 plugin and a standalone Windows application.
* Streams samples from disk so full multi-mic instruments stay within practical memory limits.
* Edits velocity curves and pedal noise levels per preset and saves them with the project.
* Scans and indexes installed piano libraries from the Library Manager.
​
## Migration from previous versions

Version 2026.3 drops the 32-bit standalone host and moves all settings from the old `Documents/Eastwest Pianos` folder into `%APPDATA%\Eastwest\Pianos Platinum`. Projects saved with the 32-bit host still load in the 64-bit VST3, but any custom mic balance stored in the old format is read once and then rewritten in the new layout. Tonal presets from 2025.x releases remain compatible.

To upgrade, close any open host, back up the old `Documents/Eastwest Pianos` folder, then run the 2026.3 installer. On first launch, use Import Settings in the Preferences window to pull mic balances and velocity curves from the backup, and re-add the VST3 in your DAW if it was previously pointing at the 32-bit path.

## FAQ

### Can I mix microphone positions differently for each grand piano?

Yes. Each of the four piano models keeps its own mic balance, so changes to the close and room levels on one piano do not affect the others.

### Do tonal presets carry over between the VST3 plugin and the standalone app?
​
Yes. Presets are stored in the shared settings folder under `%APPDATA%`, and both builds read the same preset list on launch.

### How much disk space do the four piano sample sets need?

A full install of all four grands with every microphone position takes roughly 60 GB, and individual pianos can be installed separately from the Library Manager.

### Why did my project fail to reopen after updating to 2026.3?

Projects that referenced the removed 32-bit standalone host need the VST3 instance re-added once; after that the project opens normally and keeps its mic and preset settings.

## Notes

Eastwest Pianos Platinum is a product of Eastwest Sounds. Windows is a trademark of Microsoft Corporation. VST is a trademark of Steinberg Media Technologies GmbH. All other product names are the property of their respective owners.

<!-- m:c335b6426c -->
