# Installing the custom home screen on your Xteink X3

"Flashing" means replacing the software inside the reader. You do it from the reader's own
menu. There is no cable and nothing to open.

**Time:** about 30 minutes, most of it reading and checking.
**Order matters:** do the steps from top to bottom, and stop where a step says stop.

> **Progress, 1 January 2027: steps 2 and 3 are done.** The card was in the PC, so the files were
> copied straight onto it, checked, and the whole card was backed up to
> `x3-sd-backup-2027-01-01`. Continue at **step 1, point 1** (charge and unplug), then **step 4**.

## Before you start: what can go wrong

- **Your books and settings stay on the SD card.** Flashing doesn't erase it.
- **The reader checks the file before installing it.** A damaged file, or one for another
  reader, is refused and nothing changes.
- **Your way back is Recovery Mode**, a start-up menu that can install the official software
  again. Step 4 tests it *before* you change anything.
- **The real risk:** if new software can't start at all, Recovery Mode can't start either.
  This reader has no working USB connection, so the only fix left would be opening it up. This is
  unlikely, but it can happen, and this build has not been tested on a real X3 yet.

If you aren't comfortable with that last point, stop here. Sending books over Wi-Fi works on your
current software without any of this.

## The buttons

| Where | Buttons | In menus |
|---|---|---|
| Below the screen | Back, Confirm, Left, Right | Left and Right move the selection |
| On the side | Power, Side Up, Side Down | Side Up and Side Down also move the selection |

The bottom of the screen shows what each button below it does. To find **Side Up**, open any menu and
press the side buttons: Side Up is the one that moves the selection up. You need it in step 4.

**Turning the reader off or on:** hold Power for about a second, then let go.

## Step 1: Get ready

1. Charge the reader to **at least 50%**, then **unplug the cable**. Recovery Mode may not open
   while the cable is connected.
2. Connect the PC and the reader to the same Wi-Fi network.
3. Optional but wise: turn the reader off, put its SD card in the PC, and copy the whole card to a
   folder. This keeps your reading positions and bookmarks safe. Put the card back afterwards.

## Step 2: Download the official software (your way back)

On the PC, run this to download official CrossPoint 2.1.0:

```powershell
Invoke-WebRequest "https://github.com/crosspoint-reader/crosspoint-reader/releases/download/2.1.0/crosspoint-2.1.0-x3-x4.bin" -OutFile "C:\Users\vinhddn\Documents\PersonalProjects\Crosspoint\x3-home-app\firmware\crosspoint-2.1.0-x3-x4.bin"
```

Then check that it arrived intact:

```powershell
(Get-FileHash "C:\Users\vinhddn\Documents\PersonalProjects\Crosspoint\x3-home-app\firmware\crosspoint-2.1.0-x3-x4.bin").Hash -eq "84a98c7ec30b6577f15c9fa8dd83304b46952bff47e941ff794d428dc3021cb0"
```

It must say **True**. If it says False, delete the file and download it again.

## Step 3: Send everything to the reader

1. On the reader: **Home > File Transfer (Truyền tệp) > Join a Network (Kết nối mạng)**. Leave that screen open.
2. On the PC, run:

```powershell
& "C:\Users\vinhddn\Documents\PersonalProjects\Crosspoint\x3-home-app\send-to-x3.ps1" -App -Firmware "C:\Users\vinhddn\Documents\PersonalProjects\Crosspoint\x3-home-app\firmware\crosspoint-2.1.0-x3-x4.bin","C:\Users\vinhddn\Documents\PersonalProjects\Crosspoint\x3-home-app\firmware\x3-home-firmware.bin"
```

3. Wait for four lines that start with **Sent**: `app.bin`, `manifest.json`,
   `crosspoint-2.1.0-x3-x4.bin` and `x3-home-firmware.bin`.
4. On the reader, press **Back** to leave File Transfer.

If it says *No reader at crosspoint.local*, add `-Reader` and the address on the reader's screen to
the end of the command, for example `-Reader 192.168.1.50`.

Nothing has been installed yet. The files are only on the card.

## Step 4: Practise Recovery Mode

This changes nothing on the reader.

1. Check that the cable is unplugged. Turn the reader **off**.
2. Press and hold **Side Up**. While holding it, press and hold **Power** too.
3. Keep both held until the screen changes, then let go.
4. You should see **Chọn tệp firmware (.bin)** (*Select firmware file*) with `crosspoint-2.1.0-x3-x4.bin` in the list.

**Don't select anything.** Back doesn't leave this screen. To leave, hold Power to turn the reader
off, then turn it on normally.

> **STOP if this screen doesn't open after three tries, or the official file isn't listed.**
> Don't go on to step 5. Tell me what you saw instead.

## Step 5: Install

1. Go to **Cài đặt > Hệ thống > Cập nhật firmware từ thẻ SD**
   (*Settings > System > SD Card Firmware Update*).
