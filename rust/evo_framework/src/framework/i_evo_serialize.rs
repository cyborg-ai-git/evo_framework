//==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
//==================================================================================================
//! [cyborgai_app_automation]: v20251191054 ()
//! ## evo_framework
//! ### 202512321
//!
//! {_DOC_}
//!
#![cfg_attr(
    all(doc, feature = "doc-uml"),
    doc = include_str!("../../../../../documentation/data/evo_framework.svg")
)]
//!
//! [cyborgai_app_automation]:  https://github.com/cyborg-ai-git/evo_automation-rust
//==================================================================================================
use crate::EnumError;
//==================================================================================================
/// A base trait representing an object-safe entity for data modeling and persistence.
///
/// The IEntity trait defines core functionality needed for objects that need to be:
/// - Uniquely identifiable
/// - Version managed
/// - Time tracked
/// - Serializable/deserializable
/// - Debug printable
/// - Thread safe
/// - Type erasable
///
/// By combining key traits like ID, IEvo, and ITime with serialization and
/// type erasure capabilities, IEntity provides a complete interface for managing
/// stateful domain objects in a type-safe and thread-safe way.
//==================================================================================================
/// The IEntity trait combines core entity behaviors with type system capabilities
pub trait IEvoSerialize {
    /// Serializes instance into a byte vector.
    ///
    /// # Returns
    ///
    /// Returns a Result containing either:
    /// - `Ok(Vec<u8>)` - Serialized bytes on success
    /// - `Err(EnumError)` - Error details on failure
    fn to_bytes(&self) -> Result<Vec<u8>, EnumError> { todo!() }

    /// Creates a new entity instance from serialized bytes.
    ///
    /// # Parameters
    ///
    /// * `data` - Byte slice containing serialized entity data
    ///
    /// # Returns
    ///
    /// Returns a Result containing either:
    /// - `Ok(Self)` - New entity instance on success
    /// - `Err(EnumError)` - Error details on failure
    fn from_bytes(data: &[u8]) -> Result<Self, EnumError>
    where
        Self: Sized { todo!() }

    /// Creates a type-erased entity instance from serialized bytes.
    ///
    /// # Parameters
    ///
    /// * `data` - Byte slice containing serialized entity data
    ///
    /// # Returns
    ///
    /// Returns a Result containing either:
    /// - `Ok(Self)` - Type  reference on success
    /// - `Err(EnumError)` - Error details on failure
    fn from_bytes_instance(&self, data: &[u8]) -> Result<Self, EnumError>
    where
        Self: Sized { todo!() }
}
//==================================================================================================