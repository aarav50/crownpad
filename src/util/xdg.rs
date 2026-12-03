use std::{
    env,
    ffi::OsString,
    path::{Path, PathBuf},
};

const APPLICATIONS: &str = "applications";
const LOCAL_DATA: &str = ".local/share";
const SYSTEM_DATA: &str = "/usr/local/share:/usr/share";
/// The macOS-style folder of GUI apps, one `<Name>.app` bundle each. It comes first, so its
/// bundles shadow the same desktop ids in the XDG folders.
pub const APPLICATIONS_FOLDER: &str = "/Applications";

/// Where applications are installed: `/Applications`, then the user's own, then the system's.
pub fn application_dirs() -> Vec<PathBuf> {
    let xdg_dirs = data_dirs(
        env::var_os("XDG_DATA_HOME"),
        env::var_os("HOME"),
        env::var_os("XDG_DATA_DIRS"),
    )
    .into_iter()
    .map(|dir| dir.join(APPLICATIONS));
    std::iter::once(PathBuf::from(APPLICATIONS_FOLDER))
        .chain(xdg_dirs)
        .collect()
}

/// `$XDG_DATA_HOME` then `$XDG_DATA_DIRS`, each falling back to its default when unset or empty;
/// relative entries are ignored, as the spec asks.
fn data_dirs(
    data_home: Option<OsString>,
    home: Option<OsString>,
    data_dirs: Option<OsString>,
) -> Vec<PathBuf> {
    let user = non_empty(data_home)
        .map(PathBuf::from)
        .or_else(|| non_empty(home).map(|home| Path::new(&home).join(LOCAL_DATA)));
    let system = non_empty(data_dirs).unwrap_or_else(|| SYSTEM_DATA.into());
    user.into_iter()
        .chain(env::split_paths(&system))
        .filter(|dir| dir.is_absolute())
        .collect()
}

fn non_empty(value: Option<OsString>) -> Option<OsString> {
    value.filter(|value| !value.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(dirs: &[&str]) -> Vec<PathBuf> {
        dirs.iter().map(PathBuf::from).collect()
    }

    #[test]
    fn the_user_data_dir_comes_before_the_system_ones() {
        let dirs = data_dirs(
            Some("/data/home".into()),
            Some("/home/me".into()),
            Some("/opt/share:relative:/usr/share".into()),
        );
        assert_eq!(dirs, paths(&["/data/home", "/opt/share", "/usr/share"]));
    }

    #[test]
    fn unset_dirs_fall_back_to_their_defaults() {
        let dirs = data_dirs(Some("".into()), Some("/home/me".into()), None);
        assert_eq!(
            dirs,
            paths(&["/home/me/.local/share", "/usr/local/share", "/usr/share"])
        );
    }
}
