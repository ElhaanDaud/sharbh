use std::fmt;
use std::io;

#[derive(Debug)]
pub enum PitchError {
    CliUsage(String),
    Io(io::Error),
    InvalidSpec(String),
    ComplianceViolation(String),
    BudgetExceeded(String),
    MediaTool(String),
    VerificationFailed(String),
}

impl PitchError {
    #[must_use]
    pub fn exit_code(&self) -> u8 {
        match self {
            Self::CliUsage(_) => 2,
            Self::Io(_) => 3,
            Self::InvalidSpec(_) => 4,
            Self::ComplianceViolation(_) => 5,
            Self::BudgetExceeded(_) => 6,
            Self::MediaTool(_) => 7,
            Self::VerificationFailed(_) => 8,
        }
    }
}

impl fmt::Display for PitchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CliUsage(msg) => write!(f, "{msg}"),
            Self::Io(err) => write!(f, "I/O error: {err}"),
            Self::InvalidSpec(msg) => write!(f, "Invalid pitch spec: {msg}"),
            Self::ComplianceViolation(msg) => write!(f, "Compliance violation: {msg}"),
            Self::BudgetExceeded(msg) => write!(f, "Budget exceeded: {msg}"),
            Self::MediaTool(msg) => write!(f, "Media tool error: {msg}"),
            Self::VerificationFailed(msg) => write!(f, "Verification failed: {msg}"),
        }
    }
}

impl std::error::Error for PitchError {}

impl From<io::Error> for PitchError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}
