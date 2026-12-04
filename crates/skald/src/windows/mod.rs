//! What the app asks of the system on Windows, where macOS has its own modules: start at login, the
//! permissions the first-run window shows, and the console's Ctrl-C; the version the setup's entry in
//! Settings › Apps shows; and the foreground a second start passes on.

pub(crate) mod apps_entry;
pub(crate) mod console;
pub(crate) mod foreground;
pub(crate) mod login;
pub(crate) mod permissions;
