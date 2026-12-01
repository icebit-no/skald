-- Skald's lines for Omarchy's Hyprland configuration in Lua, as the README gives them. They call Omarchy's
-- helpers, so load this file at the end of ~/.config/hypr/hyprland.lua, after Omarchy's defaults and your
-- bindings (`dofile("/usr/share/skald/hyprland.lua")`), or copy the lines you want: the keys to the end of
-- bindings.lua, the rules to hyprland.lua. Hyprland's own configuration language takes hyprland.conf.

-- Hold right Ctrl to talk to Skald: the press starts a take and the release stops it. non_consuming lets
-- right Ctrl through, so right Ctrl+C still copies.
o.bind_hold("Control_R", "Start Skald (push-to-talk)", "skald start", "Stop Skald (push-to-talk)", "skald stop", { non_consuming = true })

-- Ctrl+Super+X starts and stops a hands-free take, and reaches no other app. rebind takes the chord from
-- Omarchy's own dictation, which keeps it for those who used it before.
o.rebind("SUPER + CTRL + X", "Toggle Skald (hands-free)", "skald toggle")

-- The first-run and settings windows float rather than tile.
o.window("^(app\\.icebit\\.skald)$", { float = true })

-- The System theme's blurred background.
hl.layer_rule({ match = { namespace = "^skald$" }, blur = true, ignore_alpha = 0 })
