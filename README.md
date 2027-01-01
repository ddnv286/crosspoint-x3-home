# X3 Home

A home screen for the Xteink X3 on CrossPoint: the current book with a large cover, reading
stats and the launcher icons, in English and Vietnamese. It runs from the SD card
(`/plugins/x3-home`) on firmware built with dessen apps; the cover needs the changes in
`firmware-patch`.

- `src/x3home.rs`: the app. `build.sh` builds `build/app.bin` and runs the screen tests (WSL).
- `preview/render.sh`: draws every screen to `build/preview`.
- `send-to-x3.ps1`: sends books, the app or firmware over Wi-Fi while File Transfer is open.
- `firmware-patch/`: the changes to CrossPoint's firmware: covers without PSRAM, and English and
  Vietnamese menus only.
- `FLASHING-GUIDE.md`: how to install the firmware and this app on the reader.
- `test/test_sender.py`: the sender's tests, `py -3.11 -m unittest test.test_sender`.

The app and the firmware must use the same dessen commit (now `ab09b60`).

## Building the firmware

The patches apply to [crosspoint-reader](https://github.com/crosspoint-reader/crosspoint-reader)
(MIT) at commit `c6539a7`:

```bash
git clone -c core.autocrlf=false https://github.com/crosspoint-reader/crosspoint-reader
cd crosspoint-reader
git checkout -b x3-home c6539a7
git submodule update --init --recursive
git am ../x3-home-app/firmware-patch/*.patch
```

Set up PlatformIO as its `docs/contributing/getting-started.md` says. Build from PowerShell, not Git
Bash; the second part of the version number is yours to choose:

```powershell
$env:PYTHONUTF8 = '1'; $env:CROSSPOINT_RC_HASH = 'x3home2'
pio run -e gh_release_rc
```

The result is `.pio/build/gh_release_rc/firmware.bin`. Built files (`build/`, `firmware/`) are not in
this repository.
