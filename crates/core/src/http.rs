//! Fetching: the feeds as text and the app files as downloads that report their progress and can be cancelled.

use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use ureq::config::Config;
use ureq::tls::{RootCerts, TlsConfig};

use crate::error::{Error, Result};

/// Called with the bytes received so far and the total when the server says it.
pub type OnProgress<'a> = &'a mut dyn FnMut(u64, Option<u64>);

pub trait Http: Send + Sync {
    fn get_text(&self, url: &str) -> Result<String>;
    /// Downloads `url` to `dest` (through a `.part` file, so a stopped download never looks like a finished one). Stops with
    /// [`Error::Cancelled`] as soon as `cancel` is set.
    fn download(
        &self,
        url: &str,
        dest: &Path,
        on_progress: OnProgress<'_>,
        cancel: &AtomicBool,
    ) -> Result<()>;
}

pub struct UreqHttp {
    agent: ureq::Agent,
}

impl UreqHttp {
    pub fn new() -> Self {
        let config = Config::builder()
            .user_agent(concat!("SidereaLauncher/", env!("CARGO_PKG_VERSION")))
            .timeout_connect(Some(Duration::from_secs(15)))
            .timeout_recv_response(Some(Duration::from_secs(30)))
            // The certificates of the system, so a company proxy with its own root works.
            .tls_config(
                TlsConfig::builder()
                    .root_certs(RootCerts::PlatformVerifier)
                    .build(),
            )
            .build();
        Self {
            agent: config.into(),
        }
    }
}

impl Default for UreqHttp {
    fn default() -> Self {
        Self::new()
    }
}

fn network(error: ureq::Error) -> Error {
    Error::Network(error.to_string())
}

impl Http for UreqHttp {
    fn get_text(&self, url: &str) -> Result<String> {
        let mut response = self
            .agent
            .get(url)
            .header("Accept", "application/json")
            .call()
            .map_err(network)?;
        response.body_mut().read_to_string().map_err(network)
    }

    fn download(
        &self,
        url: &str,
        dest: &Path,
        on_progress: OnProgress<'_>,
        cancel: &AtomicBool,
    ) -> Result<()> {
        // The asset addresses of a feed are API addresses (`api.github.com/.../assets/<id>`) that answer with the file only for this header.
        let mut response = self
            .agent
            .get(url)
            .header("Accept", "application/octet-stream")
            .call()
            .map_err(network)?;
        let total = response.body().content_length();
        let part = dest.with_extension("part");
        let result = copy_with_progress(
            &mut response.body_mut().with_config().limit(u64::MAX).reader(),
            &part,
            total,
            on_progress,
            cancel,
        );
        match result {
            Ok(()) => {
                fs::rename(&part, dest)?;
                Ok(())
            }
            Err(error) => {
                let _ = fs::remove_file(&part);
                Err(error)
            }
        }
    }
}

fn copy_with_progress(
    source: &mut dyn Read,
    part: &Path,
    total: Option<u64>,
    on_progress: OnProgress<'_>,
    cancel: &AtomicBool,
) -> Result<()> {
    let mut file = File::create(part)?;
    let mut buffer = vec![0_u8; 64 * 1024];
    let mut received = 0_u64;
    on_progress(0, total);
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err(Error::Cancelled);
        }
        let read = source
            .read(&mut buffer)
            .map_err(|e| Error::Network(e.to_string()))?;
        if read == 0 {
            break;
        }
        file.write_all(&buffer[..read])?;
        received += read as u64;
        on_progress(received, total);
    }
    file.flush()?;
    if let Some(total) = total.filter(|total| *total != received) {
        return Err(Error::Network(format!(
            "the download stopped after {received} of {total} bytes"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;
    use std::sync::atomic::AtomicBool;

    use super::copy_with_progress;
    use crate::error::Error;

    #[test]
    fn a_download_is_written_and_reports_its_progress() {
        let dir = tempfile::tempdir().unwrap();
        let part = dir.path().join("a.part");
        let mut seen = Vec::new();
        let data = vec![7_u8; 150_000];
        copy_with_progress(
            &mut Cursor::new(data.clone()),
            &part,
            Some(150_000),
            &mut |received, total| seen.push((received, total)),
            &AtomicBool::new(false),
        )
        .unwrap();
        assert_eq!(std::fs::read(&part).unwrap(), data);
        assert_eq!(seen.first(), Some(&(0, Some(150_000))));
        assert_eq!(seen.last(), Some(&(150_000, Some(150_000))));
    }

    #[test]
    fn a_set_cancel_flag_stops_the_download() {
        let dir = tempfile::tempdir().unwrap();
        let result = copy_with_progress(
            &mut Cursor::new(vec![1_u8; 10]),
            &dir.path().join("a.part"),
            None,
            &mut |_, _| {},
            &AtomicBool::new(true),
        );
        assert!(matches!(result, Err(Error::Cancelled)));
    }

    #[test]
    fn a_download_that_ends_short_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let result = copy_with_progress(
            &mut Cursor::new(vec![1_u8; 10]),
            &dir.path().join("a.part"),
            Some(20),
            &mut |_, _| {},
            &AtomicBool::new(false),
        );
        assert!(matches!(result, Err(Error::Network(_))));
    }
}
