//! A field type does not need to implement `Error` if it has an inherent
//! `as_dyn_error` method. See <https://github.com/dtolnay/thiserror/issues/452>.

use std::error::Error as StdError;
use std::fmt::{self, Display};
use std::io;
use thiserror::Error;

// Deliberately implements neither `Error` nor `Deref<Target = dyn Error>`.
#[derive(Debug)]
struct Report(io::Error);

impl Report {
    fn new() -> Self {
        Report(io::Error::other("oh no!"))
    }

    fn as_dyn_error(&self) -> &(dyn StdError + Send + Sync + 'static) {
        &self.0
    }
}

impl Display for Report {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        write!(formatter, "report: {}", self.0)
    }
}

#[test]
fn test_struct() {
    #[derive(Error, Debug)]
    #[error("outer")]
    struct Source(#[from] Report);

    #[derive(Error, Debug)]
    #[error("outer")]
    struct OptionalSource(#[source] Option<Report>);

    #[derive(Error, Debug)]
    #[error(transparent)]
    struct Transparent(Report);

    let error = Source::from(Report::new());
    assert_eq!("oh no!", error.source().unwrap().to_string());

    let error = OptionalSource(Some(Report::new()));
    assert_eq!("oh no!", error.source().unwrap().to_string());

    let error = Transparent(Report::new());
    assert_eq!("report: oh no!", error.to_string());
    assert!(error.source().is_none());
}

#[test]
fn test_enum() {
    #[derive(Error, Debug)]
    enum Error {
        #[error("outer")]
        Source(#[from] Report),
        #[error("outer")]
        OptionalSource(#[source] Option<Report>),
        #[error(transparent)]
        Transparent(Report),
    }

    let error = Error::from(Report::new());
    assert_eq!("oh no!", error.source().unwrap().to_string());

    let error = Error::OptionalSource(Some(Report::new()));
    assert_eq!("oh no!", error.source().unwrap().to_string());

    let error = Error::Transparent(Report::new());
    assert_eq!("report: oh no!", error.to_string());
    assert!(error.source().is_none());
}
