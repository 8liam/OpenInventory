//! What the command line asks for.

#[cfg(feature = "fixture")]
pub(crate) mod fixture;

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Command {
    Serve,
    /// Asks the server running with the same settings whether it is well.
    Healthcheck,
    #[cfg(feature = "fixture")]
    Fixture(fixture::FixtureOptions),
}

const HEALTHCHECK: &str = "healthcheck";

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[error("unknown argument {0}. Usage: openinventory [healthcheck]")]
pub(crate) struct UsageError(String);

/// The command this process was started with.
pub(crate) fn from_env() -> Result<Command, UsageError> {
    let command = parse(std::env::args().skip(1))?;
    #[cfg(feature = "fixture")]
    if command == Command::Serve
        && let Some(options) = fixture::from_env()
    {
        return Ok(Command::Fixture(options));
    }
    Ok(command)
}

fn parse(arguments: impl IntoIterator<Item = String>) -> Result<Command, UsageError> {
    let arguments: Vec<String> = arguments.into_iter().collect();
    #[cfg(feature = "fixture")]
    if let Some(options) = fixture::parse(&arguments) {
        return Ok(Command::Fixture(options));
    }
    let (command, rest) = match arguments.split_first() {
        Some((first, rest)) if first == HEALTHCHECK => (Command::Healthcheck, rest),
        _ => (Command::Serve, &arguments[..]),
    };
    rest.first()
        .map_or(Ok(command), |unknown| Err(UsageError(unknown.clone())))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(line: &str) -> Result<Command, UsageError> {
        parse(line.split_whitespace().map(str::to_owned))
    }

    #[test]
    fn a_bare_call_serves_and_anything_unknown_is_refused() {
        assert_eq!(parsed(""), Ok(Command::Serve));
        assert_eq!(parsed("healthcheck"), Ok(Command::Healthcheck));
        assert_eq!(parsed("--help"), Err(UsageError("--help".to_owned())));
        assert_eq!(
            parsed("healthcheck now").unwrap_err().to_string(),
            "unknown argument now. Usage: openinventory [healthcheck]"
        );
    }

    #[cfg(feature = "fixture")]
    #[test]
    fn a_fixture_run_names_its_folder_and_scenario() {
        assert_eq!(
            parsed("--fixture fixtures/parity --scenario empty"),
            Ok(Command::Fixture(fixture::FixtureOptions {
                directory: "fixtures/parity".into(),
                scenario: Some("empty".to_owned()),
            }))
        );
        assert!(parsed("--fixture").is_err());
        assert!(parsed("--fixture a --scenari empty").is_err());
    }
}
