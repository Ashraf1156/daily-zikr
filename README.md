# Zikr Counter

A small Windows app for daily zikr. Keep a library of the zikr you read, press the backtick key (`` ` ``) to count, and see how many you made today and in total.

- Library of zikr: six defaults (Subhanallah, Alhamdulillah, Allahu Akbar, La ilaha illallah, Astaghfirullah, short durood), plus any text you paste in.
- Count with the `` ` `` key while the window is focused, or click the button. Undo takes back one count.
- Totals: today, all time, per zikr, and the last 7 days.
- Data is saved to `%APPDATA%\ZikrCounter\data.json` as plain JSON, and nothing is sent anywhere.

## Install

Build the app yourself (below), then run:

```powershell
.\install.ps1              # copies the app and adds a Start menu shortcut
.\install.ps1 -AutoStart   # also opens the counter when you sign in to Windows
```

Uninstalling does not delete your counts. To remove them, delete `%APPDATA%\ZikrCounter`.

## Build

You need Rust (rustup). With the MSVC toolchain and Visual Studio Build Tools:

```powershell
cargo build --release
```

The exe is then at `target\release\zikr-counter.exe`.

If you use the GNU toolchain with MinGW instead, build with:

```powershell
cargo +stable-x86_64-pc-windows-gnu build --release
```

## Test

```powershell
cargo test
```

## Notes

- Arabic is shaped in the app so letters join correctly, since the UI library does not do this itself. Only the display is changed; your saved text is stored exactly as pasted.
- The backtick only counts while this window is focused, so it does not take over the key in other apps.

## Free and open source

Zikr Counter is free for everyone to use, copy, change and share. There are no ads, no accounts, and no fees.

## License

MIT. See [LICENSE](LICENSE).
