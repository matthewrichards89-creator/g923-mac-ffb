# Complete beginner's guide: Logitech G920 force feedback in ETS2 on Mac

This guide assumes you have never used GitHub, Rust, or Terminal before. Follow the steps in order. Start with the conservative profile.

## Before you begin

You need:

- an Apple Silicon Mac (M1, M2, M3, M4, or newer);
- Euro Truck Simulator 2 installed through Steam;
- a Logitech G920 firmly attached to a stable desk;
- an internet connection for the one-time Rust installation and build.

This is an experimental community project, not an official Logitech driver. The environmental effects have been physically tested on one G920 setup. Keep your thumbs outside the wheel rim during the first test.

## Step 1: download the project

1. Open the [project's main GitHub page](https://github.com/matthewrichards89-creator/g923-mac-ffb).
2. Click the green **Code** button.
3. Click **Download ZIP**.
4. Open your **Downloads** folder and double-click the ZIP file.
5. Move the extracted `g923-mac-ffb-main` folder somewhere you will keep it. Your Desktop is easiest.

Do not move or delete that folder after setup; the launcher uses the files inside it.

## Step 2: install Rust once

Rust builds the small native force-feedback program for your Mac.

1. Press **Command + Space**.
2. Type **Terminal**, then press **Return**.
3. Copy and paste this command from the [official Rust installation page](https://rust-lang.org/install.html):

   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

4. Press **Return**.
5. When asked, choose the default installation by pressing **Return**.
6. Close Terminal when it finishes.

Only use the command from the official `rust-lang.org` page. You do not need to understand Rust or write code.

## Step 3: start ETS2 with force feedback

1. Open the downloaded project folder.
2. Open the `dist` folder.
3. Hold **Control** and click `Launch ETS2 with G920 FFB.command`.
4. Choose **Open**.

The first run builds the force-feedback program. This can take several minutes. The launcher then:

1. installs the telemetry plug-in;
2. installs the conservative settings on first use;
3. opens ETS2 through Steam;
4. waits for ETS2 to initialise the wheel;
5. starts the G920 daemon afterward.

Keep the Terminal window open while playing. When ETS2 displays its SDK plug-in warning, accept it and continue.

If macOS does not offer **Open**, try opening the file once, then go to **System Settings → Privacy & Security**, scroll down, and choose **Open Anyway**. Only do this when you downloaded the file from this repository and recognise it.

## Step 4: make the first safe test

1. Secure the wheel firmly.
2. Start with the truck stopped.
3. Keep your thumbs outside the wheel rim.
4. Drive slowly over a small bump.
5. Try gentle braking before testing a wall impact.

To stop immediately, click the launcher Terminal window and press **Control + C**.

## Choosing conservative or strong feedback

1. Open the project's `dist` folder.
2. Control-click `Choose G920 FFB Strength.command` and choose **Open**.
3. Type `1` for conservative or `2` for strong.

The switcher backs up the current configuration to `~/.config/g923/g923.toml.backup`. The strong profile is intentionally powerful. Secure the wheel before selecting it.

## What you should feel

- engine vibration that changes with RPM;
- road texture from suspension movement;
- left/right bumps and kerbs;
- landing impacts when wheels regain ground contact;
- stronger shaking during inferred collisions;
- added steering weight and a short pulse during braking.

ETS2 does not send named “kerb” or “collision” events through this bridge. Those sensations are inferred from suspension, wheel-contact, pedal, and acceleration telemetry.

## Troubleshooting

### “Rust is not installed yet”

Repeat Step 2, close Terminal, and run the launcher again.

### The first build shows an Apple developer-tools message

Allow macOS to install its Command Line Tools, wait for installation to finish, then run the launcher again.

### ETS2 opens but there is no force feedback

- Make sure the G920 is connected before launching.
- Keep the launcher Terminal window open.
- Confirm ETS2 showed and accepted the SDK plug-in warning.
- Quit ETS2 completely, then use the launcher again. Do not start the daemon before ETS2.

### Engine rumble works but bumps do not

Make sure `[ffb.surface]` has `enabled = true` in `~/.config/g923/g923.toml`. The included conservative and strong profiles both enable it.

### The feedback is uncomfortable

Press **Control + C**, then run the strength chooser and select `1` for conservative.

### Asking for help

Open a [G920 help report](https://github.com/matthewrichards89-creator/g923-mac-ffb/issues/new?template=g920-help.yml). Never post passwords, GitHub codes, or the contents of private configuration folders. Include your Mac model, macOS version, ETS2 version, and exactly what appeared in the launcher window.

## Credits and licence status

This is a community fork of Cesar Ovilla's original G923 project. Matthew Richards performed G920 hardware testing and tuning. ChatGPT by OpenAI assisted with implementation and documentation. See [CREDITS.md](CREDITS.md) for complete attribution and the important upstream licensing note.
