//! Extracts static HDR10 metadata and prints encoder parameters.
//!
//! The metadata is read with `ffprobe`, which has to be installed. Dynamic HDR10+
//! and Dolby Vision metadata is ignored.
//!
//! The report is written to standard output. Failures are written to standard
//! error and lead to exit status 1, or 2 if the arguments are invalid. A video
//! without HDR metadata is not a failure.

use std::io;

mod cli;
mod encoder;
mod metadata;
mod probe;
mod report;

fn main() -> anyhow::Result<()> {
    let args = cli::Args::parse();
    let metadata = probe::probe(&args.video, args.max_frames)?;
    report::write(&mut io::stdout().lock(), &args.video, &metadata)?;
    Ok(())
}
