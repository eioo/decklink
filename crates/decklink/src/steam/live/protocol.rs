//! Chrome DevTools Protocol messages used by DeckLink.
//!
//! Only `Runtime.evaluate` is exposed. All operation arguments are encoded by
//! `serde_json`, so user strings can never become JavaScript source.

use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;

use super::errors::LiveError;

// Artwork is sent inline as base64. Keep this below the CDP message limit while
// allowing a bounded 5 MiB encoded image plus its JSON envelope.
const MAX_EXPRESSION_BYTES: usize = 7 * 1024 * 1024;
const EVALUATION_TIMEOUT_MS: u64 = 10_000;
const MAX_ERROR_CHARACTERS: usize = 1_000;

#[derive(Debug, Serialize)]
struct EvaluateParams<'a> {
    expression: &'a str,
    #[serde(rename = "awaitPromise")]
    await_promise: bool,
    #[serde(rename = "returnByValue")]
    return_by_value: bool,
    timeout: u64,
}

#[derive(Debug, Serialize)]
struct EvaluateRequest<'a> {
    id: u64,
    method: &'static str,
    params: EvaluateParams<'a>,
}

#[derive(Debug, Deserialize)]
pub struct CdpMessage {
    pub id: Option<u64>,
    #[serde(default)]
    pub result: Option<CdpResult>,
    #[serde(default)]
    pub error: Option<CdpError>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CdpResult {
    #[serde(default)]
    pub result: Option<CdpRemoteObject>,
    #[serde(default)]
    pub exception_details: Option<CdpExceptionDetails>,
}

#[derive(Debug, Deserialize)]
pub struct CdpRemoteObject {
    #[serde(default)]
    pub value: Option<Value>,
    #[serde(default)]
    pub subtype: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CdpExceptionDetails {
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub exception: Option<CdpRemoteObject>,
}

#[derive(Debug, Deserialize)]
pub struct CdpError {
    #[serde(default)]
    pub code: i64,
    #[serde(default)]
    pub message: String,
}

pub fn evaluate_request(id: u64, expression: &str) -> Result<String, LiveError> {
    if expression.len() > MAX_EXPRESSION_BYTES {
        return Err(LiveError::new(
            "steam_expression_too_large",
            "The Steam operation is too large to send.",
            false,
        ));
    }

    serde_json::to_string(&EvaluateRequest {
        id,
        method: "Runtime.evaluate",
        params: EvaluateParams {
            expression,
            await_promise: true,
            return_by_value: true,
            timeout: EVALUATION_TIMEOUT_MS,
        },
    })
    .map_err(|error| LiveError::protocol(format!("Could not encode the Steam request: {error}")))
}

pub fn parse_message(text: &str) -> Result<CdpMessage, LiveError> {
    serde_json::from_str(text)
        .map_err(|error| LiveError::protocol(format!("Steam sent an invalid CDP message: {error}")))
}

pub fn extract_value(message: CdpMessage) -> Result<Value, LiveError> {
    if let Some(error) = message.error {
        return Err(LiveError::protocol(format!(
            "Steam rejected the operation ({}): {}",
            error.code,
            truncate(&error.message)
        )));
    }

    let result = message
        .result
        .ok_or_else(|| LiveError::invalid_response("Steam returned no result."))?;

    if let Some(details) = result.exception_details {
        let description = details
            .exception
            .and_then(|exception| exception.description)
            .or(details.text)
            .unwrap_or_else(|| "Steam's JavaScript operation failed.".to_owned());
        return Err(LiveError::invalid_response(truncate(&description)));
    }

    let remote = result
        .result
        .ok_or_else(|| LiveError::invalid_response("Steam returned no value."))?;

    if remote.subtype.as_deref() == Some("error") {
        return Err(LiveError::invalid_response(
            remote
                .description
                .unwrap_or_else(|| "Steam's JavaScript operation failed.".to_owned()),
        ));
    }

    remote
        .value
        .ok_or_else(|| LiveError::invalid_response("Steam returned no value."))
}

/// Encodes a value as a JavaScript string literal. Prefer this over manual
/// quoting for every future write or update operation.
pub fn js_string(value: &str) -> Result<String, LiveError> {
    serde_json::to_string(value)
        .map_err(|error| LiveError::protocol(format!("Could not encode the value: {error}")))
}

fn truncate(value: &str) -> String {
    let mut characters = value.chars();
    let truncated: String = characters.by_ref().take(MAX_ERROR_CHARACTERS).collect();
    if characters.next().is_some() {
        format!("{truncated}…")
    } else {
        truncated
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_a_runtime_evaluate_request() {
        let encoded = evaluate_request(7, "1 + 1").expect("request");
        let value: Value = serde_json::from_str(&encoded).expect("valid json");

        assert_eq!(value["id"], 7);
        assert_eq!(value["method"], "Runtime.evaluate");
        assert_eq!(value["params"]["expression"], "1 + 1");
        assert_eq!(value["params"]["awaitPromise"], true);
        assert_eq!(value["params"]["returnByValue"], true);
        assert_eq!(value["params"]["timeout"], 10_000);
    }

    #[test]
    fn extracts_a_returned_value() {
        let message =
            parse_message(r#"{"id":1,"result":{"result":{"type":"object","value":{"ok":true}}}}"#)
                .expect("message");

        assert_eq!(
            extract_value(message).expect("value"),
            serde_json::json!({"ok": true})
        );
    }

    #[test]
    fn ignores_events_without_an_id() {
        let message = parse_message(
            r#"{"method":"Runtime.executionContextCreated","params":{"context":{}}}"#,
        )
        .expect("event");

        assert_eq!(message.id, None);
    }

    #[test]
    fn reports_javascript_exceptions_without_leaking_unbounded_text() {
        let message = parse_message(
            r#"{"id":2,"result":{"result":{"type":"object"},"exceptionDetails":{"text":"SteamClient is not defined"}}}"#,
        )
        .expect("message");

        assert_eq!(
            extract_value(message),
            Err(LiveError::invalid_response("SteamClient is not defined"))
        );
    }

    #[test]
    fn reports_protocol_errors() {
        let message =
            parse_message(r#"{"id":3,"error":{"code":-32601,"message":"Method not found"}}"#)
                .expect("message");

        assert_eq!(
            extract_value(message),
            Err(LiveError::protocol(
                "Steam rejected the operation (-32601): Method not found"
            ))
        );
    }

    #[test]
    fn encodes_user_strings_as_literals_not_source() {
        let dangerous = "\"); window.evil = true; //";
        let encoded = js_string(dangerous).expect("literal");
        let decoded: String = serde_json::from_str(&encoded).expect("valid literal");

        assert_eq!(decoded, dangerous);
        assert!(encoded.starts_with('"'));
        assert!(encoded.ends_with('"'));
    }
}
