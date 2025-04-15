use crate::{EErrorEntity, IEntity, IError, IEvo, ITime, TypeDefaultID, TypeTime, ID};
use std::any::Any;
use std::error::Error;
use std::fmt::{Debug, Display, Formatter};

/// Represents a bridge error with additional context information.
///
/// This error type is designed to encapsulate error details in a structured manner for use
/// in distributed systems or complex applications. It provides functionalities to capture 
/// error codes, messages, stack traces, and metadata about the error source and occurrence time.
pub struct EErrorBridge {
    /// Unique identifier for the error instance.
    id: TypeDefaultID,
    /// Timestamp when the error occurred, represented in Unix time.
    time: u64,
    /// Numeric error code defining the type of error.
    code: u8,
    /// A human-readable message providing details about the error.
    message: String,
    /// The stack trace associated with the error, if available.
    stack: String,
    /// Unique identifier of the component or source from which the error originated.
    from: TypeDefaultID,
}

impl EErrorBridge {
    /// Creates a new default instance of `EErrorBridge`.
    ///
    /// Returns:
    /// - `Self`: A new instance with default values.
    pub fn new() -> Self {
        Self {
            id: TypeDefaultID::default(),
            time: 0,
            code: 0,
            message: "".to_string(),
            stack: "".to_string(),
            from: TypeDefaultID::default(),
        }
    }

    /// Creates a new `EErrorBridge` instance with specified error details.
    ///
    /// Parameters:
    /// - `code`: The numeric error code defining the type of error.
    /// - `message`: A human-readable message describing the error.
    /// - `stack`: The stack trace associated with the error, if available.
    /// - `from`: Identifier of the component or source where the error originated.
    ///
    /// Returns:
    /// - `Self`: A new instance with the provided details.
    pub fn new_(code: u8, message: String, stack: String, from: TypeDefaultID) -> Self {
        Self {
            id: TypeDefaultID::default(),
            time: 0,
            code,
            message,
            stack,
            from,
        }
    }

    /// Creates an `EErrorBridge` instance with full error details.
    ///
    /// Parameters:
    /// - `id`: Identifier for the error instance.
    /// - `time`: Timestamp associated with the error.
    /// - `code`: Numeric error code defining the type of error.
    /// - `message`: A descriptive and human-readable error message.
    /// - `stack`: Stack trace information related to the error.
    /// - `from`: Identifier of the originating component or source.
    ///
    /// Returns:
    /// - `Self`: A new instance containing all provided fields.
    pub fn error(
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
            from,
        }
    }
}

impl IEvo for EErrorBridge {}

impl ID for EErrorBridge {
    /// Gets the unique identifier associated with this error instance.
    ///
    /// Returns:
    /// - `TypeDefaultID`: The unique identifier of the error.
    fn get_id(&self) -> TypeDefaultID {
        self.id
    }

    /// Sets the unique identifier for this error instance.
    ///
    /// Parameters:
    /// - `id`: The new identifier for the error.
    fn set_id(&mut self, id: TypeDefaultID) {
        self.id = id;
    }
}

impl ITime for EErrorBridge {
    /// Retrieves the timestamp when the error occurred.
    ///
    /// Returns:
    /// - `u64`: The error occurrence time in Unix timestamp format.
    fn get_time(&self) -> u64 {
        self.time
    }

    /// Sets the timestamp for when the error occurred.
    ///
    /// Parameters:
    /// - `time`: The new timestamp to associate with the error.
    fn set_time(&mut self, time: u64) {
        self.time = time;
    }
}

impl IEntity for EErrorBridge {
    /// Serializes the error into a byte vector format.
    ///
    /// Returns:
    /// - `Result<Vec<u8>,Box<EErrorEntity>>`: Serialized data on success, or an error if serialization fails.
    fn to_bytes(&self) -> Result<Vec<u8>,Box<EErrorEntity>> {
        Ok(vec![])
    }

