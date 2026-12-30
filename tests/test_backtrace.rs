#![cfg(feature = "std")]
#![cfg_attr(thiserror_nightly_testing, feature(error_generic_member_access))]

use thiserror::Error;

#[derive(Error, Debug)]
#[error("...")]
pub struct Inner;

#[cfg(thiserror_nightly_testing)]
#[derive(Error, Debug)]
#[error("...")]
pub struct InnerBacktrace {
    backtrace: std::backtrace::Backtrace,
}

#[cfg(thiserror_nightly_testing)]
pub mod structs {
    use super::{Inner, InnerBacktrace};
    use std::backtrace::Backtrace;
    use std::error::{self, Error};
    use std::sync::Arc;
    use thiserror::Error;

    mod not_backtrace {
        #[derive(Debug)]
        pub struct Backtrace;
    }

    #[derive(Error, Debug)]
    #[error("...")]
    pub struct PlainBacktrace {
        backtrace: Backtrace,
    }

    #[derive(Error, Debug)]
    #[error("...")]
    pub struct ExplicitBacktrace {
        #[backtrace]
        backtrace: Backtrace,
    }

    #[derive(Error, Debug)]
    #[error("...")]
    pub struct NotBacktrace {
        backtrace: crate::structs::not_backtrace::r#Backtrace,
    }

    #[derive(Error, Debug)]
    #[error("...")]
    pub struct OptBacktrace {
        #[backtrace]
        backtrace: Option<Backtrace>,
    }

    #[derive(Error, Debug)]
    #[error("...")]
    pub struct ArcBacktrace {
        #[backtrace]
        backtrace: Arc<Backtrace>,
    }

    #[derive(Error, Debug)]
    #[error("...")]
    pub struct BacktraceFrom {
        #[from]
        source: Inner,
        #[backtrace]
        backtrace: Backtrace,
    }

    #[derive(Error, Debug)]
    #[error("...")]
    pub struct CombinedBacktraceFrom {
        #[from]
        #[backtrace]
        source: InnerBacktrace,
    }

    #[derive(Error, Debug)]
    #[error("...")]
    pub struct OptBacktraceFrom {
        #[from]
        source: Inner,
        #[backtrace]
        backtrace: Option<Backtrace>,
    }

    #[derive(Error, Debug)]
    #[error("...")]
    pub struct ArcBacktraceFrom {
        #[from]
        source: Inner,
        #[backtrace]
        backtrace: Arc<Backtrace>,
    }

    #[derive(Error, Debug)]
    #[error("...")]
    pub struct AnyhowBacktrace {
        #[backtrace]
        source: anyhow::Error,
    }

    #[derive(Error, Debug)]
    #[error("...")]
    pub struct BoxDynErrorBacktrace {
        #[backtrace]
        source: Box<dyn Error>,
    }

    #[test]
    fn test_backtrace() {
        let error = PlainBacktrace {
            backtrace: Backtrace::capture(),
        };
        assert!(error::request_ref::<Backtrace>(&error).is_some());

        let error = ExplicitBacktrace {
            backtrace: Backtrace::capture(),
        };
        assert!(error::request_ref::<Backtrace>(&error).is_some());

        let error = OptBacktrace {
            backtrace: Some(Backtrace::capture()),
        };
        assert!(error::request_ref::<Backtrace>(&error).is_some());

        let error = ArcBacktrace {
            backtrace: Arc::new(Backtrace::capture()),
        };
        assert!(error::request_ref::<Backtrace>(&error).is_some());

        let error = BacktraceFrom::from(Inner);
        assert!(error::request_ref::<Backtrace>(&error).is_some());

        let error = CombinedBacktraceFrom::from(InnerBacktrace {
            backtrace: Backtrace::capture(),
        });
        assert!(error::request_ref::<Backtrace>(&error).is_some());

        let error = OptBacktraceFrom::from(Inner);
        assert!(error::request_ref::<Backtrace>(&error).is_some());

        let error = ArcBacktraceFrom::from(Inner);
        assert!(error::request_ref::<Backtrace>(&error).is_some());

        let error = AnyhowBacktrace {
            source: anyhow::Error::msg("..."),
        };
        assert!(error::request_ref::<Backtrace>(&error).is_some());

        let error = BoxDynErrorBacktrace {
            source: Box::new(PlainBacktrace {
                backtrace: Backtrace::capture(),
            }),
        };
        assert!(error::request_ref::<Backtrace>(&error).is_some());
    }
}

#[cfg(thiserror_nightly_testing)]
pub mod enums {
    use super::{Inner, InnerBacktrace};
    use std::backtrace::Backtrace;
    use std::error;
    use std::sync::Arc;
    use thiserror::Error;

