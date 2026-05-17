// Copyright 2026 JieShuang
//
// Licensed under the Apache License, Version 2.0 (the "License");

//! Output formatting for the CLI. Defaults to JSON (LLM-friendly) but supports
//! pretty/text rendering for human use.

use serde::Serialize;

use crate::Result;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum Format {
    /// Compact JSON, one line. Default — easy for LLMs to read and parse.
    #[default]
    Json,
    /// Pretty-printed JSON.
    Pretty,
}

pub fn emit<T: Serialize>(format: Format, value: &T) -> Result<()> {
    let s = match format {
        Format::Json => serde_json::to_string(value),
        Format::Pretty => serde_json::to_string_pretty(value),
    }
    .map_err(|e| crate::Error::DecodeJson {
        source: e,
        body: String::new(),
    })?;
    println!("{s}");
    Ok(())
}
