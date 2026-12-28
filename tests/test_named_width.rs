use thiserror::Error;

#[test]
fn named_width_and_precision() {
    #[derive(Debug, Error)]
    #[error("{value:>width$.precision$}")]
    struct Error {
        value: f64,
        width: usize,
        precision: usize,
    }

    assert_eq!(
        Error {
            value: 1.25,
            width: 7,
            precision: 2,
        }
        .to_string(),
        "   1.25",
    );
}

#[test]
fn generated_name_collision() {
    #[derive(Debug, Error)]
    #[error("{message}{value:>__display_message$}")]
    struct WidthError {
        message: &'static str,
        value: usize,
        __display_message: usize,
    }

    assert_eq!(
        WidthError {
            message: "x",
            value: 3,
            __display_message: 3,
        }
        .to_string(),
        "x  3",
    );

    #[derive(Debug, Error)]
    #[error("{message:?}{value:>__field_message$.___field_message$}")]
    struct PrecisionError {
        message: &'static str,
        value: f64,
        __field_message: usize,
        ___field_message: usize,
    }

    assert_eq!(
        PrecisionError {
            message: "x",
            value: 1.25,
            __field_message: 7,
            ___field_message: 2,
        }
        .to_string(),
        "\"x\"   1.25",
    );
}
