//#========================================================================================================================================
//#   CyborgAI CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International  https://github.com/cyborg-ai-git
//#========================================================================================================================================

//--------------------------------------------------------------------------------------------------
//! [cyborgai_app_automation]: v20251191054 ()
//! ## evo_framework
//! ### 202512321
//!
//! {_DOC_}
//!
#![cfg_attr(
    all(doc, feature = "doc-uml"),
    doc = include_str!("./../../../../Documentation/data/evo_framework.svg")
)]
//!
//! [cyborgai_app_automation]:  https://github.com/cyborg-ai-git/evo_automation-rust

use crate::IError;
use crate::framework::i_evo::IEvo;
use crate::framework::i_id::ID;
use crate::framework::i_time::ITime;
use std::any::Any;
///! A base trait representing an object-safe entity, commonly used for
///! serialization, deserialization, and string representation.
///
/// This trait combines the functionality of several other traits, such as:
/// - `ID` to handle unique identifiers.
/// - `IEvo` for version management.
/// - `ITime` for time tracking.
///
/// Additionally, it provides methods for:
/// - Serialization and deserialization.
/// - Converting the object to a human-readable string representation.
//--------------------------------------------------------------------------------------------------
use std::error::Error;
use std::sync::Arc;
//--------------------------------------------------------------------------------------------------

///IEntity
pub trait IEntity: Any + IEvo + ID + ITime + Send + Sync {
    /// Serializes the object into a vector of bytes.
    ///
    /// # Returns
    ///
    /// - `Ok(Vec<u8>)` containing the serialized bytes if successful.
    /// - `Err(Box<dyn Error>)` if serialization fails.
    fn to_bytes(&self) -> Result<Vec<u8>, Box<dyn IError>>;

    /// Deserializes an object from a slice of bytes.
    ///
    /// # Arguments
    ///
    /// - `data` - A slice of bytes representing the serialized object.
    ///
    /// # Returns
    ///
    /// - `Ok(Self)` if deserialization is successful.
    /// - `Err(Box<dyn Error>)` if deserialization fails.
    fn from_bytes(data: &[u8]) -> Result<Self, Box<dyn IError>>
    where
        Self: Sized;

    ///for
    fn from_bytes_instance(&self, data: &[u8]) -> Result<Self, Box<dyn IError>>
    where
        Self: Sized;

    /// Outputs a human-readable string representation of the object.
    ///
    /// # Returns
    ///
    /// A `String` containing the object representation.
    ///
    /// ### Default Implementation
    ///
    /// This method uses the `Debug` trait by default. Override this method
    /// to provide a custom representation.
    fn to_string(&self) -> String;

    /// Converts the object into a type-erased reference.
    ///
    /// # Returns
    ///
    /// A reference to the object as a dynamic `Any` trait, which enables
    /// dynamic downcasting and runtime type information retrieval.
    ///
    /// # Details
    ///
    /// This method is particularly useful in scenarios where multiple
    /// different types need to be stored or passed around in a type-erased
    /// fashion. The returned value can then be downcast using the `Any`
    /// trait to retrieve the original type, if known.
    ///
    /// ### Caveats
    ///
    /// - This method does not guarantee the success of downcasting; you must
    ///   ensure that the type you downcast to matches the original type of
    ///   the object.
    /// - This method is typically used with reflection-like patterns
    ///   or type inspections in highly dynamic use cases.
    fn as_any(&self) -> &dyn Any;

    /// Converts the object into a type-erased reference.
    ///
    /// # Returns
    ///
    /// A reference to the object as a dynamic `Any` trait, which enables
    /// dynamic downcasting and runtime type information retrieval.
    ///
    /// # Details
    ///
    /// This method is particularly useful in scenarios where multiple
    /// different types need to be stored or passed around in a type-erased
    /// fashion. The returned value can then be downcast using the `Any`
    /// trait to retrieve the original type, if known.
    ///
    /// ### Caveats
    ///
    /// - This method does not guarantee the success of downcasting; you must
    ///   ensure that the type you downcast to matches the original type of
    ///   the object.
    /// - This method is typically used with reflection-like patterns
    ///   or type inspections in highly dynamic use cases.
    fn as_any_mut(&mut self) -> &mut dyn Any;

    fn into_any(self: Box<Self>) -> Box<dyn Any>
    where
        Self: Sized + 'static,
    {
        self
    }

    fn into_any_arc(self: Arc<Self>) -> Arc<dyn Any>
    where
        Self: Sized + 'static,
    {
        self
    }
}
//--------------------------------------------------------------------------------------------------
