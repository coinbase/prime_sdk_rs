/*
 * Copyright 2025-present Coinbase Global, Inc.
 *
 * Licensed under the Apache License, Version 2.0 (the "License");
 * you may not use this file except in compliance with the License.
 * You may obtain a copy of the License at
 *
 *  http://www.apache.org/licenses/LICENSE-2.0
 *
 * Unless required by applicable law or agreed to in writing, software
 * distributed under the License is distributed on an "AS IS" BASIS,
 * WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 * See the License for the specific language governing permissions and
 * limitations under the License.
 */

//! Error types for the Coinbase Prime SDK.

use std::fmt;

use serde::{Deserialize, Serialize};

pub use core_rs::error::*;

/// Top-level machine-readable error codes returned by the Coinbase Prime REST API.
///
/// See <https://docs.cdp.coinbase.com/api-reference/prime-api/rest-api/errors>.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ApiErrorCode {
    /// HTTP 401: The request could not be authenticated.
    AuthenticationFailed,
    /// HTTP 400: A required precondition was not met.
    FailedPrecondition,
    /// HTTP 500: An unexpected internal error occurred.
    InternalError,
    /// HTTP 501: The endpoint or operation is not yet implemented.
    NotImplemented,
    /// HTTP 403: The API key lacks permission to perform this action.
    PermissionDenied,
    /// HTTP 429: Request rate limit exceeded.
    RateLimitExceeded,
    /// HTTP 400: A required request field was not provided.
    RequiredFieldMissing,
    /// HTTP 404: The requested resource could not be found.
    ResourceNotFound,
    /// HTTP 503: The service is temporarily unavailable.
    ServiceUnavailable,
    /// HTTP 400: One or more request fields are invalid or incompatible.
    ValidationError,
    /// Forward-compatible fallback for unrecognized error codes added by the API.
    Other(String),
}

impl ApiErrorCode {
    /// Returns the wire-format string representation of this error code.
    pub fn as_str(&self) -> &str {
        match self {
            Self::AuthenticationFailed => "AUTHENTICATION_FAILED",
            Self::FailedPrecondition => "FAILED_PRECONDITION",
            Self::InternalError => "INTERNAL_ERROR",
            Self::NotImplemented => "NOT_IMPLEMENTED",
            Self::PermissionDenied => "PERMISSION_DENIED",
            Self::RateLimitExceeded => "RATE_LIMIT_EXCEEDED",
            Self::RequiredFieldMissing => "REQUIRED_FIELD_MISSING",
            Self::ResourceNotFound => "RESOURCE_NOT_FOUND",
            Self::ServiceUnavailable => "SERVICE_UNAVAILABLE",
            Self::ValidationError => "VALIDATION_ERROR",
            Self::Other(code) => code.as_str(),
        }
    }
}

impl From<String> for ApiErrorCode {
    fn from(s: String) -> Self {
        match s.as_str() {
            "AUTHENTICATION_FAILED" => Self::AuthenticationFailed,
            "FAILED_PRECONDITION" => Self::FailedPrecondition,
            "INTERNAL_ERROR" => Self::InternalError,
            "NOT_IMPLEMENTED" => Self::NotImplemented,
            "PERMISSION_DENIED" => Self::PermissionDenied,
            "RATE_LIMIT_EXCEEDED" => Self::RateLimitExceeded,
            "REQUIRED_FIELD_MISSING" => Self::RequiredFieldMissing,
            "RESOURCE_NOT_FOUND" => Self::ResourceNotFound,
            "SERVICE_UNAVAILABLE" => Self::ServiceUnavailable,
            "VALIDATION_ERROR" => Self::ValidationError,
            _ => Self::Other(s),
        }
    }
}

impl fmt::Display for ApiErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for ApiErrorCode {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for ApiErrorCode {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        Ok(Self::from(s))
    }
}

