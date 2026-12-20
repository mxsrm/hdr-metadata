//! Encoder parameters for static HDR10 metadata.

use std::fmt::Write;

use crate::metadata::{Chromaticity, ContentLight, MasteringDisplay};

/// Returns the parameters for x265's `--x265-params` syntax.
///
/// x265 expects integers: chromaticities in units of 0.00002 and luminances in
/// units of 0.0001 cd/m².
pub(crate) fn x265(display: &MasteringDisplay, light: Option<ContentLight>) -> String {
    let point = |p: Chromaticity| format!("{:.0},{:.0}", (p.x * 50_000.0).round(), (p.y * 50_000.0).round());
    let mut params = format!(
        "master-display=G({})B({})R({})WP({})L({:.0},{:.0})",
        point(display.green),
        point(display.blue),
        point(display.red),
        point(display.white_point),
        (display.max_luminance * 10_000.0).round(),
        (display.min_luminance * 10_000.0).round(),
    );
    push_light(&mut params, "max-cll", light);
    params
}

/// Returns the parameters for SVT-AV1's `--svtav1-params` syntax.
///
/// SVT-AV1 expects decimal numbers, with luminances in cd/m².
pub(crate) fn svt_av1(display: &MasteringDisplay, light: Option<ContentLight>) -> String {
    let point = |p: Chromaticity| format!("{:.4},{:.4}", p.x, p.y);
    let mut params = format!(
        "mastering-display=G({})B({})R({})WP({})L({:.4},{:.4})",
        point(display.green),
        point(display.blue),
        point(display.red),
        point(display.white_point),
        display.max_luminance,
        display.min_luminance,
    );
    push_light(&mut params, "content-light", light);
    params
}

/// Appends the light levels as another parameter, if there are any.
fn push_light(params: &mut String, name: &str, light: Option<ContentLight>) {
    if let Some(ContentLight { max_cll, max_fall }) = light {
        write!(params, ":{name}={max_cll},{max_fall}").expect("writing to a string cannot fail");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A BT.2020 display with a D65 white point.
    const DISPLAY: MasteringDisplay = MasteringDisplay {
        red: Chromaticity { x: 0.708, y: 0.292 },
        green: Chromaticity { x: 0.17, y: 0.797 },
        blue: Chromaticity { x: 0.131, y: 0.046 },
        white_point: Chromaticity { x: 0.3127, y: 0.329 },
        min_luminance: 0.005,
        max_luminance: 1000.0,
    };
    const LIGHT: ContentLight = ContentLight {
        max_cll: 1000,
        max_fall: 400,
    };

    #[test]
    fn formats_x265_parameters() {
        let display = "master-display=G(8500,39850)B(6550,2300)R(35400,14600)WP(15635,16450)L(10000000,50)";
        assert_eq!(x265(&DISPLAY, None), display);
        assert_eq!(x265(&DISPLAY, Some(LIGHT)), format!("{display}:max-cll=1000,400"));
    }

    #[test]
    fn formats_svt_av1_parameters() {
        let display =
            "mastering-display=G(0.1700,0.7970)B(0.1310,0.0460)R(0.7080,0.2920)WP(0.3127,0.3290)L(1000.0000,0.0050)";
        assert_eq!(svt_av1(&DISPLAY, None), display);
        assert_eq!(
            svt_av1(&DISPLAY, Some(LIGHT)),
            format!("{display}:content-light=1000,400")
        );
    }
}
