//! Windows `.cmd` and `.bat` argument validation (CVE-2024-24576).

use crate::PtySysError;

/// Rejects arguments containing `CR`, `LF`, `NUL`, `"`, or `%` for `.cmd` and `.bat` programs.
pub fn validate_windows_batch_args(program: &str, args: &[String]) -> Result<(), PtySysError> {
    let lower = program.to_ascii_lowercase();
    if !(lower.ends_with(".cmd") || lower.ends_with(".bat")) {
        return Ok(());
    }
    for arg in args {
        if arg.contains(['\r', '\n', '\0', '"', '%']) {
            return Err(PtySysError::UnsafeBatchArgument(arg.clone()));
        }
    }
    Ok(())
}
