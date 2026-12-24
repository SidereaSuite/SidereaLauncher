//! Tests against the real feeds and downloads of GitHub. They need the network and download a few megabytes, so they are ignored by
//! default: `cargo test -p launcher-core --test network -- --ignored`. They write only into a temp folder.

use std::sync::atomic::AtomicBool;

use launcher_core::Catalog;
use launcher_core::feed::Feed;
use launcher_core::http::{Http, UreqHttp};
use launcher_core::platform::{Os, Target};
use launcher_core::verify;

#[test]
#[ignore = "needs the network"]
fn the_real_feeds_parse_and_have_a_file_for_every_system() {
    let http = UreqHttp::new();
    for app in Catalog::embedded().visible().filter(|app| !app.coming_soon) {
        let feed = Feed::parse(&http.get_text(app.feed.as_deref().unwrap()).unwrap()).unwrap();
        for (os, arch) in [
            (Os::Macos, "aarch64"),
            (Os::Macos, "x86_64"),
            (Os::Windows, "x86_64"),
            (Os::Linux, "x86_64"),
        ] {
            let target = Target {
                os,
                arch: arch.to_owned(),
            };
            assert!(
                feed.asset_for(&target).is_some(),
                "{}: nothing for {os:?} {arch}",
                app.id
            );
        }
        let notes = feed.notes();
        assert!(
            !notes.en.is_empty() && !notes.de.is_empty(),
            "{}: notes",
            app.id
        );
    }
}

/// The whole chain on the real thing: feed, download with the `Accept` header, and the signature against the key of the catalogue.
#[test]
#[ignore = "needs the network and downloads the macOS build of Siderea Show"]
fn the_real_macos_download_of_show_passes_the_signature_check() {
    real_macos_download_passes_the_signature_check("show");
}

#[test]
#[ignore = "needs the network and downloads the macOS build of Siderea Stack"]
fn the_real_macos_download_of_stack_passes_the_signature_check() {
    real_macos_download_passes_the_signature_check("stack");
}

fn real_macos_download_passes_the_signature_check(id: &str) {
    let http = UreqHttp::new();
    let catalog = Catalog::embedded();
    let app = catalog.find(id).unwrap();
    let feed = Feed::parse(&http.get_text(app.feed.as_deref().unwrap()).unwrap()).unwrap();
    let target = Target {
        os: Os::Macos,
        arch: "aarch64".to_owned(),
    };
    let asset = feed.asset_for(&target).unwrap();

    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join(format!("{id}.app.tar.gz"));
    let mut last = (0, None);
    http.download(
        &asset.url,
        &file,
        &mut |received, total| last = (received, total),
        &AtomicBool::new(false),
    )
    .unwrap();
    assert_eq!(Some(last.0), last.1, "the progress ends at the total");

    verify::verify_file(&file, app.pubkey.as_deref().unwrap(), &asset.signature).unwrap();

    // The same bytes with one changed byte are refused.
    let mut data = std::fs::read(&file).unwrap();
    data[100] ^= 1;
    assert!(verify::verify(&data, app.pubkey.as_deref().unwrap(), &asset.signature).is_err());
}
