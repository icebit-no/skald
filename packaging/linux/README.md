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
binary, and «Systemets» from the freedesktop sound theme (`sound-theme-freedesktop`), silent without it. The
microphones come from PipeWire through `pipewire-pulse`, by the names the desktop's sound settings show, and
from ALSA without it (D-88).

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
configuration instead; for Hyprland that is `exec-once = skald --login`, and in Omarchy's Lua configuration
`o.launch_on_start("skald --login")` in `~/.config/hypr/autostart.lua`, as Omarchy's template there shows.
`--login` tells Skald that the desktop started it, so it shows only its item in the panel; started from a
launcher or a terminal without it, Skald opens its settings window, and started again while it runs, it brings
that window forward (D-106).

A Skald from the release tarball updates itself where its binary lies in a `bin` folder you can write,
outside `/usr`: `~/.local/bin/skald`, or the unpacked tarball's own `usr/bin/skald`. With «Oppdater Skald
automatisk» on, it downloads a new release, checks its signature, and when it quits, restarts or sits idle
replaces the binary and those of the tarball's files the prefix already has (D-99). A build from source,
skald-bin and anything under `/usr` show the new version in Om instead.

Hyprland tiles the first-run and settings windows like any other. To float them, add a rule for Skald's
windows, which name themselves `app.icebit.skald`:

```ini
windowrule = float, class:^(app\.icebit\.skald)$
```

In Omarchy's Lua configuration ([below](#omarchys-configuration-in-lua)) the rule goes in
`~/.config/hypr/hyprland.lua`:

```lua
o.window("^(app\\.icebit\\.skald)$", { float = true })
```

## The key

A Wayland desktop gives the keyboard to no program, so Hyprland holds the key for Skald. Skald never reads
the keyboard itself (`/dev/input`) and needs no `input` group (D-47). Hyprland's configuration is written in
its own language, or on Omarchy 4.5 with Hyprland 0.56 in Lua, with Omarchy's helpers; the lines for each
follow. The settings window's «Tasten du holder inne for å snakke» shows the lines for the key set in the
language it finds: Omarchy's Lua where Omarchy's helpers are installed,
`$OMARCHY_PATH/default/hypr/helpers.lua`, and Hyprland's own language anywhere else (D-84). They are folded
behind «Vis linjene», and «Kopier» beside them puts them on the clipboard (D-94).

### Hyprland's own configuration

Add these lines to Hyprland's configuration, `~/.config/hypr/hyprland.conf` (on an Omarchy from before its Lua
configuration, `~/.config/hypr/bindings.conf`):

```ini
# Hold right Ctrl to talk to Skald. The n lets right Ctrl through, so right Ctrl+C still copies.
bindn = , Control_R, exec, skald start
bindrn = CTRL, Control_R, exec, skald stop
# Ctrl+Super+X starts and stops a hands-free take, and reaches no other app.
bind = CTRL SUPER, X, exec, skald toggle
```

Another key works the same way: the settings window shows the two lines for the key set, such as `Shift_R`
with `SHIFT`, `Super_L` with `SUPER` or `F13` with nothing before the comma, and `skald config set hold_key
right-shift` makes the hint and the menu name it (D-61).

The release line names CTRL because Hyprland matches the release of a modifier with that modifier still in
its mask. If the press does not start a take, add the press line once more with `CTRL` before the comma; a
press or a release that arrives twice counts once.

### Omarchy's configuration in Lua

Omarchy 4.5 configures Hyprland 0.56 in Lua, in `~/.config/hypr/hyprland.lua`, `bindings.lua` and the files
beside them, with helpers of its own. Add these lines to the end of `~/.config/hypr/bindings.lua`:

```lua
-- Hold right Ctrl to talk to Skald: the press starts a take and the release stops it. non_consuming lets
-- right Ctrl through, so right Ctrl+C still copies.
o.bind_hold("Control_R", "Start Skald (push-to-talk)", "skald start", "Stop Skald (push-to-talk)", "skald stop", { non_consuming = true })
-- Ctrl+Super+X starts and stops a hands-free take, and reaches no other app.
o.rebind("SUPER + CTRL + X", "Toggle Skald (hands-free)", "skald toggle")
```

`o.bind_hold` binds the press to `skald start` and the release to `skald stop`. Its release half ignores the
modifiers and is transparent, so it runs with the key's own modifier still down, and after another key was
let go during the hold, where a plain release binding is skipped; it runs only after its own press, and
passes the key on. `o.rebind` takes the chord from Omarchy's own dictation: an Omarchy migration keeps
Ctrl+Super+X bound to it for those who used it before, and a plain `o.bind` would leave the chord to both.

