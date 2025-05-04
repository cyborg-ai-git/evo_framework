use std::error::Error;
use crate::TypeID;

/// A thread-safe and async-safe error trait, extending the standard Error trait.
/// Provides methods for managing error codes, messages, stack details, and originating IDs.
pub trait IError: Error + Send + Sync {
    /// Retrieves the error's code.
    ///
    /// # Returns
    /// A `u64` representing the code of the error.
    fn get_code(&self) -> u64;

    /// Sets the error's code.
    ///
    /// # Parameters
    /// - `code`: A `u64` value representing the code of the error.
    fn set_code(&mut self, code: u64);

    /// Retrieves the error's message.
    ///
    /// # Returns
    /// A `String` containing the description or message for the error.
    fn get_message(&self) -> String;

    /// Sets the error's message.
    ///
    /// # Parameters
    /// - `message`: A `&str` containing the new message or description.
    fn set_message(&mut self, message: &str);

    /// Retrieves the error's stack information or trace (if available).
    ///
    /// # Returns
    /// A `String` containing stack trace or contextual stack information.
    fn get_stack(&self) -> String;

    /// Sets the error's stack information.
    ///
    /// # Parameters
    /// - `stack`: A `&str` representing the stack trace or contextual details.
    fn set_stack(&mut self, stack: &str);

    /// Retrieves the originating ID of the error.
    ///
    /// # Returns
    /// A `TypeDefaultID` representing the source or originating ID of the error.
    fn get_from(&self) -> TypeID;

    /// Sets the originating ID of the error.
    ///
    /// # Parameters
    /// - `from`: A `TypeDefaultID` representing the source or originating ID.
    fn set_from(&mut self, from: TypeID);
    fn get_id(&self) -> TypeID;
}
