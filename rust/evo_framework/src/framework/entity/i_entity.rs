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
use crate::{EnumError, ISerialize};
use crate::framework::i_evo::IEvo;
use crate::framework::i_id::ID;
use crate::framework::i_time::ITime;
use std::any::Any;
use std::fmt::Debug;
use std::sync::Arc;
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
pub trait IEntity: Any + IEvo + ID + ITime /*+ ISerialize*/ + Debug + Send + Sync {
    /// Serializes this entity instance into a byte vector.
    /// TODO: to use ISerialize
    /// # Returns
    ///
    /// Returns a Result containing either:
    /// - `Ok(Vec<u8>)` - Serialized bytes on success
    /// - `Err(EnumError)` - Error details on failure
    fn to_bytes(&self) -> Result<Vec<u8>, EnumError>;

    /// Creates a new entity instance from serialized bytes.
    /// TODO: to use ISerialize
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
        Self: Sized;

    /// Creates a type-erased entity instance from serialized bytes.
    /// TODO: to use ISerialize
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
        Self: Sized;

    /// Returns a human-readable string representation of this entity.
    ///
    /// # Returns
    ///
    /// A String containing the entity's string representation.
    fn to_string(&self) -> String;

    /// Gets an immutable type-erased reference to this entity.
    ///
    /// # Returns
    ///
    /// A reference to this entity as `dyn Any` for type-erased access.
    fn as_any(&self) -> &dyn Any;

    /// Gets a mutable type-erased reference to this entity.
    ///
    /// # Returns
    ///
    /// A mutable reference to this entity as `dyn Any` for type-erased access.
    fn as_any_mut(&mut self) -> &mut dyn Any;

    /// Converts this entity into a type-erased boxed value.
    ///
    /// # Returns
    ///
    /// Takes ownership and returns a `Box<dyn Any>` containing this entity.
    fn into_any(self: Box<Self>) -> Box<dyn Any>
    where
        Self: Sized + 'static,
    {
        self
    }
}
//==================================================================================================