Another key goes in place of `Control_R` and needs nothing else, since the release names no modifier: right
⌘ on a Mac keyboard is `Super_R` (`skald config set hold_key right-command`), and `Shift_R` or `F13` work the
same way. The settings window shows the line for the key set. The lines are tried with `Super_R` on a Mac
keyboard (#40); right Ctrl, the default, is not yet tried with them on a real keyboard. If its press does not
start a take, try `ignore_mods = true` among the options, as Omarchy's own dictation key on right Alt has it.
`hyprctl reload` and then `hyprctl configerrors` say whether Hyprland took the lines.

`/usr/share/skald/hyprland.lua` holds these lines with the window rule above and the layer rule below; a line
`dofile("/usr/share/skald/hyprland.lua")` at the end of `~/.config/hypr/hyprland.lua` loads them all.

### Either way

A take arms once the key has been down for 200 ms and ends when it comes up, as on macOS. Skald knows only
the key the binding reports, so another key pressed with right Ctrl does not cancel the take: a shortcut held
longer than 200 ms records, and a take without speech never becomes text. A release Hyprland never reports
leaves the take running until the 120-second cap.

While a hands-free take runs, right Ctrl starts nothing, so you can type and use shortcuts; the take ends at
the next Ctrl+Super+X or at the cap.

`skald start`, `skald stop` and `skald toggle` answer only while Skald runs, and say so otherwise.

### Through the GlobalShortcuts portal

Skald also registers the shortcuts `hold` and `hands-free` with the GlobalShortcuts portal when it starts.
xdg-desktop-portal 1.21 and later keeps shortcuts per program and knows a program started outside a sandbox
only by its desktop entry, so it needs `app.icebit.skald.desktop` in `~/.local/share/applications` or
`/usr/share/applications` (D-89). The Arch package and the release tarball put it there; with a build of your
own, install it once:

```sh
install -Dm644 packaging/linux/app.icebit.skald.desktop ~/.local/share/applications/app.icebit.skald.desktop
```

Without it the portal turns the shortcuts down, and Skald says so in the terminal as it starts, with the
portal's reason; `skald -v` also says when they are registered. On Hyprland, with
xdg-desktop-portal-hyprland, `hyprctl globalshortcuts` then lists them as `app.icebit.skald:hold` and
`app.icebit.skald:hands-free` (or `:hold` and `:hands-free` with a portal older than 1.21, which takes them
without a name). The portal keeps listing them after Skald quits, so the line from `skald -v` is the one that
tells whether this Skald has them. These lines bind them in place of the three above:

```ini
bindn = , Control_R, global, app.icebit.skald:hold
bind = CTRL SUPER, X, global, app.icebit.skald:hands-free
```

In Omarchy's Lua configuration they go in place of the `o.bind_hold` and `o.rebind` lines, at the end of
`~/.config/hypr/bindings.lua`:

```lua
-- Hold right Ctrl to talk to Skald, through the portal. ignore_mods keeps the release, which comes with
-- right Ctrl's own CTRL down; non_consuming lets right Ctrl through, so right Ctrl+C still copies.
o.bind("Control_R", "Skald (push-to-talk)", hl.dsp.global("app.icebit.skald:hold"), { non_consuming = true, ignore_mods = true })
-- Ctrl+Super+X starts and stops a hands-free take, and reaches no other app.
o.rebind("SUPER + CTRL + X", "Toggle Skald (hands-free)", hl.dsp.global("app.icebit.skald:hands-free"))
```

Another key goes in place of `Control_R`, as `Super_R` for right ⌘ on a Mac keyboard. Outside Omarchy,
`hl.bind` takes the same key, dispatcher and options, and `hl.unbind` frees a chord before it is bound again.

Hyprland then sends the press and the release through the portal, and no `skald` process starts at each
press. A `global` line in Hyprland's own language sends the release whatever modifiers are down by then. A
Lua binding sends it only when the modifiers are those it was bound with, and right Ctrl, or right ⌘, is a
modifier of its own by the time it comes up, so without `ignore_mods` the press starts a take that no release
ends, until the next press of the key or the cap. With it the release comes however the modifiers changed
meanwhile. The Lua lines are tried with `Super_R` on Omarchy 4.5, Hyprland 0.56.2 and xdg-desktop-portal
1.22.1, by a virtual keyboard sending the key and its modifier as a real one does (#40): a hold, a tap, a hold
with Shift joining, and the chord twice. A hold on a real keyboard, and the lines in Hyprland's own language
on 0.56, are not tried. KDE Plasma and GNOME have the portal too and ask for the key in their own settings;
whether they report the release has not been tried.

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

In Omarchy's Lua configuration, in `~/.config/hypr/hyprland.lua`:

```lua
hl.layer_rule({ match = { namespace = "^skald$" }, blur = true, ignore_alpha = 0 })
```

## The release tarball

`packaging/linux/tarball.sh` packs `target/dist/skald-VERSION-linux-ARCH.tar.gz`, with its SHA-256 beside it,
for the release (D-52): the release `skald`, the desktop entry `app.icebit.skald.desktop` and the icons in
`hicolor`, these Hyprland lines as `share/skald/hyprland.conf` and Omarchy's as `share/skald/hyprland.lua`,
this README, the licence and THIRD-PARTY-NOTICES, laid out as under `/usr`. The same checkout packs to the
same bytes. Arch's package is made from it ([packaging/arch](../arch/README.md)); the release workflow
attaches the tarball to the GitHub release and pushes the package to the AUR ([RELEASING.md](../RELEASING.md)).

A build from source compiles transcribe.cpp's CPU code for the processor of the machine that builds it. When
`tarball.sh` builds on x86_64, it builds for x86-64-v3 instead: AVX2, FMA, F16C and BMI2, with no AVX-512.
That covers every Intel Core since Haswell (2013) and every AMD processor since Excavator (2015). Before it
packs a binary, whether it built the binary or was handed it, it refuses one where a C or C++ function uses
AVX-512 registers (D-109). It needs `objdump` from binutils for that check.
