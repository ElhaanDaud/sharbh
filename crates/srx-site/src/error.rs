use std::fmt;
use std::io;

#[derive(Debug)]
pub enum SiteError {
    Io(io::Error),
    ParityMismatch(String),
    InvalidManifest(String),
    BrokenLink(String),
    SecurityViolation(String),
    BudgetExceeded(String),
    CliUsage(String),
    DeployFailure(String),
}

impl SiteError {
    pub fn exit_code(&self) -> u8 {
        match self {
            Self::CliUsage(_) => 2,
            _ => 1,
        }
    }
}

impl fmt::Display for SiteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(err) => write!(f, "IO error: {err}"),
            Self::ParityMismatch(msg) => write!(f, "Parity mismatch: {msg}"),
            Self::InvalidManifest(msg) => write!(f, "Invalid manifest: {msg}"),
            Self::BrokenLink(msg) => write!(f, "Broken link or anchor: {msg}"),
            Self::SecurityViolation(msg) => write!(f, "Security violation: {msg}"),
            Self::BudgetExceeded(msg) => write!(f, "Budget exceeded: {msg}"),
            Self::CliUsage(msg) => write!(f, "CLI usage error: {msg}"),
            Self::DeployFailure(msg) => write!(f, "Deploy failed: {msg}"),
        }
    }
}

impl std::error::Error for SiteError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(err) => Some(err),
            _ => None,
        }
    }
}

impl From<io::Error> for SiteError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}
