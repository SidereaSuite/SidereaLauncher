//! macOS: an app is a bundle (`<Name>.app`) in `/Applications` or `~/Applications`. The update file is the `.app.tar.gz` of the Tauri
//! bundler. Installing unpacks it next to the target, checks what came out and swaps the bundle in; removing moves it to the Trash.

use std::fs::{self, File};
use std::path::{Path, PathBuf};

use flate2::read::GzDecoder;

use crate::error::{Error, Result};
use crate::platform::{CommandSpec, Installed, Trash};

const STAGING: &str = ".siderea-launcher-staging";

struct BundleInfo {
    identifier: String,
    version: String,
}

fn read_info(bundle: &Path) -> Option<BundleInfo> {
    let value = plist::Value::from_file(bundle.join("Contents/Info.plist")).ok()?;
    let dict = value.as_dictionary()?;
    let text = |key: &str| {
        dict.get(key)
            .and_then(plist::Value::as_string)
            .map(str::to_owned)
    };
    Some(BundleInfo {
        identifier: text("CFBundleIdentifier")?,
        version: text("CFBundleShortVersionString")?,
    })
}

/// The app in the first of `roots` that has it with the right identifier. A bundle of the same name with another identifier is not ours.
pub fn detect(roots: &[PathBuf], app_bundle: &str, bundle_id: &str) -> Option<Installed> {
    roots.iter().find_map(|root| {
        let bundle = root.join(app_bundle);
        let info = read_info(&bundle).filter(|info| info.identifier == bundle_id)?;
        Some(Installed {
            version: info.version,
            location: bundle,
            managed_by_system: false,
        })
    })
}

/// Unpacks `archive` and puts the bundle at `<install_root>/<app_bundle>`, replacing what is there. The old bundle is moved aside first and
/// put back when the new one cannot be moved in, so a failure leaves the app as it was. Returns the new bundle.
pub fn install(
    archive: &Path,
    install_root: &Path,
    app_bundle: &str,
    bundle_id: &str,
) -> Result<PathBuf> {
    let staging = install_root.join(STAGING);
    // Our own folder from an earlier run that was cut off.
    let _ = fs::remove_dir_all(&staging);
    fs::create_dir_all(&staging)?;
    let result = swap_in(archive, &staging, install_root, app_bundle, bundle_id);
    let _ = fs::remove_dir_all(&staging);
    result
}

fn swap_in(
    archive: &Path,
    staging: &Path,
    install_root: &Path,
    app_bundle: &str,
    bundle_id: &str,
) -> Result<PathBuf> {
    let unpacked = staging.join("new");
    fs::create_dir_all(&unpacked)?;
    let mut tar = tar::Archive::new(GzDecoder::new(File::open(archive)?));
    tar.set_preserve_permissions(true);
    // `unpack` refuses entries that would land outside the folder.
    tar.unpack(&unpacked)
        .map_err(|e| Error::Install(format!("the archive cannot be unpacked: {e}")))?;

    let bundle = unpacked.join(app_bundle);
    let info = read_info(&bundle)
        .ok_or_else(|| Error::Install(format!("the archive has no {app_bundle}")))?;
    if info.identifier != bundle_id {
        return Err(Error::Install(format!(
            "the archive holds {}, not {bundle_id}",
            info.identifier
        )));
    }

    let target = install_root.join(app_bundle);
    let previous = staging.join("previous");
    let had_previous = target.exists();
    if had_previous {
        fs::rename(&target, &previous)?;
    }
    if let Err(error) = fs::rename(&bundle, &target) {
        if had_previous {
            let _ = fs::rename(&previous, &target);
        }
        return Err(error.into());
    }
    Ok(target)
}

/// Moves the bundle to the Trash.
pub fn uninstall(installed: &Installed, trash: &dyn Trash) -> Result<()> {
    trash.trash(&installed.location)
}

