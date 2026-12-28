<h1 align="center">VANTOR</h1>

<p align="center">A music player for Windows, for people who keep their music as files.</p>

<p align="center"><a href="../../releases/latest"><b>Download for Windows</b></a></p>

![Browsing albums in Cover Flow, turning a sleeve over and playing a song](docs/cover-flow.gif)

VANTOR plays the music on your computer and shows it the way record sleeves deserve to be shown. It is written in Rust, runs as one 17 MB program, and has no account, no ads and no tracking.

## What it does

### Four finishes, and a studio to make your own

Obsidian Gold, Liquid Chrome, Ivory & Titanium and Nocturne. Each has its own materials, lettering and layout. The Design Studio lets you change colours, surfaces, layout and motion, and save the result to a file.

![Switching between the four finishes](docs/finishes.gif)

### A click wheel that turns

Drag around the ring to set the volume. The buttons skip, pause and take you back to your albums.

![Turning the click wheel to change the volume](docs/click-wheel.gif)

### Clicks you can feel

Every sleeve in Cover Flow and every step of the click wheel and volume knob gives a small click the moment you move it, in the spirit of the old iPods. Settings has a switch to turn it off and a slider for how loud it is.

The click was made for VANTOR and plays beside the music, so it never changes your songs. In exclusive mode it stays silent while music plays. Bluetooth headphones play every sound a moment late, so the click feels best through a wire or speakers.

### Lyrics that follow the song

VANTOR finds lyrics on [LRCLIB](https://lrclib.net) and falls back to the ones in your files. You can turn the online search off, or choose a lyrics file yourself.

![Lyrics moving in time with a song](docs/lyrics.gif)

### Your folders, as you arranged them

Add any folder and play straight through it, or open the folders inside. Taking a folder out again never touches the files. If a drive is unplugged, its songs keep their play counts and playlists until it comes back.

![Opening a folder and playing it](docs/folders.gif)

### Fix all

Looks up songs with missing or wrong details in Apple's public music catalogue. You see every change first and choose what to keep. Your files are only written to if you ask for it.

![The Fix all page with suggested changes](docs/fix-all.png)

### Sound

- Plays FLAC, ALAC, WAV, AIFF, MP3, AAC and Ogg Vorbis.
- Shows what each file really is, such as "Hi-Res Lossless 24-bit / 96 kHz".
- Shares the output with your other apps by default. Exclusive mode sends music straight to the device at the file's own rate, and is one switch in Settings.
- Tells you whenever something changes the samples on their way to the device.

![The Studio page with spectrum and levels](docs/studio.png)

## Install

1. Download `VANTOR-Setup-1.5.2.exe` from the [latest release](../../releases/latest).
2. Open it and press Install. It does not need administrator rights.

![The VANTOR installer](docs/installer.png)

Windows may say it does not recognise the app, because the program is not signed. Choose "More info", then "Run anyway", if you trust where you got it. The release page lists a SHA-256 checksum so you can check the file.

To update, open a newer installer, or use Settings, Version, "Update from a file". Your library and settings stay. VANTOR never updates itself.

VANTOR needs Windows 10 or 11 (64-bit) and Microsoft Edge WebView2, which most Windows computers already have.

## Keys

| Key | Does |
| --- | --- |
| Space | Play or pause |
| Ctrl + Left, Ctrl + Right | Previous or next song |
| Left, Right, or typing an artist or album, whichever the sleeves are sorted by | Move through Cover Flow |
| Enter | Turn the sleeve over |
| Ctrl + F | Search |
| F11 | Full screen |
| Backspace | Go back |

## Privacy

Your library stays on your computer. VANTOR only goes online for two things:

- **Lyrics:** the title, artist, album and length of a song go to LRCLIB the first time you show its lyrics. You can turn this off in Settings.
- **Song details:** the artist, the song or album name and your Windows region go to Apple's catalogue when you open Fix details or start a search in Fix all. Covers you pick are downloaded from there too.

## Build it yourself

You need [Rust](https://rustup.rs), [Node.js](https://nodejs.org) and the Visual Studio C++ build tools.

```
npm install
npx vite build
cd src-tauri
cargo build --release --features tauri/custom-protocol
```

The program is then `src-tauri/target/release/vantor.exe`. A copy with "Setup" in its file name opens as the installer. `tools/release.sh` makes the one for publishing.

| Folder | Holds |
| --- | --- |
| `src-tauri/src` | Audio engine, library, lyrics, installer (Rust) |
| `src/views`, `src/ui`, `src/shell` | Pages and controls (Svelte) |
| `src/lib` | Themes, materials and state (TypeScript) |

## Credits

Built with [Tauri](https://tauri.app), [Svelte](https://svelte.dev), [Symphonia](https://github.com/pdeljanov/Symphonia), [cpal](https://github.com/RustAudio/cpal), [Rubato](https://github.com/HEnquist/rubato), [Lofty](https://github.com/Serial-ATA/lofty-rs) and [SQLite](https://sqlite.org). Lettering is set in Jost, Spectral, Hanken Grotesk, Inter, IBM Plex and DM Mono, all under the SIL Open Font License. Lyrics come from LRCLIB and song details from Apple's search service. VANTOR is not connected to either.

The albums, artists and songs in these pictures are made up for the demo.

## Licence

VANTOR's own code is under the [MIT licence](LICENSE). The libraries and fonts it uses keep their own licences.
