use std::fmt;

/// Every failure the core can report. The core never panics on bad input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoreError {
    /// Text could not be parsed (`what` names the thing: "square", "move", "piece", "variant").
    Parse { what: String, message: String },
    /// Data parsed fine but breaks a rule of the data format.
    InvalidData(String),
    /// The move is not in the list of legal moves.
    IllegalMove(String),
    /// The game has already ended.
    GameOver,
    /// The request does not fit this game (a draw by agreement among more than two players).
    NotAllowed(String),
}

impl CoreError {
    pub(crate) fn parse(what: &str, message: impl Into<String>) -> CoreError {
        CoreError::Parse {
            what: what.to_string(),
            message: message.into(),
        }
    }
}

impl fmt::Display for CoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CoreError::Parse { what, message } => write!(f, "invalid {what}: {message}"),
            CoreError::InvalidData(message) => write!(f, "invalid data: {message}"),
            CoreError::IllegalMove(message) => write!(f, "illegal move: {message}"),
            CoreError::GameOver => write!(f, "the game is already over"),
            CoreError::NotAllowed(message) => write!(f, "{message}"),
        }
    }
}

impl std::error::Error for CoreError {}