2. Select **`x3-home-firmware.bin`**. The reader shows *Đang kiểm tra firmware...*
3. It asks **Cập nhật firmware?** and shows the file name. Read the name, then choose **Xác nhận**
   (*Confirm*). **Hủy** cancels.
4. You see *Đang cập nhật...* and *Không được tắt nguồn!* (*Do not power off*). **Don't press anything until it finishes.**
5. It shows *Cập nhật hoàn tất* (*Update complete*) and restarts by itself. If it doesn't restart, hold Power for a few
   seconds.

Give the first start a full minute.

## Step 6: Check it before going further

1. Open **Cài đặt** (*Settings*). The version at the top should be **2.1.0-rc+x3home**.
2. Open a book, turn a few pages, and go back Home.
3. **Repeat step 4** on the new software, so you know Recovery Mode still works.

The home screen still looks like the old one. That's expected: the new one is off until step 7.

## Step 7: Turn on the new home screen

Do these in this order; the second menu stays empty until the first is on.

1. **Cài đặt > Kết nối > Plugin** (*Settings > Connectivity > Plugins*): choose **Bật** (*Enabled*).
2. **Cài đặt > Hiển thị > Home Launcher** (*Settings > Display*): choose **X3 Home**. This menu has no
   Vietnamese name yet.
3. **Cài đặt > Hệ thống > Đồng hồ** (*Settings > System > Clock*): check that **Múi giờ** (*Time Zone*) is
   *Bangkok / Jakarta / Hanoi*, and use **Đồng bộ đồng hồ** (*Sync Clock*) once. "Today" and your
   streak depend on the clock.
4. Go Home. If the book has a cover, *Đang tải* (*Loading*) appears once while it's prepared.

Your current book, *Dưới Bầu Trời Giả*, has no cover image in its file, so you'll see its title and
author instead. Open a book that has a cover to see the large one. The home screen's own labels
(Today, 7 days, Library...) are in English.

On the new home, **Confirm** or **Back** resumes your book. **Left** and **Right** move to the icons and
then to the charts.

## Step 8: Try these and tell me what happens

- Open a second book and go Home. Its cover should appear.
- Go Home again. *Đang tải* should **not** appear a second time.
- Open each of the five icons.
- Turn the reader off and on.
- Open and close a book about 10 times. Watch for it getting slower, a missing cover, or a
  *Lỗi hệ thống* (*System Crash*) screen.

## If something goes wrong

| What you see | What to do |
|---|---|
| *Tệp firmware không hợp lệ* (*Invalid firmware file*) or *Firmware dành cho thiết bị khác* (*for a different device*) | Nothing was changed. Send the files again (step 3). |
| *Cập nhật thất bại* (*Update failed*) | The old software is still the active one. Try step 5 once more. |
| The new home looks wrong or is stuck | Hold **Back** for a second to get the built-in home, then set **Home Launcher** to **Default (CrossPoint)**. |
| A book has no cover on the new home | Open the book and go Home again. Very wide covers, and some covers for text files, aren't supported. |
| *Lỗi hệ thống* (*System Crash*) | Press Back. If it comes back, set Home Launcher to Default. Send me `crash_report.txt` from the card. |
| A frozen screen | Press the small Reset button if yours has one, then hold Power for a few seconds. |
| It doesn't start | Unplug the cable and try Recovery Mode (step 4). If that opens, install `crosspoint-2.1.0-x3-x4.bin`. |
| A blank screen and no Recovery Mode | Charge it for an hour and try again. If it still doesn't open, stop and tell me. |

## Installing a later build

You don't take the card out for this.

1. On the reader, open **Truyền tệp** (*File Transfer*; the **Transfer** or **Truyền** icon on the new home) and join
   your network.
2. On the PC, send the home app and the new firmware. For the English and Vietnamese build:

```powershell
& "C:\Users\vinhddn\Documents\PersonalProjects\Crosspoint\x3-home-app\send-to-x3.ps1" -App -Firmware "C:\Users\vinhddn\Documents\PersonalProjects\Crosspoint\x3-home-app\firmware\x3-home-en-vi.bin"
```

3. Do step 5 with the new file name, then check the version: this build is **2.1.0-rc+x3home2**.

Leave the older `.bin` files on the card. They are your way back.

## Going back to official CrossPoint

Do step 5 again, but select **`crosspoint-2.1.0-x3-x4.bin`**. Keep that file on the card.

## Don't

- **Don't use *Kiểm tra cập nhật* (*Check for Updates*)** while this build is installed. It offers official 2.1.0, which
  would remove the custom version.
- **Don't use the Xteink Unlocker** for this.
- **Don't leave File Transfer open** when you're done. It has no password.

## Good to know

- This build comes from CrossPoint's unreleased development version, so small bugs are possible.
- Library loans protected with LCP won't open on a home-made build.
- To change the home screen later, you only send the app again (`-App`). You don't flash again.
