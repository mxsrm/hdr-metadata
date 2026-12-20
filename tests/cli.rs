//! Tests of the whole program, which need `ffprobe`.

use std::process::{Command, Output};

fn hdr_metadata(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_hdr-metadata"))
        .args(args)
        .current_dir("tests/data")
        .output()
        .unwrap()
}

#[test]
fn prints_the_metadata_of_a_video() {
    let output = hdr_metadata(&["hdr10.mkv"]);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "
File: hdr10.mkv
Frames scanned: 1

color_space:       bt2020nc
color_primaries:   bt2020
color_transfer:    smpte2084

x265:
master-display=G(8500,39850)B(6550,2300)R(35400,14600)WP(15635,16450)L(10000000,50):max-cll=1000,400

SVT-AV1:
mastering-display=G(0.1700,0.7970)B(0.1310,0.0460)R(0.7080,0.2920)WP(0.3127,0.3290)L(1000.0000,0.0050):\
         content-light=1000,400
"
    );
}

#[test]
fn shows_why_a_file_cannot_be_read() {
    let output = hdr_metadata(&["missing.mkv"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let message = String::from_utf8(output.stderr).unwrap();
    assert!(message.contains("missing.mkv: No such file or directory"), "{message}");
}

#[test]
fn rejects_invalid_arguments() {
    assert_eq!(hdr_metadata(&[]).status.code(), Some(2));
    assert_eq!(hdr_metadata(&["hdr10.mkv", "0"]).status.code(), Some(2));
}
