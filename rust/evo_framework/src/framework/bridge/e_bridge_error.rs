use crate::{IEntity, IError, IEvo, ITime, TypeDefaultID, ID};
use std::any::Any;
use std::error::Error;
use std::fmt::{Debug, Display, Formatter};

/// Represents a bridge error with additional context information.
///
/// This error type includes details like error code, message, stack trace,
/// source ID, and timestamps for tracking error propagation across components.
//#[derive(Clone)]
pub struct EBridgeError {
    id: TypeDefaultID,
    time: u64,
    code: u8,
    message: String,
    stack: String,
    from: TypeDefaultID,
}

impl EBridgeError {
    /// Creates a new default instance of EBridgeError.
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

    /// Creates a new instance with specified error details.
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
}

impl IEvo for EBridgeError {}

impl ID for EBridgeError {
    /// Gets the unique identifier for this error instance.
    fn get_id(&self) -> TypeDefaultID {
        self.id
    }

    /// Sets the unique identifier for this error instance.
    fn set_id(&mut self, id: TypeDefaultID) {
        self.id = id;
    }
}

impl ITime for EBridgeError {
    /// Gets the timestamp associated with this error.
    fn get_time(&self) -> u64 {
        self.time
    }

    /// Sets the timestamp for this error.
    fn set_time(&mut self, time: u64) {
        self.time = time;
    }
}

impl IEntity for EBridgeError {
    /// Serializes the error into a byte vector.
    fn to_bytes(&self) -> Result<Vec<u8>, Box<dyn Error>> {
        Ok(vec![])
    }

    /// Deserializes the error from a byte slice.
    fn from_bytes(_data: &[u8]) -> Result<Self, Box<dyn Error>> {
        Ok(EBridgeError::new())
    }


        /// Implemntation of entity `{entity_name}`
        fn from_bytes_instance(&self, data: &[u8]) -> Result<Box<dyn IEntity>, Box<dyn Error>>  where
            Self: Sized{
            Self::from_bytes(data)
                .map(|instance| Box::new(instance) as Box<dyn IEntity>)
        }


    //..............................................................................................


    /// Converts the error to a string representation.
    fn to_string(&self) -> String {
        todo!()
    }

    /// Provides type-erased access to the error instance.
    fn as_any(&self) -> &dyn Any {
        todo!()
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        todo!()
    }

    //..............................................................................................
}

impl Error for EBridgeError {}

impl Debug for EBridgeError {
    /// Formats the error for debugging purposes.
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "EBridgeError {{ code: {}, message: {}, stack: {}, from: {:?} }}",
            self.code, self.message, self.stack, self.from
        )
    }
}

impl Display for EBridgeError {
    /// Formats the error for display purposes.
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "EBridgeError {{ code: {}, message: {}, stack: {}, from: {:?} }}",
            self.code, self.message, self.stack, self.from
        )
    }
}

impl IError for EBridgeError {
    /// Gets the numeric error code.
    fn get_code(&self) -> u8 {
        self.code
    }

    /// Sets the numeric error code.
    fn set_code(&mut self, code: u8) {
        self.code = code;
    }

    /// Gets the human-readable error message.
    fn get_message(&self) -> String {
        self.message.clone()
    }

    /// Sets the human-readable error message.
    fn set_message(&mut self, message: &str) {
        self.message = message.to_string();
    }

    /// Gets the stack trace associated with the error.
    fn get_stack(&self) -> String {
        self.stack.clone()
    }

    /// Sets the stack trace for the error.
    fn set_stack(&mut self, stack: &str) {
        self.stack = stack.to_string();
    }

    /// Gets the source component ID where the error originated.
    fn get_from(&self) -> TypeDefaultID {
        self.from.clone()
    }

    /// Sets the source component ID where the error originated.
    fn set_from(&mut self, from: TypeDefaultID) {
        self.from = from;
    }
}