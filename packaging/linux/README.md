# Skald on Linux

How to build and run Skald on Linux, on Omarchy and other Hyprland desktops first (D-7), and how the desktop
holds the key you talk with (D-39). Linux is M5 in [plan.md](../../docs/plan.md). Skald shows the overlay as a
layer-shell surface (D-44) and inserts the text where the cursor is, through the clipboard and Ctrl+V (D-42);
the menu is in Waybar's tray (D-46).

## Build

Needs Rust through rustup (the toolchain in `rust-toolchain.toml` is installed on first use), a C++ compiler,
CMake for transcribe.cpp, and the libraries the crates link. On Arch and Omarchy:

```sh
sudo pacman -S --needed base-devel cmake alsa-lib wayland libxkbcommon-x11 libx11 fontconfig wtype \
  vulkan-headers vulkan-icd-loader spirv-headers shaderc
cargo build --release
install -m 755 target/release/skald ~/.local/bin/skald
```

transcribe.cpp is built with its Vulkan backend (D-50), so the model computes on the GPU through the
driver's Vulkan (`vulkan-radeon`, `vulkan-intel` or NVIDIA's `nvidia-utils`). Without a Vulkan driver it
computes on the CPU, several times slower, and Skald says so when the model loads. wtype sends the Ctrl+V that
pastes the text; the clipboard needs no program of its own, only a compositor with the wlroots data-control
protocol, as Hyprland has. The start and end sounds play with PipeWire's `pw-play`: Skald's own sets from the
binary, and «Systemets» from the freedesktop sound theme (`sound-theme-freedesktop`), silent without it.

Skald is built for Wayland compositors. X11 is out of scope for now: it is not tried, and insertion needs
Wayland's data-control protocol and virtual keyboard.

## Run

```sh
skald
```

The first start opens «Kom i gang med Skald», which downloads the speech model with its SHA-256 checked and
lets you try a dictation. Then Skald says `Klar. Hold høyre Ctrl for å snakke.` and listens for the key
bindings below. Ctrl+C in the terminal ends it, or `pkill -INT skald` when Hyprland started it.
`skald --terminal` takes dictation without the overlay and the windows; it says where the model belongs and
gives the `curl` line when it is missing.

«Start Skald ved innlogging» (`skald config set start_at_login true`) writes an autostart entry,
`~/.config/autostart/skald.desktop`, which desktops that follow the autostart specification start at login,
as Hyprland does when uwsm runs it. A compositor that ignores autostart entries starts Skald from its own
configuration instead; for Hyprland that is `exec-once = skald` (on Omarchy, `~/.config/hypr/autostart.conf`).

Hyprland tiles the first-run and settings windows like any other. To float them, add a rule for Skald's
windows, which name themselves `app.icebit.skald`:

```ini
windowrule = float, class:^(app\.icebit\.skald)$
```

## The key

A Wayland desktop gives the keyboard to no program, so Hyprland holds the key for Skald. Skald never reads
the keyboard itself (`/dev/input`) and needs no `input` group (D-47). Add these lines to Hyprland's
configuration (on Omarchy, `~/.config/hypr/bindings.conf`):

```ini
# Hold right Ctrl to talk to Skald. The n lets right Ctrl through, so right Ctrl+C still copies.
bindn = , Control_R, exec, skald start
bindrn = CTRL, Control_R, exec, skald stop
# Ctrl+Super+X starts and stops a hands-free take, and reaches no other app.
bind = CTRL SUPER, X, exec, skald toggle
```

Another key works the same way: the settings window's «Tasten du holder inne for å snakke» shows the two
lines for the key set, such as `Shift_R` with `SHIFT`, `Super_L` with `SUPER` or `F13` with nothing before the
comma, and `skald config set hold_key right-shift` makes the hint and the menu name it (D-61).

The release line names CTRL because Hyprland matches the release of a modifier with that modifier still in
its mask. If the press does not start a take, add the press line once more with `CTRL` before the comma; a
press or a release that arrives twice counts once.

A take arms once the key has been down for 200 ms and ends when it comes up, as on macOS. Skald knows only
the key the binding reports, so another key pressed with right Ctrl does not cancel the take: a shortcut held
longer than 200 ms records, and a take without speech never becomes text. A release Hyprland never reports
leaves the take running until the 120-second cap.

While a hands-free take runs, right Ctrl starts nothing, so you can type and use shortcuts; the take ends at
the next Ctrl+Super+X or at the cap.

`skald start`, `skald stop` and `skald toggle` answer only while Skald runs, and say so otherwise.

### Through the GlobalShortcuts portal

Skald also registers the shortcuts `hold` and `hands-free` with the GlobalShortcuts portal when it starts. On
Hyprland, with xdg-desktop-portal-hyprland, `hyprctl globalshortcuts` lists them as `app.icebit.skald:hold`
and `app.icebit.skald:hands-free` (or `:hold` and `:hands-free`, where the portal keeps no names for programs
started outside a sandbox), and these lines bind them in place of the three above:

```ini
bindn = , Control_R, global, app.icebit.skald:hold
bind = CTRL SUPER, X, global, app.icebit.skald:hands-free
```

Hyprland then sends the press and the release through the portal, and no `skald` process starts at each
press. KDE Plasma and GNOME have the portal too and ask for the key in their own settings; whether they report
the release has not been tried.

## The menu

Skald's item, the rune ᚨ, shows in Waybar's tray (D-46), with a red dot while it records and a gold dot while
it carves. A click opens the menu: the microphones, the latest texts, bokmål or nynorsk, the settings and «Avslutt
Skald». Waybar needs its `tray` module, which Omarchy's bar has.

## The overlay

The pill is a layer-shell surface named `skald`, at the bottom of the monitor with the focus. It takes no
keyboard and lets every click through. It takes the desktop's wish for reduced motion from the Settings
portal, where the desktop answers for it. On Omarchy the System theme is a box in the current Omarchy
theme, with Hyprland's rounding, that follows a change of theme while Skald runs. It is drawn a little
see-through, and Rund asks for a blurred background; Hyprland blurs behind a layer surface only through a
rule:

```ini
layerrule = blur, skald
layerrule = ignorezero, skald
```

## The release tarball

`packaging/linux/tarball.sh` packs `target/dist/skald-VERSION-linux-ARCH.tar.gz`, with its SHA-256 beside it,
for the release (D-52): the release `skald`, the desktop entry `app.icebit.skald.desktop` and the icons in
`hicolor`, these Hyprland lines as `share/skald/hyprland.conf`, this README, the licence and
THIRD-PARTY-NOTICES, laid out as under `/usr`. The same checkout packs to the same bytes. Arch's
package is made from it ([packaging/arch](../arch/README.md)); the release workflow attaches the tarball to the
GitHub release and pushes the package to the AUR ([RELEASING.md](../RELEASING.md)).
