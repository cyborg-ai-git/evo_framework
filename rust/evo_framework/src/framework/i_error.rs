use std::error::Error;
use crate::TypeDefaultID;

// Trait with Send + Sync for cross-thread/async use
pub trait IError: Error + Send + Sync {
    // Code methods
    fn get_code(&self) -> u8;
    fn set_code(&mut self, code: u8);

    // Message methods
    fn get_message(&self) -> String;
    fn set_message(&mut self, message: &str);

    // Stack methods
    fn get_stack(&self) -> String;
    fn set_stack(&mut self, stack: &str);

    // [u8; 32] methods
    fn get_from(&self) -> TypeDefaultID;
    fn set_from(&mut self, from: TypeDefaultID);
}
