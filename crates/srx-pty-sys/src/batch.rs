//! Windows `.cmd`, `.bat`, and `cmd.exe` argument validation (CVE-2024-24576).

use crate::PtySysError;

/// Rejects arguments containing CVE-2024-24576 shell metacharacters for batch programs.
pub fn validate_windows_batch_args(program: &str, args: &[String]) -> Result<(), PtySysError> {
    let trimmed = program.trim_end_matches([' ', '.']).to_ascii_lowercase();
    let basename = trimmed.rsplit(['\\', '/']).next().unwrap_or(&trimmed);
    let is_batch = trimmed.ends_with(".cmd")
        || trimmed.ends_with(".bat")
        || basename == "cmd"
        || basename == "cmd.exe";
    if !is_batch {
        return Ok(());
    }
    for arg in args {
        if arg.contains([
            '\r', '\n', '\0', '"', '%', '&', '|', '<', '>', '^', '!', '(', ')', ';',
        ]) {
            return Err(PtySysError::UnsafeBatchArgument(arg.clone()));
        }
    }
    Ok(())
}
