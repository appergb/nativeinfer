use std::net::SocketAddr;
use std::path::PathBuf;

use clap::{Args, Parser, Subcommand, ValueEnum};

use crate::ServiceError;

#[derive(Parser, Debug)]
#[command(name = "nativeinfer", version, about = "Local inference control plane")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    Serve(ServeArgs),
    Doctor(DoctorArgs),
}

#[derive(Args, Clone, Debug)]
pub struct ServeArgs {
    #[arg(long, default_value = "127.0.0.1:0")]
    pub bind: SocketAddr,
    #[arg(long)]
    pub data_dir: PathBuf,
}

#[derive(Args, Clone, Debug)]
pub struct DoctorArgs {
    #[arg(long, value_enum, default_value_t = OutputFormat::Json)]
    pub format: OutputFormat,
}

#[derive(ValueEnum, Clone, Copy, Debug, Eq, PartialEq)]
pub enum OutputFormat {
    Json,
}

pub fn validate_bind(address: SocketAddr) -> Result<SocketAddr, ServiceError> {
    if address.ip().is_loopback() {
        Ok(address)
    } else {
        Err(ServiceError::NonLoopbackBind)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_non_loopback_bind() {
        let address = "0.0.0.0:0".parse().expect("test address is valid");
        let error = validate_bind(address).expect_err("wildcard bind must fail closed");
        assert_eq!(error.code(), "config.non_loopback_bind");
    }

    #[test]
    fn accepts_ipv4_and_ipv6_loopback_ranges() {
        let ipv4 = "127.42.0.9:0".parse().expect("IPv4 test address is valid");
        let ipv6 = "[::1]:0".parse().expect("IPv6 test address is valid");
        assert_eq!(validate_bind(ipv4).expect("127/8 is loopback"), ipv4);
        assert_eq!(
            validate_bind(ipv6).expect("IPv6 loopback is accepted"),
            ipv6
        );
    }
}
