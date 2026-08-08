#![forbid(unsafe_code)]

use std::io::Write as _;
use std::process::ExitCode;

use clap::{Parser, error::ErrorKind};
use nativeinfer_service::{Cli, ErrorEnvelope, ServiceError, run};

#[tokio::main]
async fn main() -> ExitCode {
    let _ = tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_ansi(false)
        .without_time()
        .try_init();

    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(error)
            if matches!(
                error.kind(),
                ErrorKind::DisplayHelp | ErrorKind::DisplayVersion
            ) =>
        {
            let _ = error.print();
            return ExitCode::SUCCESS;
        }
        Err(_) => return exit_with_error(&ServiceError::InvalidArguments),
    };

    match run(cli).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => exit_with_error(&error),
    }
}

fn exit_with_error(error: &ServiceError) -> ExitCode {
    let stderr = std::io::stderr();
    let mut stderr = stderr.lock();
    if serde_json::to_writer(&mut stderr, &ErrorEnvelope::from(error)).is_err()
        || stderr.write_all(b"\n").is_err()
        || stderr.flush().is_err()
    {
        let _ = stderr.write_all(b"{\"code\":\"service.diagnostic_write_failed\",\"message\":\"diagnostic output could not be written\"}\n");
        let _ = stderr.flush();
    }
    ExitCode::from(2)
}
