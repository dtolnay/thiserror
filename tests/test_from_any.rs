use anyhow::anyhow;
use std::error::Error as _;
use std::io;
use thiserror::Error;

#[derive(Debug)]
#[allow(dead_code)]
struct NotAnError(u32);

#[derive(Error, Debug)]
#[error("string: {0}")]
struct FromString(#[from] String);

#[derive(Error, Debug)]
#[error("static str: {0}")]
struct FromStr(#[from] &'static str);

#[derive(Error, Debug)]
#[error("boxed str: {0}")]
struct FromBoxStr(#[from] Box<str>);

#[derive(Error, Debug)]
#[error("code: {0}")]
struct FromUsize(#[from] usize);

#[derive(Error, Debug)]
#[error("custom: {0:?}")]
struct FromCustom(#[from] NotAnError);

#[derive(Error, Debug)]
#[error("optional code: {0:?}")]
struct FromOptional(#[from] Option<usize>);

#[derive(Error, Debug)]
#[error("error code")]
enum FromAnyEnum {
    Code(#[from] usize),
    Text(#[from] String),
    Boxed(#[from] Box<str>),
    Io(#[from] io::Error),
}

#[derive(Error, Debug)]
#[error("wrapped anyhow")]
struct FromAnyhow(#[from] anyhow::Error);

#[test]
fn test_from_non_error_types() {
    assert_eq!(FromString::from("hello".to_owned()).to_string(), "string: hello");
    assert_eq!(FromStr::from("hello").to_string(), "static str: hello");
    assert_eq!(
        FromBoxStr::from(Box::<str>::from("hello")).to_string(),
        "boxed str: hello",
    );
    assert_eq!(FromUsize::from(7usize).to_string(), "code: 7");
    assert_eq!(
        FromCustom::from(NotAnError(9)).to_string(),
        "custom: NotAnError(9)",
    );
    assert_eq!(
        FromOptional::from(11usize).to_string(),
        "optional code: Some(11)",
    );
}

#[test]
fn test_non_error_from_has_no_source() {
    assert!(FromString::from("hello".to_owned()).source().is_none());
    assert!(FromStr::from("hello").source().is_none());
    assert!(FromBoxStr::from(Box::<str>::from("hello")).source().is_none());
    assert!(FromUsize::from(7usize).source().is_none());
    assert!(FromCustom::from(NotAnError(9)).source().is_none());
    assert!(FromOptional::from(11usize).source().is_none());
}

#[test]
fn test_error_from_still_has_source() {
    let error = FromAnyEnum::from(io::Error::other("oh no!"));
    let source = error.source().unwrap();
    assert!(source.downcast_ref::<io::Error>().is_some());

    let error = FromAnyEnum::from(7usize);
    assert!(error.source().is_none());
    assert_eq!(error.to_string(), "error code");
}

#[test]
fn test_anyhow_from_still_has_source() {
    let error = FromAnyhow::from(anyhow!("inner"));
    assert!(error.source().is_some());
}
