//! The language Hyprland's configuration is written in on this desktop, so the settings window shows the
//! lines that hold the key in it (D-84): Omarchy's Lua, with an `o.bind_hold` line, where Omarchy's Hyprland
//! helpers are installed, and Hyprland's own language anywhere else. And where the files with all the
//! lines were installed beside skald, which `skald --help` names.
//!
//! The lines on Omarchy call the helpers Omarchy defines in `default/hypr/helpers.lua` under its folder, so
//! that file is what is looked for, in the folder `OMARCHY_PATH` names, or Omarchy's own default when the
//! variable is not set, as Omarchy's `hyprland.lua` finds it. The variable alone would not do: an Omarchy
//! from before the Lua configuration sets it too, and its configuration takes Hyprland's own lines.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use skald_settings::HyprlandConfig;

/// Where Omarchy is when `OMARCHY_PATH` does not say.
const OMARCHY_DEFAULT: &str = "/usr/share/omarchy";

/// The helpers Omarchy's Lua configuration defines, `o.bind_hold` among them, under Omarchy's folder.
const HELPERS: &str = "default/hypr/helpers.lua";

/// The language of this desktop's Hyprland configuration, read once at start.
pub(crate) fn config() -> HyprlandConfig {
    config_in(&omarchy_folder(std::env::var_os("OMARCHY_PATH")))
}

/// Omarchy's folder: the one `OMARCHY_PATH` names, or the default when it is unset or empty.
fn omarchy_folder(omarchy_path: Option<OsString>) -> PathBuf {
    omarchy_path
        .filter(|folder| !folder.is_empty())
        .map_or_else(|| PathBuf::from(OMARCHY_DEFAULT), PathBuf::from)
}

fn config_in(omarchy: &Path) -> HyprlandConfig {
    if omarchy.join(HELPERS).is_file() {
        HyprlandConfig::OmarchyLua
    } else {
        HyprlandConfig::Hyprlang
    }
}

/// The folder the files with Hyprland's lines were installed in beside this skald, `hyprland.conf` and
/// `hyprland.lua`; `None` for a skald run from where it was built.
pub(crate) fn installed_lines() -> Option<PathBuf> {
    lines_beside(&std::env::current_exe().ok()?)
}

/// `<prefix>/share/skald` for `<prefix>/bin/skald`, as the release tarball and skald-bin lay them out
/// (packaging/linux), when the lines are there.
fn lines_beside(skald: &Path) -> Option<PathBuf> {
    let folder = skald.parent()?.parent()?.join("share/skald");
    folder.join("hyprland.conf").is_file().then_some(folder)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::files::tests::Scratch;

    #[test]
    fn omarchy_with_its_lua_helpers_takes_the_lua_lines() {
        let scratch = Scratch::new("hyprland-omarchy");
        let omarchy = scratch.0.join("omarchy");
        let hypr = omarchy.join("default/hypr");
        fs::create_dir_all(&hypr).unwrap();
        assert_eq!(
            config_in(&omarchy),
            HyprlandConfig::Hyprlang,
            "an Omarchy without the helpers, as before its Lua configuration"
        );
        fs::write(hypr.join("helpers.lua"), "o = o or {}\n").unwrap();
        assert_eq!(config_in(&omarchy), HyprlandConfig::OmarchyLua);
        assert_eq!(
            config_in(&scratch.0.join("nowhere")),
            HyprlandConfig::Hyprlang
        );
    }

    #[test]
    fn the_lines_are_found_beside_an_installed_skald() {
        let scratch = Scratch::new("hyprland-installed");
        let usr = scratch.0.join("usr");
        fs::create_dir_all(usr.join("bin")).unwrap();
        let skald = usr.join("bin/skald");
        assert_eq!(lines_beside(&skald), None, "a skald without them");
        fs::create_dir_all(usr.join("share/skald")).unwrap();
        fs::write(usr.join("share/skald/hyprland.conf"), "").unwrap();
        assert_eq!(lines_beside(&skald), Some(usr.join("share/skald")));
        assert_eq!(lines_beside(Path::new("skald")), None);
    }

    #[test]
    fn omarchy_is_looked_for_where_its_variable_says_or_where_omarchy_puts_it() {
        assert_eq!(
            omarchy_folder(Some("/home/a/.local/share/omarchy".into())),
            Path::new("/home/a/.local/share/omarchy")
        );
        assert_eq!(omarchy_folder(None), Path::new("/usr/share/omarchy"));
        assert_eq!(
            omarchy_folder(Some(OsString::new())),
            Path::new("/usr/share/omarchy"),
            "set but empty is unset, as Omarchy's paths.lua takes it"
        );
    }
}
