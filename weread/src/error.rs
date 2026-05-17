// Copyright 2026 JieShuang
//
// Licensed under the Apache License, Version 2.0 (the "License");

use thiserror::Error;

pub type Result<T> = std::result::Result<T, Error>;

/// All error paths a CLI user can hit. Each variant is actionable.
#[derive(Debug, Error)]
pub enum Error {
    /// `WEREAD_APIKEY` / `WEREAD_API_KEY` not set in environment.
    #[error("WEREAD_APIKEY environment variable is not set; export WEREAD_APIKEY=wrk-... first")]
    MissingApiKey,

    /// HTTP transport failed (DNS, TCP, TLS, etc).
    #[error("transport error: {0}")]
    Transport(#[from] reqwest::Error),

    /// Body bytes failed JSON parsing.
    #[error("response is not valid JSON: {source}\nbody: {body}")]
    DecodeJson {
        source: serde_json::Error,
        body: String,
    },

    /// Gateway returned non-zero `errcode`.
    #[error("gateway error code {code} ({errlog:?}): {message}")]
    Gateway {
        code: i64,
        message: String,
        errlog: Option<String>,
    },

    /// Response shape didn't match the declared model — usually means the
    /// gateway changed; treat as a bug, not as user error.
    #[error("response shape mismatch for {api}: {source}\nbody: {body}")]
    Shape {
        api: String,
        source: serde_json::Error,
        body: String,
    },

    /// CLI-level argument error (e.g. invalid date string).
    #[error("invalid argument: {0}")]
    InvalidArg(String),
}

impl Error {
    pub fn invalid_arg(msg: impl Into<String>) -> Self {
        Self::InvalidArg(msg.into())
    }
}
