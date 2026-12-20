//! Static HDR10 metadata and its representation in the output of `ffprobe`.

use anyhow::{Context, Result, bail};
use serde::Deserialize;

/// The static HDR10 metadata of a video.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct HdrMetadata {
    /// The color properties, which are also present in SDR videos.
    pub(crate) color: Color,
    /// The display used to master the video.
    pub(crate) mastering_display: Option<MasteringDisplay>,
    /// The light levels of the content.
    pub(crate) content_light: Option<ContentLight>,
    /// The number of frames examined to find the metadata.
    pub(crate) frames_scanned: usize,
}

impl HdrMetadata {
    /// Returns `true` once there is nothing left to look for.
    const fn is_complete(&self) -> bool {
        self.mastering_display.is_some() && self.content_light.is_some()
    }

    /// Adds the metadata of the next frame. Earlier frames take precedence.
    fn add_frame(&mut self, frame: Frame) {
        self.frames_scanned += 1;
        self.color = std::mem::take(&mut self.color).or(frame.color);
        for side_data in frame.side_data {
            match side_data {
                SideData::MasteringDisplay(display) => {
                    self.mastering_display = self.mastering_display.or_else(|| display.complete());
                }
                SideData::ContentLight(light) => {
                    self.content_light.get_or_insert(light);
                }
                SideData::Other => {}
            }
        }
    }
}

/// Color properties by the names that FFmpeg uses, or `None` if unspecified.
#[derive(Debug, Default, PartialEq, Eq, Deserialize)]
pub(crate) struct Color {
    /// The matrix coefficients, such as `bt2020nc`.
    #[serde(rename = "color_space")]
    pub(crate) space: Option<String>,
    /// The color primaries, such as `bt2020`.
    #[serde(rename = "color_primaries")]
    pub(crate) primaries: Option<String>,
    /// The transfer characteristics, such as `smpte2084`.
    #[serde(rename = "color_transfer")]
    pub(crate) transfer: Option<String>,
}

impl Color {
    /// Replaces unspecified properties with those of `other`.
    fn or(self, other: Self) -> Self {
        Self {
            space: self.space.or(other.space),
            primaries: self.primaries.or(other.primaries),
            transfer: self.transfer.or(other.transfer),
        }
    }
}

/// The color volume of the display used to master a video.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct MasteringDisplay {
    pub(crate) red: Chromaticity,
    pub(crate) green: Chromaticity,
    pub(crate) blue: Chromaticity,
    pub(crate) white_point: Chromaticity,
    /// The minimum luminance in cd/m².
    pub(crate) min_luminance: f64,
    /// The maximum luminance in cd/m².
    pub(crate) max_luminance: f64,
}

/// CIE 1931 chromaticity coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Chromaticity {
    pub(crate) x: f64,
    pub(crate) y: f64,
}

/// The light levels of a video in cd/m².
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub(crate) struct ContentLight {
    /// The maximum content light level (MaxCLL).
    #[serde(rename = "max_content")]
    pub(crate) max_cll: u32,
    /// The maximum frame-average light level (MaxFALL).
    #[serde(rename = "max_average")]
    pub(crate) max_fall: u32,
}

/// The JSON output of `ffprobe -show_streams -show_frames`.
#[derive(Debug, Deserialize)]
pub(crate) struct ProbeOutput {
    #[serde(default)]
    streams: Vec<Color>,
    #[serde(default)]
    frames: Vec<Frame>,
}

impl ProbeOutput {
    /// Combines the metadata of the stream and its frames.
    ///
    /// Frames are examined in order until the metadata is complete.
    ///
    /// # Errors
    ///
    /// Returns an error if there is no stream or no frame.
    pub(crate) fn into_metadata(self) -> Result<HdrMetadata> {
        let color = self.streams.into_iter().next().context("no video stream found")?;
        let mut metadata = HdrMetadata {
            color,
            ..HdrMetadata::default()
        };
        for frame in self.frames {
            metadata.add_frame(frame);
            if metadata.is_complete() {
                break;
            }
        }
        if metadata.frames_scanned == 0 {
            bail!("no video frame could be decoded");
        }
        Ok(metadata)
    }
}

#[derive(Debug, Deserialize)]
struct Frame {
    #[serde(flatten)]
    color: Color,
    #[serde(default, rename = "side_data_list")]
    side_data: Vec<SideData>,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "side_data_type")]
enum SideData {
    #[serde(rename = "Mastering display metadata")]
    MasteringDisplay(PartialMasteringDisplay),
    #[serde(rename = "Content light level metadata")]
    ContentLight(ContentLight),
    #[serde(other)]
    Other,
}

/// A mastering display as reported by `ffprobe`.
///
/// Videos may specify only the chromaticities or only the luminance. `ffprobe`
/// leaves out the other fields in that case.
#[derive(Debug, Deserialize)]
struct PartialMasteringDisplay {
    red_x: Option<Rational>,
    red_y: Option<Rational>,
    green_x: Option<Rational>,
    green_y: Option<Rational>,
    blue_x: Option<Rational>,
    blue_y: Option<Rational>,
    white_point_x: Option<Rational>,
    white_point_y: Option<Rational>,
    min_luminance: Option<Rational>,
    max_luminance: Option<Rational>,
}

