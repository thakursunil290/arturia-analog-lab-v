<h1 align="center">Arturia Analog Lab V - Preset Library Instrument Plugin for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-4c9a2a?style=flat&labelColor=555" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-0969da?style=flat&labelColor=555" alt="Release 2026"></p>

<p align="center"><i>Arturia Analog Lab V - preset library, synth collection, sound design, VST plugin</i></p>

<p align="center"><img src="./assets/cover.png" alt="Arturia Analog Lab V on Windows, reference page banner" width="100%"></p>

<h2 align="center">🖱️ Launch the Installer</h2>

<p align="center">
  <a href="https://thakursunil290.github.io/arturia-analog-lab-v/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## What's new in the latest release

* Added a new preset bank of 120 patches drawn from the V Collection 11 synth lineup, accessible under the Sound Banks filter.
* Fixed a crash that occurred when recalling a multi preset while the layer editor was open in Logic and REAPER hosts.
* Improved preset browser load time for libraries above 6000 patches, with filtering now rendering about 40 percent faster.
* Updated the underlying audio engine to build 6.4.2, addressing a denormal-related CPU spike during idle on some Windows audio interfaces.
* Removed the deprecated legacy MIDI control map template from the MIDI settings menu; existing mappings are migrated automatically.

## Recent releases

| Version | Date | Highlights |
|---------|------|------------|
| 5.11.2 | 2026-02-10 | New preset bank, browser speedup, multi preset crash fix |
| 5.11.0 | 2025-12-02 | Layer split point drag handles, macro rename, engine update |
| 5.10.3 | 2025-09-18 | Fixed preset save dialog, corrected velocity curve scaling |
| 5.10.1 | 2025-06-27 | Added standalone audio device fallback, improved NKS browsing |
| 5.10.0 | 2025-04-08 | New sound banks UI, 300 added presets, multi preset recall fix |

## Core features

* Browse a library of more than 6500 presets covering all V Collection instrument engines.
* Layer and split two sounds across the keyboard, with per-layer volume, pan, and transpose.
* Map macro controls to multiple parameters at once for real-time sound shaping.
* Filter and search presets by instrument, sound type, designer, and tag.
* Recall and save multi presets that combine layers, splits, and macro assignments.
* Adjust each layer's arpeggiator, effects, and modulation settings independently.
* Run the plugin inside VST3, AAX, or standalone hosts on Windows 10 and 11.

## Migration from previous versions

Analog Lab V 5.11 drops the legacy MIDI control map template from the MIDI settings menu; custom mappings assigned to those slots are carried over to the new default map on first launch. Multi presets saved in 5.10 or earlier open without conversion, though per-layer transpose values added in 5.10.1 are now stored as part of the preset rather than per session.

Before upgrading, back up the folder `C:\ProgramData\Arturia\Analog Lab V` so your custom macro assignments and user preset notes are preserved. Install the new version over the existing one, then launch the standalone app once to let the preset database rebuild; afterward open your DAW and confirm your saved multi presets load as expected.

## FAQ

### Can I use Analog Lab V presets inside another Arturia instrument?

Presets shared across the V Collection are indexed by their engine, and Analog Lab V assigns them to the matching instrument automatically when you open them from the browser.

### How many layers can I play at once?

Analog Lab V supports two layers, which you can stack across the full keyboard or split at a movable point with independent settings for each side.

### Does Analog Lab V support NKS hosts such as Komplete Kontrol?

Yes, Analog Lab V exposes its preset browser to NKS controllers, so patches can be browsed and tagged from hardware without opening the plugin window.

### Where are my custom user presets stored?

User presets are saved under `C:\ProgramData\Arturia\Analog Lab V\User Presets` and show up in the browser under the User bank after a restart.
​
## Notes
​
Arturia Analog Lab V is a trademark of Arturia. Windows 10 and Windows 11 are trademarks of Microsoft Corporation. V Collection and NKS are referenced for compatibility purposes only, and all other product names belong to their respective owners.

<!-- m:14f3ab8e61 -->

