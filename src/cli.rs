use::std::path::PathBuf;
use clap::Parser;

const NAME: &str = env!("CARGO_PKG_NAME");

#[derive(Parser, Debug)]
#[command(name = NAME, version, about)]
pub(crate) struct Cli {
    /// Path to the DNS log file
    pub(crate) input_file: PathBuf,
}

#[cfg(test)]
mod tests {

    use super::*;

    use clap::error::ErrorKind;
    use std::{assert_eq, env::temp_dir};
    use std::ffi::OsString;

    #[test]
    fn valid_relative_path() {
        let cli = Cli::try_parse_from([
            "dns-log-analyzer",
            "samples/dns.log",
        ]).unwrap();

        assert_eq!(cli.input_file, PathBuf::from("samples/dns.log"));
    }

    #[test]
    fn valid_absolute_path() {
        let  dir = temp_dir().join("samples/dns.log");


        let cli = Cli::try_parse_from([
            OsString::from("dns-log-analyzer"),
            dir.as_os_str().to_os_string(),
        ]).unwrap();

        assert!(cli.input_file.is_absolute());
        assert_eq!(cli.input_file, dir.as_path());
    }

    #[test]
    fn path_containing_spaces() {
        let cli = Cli::try_parse_from([
            "dns-log-analyzer",
            "samples/dns query logs.log",
        ]).unwrap();

        assert_eq!(cli.input_file, PathBuf::from("samples/dns query logs.log"));
    }

    #[test]
    fn missing_input_argument() {
        let cli = Cli::try_parse_from([
            "dns-log-analyzer",
        ]).unwrap_err();

        assert_eq!(cli.kind(), ErrorKind::MissingRequiredArgument);
    }

    #[test]
    fn unexpected_additional_argument() {
        let cli = Cli::try_parse_from([
            "dns-log-analyzer",
            "samples/dns.log",
            "extra"
        ]).unwrap_err();

        assert_eq!(cli.kind(), ErrorKind::UnknownArgument);
    }

    #[test]
    fn unknown_flag() {
        let cli = Cli::try_parse_from([
            "dns-log-analyzer",
            "--unknown",
        ]).unwrap_err();

        assert_eq!(cli.kind(), ErrorKind::UnknownArgument);
    }

    #[test]
    fn help_flag() {
        let cli = Cli::try_parse_from([
            "dns-log-analyzer",
            "--help",
        ]).unwrap_err();

        assert_eq!(cli.kind(), ErrorKind::DisplayHelp);
    }

    #[test]
    fn version_flag() {
        let cli = Cli::try_parse_from([
            "dns-log-analyzer",
            "--version",
        ]).unwrap_err();

        assert_eq!(cli.kind(), ErrorKind::DisplayVersion);
    }

    #[test]
    fn nonexistant_file_path() {
        let cli = Cli::try_parse_from([
            "dns-log-analyzer",
            "does-not-exist.log",
        ]);

        assert!(cli.is_ok());
    }
}