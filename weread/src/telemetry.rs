// Copyright 2026 JieShuang
//
// Licensed under the Apache License, Version 2.0 (the "License");

//! Logging + tracing init. Uses [`logforth`] (compatible with `log` macros)
//! and [`fastrace`] for spans.

use fastrace::collector::ConsoleReporter;
use std::sync::OnceLock;

static INIT: OnceLock<()> = OnceLock::new();

/// Initialize logging and tracing. Idempotent; safe to call multiple times.
///
/// `verbose=true` enables debug-level logs. Default is `info`.
pub fn init(verbose: bool) {
    INIT.get_or_init(|| {
        let level = if verbose {
            log::LevelFilter::Debug
        } else {
            log::LevelFilter::Info
        };
        logforth::stderr().apply();
        log::set_max_level(level);

        // fastrace reporter: stderr console.
        fastrace::set_reporter(ConsoleReporter, fastrace::collector::Config::default());
    });
}

/// Flush pending spans / logs (call before process exit).
pub fn shutdown() {
    fastrace::flush();
}
