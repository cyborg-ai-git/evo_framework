use std::error::Error;
use std::fmt::{Debug, Display, Formatter};
use crate::{IError, TypeDefaultID};

pub struct EBridgeError {
    code:u8,
    message: String,
    stack:String,
    from: TypeDefaultID
}

impl EBridgeError {
    pub fn new(code:u8, message:String, stack:String, from:TypeDefaultID) -> Self {
       Self{
           code,
           message,
           stack,
           from
       }
    }
}

impl Error for EBridgeError {}

impl Debug for EBridgeError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "EBridgeError {{ code: {}, message: {}, stack: {}, from: {:?} }}",
            self.code,
            self.message,
            self.stack,
            self.from
        )
    }
}

impl Display for EBridgeError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "EBridgeError {{ code: {}, message: {}, stack: {}, from: {:?} }}",
            self.code,
            self.message,
            self.stack,
            self.from
        )
    }
}

impl IError for EBridgeError {
    fn get_code(&self) -> u8 {
       self.code
    }

    fn set_code(&mut  self, code: u8) {
        self.code = code;
    }

    fn get_message(&self) -> String {
        self.message.clone()
    }

    fn set_message(&mut self, message: &str) {
       self.message = message.to_string();
    }

    fn get_stack(&self) -> String {
       self.stack.clone()
    }

    fn set_stack(&mut self, stack: &str) {
       self.stack = stack.to_string();
    }

    fn get_from(&self) -> TypeDefaultID {
       self.from.clone()
    }

    fn set_from(&mut self, from: TypeDefaultID) {
       self.from = from;
    }
}