//! The command-line interface.

use std::num::NonZeroUsize;
use std::path::PathBuf;

use clap::{Arg, ArgMatches, Command, value_parser};

/// The frame limit if none is given.
const DEFAULT_MAX_FRAMES: NonZeroUsize = NonZeroUsize::new(30).unwrap();

/// The command-line arguments.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Args {
    /// The video to inspect.
    pub(crate) video: PathBuf,
    /// The number of frames after which to stop looking for metadata.
    pub(crate) max_frames: NonZeroUsize,
}

impl Args {
    /// Parses the arguments of the current process.
    ///
    /// Prints a message and exits if they are invalid or ask for help.
    pub(crate) fn parse() -> Self {
        Self::from_matches(&command().get_matches())
    }

    fn from_matches(matches: &ArgMatches) -> Self {
        let max_frames = ["max-frames", "frames"]
            .into_iter()
            .find_map(|id| matches.get_one(id).copied())
            .unwrap_or(DEFAULT_MAX_FRAMES);
        Self {
            video: matches.get_one::<PathBuf>("video").expect("VIDEO is required").clone(),
            max_frames,
        }
    }
}

fn command() -> Command {
    Command::new(env!("CARGO_PKG_NAME"))
        .version(env!("CARGO_PKG_VERSION"))
        .about("Extract static HDR10 metadata and print x265 / SVT-AV1 parameters")
        .arg_required_else_help(true)
        .arg(
            Arg::new("video")
                .value_name("VIDEO")
                .help("Input video file")
                .required(true)
                .value_parser(value_parser!(PathBuf)),
        )
        .arg(
            Arg::new("frames")
                .value_name("MAX_FRAMES")
                .help("Decoded-frame limit (default: 30)")
                .value_parser(value_parser!(NonZeroUsize)),
        )
        .arg(
            Arg::new("max-frames")
                .long("max-frames")
                .value_name("N")
                .help("Decoded-frame limit (default: 30)")
                .conflicts_with("frames")
                .value_parser(value_parser!(NonZeroUsize)),
        )
}

#[cfg(test)]
mod tests {
    use clap::error::ErrorKind;

    use super::*;

    fn parse(args: &[&str]) -> Result<Args, ErrorKind> {
        command()
            .try_get_matches_from(["hdr-metadata"].iter().chain(args))
            .map(|matches| Args::from_matches(&matches))
            .map_err(|error| error.kind())
    }

    #[test]
    fn command_is_consistent() {
        command().debug_assert();
    }

    #[test]
    fn accepts_the_frame_limit_in_both_forms() {
        let expected = |max_frames| {
            Ok(Args {
                video: "movie.mkv".into(),
                max_frames: NonZeroUsize::new(max_frames).unwrap(),
            })
        };
        assert_eq!(parse(&["movie.mkv"]), expected(30));
        assert_eq!(parse(&["movie.mkv", "100"]), expected(100));
        assert_eq!(parse(&["--max-frames", "100", "movie.mkv"]), expected(100));
    }

    #[test]
    fn rejects_zero_and_conflicting_frame_limits() {
        assert_eq!(parse(&["movie.mkv", "0"]), Err(ErrorKind::ValueValidation));
        assert_eq!(
            parse(&["movie.mkv", "--max-frames", "0"]),
            Err(ErrorKind::ValueValidation)
        );
        assert_eq!(
            parse(&["movie.mkv", "100", "--max-frames", "200"]),
            Err(ErrorKind::ArgumentConflict)
        );
    }

    #[test]
    fn accepts_filenames_that_start_with_a_hyphen() {
        assert_eq!(parse(&["--", "-movie.mkv"]).unwrap().video, PathBuf::from("-movie.mkv"));
    }
}
