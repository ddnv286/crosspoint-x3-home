# X3 Home

A home screen for the Xteink X3 on CrossPoint: the current book with a large cover, reading
stats and the launcher icons. It runs from the SD card (`/plugins/x3-home`) on firmware built
with dessen apps; the cover needs the `x3-home` branch of `crosspoint-reader`.

- `src/x3home.rs`: the app. `build.sh` builds `build/app.bin` and runs the screen tests (WSL).
- `preview/render.sh`: draws every screen to `build/preview`.
- `send-to-x3.ps1`: sends books, the app or firmware over Wi-Fi while File Transfer is open.
- `FLASHING-GUIDE.md`: how to install the firmware and this app on the reader.
- `test/test_sender.py`: the sender's tests, `py -3.11 -m unittest test.test_sender`.

The app and the firmware must use the same dessen commit (now `ab09b60`).
