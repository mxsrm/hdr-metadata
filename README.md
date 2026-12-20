# HDR metadata extractor

Reads the static HDR10 metadata of a video and prints the matching parameters
for x265 and SVT-AV1. Dynamic HDR10+ and Dolby Vision metadata is not supported.

```console
$ hdr-metadata movie.mkv

File: movie.mkv
Frames scanned: 1

color_space:       bt2020nc
color_primaries:   bt2020
color_transfer:    smpte2084

x265:
master-display=G(8500,39850)B(6550,2300)R(35400,14600)WP(15635,16450)L(10000000,50):max-cll=1000,400

SVT-AV1:
mastering-display=G(0.1700,0.7970)B(0.1310,0.0460)R(0.7080,0.2920)WP(0.3127,0.3290)L(1000.0000,0.0050):content-light=1000,400
```

## Requirements

`ffprobe`, which is part of [FFmpeg](https://ffmpeg.org), has to be in the `PATH`.
Building requires Rust 1.85 or newer.

```sh
cargo install --locked --git https://github.com/mxsrm/hdr-metadata
```

## Usage

```sh
hdr-metadata movie.mkv
hdr-metadata movie.mkv 100
hdr-metadata --max-frames 100 movie.mkv
hdr-metadata -- -movie.mkv
```

The metadata is usually attached to the first frame. By default, up to 30 frames
are searched; the second argument or `--max-frames` changes this limit.

The exit status is 0 on success, even if the video has no HDR metadata, 1 if the
video cannot be read, and 2 if the arguments are invalid.

## Development

The tasks in the `justfile` need [just](https://just.systems) and a nightly
toolchain for formatting and Clippy.

- `just check` runs Clippy, the tests, and the format and documentation checks.
- `just deny` and `just audit` check the dependencies with
  [cargo-deny](https://github.com/EmbarkStudios/cargo-deny) and
  [cargo-audit](https://github.com/rustsec/rustsec/tree/main/cargo-audit).
- `just release <level>` publishes a signed release with
  [cargo-release](https://github.com/crate-ci/cargo-release) and
  [git-cliff](https://git-cliff.org). `cargo release <level>` previews it.
