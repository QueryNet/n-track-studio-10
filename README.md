<h1 align="center">N Track Studio 10 - Multitrack Recording and Mixing DAW for Windows 10/11</h1>

<p align="center"><i>N Track Studio 10 is a Windows digital audio workstation for recording, editing, mixing and exporting multitrack sessions with virtual instruments, effects and MIDI. This page documents requirements, configuration paths, CLI flags, shortcuts and known fixes for admins, studio engineers and power users running it on Windows 10 and 11.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-4c9a2a?style=flat&labelColor=1f2328" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-0891b2?style=flat&labelColor=1f2328" alt="Version 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="N Track Studio 10 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://querynet.github.io/n-track-studio-10/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#engine-comparison">Engine Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

N Track Studio 10 combines a multitrack recorder, a non-destructive editor and a MIDI sequencer in a single Windows application, with a built-in mixer that renders finished songs and podcast episodes to WAV or MP3. The notes below target deployment, configuration and audio troubleshooting rather than a feature tour.

### What It Does

The application captures up to unlimited audio and MIDI tracks through ASIO, WASAPI or WDM drivers, applies insert and send effects per channel, and arranges clips on a timeline. Editing is non-destructive: fades, trims, time-stretching and pitch changes are stored as clip properties, and the original recorded media stays untouched on disk.

### Who It Is For

Home studio recordists, podcast producers and small project studios use N Track Studio 10 to track bands, build MIDI arrangements with virtual instruments and mix to stereo. IT admins deploy it on shared workstation images and tune the audio engine per machine.

### What Ships in the Build

The installer includes the main editor, the built-in effects rack (EQ, compression, reverb, delay, chorus), a set of bundled virtual instruments, the MP3/WAV export engine and a command-line renderer for batch jobs. Sample content and demo projects are optional at install time.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 version 1809 (x64) | Windows 11 22H2 or later |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz or higher |
| RAM | 4 GB | 16 GB for large multitrack sessions |
| GPU or display | 1280x800, integrated graphics | 1920x1080, dedicated GPU with 2 GB VRAM |
| Storage | 2 GB free for install | SSD with 50 GB+ free for session media |
| Audio interface | WDM or WASAPI onboard audio | ASIO driver interface, 24-bit/96 kHz capable |

## Key Features

* **Multitrack Recording** , captures simultaneous audio and MIDI inputs on separate tracks with punch-in and loop recording.
* **Non-destructive Editing** , stores trims, fades and gain changes as clip metadata so recorded files remain unmodified.
* **MIDI Piano Roll** , edits notes, velocity and controllers, and routes MIDI to bundled or third-party virtual instruments.
* **Built-in Effects Rack** , inserts EQ, compression, reverb, delay and modulation effects directly on channels and buses.
* **Stereo and Stem Export** , renders full mixes or individual stems to WAV or MP3 with configurable bit depth and bitrate.
* **ASIO, WASAPI and WDM Support** , selects an audio backend per device and reports driver latency in the engine settings.
* **Session Templates** , starts new projects from saved track, bus and routing layouts for repeatable setups.
* **Batch Rendering** , processes queued sessions through the headless renderer without opening the full editor.

## Configuration

| Path | Purpose |
|---|---|
| `%APPDATA%\N Track Studio 10\settings.ini` | Global application preferences, audio engine and UI options |
| `%APPDATA%\N Track Studio 10\keymap.xml` | User-defined keyboard shortcut assignments |
| `%LOCALAPPDATA%\N Track Studio 10\Cache` | Waveform peak files and transient render caches |
| `%LOCALAPPDATA%\N Track Studio 10\Logs` | Session logs, engine diagnostics and crash reports |
| `%PROGRAMDATA%\N Track Studio 10\Presets` | Machine-wide effect and instrument presets shared by all users |
| `%PROGRAMDATA%\N Track Studio 10\Plugins` | Shared VST2/VST3 scan path used by the plugin manager |

| Setting | Default | Notes |
|---|---|---|
| Audio backend | WASAPI Shared | Switch to ASIO for lowest latency on dedicated interfaces |
| Buffer size | 512 samples | Lower to 128-256 on stable ASIO drivers; raise on dropouts |
| Sample rate | 44100 Hz | Set to 48000 Hz or 96000 Hz before recording to avoid resampling |
| Auto-save interval | 5 minutes | Range 1-60 minutes; stored in `settings.ini` as `AutoSaveMins` |
| Update channel | Stable | Options: Stable, Beta; Beta receives pre-release builds |
| Log level | Info | Options: Error, Warn, Info, Debug; Debug grows log files quickly |
| Telemetry | Opt-in | Disabled by default; controlled by `TelemetryEnabled=0` in `settings.ini` |
| MP3 export bitrate | 192 kbps | Configurable per export; CBR or VBR available |

## Engine Comparison

