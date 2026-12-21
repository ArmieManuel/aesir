use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HerdrError {
    NotInstalled,
    ServerUnavailable,
    CommandFailed { stderr: String },
    UnexpectedOutput(String),
}

impl fmt::Display for HerdrError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HerdrError::NotInstalled => write!(f, "the bundled herdr binary was not found"),
            HerdrError::ServerUnavailable => write!(f, "the herdr server is not available"),
            HerdrError::CommandFailed { stderr } => write!(f, "herdr command failed: {stderr}"),
            HerdrError::UnexpectedOutput(out) => write!(f, "unexpected herdr output: {out}"),
        }
    }
}

impl std::error::Error for HerdrError {}
