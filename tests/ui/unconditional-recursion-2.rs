use thiserror::Error;

#[derive(Error, Debug)]
#[error("{}", self)]
pub struct ErrorPositional;

#[derive(Error, Debug)]
#[error("{}", self,)]
pub struct ErrorTrailingComma;

#[derive(Error, Debug)]
#[error("{} {}", x, self)]
pub struct ErrorSecondPositional {
    x: i32,
}

#[derive(Error, Debug)]
#[error("{0} {1}", x, self)]
pub struct ErrorExplicitPositional {
    x: i32,
}

#[derive(Error, Debug)]
#[error("{:>10}", self)]
pub struct ErrorFormatSpec;

#[derive(Error, Debug)]
#[error("{msg}", msg = self)]
pub struct ErrorNamedArg;

#[derive(Error, Debug)]
#[error("{}", &self)]
pub struct ErrorRefSelf;

// Non-recursive: Debug does not recurse through Display.
#[derive(Error, Debug)]
#[error("{:?} {}", self, x)]
pub struct ErrorDebugNotRecursive {
    x: i32,
}

fn main() {
    __FAIL__;
}
