//#========================================================================================================================================
//#   CyborgAI CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International  https://github.com/cyborg-ai-git
//#========================================================================================================================================
/*
#![warn(dead_code)]
#![warn(missing_docs)]
// ---------------------------------------------------------------------------------------------------------------------------------------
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
///! A base trait representing an object-safe entity, commonly used for
///! serialization, deserialization, and string representation.
///
/// This trait combines the functionality of several other traits, such as:
/// - `ID<K>` to handle unique identifiers.
/// - `IEvo` for version management.
/// - `ITime` for time tracking.
///
/// Additionally, it provides methods for:
/// - Serialization and deserialization.
/// - Converting the object to a human-readable string representation.
///

// ---------------------------------------------------------------------------------------------------------------------------------------
use crate::framework::i_evo::IEvo;
use std::error::Error;
use std::fmt::Debug;
use crate::framework::{ITime, ID};
// ---------------------------------------------------------------------------------------------------------------------------------------
pub trait IEntity<K>: ID<K> + IEvo + ITime {
    /// Serializes the object into a vector of bytes.
    ///
    /// # Returns
    ///
    /// - `Ok(Vec<u8>)` containing the serialized bytes if successful.
    /// - `Err(Box<dyn Error>)` if serialization fails.
    fn to_bytes(&self) -> Result<Vec<u8>, Box<dyn Error>>;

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
    fn from_bytes(data: &[u8]) -> Result<Self, Box<dyn Error>>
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

    fn to_string(&self) -> String
    where
        Self: Debug,
    {
        format!("{:?}", self)
    }
}
// ---------------------------------------------------------------------------------------------------------------------------------------
*/