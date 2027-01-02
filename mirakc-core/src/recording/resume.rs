//! Starts an interrupted recording again while its TV program is on the air (issue #148).
//!
//! `MIRAKC_RESUME` selects what is compared: `off` (the default), `append` (the same record and
//! content file) or `segment` (a new record and content file for each attempt).

use std::path::PathBuf;

use chrono::Duration;
use chrono_jst::jst::Jst;

use super::RecordingSchedule;

// Includes the first one.
const MAX_ATTEMPTS: u32 = 3;

// A recording which ends by itself this long before the end of its TV program was interrupted.
pub(super) const END_MARGIN_SECS: i64 = 30;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Mode {
    Off,
    Append,
    Segment,
}

pub(super) fn mode() -> Mode {
    match std::env::var("MIRAKC_RESUME").as_deref() {
        Ok("append") => Mode::Append,
        Ok("segment") => Mode::Segment,
        _ => Mode::Off,
    }
}

// Whether another attempt is allowed while more than `margin` of the TV program remains.
pub(super) fn allowed(schedule: &RecordingSchedule, margin: Duration) -> bool {
    mode() != Mode::Off
        && !schedule.stopped
        && schedule.attempts + 1 < MAX_ATTEMPTS
        && schedule
            .program
            .end_at()
            .is_none_or(|end_at| end_at - Jst::now() > margin)
}

pub(super) fn retry_delay(attempts: u32) -> Duration {
    let secs = if attempts <= 1 { 1 } else { 10 };
    Duration::try_seconds(secs).unwrap()
}

// `path` itself, or the first of `path.1`, `path.2`, ... which does not exist.  The extension is
// kept.
pub(super) fn unused_path(path: PathBuf) -> PathBuf {
    let mut candidate = path.clone();
    let mut n = 0;
    while candidate.try_exists().unwrap_or(false) {
        n += 1;
        candidate = match path.extension() {
            Some(ext) => {
                let mut ext_with_n = std::ffi::OsString::from(format!("{n}."));
                ext_with_n.push(ext);
                path.with_extension(ext_with_n)
            }
            None => path.with_extension(n.to_string()),
        };
    }
    candidate
}

pub(super) fn is_zero(attempts: &u32) -> bool {
    *attempts == 0
}
