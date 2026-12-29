//! The "Send to Kindle with Tomacko" action in the menu of Finder.

use std::{env, fs, io, path::PathBuf, process::Command};

pub(crate) const IS_AVAILABLE: bool = cfg!(target_os = "macos");

const INFO: &str = include_str!("../assets/finder/Info.plist");
const WORKFLOW: &str = include_str!("../assets/finder/document.wflow");

pub(crate) fn is_installed() -> bool {
    folder().is_ok_and(|folder| folder.exists())
}

pub(crate) fn install() -> io::Result<()> {
    let contents = folder()?.join("Contents");
    let command = xml_text(&command(&env::current_exe()?.to_string_lossy()));
    fs::create_dir_all(&contents)?;
    fs::write(contents.join("Info.plist"), INFO)?;
    fs::write(
        contents.join("document.wflow"),
        WORKFLOW.replace("{command}", &command),
    )?;
    refresh_menu();
    Ok(())
}

pub(crate) fn remove() -> io::Result<()> {
    fs::remove_dir_all(folder()?)?;
    refresh_menu();
    Ok(())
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
    text.replace('&', "&amp;").replace('<', "&lt;")
}

/// Without this, the menu may not change until the next login.
fn refresh_menu() {
    if IS_AVAILABLE {
        let _ = Command::new("/System/Library/CoreServices/pbs")
            .arg("-update")
            .status();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn any_path_can_be_used_in_the_command() {
        assert_eq!(
            xml_text(&command("/Apps & more/It's <mine>/tomacko")),
            "set -m\n'/Apps &amp; more/It'\\''s &lt;mine>/tomacko' \"$@\" >/dev/null 2>&amp;1 &amp;"
        );
    }
}
