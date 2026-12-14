//! Support for the self-update of the launcher. The updater plugin does the check, download, signature check and install; the one
//! thing the window needs to ask is whether this installation can replace itself.

use std::ffi::OsStr;
use std::path::Path;

/// Whether "Install and Restart" can work for this installation. Never in a debug build (`pnpm tauri dev`): its binary is not inside
/// an app bundle, and the updater would try to replace what is not an installation. On Linux only an AppImage replaces itself; a
/// `.deb` is owned by the package manager, so the window offers the release page instead. macOS (app bundle) and the Windows
/// installer always can.
#[tauri::command]
pub fn update_install_supported() -> bool {
    install_supported(
        !cfg!(debug_assertions),
        cfg!(target_os = "linux"),
        std::env::current_exe().is_ok_and(|exe| {
            inside_appimage(
                std::env::var_os("APPIMAGE").as_deref(),
                std::env::var_os("APPDIR").as_deref().map(Path::new),
                &exe,
            )
        }),
    )
}

fn install_supported(release: bool, linux: bool, appimage: bool) -> bool {
    release && (!linux || appimage)
}

/// Whether the running program is the one an AppImage started: `APPIMAGE` names the image, `APPDIR` its mount, and the executable
/// lies inside that mount. The two variables alone are not enough: they are handed on to every program started from an AppImage, so
/// a `.deb` installation started from one would think it is that AppImage and the updater would replace the other program.
fn inside_appimage(appimage: Option<&OsStr>, appdir: Option<&Path>, exe: &Path) -> bool {
    // Both sides resolved: the mount may lie under a symlink (APPDIR keeps it, the executable path comes resolved from the system).
    let resolved = |path: &Path| path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    appimage.is_some() && appdir.is_some_and(|dir| resolved(exe).starts_with(resolved(dir)))
}

#[cfg(test)]
mod tests {
    use super::{inside_appimage, install_supported};
    use std::ffi::OsStr;
    use std::path::Path;

    #[test]
    fn only_a_linux_install_outside_an_appimage_cannot_update_itself() {
        assert!(install_supported(true, false, false));
        assert!(install_supported(true, true, true));
        assert!(!install_supported(true, true, false));
    }

    #[test]
    fn a_debug_build_never_updates_itself() {
        assert!(!install_supported(false, false, false));
        assert!(!install_supported(false, true, true));
    }

    #[test]
    fn a_program_inside_the_mount_of_the_appimage_is_that_appimage() {
        let image = Some(OsStr::new("/home/me/Siderea-Launcher.AppImage"));
        let mount = Some(Path::new("/tmp/.mount_Sidereab12"));
        assert!(inside_appimage(
            image,
            mount,
            Path::new("/tmp/.mount_Sidereab12/usr/bin/launcher-app")
        ));
    }

    // The runtime mounts under $TMPDIR: when that path holds a symlink APPDIR keeps it, while the system reports the executable resolved.
    #[cfg(unix)]
    #[test]
    fn an_appdir_that_reaches_the_mount_through_a_symlink_is_still_the_appimage() {
        use std::fs;
        let base = std::env::temp_dir().join(format!("launcher-appdir-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let mount = base.join("real").join(".mount_Sidereab12");
        fs::create_dir_all(mount.join("usr/bin")).unwrap();
        let exe = mount.join("usr/bin/launcher-app");
        fs::write(&exe, b"").unwrap();
        std::os::unix::fs::symlink(base.join("real"), base.join("link")).unwrap();
        let appdir = base.join("link").join(".mount_Sidereab12");
        let image = Some(OsStr::new("/home/me/Siderea-Launcher.AppImage"));
        // The executable as /proc/self/exe reports it: resolved. APPDIR as the runtime exported it: through the symlink.
        assert!(inside_appimage(
            image,
            Some(appdir.as_path()),
            &exe.canonicalize().unwrap()
        ));
        fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn variables_handed_on_from_another_appimage_do_not_make_a_program_one() {
        let image = Some(OsStr::new("/home/me/Other.AppImage"));
        let mount = Some(Path::new("/tmp/.mount_Otherxyz"));
        // A .deb installation started from a terminal that is itself an AppImage.
        assert!(!inside_appimage(
            image,
            mount,
            Path::new("/usr/bin/launcher-app")
        ));
        // Without APPDIR or without APPIMAGE there is no AppImage to speak of.
        assert!(!inside_appimage(
            image,
            None,
            Path::new("/usr/bin/launcher-app")
        ));
        assert!(!inside_appimage(
            None,
            mount,
            Path::new("/tmp/.mount_Otherxyz/usr/bin/launcher-app")
        ));
    }
}