    #[derive(Error, Debug)]
    pub enum PlainBacktrace {
        #[error("...")]
        Test { backtrace: Backtrace },
    }

    #[derive(Error, Debug)]
    pub enum ExplicitBacktrace {
        #[error("...")]
        Test {
            #[backtrace]
            backtrace: Backtrace,
        },
    }

    #[derive(Error, Debug)]
    pub enum OptBacktrace {
        #[error("...")]
        Test {
            #[backtrace]
            backtrace: Option<Backtrace>,
        },
    }

    #[derive(Error, Debug)]
    pub enum ArcBacktrace {
        #[error("...")]
        Test {
            #[backtrace]
            backtrace: Arc<Backtrace>,
        },
    }

    #[derive(Error, Debug)]
    pub enum BacktraceFrom {
        #[error("...")]
        Test {
            #[from]
            source: Inner,
            #[backtrace]
            backtrace: Backtrace,
        },
    }

    #[derive(Error, Debug)]
    pub enum CombinedBacktraceFrom {
        #[error("...")]
        Test {
            #[from]
            #[backtrace]
            source: InnerBacktrace,
        },
    }

    #[derive(Error, Debug)]
    pub enum OptBacktraceFrom {
        #[error("...")]
        Test {
            #[from]
            source: Inner,
            #[backtrace]
            backtrace: Option<Backtrace>,
        },
    }

    #[derive(Error, Debug)]
    pub enum ArcBacktraceFrom {
        #[error("...")]
        Test {
            #[from]
            source: Inner,
            #[backtrace]
            backtrace: Arc<Backtrace>,
        },
    }

    #[test]
    fn test_backtrace() {
        let error = PlainBacktrace::Test {
            backtrace: Backtrace::capture(),
        };
        assert!(error::request_ref::<Backtrace>(&error).is_some());

        let error = ExplicitBacktrace::Test {
            backtrace: Backtrace::capture(),
        };
        assert!(error::request_ref::<Backtrace>(&error).is_some());

        let error = OptBacktrace::Test {
            backtrace: Some(Backtrace::capture()),
        };
        assert!(error::request_ref::<Backtrace>(&error).is_some());

        let error = ArcBacktrace::Test {
            backtrace: Arc::new(Backtrace::capture()),
        };
        assert!(error::request_ref::<Backtrace>(&error).is_some());

        let error = BacktraceFrom::from(Inner);
        assert!(error::request_ref::<Backtrace>(&error).is_some());

        let error = CombinedBacktraceFrom::from(InnerBacktrace {
            backtrace: Backtrace::capture(),
        });
        assert!(error::request_ref::<Backtrace>(&error).is_some());

        let error = OptBacktraceFrom::from(Inner);
        assert!(error::request_ref::<Backtrace>(&error).is_some());

        let error = ArcBacktraceFrom::from(Inner);
        assert!(error::request_ref::<Backtrace>(&error).is_some());
    }
}

#[test]
#[cfg_attr(
    not(thiserror_nightly_testing),
    ignore = "requires `--cfg=thiserror_nightly_testing`"
)]
fn test_backtrace() {}

#[cfg(thiserror_nightly_testing)]
mod source_provide {
    use std::backtrace::Backtrace;
    use std::cell::Cell;
    use std::error::{self, Error, Request};
    use std::fmt::{self, Display};
    use thiserror::Error;

    #[derive(Debug)]
    struct Source {
        value: u32,
        provide_calls: Cell<usize>,
    }

    impl Source {
        fn new(value: u32) -> Self {
            Source {
                value,
                provide_calls: Cell::new(0),
            }
        }
    }

