//! The "Send to Kindle with Tomacko" action in the menu of Finder.

use std::{
    env, fs, io,
    path::{Path, PathBuf},
    process::Command,
    thread,
};

pub(crate) const IS_AVAILABLE: bool = cfg!(target_os = "macos");

const INFO: &str = include_str!("../assets/finder/Info.plist");
const WORKFLOW: &str = include_str!("../assets/finder/document.wflow");

pub(crate) fn is_installed() -> bool {
    folder().is_ok_and(|folder| folder.exists())
}

pub(crate) fn install() -> io::Result<()> {
    let folder = folder()?;
    let app = env::current_exe()?;
    let outcome = write_action(&folder, &app.to_string_lossy());
    if outcome.is_err() {
        // Half an action would count as installed.
        let _ = fs::remove_dir_all(folder);
    }
    refresh_menu();
    outcome
}

pub(crate) fn remove() -> io::Result<()> {
    fs::remove_dir_all(folder()?)?;
    refresh_menu();
    Ok(())
}

fn write_action(folder: &Path, app: &str) -> io::Result<()> {
    let contents = folder.join("Contents");
    let workflow = WORKFLOW.replace("{command}", &xml_text(&command(app)));
    fs::create_dir_all(&contents)?;
    fs::write(contents.join("Info.plist"), INFO)?;
    fs::write(contents.join("document.wflow"), workflow)
}

fn folder() -> io::Result<PathBuf> {
    let home = env::home_dir().ok_or(io::ErrorKind::NotFound)?;
    Ok(home.join("Library/Services/Send to Kindle with Tomacko.workflow"))
}

/// With `set -m` the app gets a process group of its own. Otherwise macOS would
/// close it together with the action.
fn command(app: &str) -> String {
    let app = app.replace('\'', r"'\''");
    format!("set -m\n'{app}' \"$@\" >/dev/null 2>&1 &")
}

fn xml_text(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Without this, the menu may not change until the next login. Nobody waits for
/// it, because it can take a while.
fn refresh_menu() {
    if IS_AVAILABLE {
        thread::spawn(|| {
            Command::new("/System/Library/CoreServices/pbs")
                .arg("-update")
                .status()
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn any_path_can_be_used_in_the_command() {
        assert_eq!(
            xml_text(&command("/Apps & more/It's <mine>/tomacko")),
            "set -m\n'/Apps &amp; more/It'\\''s &lt;mine&gt;/tomacko' \"$@\" &gt;/dev/null 2&gt;&amp;1 &amp;"
        );
    }
}
