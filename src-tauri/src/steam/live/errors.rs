//! Typed failures for the live Steam integration layer.
//!
//! Codes are stable enough for the frontend to branch on; messages are written
//! for the user and never include credentials or unvalidated endpoint data.

use std::fmt;

use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveError {
    pub code: String,
    pub message: String,
    pub retryable: bool,
}

impl LiveError {
    pub fn new(code: impl Into<String>, message: impl Into<String>, retryable: bool) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
            retryable,
        }
    }

    pub fn steam_not_running() -> Self {
        Self::new(
            "steam_not_running",
            "Steam is not running. Live changes need a running Steam client.",
            true,
        )
    }

    pub fn debugging_unavailable() -> Self {
        Self::new(
            "steam_debugging_unavailable",
            "Steam is running, but its debugging interface is not available. Enable CEF remote debugging and restart Steam once, or close Steam and use offline import.",
            false,
        )
    }

    pub fn target_unavailable() -> Self {
        Self::new(
            "steam_target_unavailable",
            "Steam is still starting, or its SharedJSContext debugging target is not available. Try again in a moment.",
            true,
        )
    }

    pub fn api_unavailable(operation: &str) -> Self {
        Self::new(
            "steam_api_unavailable",
            format!("This Steam client does not expose the API needed to {operation}."),
            false,
        )
    }

    pub fn timeout() -> Self {
        Self::new(
            "steam_timeout",
            "Steam did not answer in time. Try again; if it keeps timing out, restart Steam with remote debugging enabled.",
            true,
        )
    }

    pub fn connection_failed(message: impl Into<String>) -> Self {
        Self::new("steam_connection_failed", message, true)
    }

    pub fn protocol(message: impl Into<String>) -> Self {
        Self::new("steam_protocol_error", message, false)
    }

    pub fn invalid_response(message: impl Into<String>) -> Self {
        Self::new("steam_invalid_response", message, true)
    }

    pub fn response_too_large() -> Self {
        Self::new(
            "steam_response_too_large",
            "Steam returned more data than DeckLink accepts. Close and reopen Steam, then try again.",
            false,
        )
    }

    pub fn confirmation_required() -> Self {
        Self::new(
            "steam_confirmation_required",
            "Confirm the change before DeckLink writes to Steam.",
            false,
        )
    }

    pub fn invalid_request(message: impl Into<String>) -> Self {
        Self::new("steam_invalid_request", message, false)
    }
}

impl fmt::Display for LiveError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.message)
    }
}

impl std::error::Error for LiveError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_camel_case_error_fields() {
        let error = LiveError::new("example", "Something failed.", true);
        let value = serde_json::to_value(error).expect("error should serialize");

        assert_eq!(value["code"], "example");
        assert_eq!(value["message"], "Something failed.");
        assert_eq!(value["retryable"], true);
    }
}
