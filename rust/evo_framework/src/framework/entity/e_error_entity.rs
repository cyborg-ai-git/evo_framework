use crate::{EnumErrorEntity, IEntity, IError, IEvo, ITime, TypeDefaultID, TypeTime, ID};
use std::any::Any;
use std::error::Error;
use std::fmt::{Debug, Display, Formatter};

/// Represents a bridge error with additional context information.
///
/// This error type is used for handling and propagating errors across
/// different components within the system. It provides detailed 
/// error information including:
///
/// * `id`: A unique identifier for the error instance, typically used 
///    for traceability.
/// * `time`: A timestamp denoting when the error occurred, represented 
///    as a `u64` integer.
/// * `code`: A numeric code representing the type or category of the
///    error. This is typically used for programmatic handling of
///    specific error cases.
/// * `message`: A human-readable text providing more context or details
///    about the error.
/// * `stack`: A string representation of the stack trace, which can 
///    help identify where in the execution path the error occurred.
/// * `from`: An identifier of the source component or entity that 
///    generated this error.
///
/// This struct also provides composite initialization methods 
/// enabling easy creation of new errors:
/// * `new`: Initializes an error with default values.
/// * `new_`: Custom constructor to initialize with specific values 
///    for fields like `code`, `message`, `stack`, and `from`.
/// * `error`: A detailed constructor that allows specification of
///    all fields, including `id` and `time`.
pub struct EErrorEntity {
    id: TypeDefaultID,
    time: TypeTime,
    code: u8,
    message: String,
    stack: String,
    from: Option<TypeDefaultID>,
}

impl EErrorEntity {
    /// Creates a new default instance of `EErrorEntity` with all values
    /// set to their respective defaults.
    ///
    /// Default values are:
    /// - `id`: Default value of `TypeDefaultID`.
    /// - `time`: 0.
    /// - `code`: 0.
    /// - `message`: Empty string.
    /// - `stack`: Empty string.
    /// - `from`: Default value of `TypeDefaultID`.
    pub fn new() -> Self {
        Self {
            id: TypeDefaultID::default(),
            time: 0,
            code: 0,
            message: "".to_string(),
            stack: "".to_string(),
            from: None,
        }
    }

    /// Creates a new instance with specified error details, excluding 
    /// `id` and `time`.
    ///
    /// Parameters:
    /// - `code`: Specifies the error code.
    /// - `message`: A detailed error message.
    /// - `stack`: The stack trace associated with the error.
    /// - `from`: The identifier of the originating source.
    ///
    /// Returns:
    /// A new `EErrorEntity` instance with the provided details.
    pub fn error_internal(message: String, stack: String) -> Self {
        Self {
            id: TypeDefaultID::default(),
            time: 0,
            code: EnumErrorEntity::InternalError.into(),
            message,
            stack,
            from: None,
        }
    }

    pub fn error(code: EnumErrorEntity, message: String, stack: String) -> Self {
        Self {
            id: TypeDefaultID::default(),
            time: 0,
            code: code.into(),
            message,
            stack,
            from: None,
        }
    }

    /// Creates a full instance of `EErrorEntity` initialized with all fields.
    ///
    /// Parameters:
    /// - `id`: Unique identifier for the instance.
    /// - `time`: The timestamp when the error occurred.
    /// - `code`: Specifies the error code.
    /// - `message`: A detailed error message.
    /// - `stack`: The stack trace associated with the error.
    /// - `from`: The identifier of the originating source.
    ///
    /// Returns:
    /// The fully initialized error instance.
    pub fn error_full(
        id: TypeDefaultID,
        time: TypeTime,
        code: u8,
        message: String,
        stack: String,
        from: TypeDefaultID,
    ) -> Self {
        Self {
            id,
            time,
            code,
            message,
            stack,
            from: Some(from),
        }
    }
}

impl Debug for EErrorEntity {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} (Code: {:?}, Stack: {})", self.message, self.code, self.stack)
    }
}

impl Display for EErrorEntity {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EErrorEntity")
            .field("code", &self.code)
            .field("message", &self.message)
            .field("stack", &self.stack)
            .finish()
    }
}
impl From<&str> for EErrorEntity {
    fn from(s: &str) -> Self {

        EErrorEntity::error_internal(s.to_string(), "".to_string())
    }
}
/*
impl From<Box<dyn std::error::Error>> for EErrorEntity {
    fn from(err: Box<dyn std::error::Error>) -> Self {
        EErrorEntity::error_internal( EnumErrorEntity::InternalError.into(),err.to_string(),String::new(), TypeDefaultID::default()) // Add stack trace if needed

    }
}*/

// Also implement conversion for non-boxed errors (e.g., std::io::Error)

impl std::error::Error for EErrorEntity {}
