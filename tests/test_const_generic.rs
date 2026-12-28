use core::fmt;
use thiserror::Error;
#[derive(Debug)]
struct Only<const N: usize>;
impl fmt::Display for Only<1> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("one")
    }
}
#[derive(Debug, Error)]
#[error("{0}")]
struct ConstError<const N: usize>(Only<N>);
#[test]
fn const_specialized_format() {
    assert_eq!(ConstError(Only::<1>).to_string(), "one");
}

#[derive(Debug, Error)]
#[error("{0}")]
#[allow(unused_braces)]
struct BracedError<const N: usize>(Only<{ N }>);
#[test]
fn const_braced_format() {
    assert_eq!(BracedError(Only::<1>).to_string(), "one");
}

impl std::error::Error for Only<1> {}

#[derive(Debug, Error)]
#[error(transparent)]
struct Transparent<const N: usize>(Only<N>);
#[test]
fn const_specialized_transparent() {
    assert_eq!(Transparent(Only::<1>).to_string(), "one");
}

#[derive(Debug, Error)]
#[error("constant message")]
struct Unformatted<const N: usize>(Only<N>);
#[test]
fn const_unused_no_display_bound() {
    assert_eq!(Unformatted(Only::<2>).to_string(), "constant message");
}

#[derive(Debug, Error)]
enum ConstEnum<const N: usize> {
    #[error("{0}")]
    Variant(Only<N>),
}
#[test]
fn const_enum_format() {
    assert_eq!(ConstEnum::Variant(Only::<1>).to_string(), "one");
}
