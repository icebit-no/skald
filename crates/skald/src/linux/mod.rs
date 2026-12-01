//! What the app asks of the system on Linux, where macOS has its own modules: start at login, the
//! permissions the first-run window shows, and the language Hyprland's configuration is written in.

pub(crate) mod hyprland;
pub(crate) mod login;
pub(crate) mod permissions;
