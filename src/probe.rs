//! Reading the metadata of a video with `ffprobe`.

use std::io;
use std::num::NonZeroUsize;
use std::path::Path;
use std::process::{Command, Stdio};

use anyhow::{Context, Result, ensure};

use crate::metadata::{HdrMetadata, ProbeOutput};

/// Reads the static HDR10 metadata of the first video stream.
///
/// Encoders usually attach the metadata to the first frame, but at most
/// `max_frames` frames are decoded to find it. Cover images are not considered
/// video streams. Damaged frames are skipped.
///
/// # Errors
///
/// Returns an error if `ffprobe` is not installed or fails, or if the file does
/// not contain a video stream with at least one intact frame.
pub(crate) fn probe(video: &Path, max_frames: NonZeroUsize) -> Result<HdrMetadata> {
    let output = Command::new("ffprobe")
        .args(["-v", "error", "-of", "json", "-show_streams", "-show_frames"])
        // Unlike `v`, `V` excludes cover images.
        .args(["-select_streams", "V:0"])
        .args(["-read_intervals", &format!("%+#{max_frames}")])
        // With `-i`, the filename may start with a hyphen.
        .arg("-i")
        .arg(video)
        .stdin(Stdio::null())
        .output()
        .map_err(|error| match error.kind() {
            io::ErrorKind::NotFound => anyhow::anyhow!("ffprobe was not found; it is part of FFmpeg"),
            _ => anyhow::Error::new(error).context("failed to run ffprobe"),
        })?;
    let messages = String::from_utf8_lossy(&output.stderr);
    let messages = messages.trim();
    ensure!(
        output.status.success(),
        "ffprobe failed ({}):\n{messages}",
        output.status
    );

    let output: ProbeOutput = serde_json::from_slice(&output.stdout).context("unexpected output from ffprobe")?;
    output.into_metadata().map_err(|error| {
        // `ffprobe` succeeds even if it cannot decode anything, but says why.
        if messages.is_empty() {
            error
        } else {
            anyhow::anyhow!("{error}:\n{messages}")
        }
    })
}
