use crate::framework::i_evo::IEvo;
use std::error::Error;
use std::fmt::Debug;
use crate::framework::{ITime, ID};

/// A base trait representing an object-safe entity, commonly used for
/// serialization, deserialization, and string representation.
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
    /// - `data_doc` - A slice of bytes representing the serialized object.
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
    /// This method has a default implementation that uses the `Debug` trait.
    /// Implementers can override this method to provide a custom string representation.
    fn to_string(&self) -> String
    where
        Self: Debug
    {
        format!("{:?}", self)
    }

}

