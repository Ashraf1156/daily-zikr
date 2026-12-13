<p align="center">
  <img src="assets/icon.png" alt="Zikr Counter icon" width="128">
</p>

<h1 align="center">Zikr Counter</h1>

<p align="center">
  A simple, free Windows app for your daily zikr.<br>
  Keep a library of the zikr you read, count with the backtick key, and see your totals for today and all time.
</p>

<p align="center">
  <a href="LICENSE"><img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-green.svg"></a>
  <img alt="Platform: Windows 10 and 11" src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078D6.svg">
  <img alt="Built with Rust" src="https://img.shields.io/badge/built%20with-Rust-orange.svg">
</p>

<p align="center">
  <img src="assets/screenshot.png" alt="Zikr Counter window showing the zikr library, today's count, and the totals" width="600">
</p>

---

## Features

- **Zikr library.** Six defaults are included: Subhanallah, Alhamdulillah, Allahu Akbar, La ilaha illallah, Astaghfirullah, and a short durood. You can paste any zikr to add it, and remove ones you no longer use.
- **Counting with the backtick key.** Press `` ` `` (the key above Tab) to count. You can also click the button. Undo takes back the last count.
- **Totals.** See today's count and all-time count for the selected zikr, a table of every zikr, and the totals for the last 7 days.
- **Arabic that looks right.** Arabic letters join and read correctly, so the zikr looks the way it should.
- **Private.** Everything is stored on your computer as a plain JSON file. Nothing is sent anywhere, and there are no accounts.
- **Free and open source** under the [MIT License](LICENSE).

## Download

Download `zikr-counter.exe` from the [latest release](https://github.com/Ashraf1156/daily-zikr/releases/latest), then run it. No installer is needed.

Windows may show a **"Windows protected your PC"** message, because the app is not code-signed. Click **More info**, then **Run anyway**. You can check the file against the SHA-256 checksum listed in the release notes.

### Optional: install it properly

Run the install script from the project folder. It copies the app to `%LOCALAPPDATA%\ZikrCounter` and adds a Start menu shortcut:

```powershell
.\install.ps1
```

To have the counter open each time you sign in to Windows:

```powershell
.\install.ps1 -AutoStart
```

Uninstalling does not delete your counts. To remove them as well, delete `%APPDATA%\ZikrCounter`.

## How to use it

1. Pick a zikr from the list on the left. The selected zikr is shown in Arabic in the middle.
2. Press `` ` `` each time you finish one repetition. Your count for today goes up by one.
3. Use **Undo last count** to correct a mistake.
4. To add your own zikr, open **Add a zikr**, give it a name (optional), paste the text, and click **Add to library**.
5. To remove a zikr from the library, select it and click **Remove from library**. Its past counts stay in your totals.

The backtick only counts while the Zikr Counter window is focused. It does not take over the key in other programs.

## Where your data is kept

| What | Where |
| --- | --- |
| Your zikr library and counts | `%APPDATA%\ZikrCounter\data.json` |
| Installed app (if you used `install.ps1`) | `%LOCALAPPDATA%\ZikrCounter\` |

The counts are stored per day, so "today" and "last 7 days" use your computer's local date. All-time totals are the sum of every day.

## Build from source

You need [Rust](https://rustup.rs). Two toolchains work on Windows:

**MSVC (the standard one).** You need the Visual Studio Build Tools with the "Desktop development with C++" workload.

```powershell
cargo build --release
```

**GNU with MinGW.** If you don't have the Visual Studio Build Tools, install the GNU toolchain and [MinGW-w64](https://www.mingw-w64.org/) so that `windres` and `gcc` are on your `PATH`:

```powershell
rustup toolchain install stable-x86_64-pc-windows-gnu
cargo +stable-x86_64-pc-windows-gnu build --release
```

Either way, the exe is at `target\release\zikr-counter.exe`.

If the build fails with a "path too long" error, the project folder path is too deep for Windows. Put the build output in a short folder instead:

```powershell
$env:CARGO_TARGET_DIR = "C:\zkbuild"
cargo build --release
```

## Run the tests

```powershell
cargo test
```

## Project layout

```
src/main.rs     window, library panel, counter and totals
src/store.rs    zikr library, daily counts, saving and loading
src/arabic.rs   joins Arabic letters for display (stored text is never changed)
build.rs        embeds the app icon in the exe
assets/         app icon and screenshot
install.ps1     per-user install script
```

## Contributing

Bug reports, suggestions and pull requests are welcome. Please keep the app simple: its job is to help you do zikr every day.

## License

Released under the [MIT License](LICENSE). You are free to use, copy, change and share it.