impl PartialMasteringDisplay {
    /// Returns the mastering display if all of its fields are present.
    fn complete(&self) -> Option<MasteringDisplay> {
        let point = |x: Option<Rational>, y: Option<Rational>| Some(Chromaticity { x: x?.0, y: y?.0 });
        Some(MasteringDisplay {
            red: point(self.red_x, self.red_y)?,
            green: point(self.green_x, self.green_y)?,
            blue: point(self.blue_x, self.blue_y)?,
            white_point: point(self.white_point_x, self.white_point_y)?,
            min_luminance: self.min_luminance?.0,
            max_luminance: self.max_luminance?.0,
        })
    }
}

/// The value of a fraction, which `ffprobe` writes as `"34000/50000"`.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(try_from = "String")]
struct Rational(f64);

impl TryFrom<String> for Rational {
    type Error = anyhow::Error;

    fn try_from(fraction: String) -> Result<Self> {
        let parse = || {
            let (numerator, denominator) = fraction.split_once('/')?;
            let (numerator, denominator): (i32, i32) = (numerator.parse().ok()?, denominator.parse().ok()?);
            (denominator != 0).then(|| Self(f64::from(numerator) / f64::from(denominator)))
        };
        parse().with_context(|| format!("invalid fraction '{fraction}'"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MASTERING_DISPLAY: &str = r#"{
        "side_data_type": "Mastering display metadata",
        "red_x": "35400/50000", "red_y": "14600/50000",
        "green_x": "8500/50000", "green_y": "39850/50000",
        "blue_x": "6550/50000", "blue_y": "2300/50000",
        "white_point_x": "15635/50000", "white_point_y": "16450/50000",
        "min_luminance": "50/10000", "max_luminance": "10000000/10000"
    }"#;
    const CONTENT_LIGHT: &str =
        r#"{"side_data_type": "Content light level metadata", "max_content": 1000, "max_average": 400}"#;

    /// Returns the metadata of a video with one entry in `frames` per frame.
    fn metadata(stream: &str, frames: &[&str]) -> Result<HdrMetadata> {
        let json = format!(r#"{{"streams": [{stream}], "frames": [{}]}}"#, frames.join(","));
        serde_json::from_str::<ProbeOutput>(&json)?.into_metadata()
    }

    fn frame(side_data: &[&str]) -> String {
        format!(r#"{{"side_data_list": [{}]}}"#, side_data.join(","))
    }

    #[test]
    fn collects_metadata_until_it_is_complete() {
        let frames = [
            frame(&[r#"{"side_data_type": "H.26[45] User Data Unregistered SEI message"}"#]),
            frame(&[MASTERING_DISPLAY]),
            frame(&[CONTENT_LIGHT]),
            frame(&[r#"{"side_data_type": "Content light level metadata", "max_content": 1, "max_average": 1}"#]),
        ];
        let metadata = metadata("{}", &frames.each_ref().map(String::as_str)).unwrap();
        assert_eq!(metadata.frames_scanned, 3);
        assert_eq!(
            metadata.content_light,
            Some(ContentLight {
                max_cll: 1000,
                max_fall: 400
            })
        );
        assert_eq!(
            metadata.mastering_display,
            Some(MasteringDisplay {
                red: Chromaticity { x: 0.708, y: 0.292 },
                green: Chromaticity { x: 0.17, y: 0.797 },
                blue: Chromaticity { x: 0.131, y: 0.046 },
                white_point: Chromaticity { x: 0.3127, y: 0.329 },
                min_luminance: 0.005,
                max_luminance: 1000.0,
            })
        );
    }

    #[test]
    fn frames_provide_color_properties_missing_from_the_stream() {
        let metadata = metadata(
            r#"{"color_space": "bt709"}"#,
            &[r#"{"color_space": "bt2020nc", "color_transfer": "smpte2084"}"#],
        )
        .unwrap();
        assert_eq!(metadata.color.space.as_deref(), Some("bt709"));
        assert_eq!(metadata.color.primaries, None);
        assert_eq!(metadata.color.transfer.as_deref(), Some("smpte2084"));
    }

    #[test]
    fn ignores_incomplete_mastering_displays() {
        let luminance_only = r#"{"side_data_type": "Mastering display metadata",
            "min_luminance": "50/10000", "max_luminance": "10000000/10000"}"#;
        let incomplete = metadata("{}", &[&frame(&[luminance_only])]).unwrap();
        assert_eq!(incomplete.mastering_display, None);
        let later = metadata("{}", &[&frame(&[luminance_only]), &frame(&[MASTERING_DISPLAY])]).unwrap();
        assert!(later.mastering_display.is_some());
    }

    #[test]
    fn requires_a_stream_and_a_frame() {
        let error = |json| {
            serde_json::from_str::<ProbeOutput>(json)
                .unwrap()
                .into_metadata()
                .unwrap_err()
                .to_string()
        };
        assert_eq!(error("{}"), "no video stream found");
        assert_eq!(error(r#"{"streams": [{}]}"#), "no video frame could be decoded");
    }

    #[test]
    fn rejects_invalid_fractions() {
        for fraction in ["", "1", "1/0", "a/b", "1/2/3"] {
            assert!(Rational::try_from(fraction.to_owned()).is_err(), "{fraction:?}");
        }
        assert_eq!(Rational::try_from("-1/4".to_owned()).unwrap(), Rational(-0.25));
    }
}
