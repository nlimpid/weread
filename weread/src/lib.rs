// Copyright 2026 JieShuang
//
// Licensed under the Apache License, Version 2.0 (the "License");

//! `weread` library: typed client over the WeRead Agent Gateway.
//!
//! The gateway accepts `POST https://i.weread.qq.com/api/agent/gateway`
//! with body `{"api_name": "/path", "skill_version": "...", ...params}`
//! and `Authorization: Bearer <api_key>`.

pub mod cli;
pub mod client;
pub mod error;
pub mod models;
pub mod output;
pub mod telemetry;

pub use crate::client::Client;
pub use crate::error::Error;
pub use crate::error::Result;

pub const SKILL_VERSION: &str = "1.0.3";
pub const DEFAULT_GATEWAY: &str = "https://i.weread.qq.com/api/agent/gateway";
