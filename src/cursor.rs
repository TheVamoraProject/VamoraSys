//! Cursor themes on disk (XCursor format): listing, installing and removing.
//! The chosen theme is `appearance.cursor_theme`, the size step is
//! `accessibility.cursor_size`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

pub struct Theme {
    /// Directory name, which is what `XCURSOR_THEME` takes.
    pub id: String,
    pub name: String,
    pub path: PathBuf,
    /// Installed for this user only, so it can be removed.
    pub user: bool,
}

/// `name` from the `[Icon Theme]` section of `index.theme`.
fn display_name(dir: &Path) -> Option<String> {
    let text = std::fs::read_to_string(dir.join("index.theme")).ok()?;
    text.lines().find_map(|line| line.strip_prefix("Name=")).map(|n| n.trim().to_string())
}

pub fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && !id.starts_with('.')
        && id.chars().all(|c| c.is_ascii_alphanumeric() || " _-.+()".contains(c))
}

pub fn user_dir(home: &Path) -> PathBuf {
    home.join(".local/share/icons")
}

/// Every theme that has cursors; a user's copy hides the system one.
pub fn themes(home: &Path, system: &Path) -> Vec<Theme> {
    let mut found = BTreeMap::new();
    for (root, user) in [(system.to_path_buf(), false), (home.join(".icons"), true), (user_dir(home), true)] {
        let Ok(entries) = std::fs::read_dir(root) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            let id = entry.file_name().to_string_lossy().into_owned();
            if !valid_id(&id) || !path.join("cursors").is_dir() {
                continue;
            }
            let name = display_name(&path).unwrap_or_else(|| id.clone());
            found.insert(id.clone(), Theme { id, name, path, user });
        }
    }
    found.into_values().collect()
}

/// Theme directories (those with `cursors/`) inside `dir`, up to two levels down.
fn find_themes(dir: &Path, depth: u32, out: &mut Vec<PathBuf>) {
    if dir.join("cursors").is_dir() {
        out.push(dir.to_path_buf());
        return;
    }
    if depth == 0 {
        return;
    }
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        if entry.file_type().is_ok_and(|t| t.is_dir()) {
            find_themes(&entry.path(), depth - 1, out);
        }
    }
}

fn run(program: &str, args: &[&std::ffi::OsStr]) -> Result<(), String> {
    match Command::new(program).args(args).status() {
        Ok(status) if status.success() => Ok(()),
        Ok(status) => Err(format!("{program} failed ({status})")),
        Err(error) => Err(format!("could not run {program}: {error}")),
    }
}

/// Installs from a theme folder or a `.tar.*` archive into the user's icons.
pub fn install(source: &Path, home: &Path) -> Result<Vec<String>, String> {
    let destination = user_dir(home);
    std::fs::create_dir_all(&destination).map_err(|e| e.to_string())?;
    let scratch = destination.join(format!(".installing-{}", std::process::id()));
    let result = (|| {
        let root = if source.is_dir() {
            source.to_path_buf()
        } else {
            std::fs::create_dir_all(&scratch).map_err(|e| e.to_string())?;
            run("tar", &["-xf".as_ref(), source.as_os_str(), "-C".as_ref(), scratch.as_os_str()])?;
            scratch.clone()
        };
        let mut found = Vec::new();
        find_themes(&root, 2, &mut found);
        let mut installed = Vec::new();
        for theme in found {
            let id = theme.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            if !valid_id(&id) {
                continue;
            }
            let target = destination.join(&id);
            if target.exists() {
                return Err(format!("'{id}' is already installed; remove it first"));
            }
            run("cp", &["-a".as_ref(), theme.as_os_str(), target.as_os_str()])?;
            installed.push(id);
        }
        if installed.is_empty() {
            return Err("no cursor theme (a folder with cursors/) found there".to_string());
        }
        Ok(installed)
    })();
    let _ = std::fs::remove_dir_all(&scratch);
    result
}

/// Tells software that does not read VamoraSys (GTK, XWayland apps) about it.
pub fn tell_other_toolkits(home: &Path, theme: &str, pixels: u32) {
    let default = home.join(".icons/default");
    if std::fs::create_dir_all(&default).is_ok() {
        let _ = std::fs::write(default.join("index.theme"), format!("[Icon Theme]\nName=Default\nInherits={theme}\n"));
    }
    for (key, value) in [("cursor-theme", theme.to_string()), ("cursor-size", pixels.to_string())] {
        let _ = Command::new("gsettings")
            .args(["set", "org.gnome.desktop.interface", key, &value])
            .stderr(std::process::Stdio::null())
            .status();
    }
}

/// Cursor size in pixels for the 1 to 4 size setting.
pub fn pixels(step: u32) -> u32 {
    [24, 32, 48, 64][step.clamp(1, 4) as usize - 1]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn installs_lists_and_rejects_bad_ids() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("pack/Vamora");
        std::fs::create_dir_all(source.join("cursors")).unwrap();
        std::fs::write(source.join("index.theme"), "[Icon Theme]\nName=Vamora Light\n").unwrap();
        let home = dir.path().join("home");
        assert_eq!(install(&dir.path().join("pack"), &home).unwrap(), ["Vamora"]);
        assert!(install(&dir.path().join("pack"), &home).is_err());
        let list = themes(&home, &dir.path().join("none"));
        assert_eq!((list[0].id.as_str(), list[0].name.as_str(), list[0].user), ("Vamora", "Vamora Light", true));
        assert!(!valid_id("../x") && !valid_id(".hidden") && valid_id("breeze_cursors"));
        assert_eq!((pixels(0), pixels(1), pixels(9)), (24, 24, 64));
    }
}