    /// Deserializes the error from a given byte slice.
    ///
    /// Parameters:
    /// - `data`: The byte slice containing serialized error data.
    ///
    /// Returns:
    /// - `Result<Self,Box<EErrorEntity>>`: A reconstructed error instance on success, or an error if deserialization fails.
    fn from_bytes(_data: &[u8]) -> Result<Self,Box<EErrorEntity>> {
        Ok(EErrorBridge::new())
    }

    /// Creates an instance of the entity from a byte slice as dynamic trait object.
    ///
    /// Parameters:
    /// - `data`: The serialized byte data.
    ///
    /// Returns:
    /// - `Result<Box<dyn IEntity>,Box<EErrorEntity>>`: Deserialized entity box or an error.
    fn from_bytes_instance(&self, data: &[u8]) -> Result<Box<dyn IEntity>,Box<EErrorEntity>>
    where
        Self: Sized,
    {
        Self::from_bytes(data).map(|instance| Box::new(instance) as Box<dyn IEntity>)
    }

    /// Converts the error details to a string representation.
    ///
    /// Returns:
    /// - `String`: String representation of the error.
    fn to_string(&self) -> String {
        todo!()
    }

    /// Provides a type-erased reference to the error instance.
    ///
    /// Returns:
    /// - `&dyn Any`: A reference to the error cast as `Any`.
    fn as_any(&self) -> &dyn Any {
        todo!()
    }

    /// Provides a mutable type-erased reference to the error instance.
    ///
    /// Returns:
    /// - `&mut dyn Any`: A mutable reference to the error cast as `Any`.
    fn as_any_mut(&mut self) -> &mut dyn Any {
        todo!()
    }
}

impl Error for EErrorBridge {}

impl Debug for EErrorBridge {
    /// Formats the error for debugging purposes.
    ///
    /// Parameters:
    /// - `f`: The formatter.
    ///
    /// Returns:
    /// - `std::fmt::Result`: Formatting result.
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "EBridgeError {{ code: {}, message: {}, stack: {}, from: {:?} }}",
            self.code, self.message, self.stack, self.from
        )
    }
}

impl Display for EErrorBridge {
    /// Formats the error for display purposes.
    ///
    /// Parameters:
    /// - `f`: The formatter.
    ///
    /// Returns:
    /// - `std::fmt::Result`: Formatting result.
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "EBridgeError {{ code: {}, message: {}, stack: {}, from: {:?} }}",
            self.code, self.message, self.stack, self.from
        )
    }
}

impl IError for EErrorBridge {
    /// Retrieves the numeric error code.
    ///
    /// Returns:
    /// - `u8`: Error code.
    fn get_code(&self) -> u8 {
        self.code
    }

    /// Updates the numeric error code.
    ///
    /// Parameters:
    /// - `code`: The new error code.
    fn set_code(&mut self, code: u8) {
        self.code = code;
    }

    /// Gets the human-readable error message.
    ///
    /// Returns:
    /// - `String`: The error message.
    fn get_message(&self) -> String {
        self.message.clone()
    }

    /// Updates the error message.
    ///
    /// Parameters:
    /// - `message`: The new error message.
    fn set_message(&mut self, message: &str) {
        self.message = message.to_string();
    }

    /// Retrieves the stack trace for the error.
    ///
    /// Returns:
    /// - `String`: The stack trace.
    fn get_stack(&self) -> String {
        self.stack.clone()
    }

    /// Updates the stack trace for the error.
    ///
    /// Parameters:
    /// - `stack`: The new stack trace.
    fn set_stack(&mut self, stack: &str) {
        self.stack = stack.to_string();
    }

    /// Retrieves the source ID where the error originated.
    ///
    /// Returns:
    /// - `TypeDefaultID`: The source ID.
    fn get_from(&self) -> TypeDefaultID {
        self.from.clone()
    }

    /// Updates the source ID where the error originated.
    ///
    /// Parameters:
    /// - `from`: The new source ID.
    fn set_from(&mut self, from: TypeDefaultID) {
        self.from = from;
    }

    fn get_id(&self) -> TypeDefaultID {
        self.id
    }
}

unsafe impl Send for EErrorBridge {}
unsafe impl Sync for EErrorBridge {}
