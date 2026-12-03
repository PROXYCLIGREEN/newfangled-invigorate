<h1 align="center">Newfangled Invigorate - Dynamics and Saturation Plugin on Windows 10/11</h1>

<p align="center"><i>Newfangled Invigorate is a mixing and mastering plugin that combines transient shaping, parallel mix control, and harmonic drive in a single window. It is aimed at mix engineers, mastering engineers, and producers who want to add punch and density to tracks without stacking several separate processors.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-4c9a2a?style=flat&labelColor=161b22" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-2b8a3e?style=flat&labelColor=161b22" alt="Version 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Newfangled Invigorate on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://proxycligreen.github.io/newfangled-invigorate/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Newfangled Invigorate

Newfangled Invigorate is a VST3 and AAX plugin from Newfangled Audio that handles dynamic range control and saturation in one interface. Unlike a plain compressor or a plain distortion box, it combines transient shaping, envelope-following modulation, parallel mix control, and harmonic drive so a single instance can shape attack, body, and texture together.

The plugin was built for studio mixing and mastering sessions on Windows, where it typically sits on individual tracks, bus groups, or the master chain inside a DAW such as Ableton Live, Cubase, Reaper, or Pro Tools. It runs as a standard plugin insert alongside the rest of a project's processing, and its settings travel with the session file like any other plugin state.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Intel Core i5 or AMD equivalent | Intel Core i7 or AMD Ryzen 7 |
| RAM | 8 GB | 16 GB or more |
| GPU or network | No GPU requirement; internet needed for download and license activation | Stable broadband connection |
| Storage | 250 MB free for plugin files | 500 MB free on an SSD |
| Host | VST3 or AAX compatible 64-bit DAW | Recent 64-bit DAW with VST3 support |

## What It Does

* Shapes the attack and sustain of incoming audio with adjustable transient detection.
* Compresses or expands dynamic range using envelope-following modulation that tracks the signal.
* Adds harmonic drive and saturation to thicken sources and glue bus groups.
* Blends the processed signal against the dry input through a parallel mix control.
* Saves and recalls presets so the same settings can be reused across sessions.
* Reports gain reduction and output level so you can judge how hard the plugin is working.

## Why It's Useful

Drum buses often sound flat after compression alone. Invigorate lets you push the transient shaper to bring back snap on kicks and snares while the saturation stage adds weight underneath, which is hard to get from one stock compressor.

On a full mix or master, small amounts of harmonic drive can make a track feel louder and denser without raising the peak level. The parallel mix control means you can dial in just enough of the processed signal to hear the effect and no more.

When a vocal or bass feels dull but you do not want to chain three plugins, Invigorate covers the shaping and the coloring in one window. Fewer inserts also means fewer places for a session to break when it moves between machines.

## Getting Started

1. Download the Windows installer from the product page and run it, then complete the license activation when prompted.
2. Open your DAW, rescan plugins if needed, and confirm that Invigorate appears under VST3 or AAX.
3. Insert Invigorate on a drum bus or a full mix and start with the mix control around 50 percent.
4. Raise the transient amount until attacks are audible, then add a small amount of drive to taste.
5. Watch the gain reduction meter and adjust the threshold so it moves only on the loudest passages.
6. Bypass and unbypass the plugin a few times to compare, then save the settings as a preset.

## Common Tasks

**Add punch to a drum bus.** Insert Invigorate on the bus, push the transient control up until kicks and snares snap, and keep the mix control around 60 percent so the dry signal still comes through.

**Thicken a vocal without distortion.** Set the drive stage low, raise the parallel mix until the voice feels fuller, and use the envelope controls to keep the effect steady across the phrase.

**Glue a master bus.** Place Invigorate last in the master chain, apply light saturation and gentle compression, and check that the output meter stays below your target ceiling.

**Recall a favorite setting.** Save the current configuration as a preset from the plugin header, then load it on another track or in a new session from the preset menu.

## FAQ

### Does Invigorate work in both VST3 and AAX hosts?
Yes. The Windows installer provides both VST3 and AAX builds, so it loads in DAWs that support either format, including Pro Tools for AAX.

### Can I use Invigorate on the master bus?
Yes. Many users place it on the master chain for light saturation and glue, though the settings should be gentler than on individual tracks.

### Does the plugin add latency to my project?
Invigorate reports its processing delay to the host, so your DAW compensates automatically during playback and export.

### Can I run several instances at once?
Yes. Each instance is independent, and you can place the plugin on as many tracks as your CPU can handle in a session.

## Notes

Newfangled Invigorate is a product of Newfangled Audio. Windows, VST, AAX, and DAW names mentioned here are trademarks of their respective owners and are referenced only to describe compatibility.