/// Structured error response returned by the Coinbase Prime REST API.
///
/// Matches the JSON error format documented in the Coinbase Prime Error Dictionary
/// (<https://docs.cdp.coinbase.com/api-reference/prime-api/rest-api/errors>).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApiErrorResponse {
    /// Machine-readable top-level error code (e.g., `VALIDATION_ERROR`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<ApiErrorCode>,
    /// Human-readable description of the error.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// Endpoint-specific machine-readable subcode (e.g., `ORDER_RESOURCE_NOT_FOUND`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subcode: Option<String>,
    /// Request trace identifier for troubleshooting with Coinbase support.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trace_id: Option<String>,
}

impl ApiErrorResponse {
    /// Returns `true` if at least one standard error field is populated.
    pub fn is_populated(&self) -> bool {
        self.code.is_some()
            || self.message.is_some()
            || self.subcode.is_some()
            || self.trace_id.is_some()
    }

    /// Attempts to extract an HTTP status code and structured [`ApiErrorResponse`]
    /// from a `core_rs` [`HttpError`].
    pub fn parse_http_error(err: &HttpError) -> Option<(u16, Self)> {
        let HttpError::Custom(raw) = err else {
            return None;
        };
        let rest = raw.strip_prefix("HTTP error ")?;
        let (status_str, body) = rest.split_once(": ")?;
        let status: u16 = status_str.parse().ok()?;
        let parsed: Self = serde_json::from_str(body.trim()).ok()?;
        parsed.is_populated().then_some((status, parsed))
    }
}

impl fmt::Display for ApiErrorResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (&self.code, &self.subcode) {
            (Some(code), Some(subcode)) => write!(f, "{code} ({subcode})")?,
            (Some(code), None) => write!(f, "{code}")?,
            (None, Some(subcode)) => write!(f, "{subcode}")?,
            (None, None) => {}
        }
        if let Some(message) = &self.message {
            if self.code.is_some() || self.subcode.is_some() {
                write!(f, ": {message}")?;
            } else {
                write!(f, "{message}")?;
            }
        }
        if let Some(trace_id) = &self.trace_id {
            if self.code.is_some() || self.subcode.is_some() || self.message.is_some() {
                write!(f, " [trace_id: {trace_id}]")?;
            } else {
                write!(f, "[trace_id: {trace_id}]")?;
            }
        }
        Ok(())
    }
}

/// Errors returned when initializing [`crate::PrimeClient`], loading credentials, or calling API endpoints.
#[derive(Debug, thiserror::Error)]
pub enum PrimeError {
    /// The `PRIME_CREDENTIALS` environment variable was not set or was not valid UTF-8.
    #[error("failed to read PRIME_CREDENTIALS environment variable: {0}")]
    MissingEnvVar(#[from] std::env::VarError),
    /// The `PRIME_CREDENTIALS` environment variable did not contain valid credentials JSON.
    #[error("failed to parse PRIME_CREDENTIALS JSON: {0}")]
    InvalidCredentials(#[from] serde_json::Error),
    /// A structured error response returned by the Coinbase Prime REST API.
    #[error("Coinbase Prime API error (HTTP {status}): {error}")]
    Api {
        /// HTTP status code returned by the API.
        status: u16,
        /// Structured error payload parsed from the response body.
        error: ApiErrorResponse,
    },
    /// An HTTP, transport, or unparsed error propagated from `core_rs`.
    #[error(transparent)]
    Http(HttpError),
}

impl From<HttpError> for PrimeError {
    fn from(err: HttpError) -> Self {
        match ApiErrorResponse::parse_http_error(&err) {
            Some((status, error)) => Self::Api { status, error },
            None => Self::Http(err),
        }
    }
}

/// Convenience result alias using [`PrimeError`].
pub type PrimeResult<T> = Result<T, PrimeError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn api_error_response_deserializes_full_prime_payload() {
        let json = r#"{
            "code": "VALIDATION_ERROR",
            "message": "Order with this orderID was not found",
            "subcode": "ORDER_RESOURCE_NOT_FOUND",
            "trace_id": "7914195803436782579"
        }"#;

        let parsed: ApiErrorResponse = serde_json::from_str(json).expect("valid error JSON");

        assert_eq!(parsed.code, Some(ApiErrorCode::ValidationError));
        assert_eq!(
            parsed.message.as_deref(),
            Some("Order with this orderID was not found")
        );
        assert_eq!(parsed.subcode.as_deref(), Some("ORDER_RESOURCE_NOT_FOUND"));
        assert_eq!(parsed.trace_id.as_deref(), Some("7914195803436782579"));
    }