| Audio engine | Reported latency (128 samples) | Relative CPU load | Multi-client | When to pick |
|---|---|---|---|---|
| ASIO | ~2.9 ms at 44.1 kHz | Lowest | Yes, with multi-client driver | Dedicated audio interfaces; live tracking |
| WASAPI Exclusive | ~5.8 ms at 44.1 kHz | Low | No | Interfaces without ASIO drivers |
| WASAPI Shared | ~22 ms at 44.1 kHz | Moderate | Yes | Editing and mixing alongside other apps |
| WDM | ~15 ms at 44.1 kHz | Moderate | Depends on driver | Legacy onboard audio and older devices |

## Keyboard Shortcuts

| Action | Shortcut |
|---|---|
| Start or stop playback | Space |
| Start or stop recording | R |
| Toggle loop playback | L |
| Split clip at playhead | S |
| Save session | Ctrl+S |
| Save session as new file | Ctrl+Shift+S |
| Undo last edit | Ctrl+Z |
| Toggle metronome | Ctrl+M |
| Show or hide mixer | F9 |
| Open export dialog | Ctrl+E |

## Command-Line Options

| Flag | Argument | Purpose |
|---|---|---|
| `--render` | `session.nts` | Renders a session to file without launching the GUI |
| `--format` | `wav`, `mp3` | Sets the output container for batch rendering |
| `--bitrate` | `128`, `192`, `320` | MP3 bitrate in kbps; ignored for WAV output |
| `--samplerate` | `44100`, `48000`, `96000` | Output sample rate in Hz |
| `--stems` | none | Renders individual track stems instead of a stereo mix |
| `--plugin-scan` | none | Rescans the VST2/VST3 directories and writes results to the plugin cache |
| `--config` | `path\to\settings.ini` | Uses an alternate settings file for the run |
| `--verbose` | none | Raises console logging to Debug for the invocation |

```bash
"ntrack-cli.exe" --render "C:\Sessions\episode12.nts" --format mp3 --bitrate 320 --samplerate 48000 --stems
```

| Exit Code | Meaning |
|---|---|
| 0 | Render completed successfully |
| 1 | Invalid arguments or missing input path |
| 2 | Session file failed to open or is corrupted |
| 3 | Output device or file write error |
| 4 | Plugin scan aborted due to a faulting VST |

## Troubleshooting

### Recorded audio is silent or empty

The track captures nothing even though the input meter shows activity at the interface. N Track Studio 10 is usually recording from a different input channel than the one wired to the source.

1. Open the track input selector and confirm the channel matches the interface input number.
2. Check Windows Settings > Privacy > Microphone and allow desktop apps access.
3. In the audio engine settings, verify the active device is the interface and not the onboard microphone array.
4. Re-arm the track, record a short test and confirm the waveform appears before starting the real take.

### Crackling or dropouts during playback

Audio stutters or produces clicks while the project is under load. The buffer size or plugin chain exceeds what the CPU can service in real time.

1. Raise the buffer size to 512 or 1024 samples in the engine settings.
2. Freeze or bypass CPU-heavy virtual instruments on tracks not being edited.
3. Set the DAW process priority to High in Task Manager, or disable core parking in the Windows power plan.
4. Switch from WASAPI Shared to ASIO or WASAPI Exclusive to remove the OS mixer from the path.

### MP3 export fails or produces zero-byte files

The export dialog finishes without progress, and no output file appears. Either the destination path is not writable or the session references missing media.

1. Export to a local folder such as `C:\Exports` rather than a network share or protected directory.
2. Confirm antivirus or Controlled Folder Access is not blocking writes to the output path.
3. Use File > Consolidate Media to relink any offline files before rendering.
4. Retry the export with a different format (WAV) to isolate whether the issue is the MP3 encoder.

### VST plugins do not appear in the effects list

Installed third-party plugins are missing from the insert menu. The plugin cache is stale or the VST folder was never scanned.

1. Open Preferences > Plugins and confirm the VST2 and VST3 scan paths include the install directory.
2. Run `ntrack-cli.exe --plugin-scan --verbose` and check the console for faulting plugins.
3. Install only 64-bit plugins; 32-bit VST bridging is not supported in the 64-bit build.
4. Clear the plugin cache under `%LOCALAPPDATA%\N Track Studio 10\Cache` and rescan.

## FAQ

### Can I move a session to another Windows machine without losing plugins?

Yes, provided the same 64-bit plugins and versions are installed on the target machine. Copy the entire session folder including the media subfolder, then open the `.nts` file; use Consolidate Media first to gather external references into one folder.

### How does N Track Studio 10 handle driver changes mid-session?

Changing the active audio device forces a reinitialize of the engine and briefly drops monitoring. Stop playback first, then switch devices in Preferences > Audio; the session data and routing are preserved while the new driver loads.

### Does the batch renderer support scheduled or headless runs?

Yes, `ntrack-cli.exe` runs without the GUI and returns the documented exit codes, so it can be called from Task Scheduler or a CI step. Supply an alternate settings file with `--config` when running under a service account that has no user profile.

## Notes

N Track Studio is a product of NCH Software. Windows, ASIO, VST and MP3 are referenced as technologies of their respective owners. Settings paths and CLI flags reflect the current Windows 10/11 x64 build and may change between releases.