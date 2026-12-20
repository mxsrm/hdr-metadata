//! The report printed for a video.

use std::io::{self, Write};
use std::path::Path;

use crate::encoder;
use crate::metadata::HdrMetadata;

/// Writes the metadata of `video` and the matching encoder parameters.
///
/// Encoder parameters require a mastering display. Missing metadata is mentioned.
///
/// # Errors
///
/// Returns an error if writing to `out` fails.
pub(crate) fn write(out: &mut impl Write, video: &Path, metadata: &HdrMetadata) -> io::Result<()> {
    let name = |property: &Option<String>| property.clone().unwrap_or_else(|| "unknown".to_owned());
    writeln!(out, "\nFile: {}", video.display())?;
    writeln!(out, "Frames scanned: {}\n", metadata.frames_scanned)?;
    writeln!(out, "color_space:       {}", name(&metadata.color.space))?;
    writeln!(out, "color_primaries:   {}", name(&metadata.color.primaries))?;
    writeln!(out, "color_transfer:    {}", name(&metadata.color.transfer))?;
    if let Some(display) = &metadata.mastering_display {
        writeln!(out, "\nx265:\n{}", encoder::x265(display, metadata.content_light))?;
        writeln!(out, "\nSVT-AV1:\n{}", encoder::svt_av1(display, metadata.content_light))?;
    } else {
        writeln!(out, "\nNo complete mastering display metadata found.")?;
    }
    if metadata.content_light.is_none() {
        writeln!(out, "\nNo content light level metadata found.")?;
    }
    Ok(())
}
