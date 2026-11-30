use core::error::Error;
use core::ops::Deref;
use core::panic::UnwindSafe;

#[doc(hidden)]
pub trait AsDynError<'a>: Sealed {
    fn as_dyn_error(&self) -> &(dyn Error + 'a);
}

impl<'a, T: Error + 'a> AsDynError<'a> for T {
    #[inline]
    fn as_dyn_error(&self) -> &(dyn Error + 'a) {
        self
    }
}

impl<'a> AsDynError<'a> for dyn Error + 'a {
    #[inline]
    fn as_dyn_error(&self) -> &(dyn Error + 'a) {
        self
    }
}

impl<'a> AsDynError<'a> for dyn Error + Send + 'a {
    #[inline]
    fn as_dyn_error(&self) -> &(dyn Error + 'a) {
        self
    }
}

impl<'a> AsDynError<'a> for dyn Error + Send + Sync + 'a {
    #[inline]
    fn as_dyn_error(&self) -> &(dyn Error + 'a) {
        self
    }
}

impl<'a> AsDynError<'a> for dyn Error + Send + Sync + UnwindSafe + 'a {
    #[inline]
    fn as_dyn_error(&self) -> &(dyn Error + 'a) {
        self
    }
}

#[doc(hidden)]
pub trait Sealed {}
impl<T: Error> Sealed for T {}
impl Sealed for dyn Error + '_ {}
impl Sealed for dyn Error + Send + '_ {}
impl Sealed for dyn Error + Send + Sync + '_ {}
impl Sealed for dyn Error + Send + Sync + UnwindSafe + '_ {}

// Used by the `#[from]` expansion. Unlike `AsDynError`, this does not require
// the field type to implement `Error`: a `#[from]` field may hold any type, and
// only fields whose type is an error contribute a source. Inherent methods take
// priority over methods found through `Deref`, which gives us this conditional
// behavior on stable Rust. The deref layer is needed for error types such as
// `anyhow::Error` which expose an `Error` through `Deref` rather than
// implementing `Error` themselves.
#[doc(hidden)]
pub struct Source<'a, T: ?Sized> {
    deref: SourceDeref<'a, T>,
}

#[doc(hidden)]
pub struct SourceDeref<'a, T: ?Sized> {
    fallback: SourceFallback<'a, T>,
}

#[doc(hidden)]
pub struct SourceFallback<'a, T: ?Sized> {
    value: &'a T,
}

impl<'a, T: ?Sized> Source<'a, T> {
    #[inline]
    pub fn new(value: &'a T) -> Self {
        Source {
            deref: SourceDeref {
                fallback: SourceFallback { value },
            },
        }
    }
}

impl<'a, T> Source<'a, T>
where
    T: Error,
{
    #[inline]
    pub fn as_source(&self) -> Option<&'a (dyn Error + 'static)>
    where
        T: 'static,
    {
        Some(self.deref.fallback.value)
    }
}

impl<'a, T> SourceDeref<'a, T>
where
    T: Deref + ?Sized,
    T::Target: TargetSource,
{
    #[inline]
    pub fn as_source(&self) -> Option<&'a (dyn Error + 'static)> {
        let value: &'a T = self.fallback.value;
        value.target_source()
    }
}

impl<'a, T: ?Sized> SourceFallback<'a, T> {
    #[inline]
    pub fn as_source(&self) -> Option<&'a (dyn Error + 'static)> {
        None
    }
}

impl<'a, T: ?Sized> Deref for Source<'a, T> {
    type Target = SourceDeref<'a, T>;

    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.deref
    }
}

impl<'a, T: ?Sized> Deref for SourceDeref<'a, T> {
    type Target = SourceFallback<'a, T>;

    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.fallback
    }
}

#[doc(hidden)]
pub trait TargetSource {
    fn target_source(&self) -> Option<&(dyn Error + 'static)>;
}

impl<T: Error + 'static> TargetSource for T {
    #[inline]
    fn target_source(&self) -> Option<&(dyn Error + 'static)> {
        Some(self)
    }
}

impl TargetSource for dyn Error + 'static {
    #[inline]
    fn target_source(&self) -> Option<&(dyn Error + 'static)> {
        Some(self)
    }
}

impl TargetSource for dyn Error + Send + 'static {
    #[inline]
    fn target_source(&self) -> Option<&(dyn Error + 'static)> {
        Some(self)
    }
}

impl TargetSource for dyn Error + Send + Sync + 'static {
    #[inline]
    fn target_source(&self) -> Option<&(dyn Error + 'static)> {
        Some(self)
    }
}

impl TargetSource for dyn Error + Send + Sync + UnwindSafe + 'static {
    #[inline]
    fn target_source(&self) -> Option<&(dyn Error + 'static)> {
        Some(self)
    }
}