    #[test]
    fn api_error_code_preserves_unknown_future_codes() {
        let json = r#"{"code":"FUTURE_ERROR_CODE","message":"something new"}"#;
        let parsed: ApiErrorResponse = serde_json::from_str(json).expect("valid error JSON");

        assert_eq!(
            parsed.code,
            Some(ApiErrorCode::Other("FUTURE_ERROR_CODE".to_string()))
        );
        assert_eq!(
            serde_json::to_string(&parsed.code).expect("serialize code"),
            r#""FUTURE_ERROR_CODE""#
        );
    }

    #[test]
    fn from_http_error_converts_structured_prime_api_error() {
        let http_err = HttpError::Custom(
            r#"HTTP error 403: {"code":"PERMISSION_DENIED","message":"forbidden","subcode":"AUTH_RESOURCE_ACCESS_DENIED","trace_id":"abc123"}"#
                .to_string(),
        );

        let prime_err = PrimeError::from(http_err);

        match prime_err {
            PrimeError::Api { status, error } => {
                assert_eq!(status, 403);
                assert_eq!(error.code, Some(ApiErrorCode::PermissionDenied));
                assert_eq!(error.message.as_deref(), Some("forbidden"));
                assert_eq!(
                    error.subcode.as_deref(),
                    Some("AUTH_RESOURCE_ACCESS_DENIED")
                );
                assert_eq!(error.trace_id.as_deref(), Some("abc123"));
            }
            other => panic!("expected PrimeError::Api, got {other:?}"),
        }
    }

    #[test]
    fn from_http_error_converts_partial_message_only_error() {
        let http_err =
            HttpError::Custom(r#"HTTP error 401: {"message":"invalid signature"}"#.to_string());

        let prime_err = PrimeError::from(http_err);

        assert!(matches!(
            prime_err,
            PrimeError::Api {
                status: 401,
                error: ApiErrorResponse {
                    code: None,
                    message: Some(ref msg),
                    subcode: None,
                    trace_id: None,
                },
            } if msg == "invalid signature"
        ));
    }

    #[test]
    fn from_http_error_falls_back_to_http_for_non_json_body() {
        let http_err = HttpError::Custom("HTTP error 502: <html>Bad Gateway</html>".to_string());
        let prime_err = PrimeError::from(http_err);

        assert!(matches!(prime_err, PrimeError::Http(HttpError::Custom(_))));
    }

    #[test]
    fn from_http_error_falls_back_to_http_for_empty_or_unrelated_json() {
        let empty = HttpError::Custom("HTTP error 500: {}".to_string());
        let unrelated = HttpError::Custom(r#"HTTP error 500: {"foo":"bar"}"#.to_string());

        assert!(matches!(
            PrimeError::from(empty),
            PrimeError::Http(HttpError::Custom(_))
        ));
        assert!(matches!(
            PrimeError::from(unrelated),
            PrimeError::Http(HttpError::Custom(_))
        ));
    }

    #[test]
    fn from_http_error_falls_back_to_http_for_non_status_custom_error() {
        let http_err = HttpError::Custom("Failed to clone request for retry".to_string());
        let prime_err = PrimeError::from(http_err);

        assert!(matches!(prime_err, PrimeError::Http(HttpError::Custom(_))));
    }

    #[test]
    fn api_error_display_includes_status_and_fields() {
        let err = PrimeError::Api {
            status: 400,
            error: ApiErrorResponse {
                code: Some(ApiErrorCode::ValidationError),
                message: Some("bad field".to_string()),
                subcode: Some("ORDER_REQUEST_INVALID".to_string()),
                trace_id: Some("trace-42".to_string()),
            },
        };

        assert_eq!(
            err.to_string(),
            "Coinbase Prime API error (HTTP 400): VALIDATION_ERROR (ORDER_REQUEST_INVALID): bad field [trace_id: trace-42]"
        );
    }
}
