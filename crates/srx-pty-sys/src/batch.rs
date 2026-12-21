//! Windows `.cmd`, `.bat`, and `cmd.exe` argument validation (CVE-2024-24576).

use crate::PtySysError;

/// Rejects arguments containing CVE-2024-24576 shell metacharacters or control chars for batch programs.
pub fn validate_windows_batch_args(program: &str, args: &[String]) -> Result<(), PtySysError> {
    if program.is_empty() || program.contains(['\0', '\r', '\n']) {
        return Err(PtySysError::UnsafeBatchArgument(program.to_owned()));
    }
    let trimmed = program
        .trim()
        .trim_end_matches([' ', '.'])
        .to_ascii_lowercase();
    let basename = trimmed.rsplit(['\\', '/']).next().unwrap_or(&trimmed);
    let is_batch = trimmed.ends_with(".cmd")
        || trimmed.ends_with(".bat")
        || trimmed.ends_with(".btm")
        || basename == "cmd"
        || basename == "cmd.exe"
        || basename == "command.com";
    if !is_batch {
        return Ok(());
    }
    for arg in args {
        if arg.chars().any(|c| c.is_ascii_control())
            || arg.contains(['"', '%', '&', '|', '<', '>', '^', '!', '(', ')', ';'])
        {
            return Err(PtySysError::UnsafeBatchArgument(arg.clone()));
        }
    }
    Ok(())
}