    impl Display for Source {
        fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
            formatter.write_str("source")
        }
    }

    impl Error for Source {
        fn provide<'a>(&'a self, request: &mut Request<'a>) {
            self.provide_calls.set(self.provide_calls.get() + 1);
            request.provide_ref::<u32>(&self.value);
        }
    }

    #[derive(Error, Debug)]
    #[error("...")]
    struct StructImplicitBacktrace {
        source: Source,
        backtrace: Backtrace,
    }

    #[derive(Error, Debug)]
    #[error("...")]
    struct StructExplicitBacktrace {
        source: Source,
        #[backtrace]
        backtrace: Backtrace,
    }

    #[derive(Error, Debug)]
    #[error("...")]
    struct StructExplicitSourceBacktrace {
        #[source]
        err: Source,
        #[backtrace]
        backtrace: Backtrace,
    }

    #[derive(Error, Debug)]
    #[error("...")]
    struct StructFromSeparateBacktrace {
        #[from]
        source: Source,
        #[backtrace]
        backtrace: Backtrace,
    }

    #[derive(Error, Debug)]
    #[error("...")]
    struct StructTupleFromSeparateBacktrace(#[from] Source, #[backtrace] Backtrace);

    #[derive(Error, Debug)]
    #[error("...")]
    struct StructFromSameBacktrace {
        #[from]
        #[backtrace]
        source: Source,
    }

    #[derive(Error, Debug)]
    #[error("...")]
    struct StructOptSourceOptBacktrace {
        #[source]
        source: Option<Source>,
        #[backtrace]
        backtrace: Option<Backtrace>,
    }

    #[derive(Error, Debug)]
    enum EnumProvide {
        #[error("...")]
        ImplicitBacktrace {
            source: Source,
            backtrace: Backtrace,
        },
        #[error("...")]
        ExplicitBacktrace {
            source: Source,
            #[backtrace]
            backtrace: Backtrace,
        },
        #[error("...")]
        ExplicitSourceBacktrace {
            #[source]
            err: Source,
            #[backtrace]
            backtrace: Backtrace,
        },
        #[error("...")]
        FromSeparateBacktrace {
            #[from]
            source: Source,
            #[backtrace]
            backtrace: Backtrace,
        },
        #[error("...")]
        TupleSeparateBacktrace(#[source] Source, #[backtrace] Backtrace),
        #[error("...")]
        SameFieldBacktrace {
            #[backtrace]
            source: Source,
        },
        #[error("...")]
        OptSourceOptBacktrace {
            #[source]
            source: Option<Source>,
            #[backtrace]
            backtrace: Option<Backtrace>,
        },
        #[error("...")]
        BacktraceOnly {
            #[backtrace]
            backtrace: Backtrace,
        },
        #[error("...")]
        SourceOnly { source: Source },
    }

    mod custom {
        use std::error::{Error, Request};
        use std::fmt::{self, Display};

        #[derive(Debug)]
        pub struct Backtrace(pub u32);

        impl Display for Backtrace {
            fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("custom backtrace")
            }
        }

        impl Error for Backtrace {
            fn provide<'a>(&'a self, request: &mut Request<'a>) {
                request.provide_ref::<u32>(&self.0);
            }
        }
    }

    #[derive(Error, Debug)]
    #[error("...")]
    struct StructSourceNamedBacktrace {
        source: custom::Backtrace,
    }

    #[derive(Error, Debug)]
    enum EnumSourceNamedBacktrace {
        #[error("...")]
        Variant { source: custom::Backtrace },
    }

    #[derive(Error, Debug)]
    enum EnumFromSameBacktrace {
        #[error("...")]
        Variant {
            #[from]
            #[backtrace]
            source: Source,
        },
    }

    #[derive(Error, Debug)]
    enum EnumTupleFromSeparateBacktrace {
        #[error("...")]
        Variant(#[from] Source, #[backtrace] Backtrace),
    }

    #[test]
    fn test_struct_provide() {
        let error = StructImplicitBacktrace {
            source: Source::new(7),
            backtrace: Backtrace::capture(),
        };
        assert_eq!(error::request_ref::<u32>(&error), Some(&7));
        assert_eq!(error.source.provide_calls.get(), 1);
        assert!(error::request_ref::<Backtrace>(&error).is_some());

        let error = StructExplicitBacktrace {
            source: Source::new(7),
            backtrace: Backtrace::capture(),
        };
        assert_eq!(error::request_ref::<u32>(&error), Some(&7));
        assert_eq!(error.source.provide_calls.get(), 1);
        assert!(error::request_ref::<Backtrace>(&error).is_some());

        let error = StructExplicitSourceBacktrace {
            err: Source::new(7),
            backtrace: Backtrace::capture(),
        };
        assert_eq!(error::request_ref::<u32>(&error), Some(&7));
        assert_eq!(error.err.provide_calls.get(), 1);
        assert!(error::request_ref::<Backtrace>(&error).is_some());

        let error = StructFromSeparateBacktrace::from(Source::new(7));
        assert_eq!(error::request_ref::<u32>(&error), Some(&7));
        assert_eq!(error.source.provide_calls.get(), 1);
        assert!(error::request_ref::<Backtrace>(&error).is_some());

        let error = StructTupleFromSeparateBacktrace::from(Source::new(7));
        assert_eq!(error::request_ref::<u32>(&error), Some(&7));
        assert_eq!(error.0.provide_calls.get(), 1);
        assert!(error::request_ref::<Backtrace>(&error).is_some());

        let error = StructFromSameBacktrace::from(Source::new(7));
        assert_eq!(error::request_ref::<u32>(&error), Some(&7));
        assert_eq!(error.source.provide_calls.get(), 1);
        assert!(error::request_ref::<Backtrace>(&error).is_none());

        let error = StructOptSourceOptBacktrace {
            source: Some(Source::new(7)),
            backtrace: None,
        };
        assert_eq!(error::request_ref::<u32>(&error), Some(&7));
        assert!(error::request_ref::<Backtrace>(&error).is_none());

        let error = StructOptSourceOptBacktrace {
            source: None,
            backtrace: Some(Backtrace::capture()),
        };
        assert_eq!(error::request_ref::<u32>(&error), None);
        assert!(error::request_ref::<Backtrace>(&error).is_some());

        let error = StructSourceNamedBacktrace {
            source: custom::Backtrace(7),
        };
        assert_eq!(error::request_ref::<u32>(&error), Some(&7));
        assert!(error::request_ref::<Backtrace>(&error).is_none());
    }

    #[test]
    fn test_enum_provide() {
        let error = EnumProvide::ImplicitBacktrace {
            source: Source::new(7),
            backtrace: Backtrace::capture(),
        };
        assert_eq!(error::request_ref::<u32>(&error), Some(&7));
        assert!(error::request_ref::<Backtrace>(&error).is_some());

        let error = EnumProvide::ExplicitBacktrace {
            source: Source::new(7),
            backtrace: Backtrace::capture(),
        };
        assert_eq!(error::request_ref::<u32>(&error), Some(&7));
        assert!(error::request_ref::<Backtrace>(&error).is_some());

        let error = EnumProvide::ExplicitSourceBacktrace {
            err: Source::new(7),
            backtrace: Backtrace::capture(),
        };
        assert_eq!(error::request_ref::<u32>(&error), Some(&7));
        assert!(error::request_ref::<Backtrace>(&error).is_some());

        let error = EnumProvide::from(Source::new(7));
        assert_eq!(error::request_ref::<u32>(&error), Some(&7));
        assert!(error::request_ref::<Backtrace>(&error).is_some());

        let error = EnumProvide::TupleSeparateBacktrace(Source::new(7), Backtrace::capture());
        assert_eq!(error::request_ref::<u32>(&error), Some(&7));
        assert!(error::request_ref::<Backtrace>(&error).is_some());

        let error = EnumTupleFromSeparateBacktrace::from(Source::new(7));
        assert_eq!(error::request_ref::<u32>(&error), Some(&7));
        assert!(error::request_ref::<Backtrace>(&error).is_some());

        let error = EnumProvide::SameFieldBacktrace {
            source: Source::new(7),
        };
        assert_eq!(error::request_ref::<u32>(&error), Some(&7));
        assert!(error::request_ref::<Backtrace>(&error).is_none());
        if let EnumProvide::SameFieldBacktrace { source } = &error {
            assert_eq!(source.provide_calls.get(), 2);
        }

        let error = EnumFromSameBacktrace::from(Source::new(7));
        assert_eq!(error::request_ref::<u32>(&error), Some(&7));
        assert!(error::request_ref::<Backtrace>(&error).is_none());
        let EnumFromSameBacktrace::Variant { source } = &error;
        assert_eq!(source.provide_calls.get(), 2);

        let error = EnumProvide::OptSourceOptBacktrace {
            source: Some(Source::new(7)),
            backtrace: None,
        };
        assert_eq!(error::request_ref::<u32>(&error), Some(&7));
        assert!(error::request_ref::<Backtrace>(&error).is_none());

        let error = EnumProvide::OptSourceOptBacktrace {
            source: None,
            backtrace: Some(Backtrace::capture()),
        };
        assert_eq!(error::request_ref::<u32>(&error), None);
        assert!(error::request_ref::<Backtrace>(&error).is_some());

        let error = EnumProvide::BacktraceOnly {
            backtrace: Backtrace::capture(),
        };
        assert_eq!(error::request_ref::<u32>(&error), None);
        assert!(error::request_ref::<Backtrace>(&error).is_some());

        let error = EnumProvide::SourceOnly {
            source: Source::new(7),
        };
        assert_eq!(error::request_ref::<u32>(&error), None);
        assert!(error::request_ref::<Backtrace>(&error).is_none());

        let error = EnumSourceNamedBacktrace::Variant {
            source: custom::Backtrace(7),
        };
        assert_eq!(error::request_ref::<u32>(&error), Some(&7));
        assert!(error::request_ref::<Backtrace>(&error).is_none());
    }
}