/// `open <bundle>`: the system starts the app the way a double click does.
pub fn open_command(installed: &Installed) -> CommandSpec {
    CommandSpec {
        program: PathBuf::from("/usr/bin/open"),
        args: vec![installed.location.to_string_lossy().into_owned()],
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::fs;
    use std::path::Path;

    use super::{detect, install, open_command, uninstall};
    use crate::platform::{Installed, Trash};

    pub(crate) const BUNDLE: &str = "Siderea Show.app";
    pub(crate) const ID: &str = "de.kuhlmay.siderea.show";

    pub(crate) fn write_bundle(root: &Path, name: &str, id: &str, version: &str) {
        let contents = root.join(name).join("Contents");
        fs::create_dir_all(contents.join("MacOS")).unwrap();
        fs::write(contents.join("MacOS/show-app"), format!("binary {version}")).unwrap();
        fs::write(
            contents.join("Info.plist"),
            format!(
                r#"<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>{id}</string>
<key>CFBundleShortVersionString</key><string>{version}</string>
</dict></plist>"#
            ),
        )
        .unwrap();
    }

    /// A `.app.tar.gz` like the bundler writes it: the bundle at the top.
    pub(crate) fn pack(dir: &Path, name: &str, id: &str, version: &str) -> std::path::PathBuf {
        let src = dir.join("src");
        write_bundle(&src, name, id, version);
        let archive = dir.join("app.tar.gz");
        let file = fs::File::create(&archive).unwrap();
        let mut builder = tar::Builder::new(flate2::write::GzEncoder::new(
            file,
            flate2::Compression::fast(),
        ));
        builder.append_dir_all(name, src.join(name)).unwrap();
        builder.into_inner().unwrap().finish().unwrap();
        archive
    }

    struct MoveToFolder(std::path::PathBuf);
    impl Trash for MoveToFolder {
        fn trash(&self, path: &Path) -> crate::error::Result<()> {
            fs::create_dir_all(&self.0)?;
            fs::rename(path, self.0.join(path.file_name().unwrap()))?;
            Ok(())
        }
    }

    #[test]
    fn an_installed_bundle_is_found_with_its_version() {
        let dir = tempfile::tempdir().unwrap();
        write_bundle(dir.path(), BUNDLE, ID, "1.0.0");
        let found = detect(&[dir.path().to_owned()], BUNDLE, ID).unwrap();
        assert_eq!(found.version, "1.0.0");
        assert_eq!(found.location, dir.path().join(BUNDLE));
        assert!(!found.managed_by_system);
    }

    #[test]
    fn the_second_folder_is_searched_when_the_first_has_nothing() {
        let (system, user) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        write_bundle(user.path(), BUNDLE, ID, "1.2.0");
        let roots = [system.path().to_owned(), user.path().to_owned()];
        assert_eq!(detect(&roots, BUNDLE, ID).unwrap().version, "1.2.0");
    }

    #[test]
    fn a_bundle_of_the_same_name_with_another_identifier_is_not_found() {
        let dir = tempfile::tempdir().unwrap();
        write_bundle(dir.path(), BUNDLE, "com.someone.else", "9.9.9");
        assert!(detect(&[dir.path().to_owned()], BUNDLE, ID).is_none());
    }

    #[test]
    fn nothing_installed_is_none() {
        let dir = tempfile::tempdir().unwrap();
        assert!(detect(&[dir.path().to_owned()], BUNDLE, ID).is_none());
    }

    #[test]
    fn installing_puts_the_unpacked_bundle_into_the_root() {
        let (work, root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let archive = pack(work.path(), BUNDLE, ID, "1.1.0");
        let target = install(&archive, root.path(), BUNDLE, ID).unwrap();
        assert_eq!(target, root.path().join(BUNDLE));
        assert_eq!(
            detect(&[root.path().to_owned()], BUNDLE, ID)
                .unwrap()
                .version,
            "1.1.0"
        );
        // Nothing of the staging is left in the folder the user looks at.
        let names: Vec<_> = fs::read_dir(root.path())
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert_eq!(names, [BUNDLE]);
    }

    #[test]
    fn installing_over_an_older_version_replaces_it_completely() {
        let (work, root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        write_bundle(root.path(), BUNDLE, ID, "1.0.0");
        fs::write(root.path().join(BUNDLE).join("Contents/old-only-file"), "x").unwrap();
        let archive = pack(work.path(), BUNDLE, ID, "1.1.0");
        install(&archive, root.path(), BUNDLE, ID).unwrap();
        assert_eq!(
            detect(&[root.path().to_owned()], BUNDLE, ID)
                .unwrap()
                .version,
            "1.1.0"
        );
        assert!(
            !root
                .path()
                .join(BUNDLE)
                .join("Contents/old-only-file")
                .exists()
        );
        assert_eq!(
            fs::read_to_string(root.path().join(BUNDLE).join("Contents/MacOS/show-app")).unwrap(),
            "binary 1.1.0"
        );
    }

    #[test]
    fn an_archive_of_another_app_is_refused_and_the_installed_app_stays() {
        let (work, root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        write_bundle(root.path(), BUNDLE, ID, "1.0.0");
        let archive = pack(work.path(), BUNDLE, "com.someone.else", "9.9.9");
        assert!(install(&archive, root.path(), BUNDLE, ID).is_err());
        assert_eq!(
            detect(&[root.path().to_owned()], BUNDLE, ID)
                .unwrap()
                .version,
            "1.0.0"
        );
    }

    #[test]
    fn an_archive_that_is_not_an_archive_is_an_error_and_leaves_no_staging() {
        let (work, root) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let archive = work.path().join("broken.tar.gz");
        fs::write(&archive, b"this is not gzip").unwrap();
        assert!(install(&archive, root.path(), BUNDLE, ID).is_err());
        assert_eq!(fs::read_dir(root.path()).unwrap().count(), 0);
    }

    #[test]
    fn uninstalling_moves_the_bundle_to_the_trash() {
        let (root, trash) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        write_bundle(root.path(), BUNDLE, ID, "1.0.0");
        let installed = detect(&[root.path().to_owned()], BUNDLE, ID).unwrap();
        uninstall(&installed, &MoveToFolder(trash.path().to_owned())).unwrap();
        assert!(!root.path().join(BUNDLE).exists());
        assert!(
            trash
                .path()
                .join(BUNDLE)
                .join("Contents/Info.plist")
                .exists()
        );
    }

    #[test]
    fn opening_runs_open_on_the_bundle() {
        let installed = Installed {
            version: "1.0.0".into(),
            location: "/Applications/Siderea Show.app".into(),
            managed_by_system: false,
        };
        let spec = open_command(&installed);
        assert_eq!(spec.program, Path::new("/usr/bin/open"));
        assert_eq!(spec.args, ["/Applications/Siderea Show.app"]);
    }
}
