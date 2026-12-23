use thiserror::Error;

#[derive(Debug)]
pub struct Span {
    pub line: usize,
}

#[derive(Error, Debug)]
#[error("error at line {span.line}")]
pub struct ParseError<S> {
    span: S,
}

fn main() {
    let error = ParseError {
        span: Span { line: 1 },
    };
    let _ = error.to_string();
}
