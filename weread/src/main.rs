// Copyright 2026 JieShuang
//
// Licensed under the Apache License, Version 2.0 (the "License");

use clap::Parser;

use weread::cli::Cli;
use weread::cli::run;

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let cli = Cli::parse();
    weread::telemetry::init(cli.verbose);
    let result = run(cli).await;
    weread::telemetry::shutdown();
    if let Err(e) = result {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}
