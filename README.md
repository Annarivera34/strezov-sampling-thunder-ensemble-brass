<h1 align="center">Strezov Sampling Thunder Ensemble Brass - Cinematic Brass Ensemble Library on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-166534?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-44cc11?style=flat" alt="Version v1.0"></p>

<p align="center"><i>Strezov Sampling Thunder Ensemble Brass - cinematic brass library, low brass sections, dynamic swells, ensemble articulations</i></p>
​
<p align="center"><img src="./assets/cover.png" alt="Strezov Sampling Thunder Ensemble Brass on Windows, reference page banner" width="100%"></p>
​
<h2 align="center">🛠️ Download for Windows 10/11</h2>

<p align="center">
  <a href="https://annarivera34.github.io/strezov-sampling-thunder-ensemble-brass/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a Low Brass Swells articulation set with three dynamic curve shapes (slow, medium, fast) mapped to the mod wheel.
* Fixed an issue where sustained horn notes dropped out after roughly 90 seconds of continuous legato play in the standalone player.
* Improved sample streaming for the tuba and contrabass trombone layers, reducing initial load time by about 35 percent on NVMe drives.
* Removed the legacy 32-bit VST2 wrapper; the library now loads only through the 64-bit VST3 and AAX plug-ins.
* Updated the bundled Kontakt player engine to version 7.10.5 with fixes for Windows 11 24H2 audio device enumeration.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-10 | Low Brass Swells, faster tuba streaming, VST3 and AAX only |
| 2026.1 | 2026-01-14 | Ensemble shorts round robin, Kontakt 7.10 engine |
| 2025.4 | 2025-11-03 | Fixed release tail cutoffs, new hall impulse preset |
| 2025.3 | 2025-09-22 | Dynamic swell controller overhaul, memory usage reduced |
| 2025.2 | 2025-07-08 | Added bass trombone sus, fixed articulation switching lag |

## Core features

* Layered low brass sections covering contrabass trombone, tuba, bass trombone, and horn ensemble in unison and divisi.
* Dynamic swells mapped to the mod wheel across all sustained articulations.
* Ensemble articulations including marcato, staccatissimo, sforzando, and measured tremolo.
* Multiple microphone positions with on-board mixer for close, section, and hall perspectives.
* Time-based legato transitions with adjustable attack and release across the full brass range.
* Standalone Windows player plus VST3 and AAX plug-in formats for use in any major DAW.
* Articulation keyswitch mapping with user-editable switch layout saved per project.
* Built-in convolution reverb with impulse responses recorded in a scoring stage.

## Migration from previous versions

Version 2026.2 drops the 32-bit VST2 wrapper and moves all plug-in loading to the 64-bit VST3 and AAX formats. Projects that still reference the old VST2 DLL will not find it on load, and the user settings directory has moved from `%APPDATA%\StrezovSampling\ThunderBrass` to `%LOCALAPPDATA%\StrezovSampling\ThunderBrass`. Any custom keyswitch layouts or mic mix presets stored in the old location must be copied across manually.

Before upgrading, open the previous version and export each keyswitch map and mic mix preset to a `.tbp` file using File > Export Presets. Close your DAW, run the 2026.2 installer, then use File > Import Presets in the new player to load each `.tbp` file. After confirming your presets load, delete the old `%APPDATA%` folder to reclaim disk space.

## FAQ

### Can I use the library on more than one Windows machine?

Yes. The license covers two activations per user, managed through the Strezov Sampling account portal. Deactivate a machine from the portal before moving the library to a new computer.
​
### Does the library require a separate Kontakt license?

No. Thunder Ensemble Brass ships with its own bundled player engine, so no separate Kontakt purchase or serial is needed.
​
### Why does my DAW not list the plug-in after the 2026.2 update?

The 32-bit VST2 wrapper was removed. Rescan your plug-in folders in the DAW and select the VST3 version, which installs to `C:\Program Files\Common Files\VST3`.

### Can I resample the ensemble sections into a lighter template?

Yes. The built-in render function in the standalone player exports any articulation to 24-bit WAV, which you can then load into a lighter sampler instance.

## Notes

Strezov Sampling and Thunder Ensemble Brass are trademarks of Strezov Sampling. Windows is a trademark of Microsoft Corporation. Kontakt is a trademark of Native Instruments. Plug-in format availability and sample content may change between releases.

<!-- m:e9d1fa7ba5 -->
