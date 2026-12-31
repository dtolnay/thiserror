use thiserror::Error;

#[derive(Error, Debug)]
#[error]
pub struct TupleWhere<T>(T)
where
    T: Copy;

#[derive(Error, Debug)]
#[error]
pub struct StructWhere<T>
where
    T: Copy,
{
    field: T,
}

#[rustfmt::skip]
#[derive(Error, Debug)]
#[error]
pub struct EmptyWhere<T>(T)
where;

fn main() {
    // No errors on the following lines. Thiserror emits Error impls despite the
    // bad attributes.
    _ = &TupleWhere(0) as &dyn std::error::Error;
    _ = &StructWhere { field: 0 } as &dyn std::error::Error;
    _ = &EmptyWhere(0) as &dyn std::error::Error;
}
