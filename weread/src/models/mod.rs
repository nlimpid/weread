// Copyright 2026 JieShuang
//
// Licensed under the Apache License, Version 2.0 (the "License");

//! Typed request/response models for every WeRead Agent Gateway API.
//!
//! These mirror what the gateway returns, but with LLM-friendly extensions:
//! - Time durations (originally seconds) provide a `_human` rendering.
//! - Star ratings (0/20/40/60/80/100) are exposed as 1-5 stars too.
//! - Progress (0-100 int, 1 == 1%) is wrapped with a Display impl that always
//!   appends `%` so downstream code never confuses it with a fraction.

pub mod book;
pub mod discover;
pub mod notes;
pub mod readdata;
pub mod review;
pub mod search;
pub mod shelf;

pub mod common;

pub use common::*;
