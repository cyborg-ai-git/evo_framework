//#========================================================================================================================================
//#   CyborgAI CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International  https://github.com/cyborg-ai-git
//#========================================================================================================================================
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

use std::error::Error;
///! This trait represents core foundational operations within the Evo namespace.
///! It provides methods to set, retrieve, query, and delete entities in a collection.
///! Designed to work with generics, allowing flexibility in the types used for
///! identifiers (keys) and entities (values).
///!
///! # Overview
///! The `IMemory` trait enables the management of entity collections through
///! methods such as adding, retrieving, querying, and deleting entities based
///! on their unique identifiers or specific queries.
///!
///! Entities are required to implement the `IEntity` trait to ensure compatibility
///! with the version management, time tracking, and unique identifiers.
///
/// Core trait for foundational operations within the Evo namespace.
/// Governs setting, retrieving, and managing entity collections.
// ---------------------------------------------------------------------------------------------------------------------------------------
use crate::framework::entity::i_entity::IEntity;
use crate::framework::i_query::IQuery;
use std::fmt;
use std::fmt::Debug;
use std::hash::Hash;
use std::sync::Arc;

// ---------------------------------------------------------------------------------------------------------------------------------------

///
/// # Trait: `IMemory`
///
/// This trait is part of the foundational abstractions within the Evo framework, enabling the management
/// of entity collections. It focuses on core capabilities to interact with the entities logically stored.
///
/// ## Key Features:
/// - Insert or update (`do_set`): Adds an entity to the collection or updates it if it already exists.
/// - Retrieve (`do_get`): Fetch entities based on their unique keys.
/// - Query (`do_query`): Search entities fulfilling specific conditions.
/// - Delete (`do_del`): Remove entities using their identifier.
/// - Clear (`do_clear`): Wipes the entire entity collection.
/// - Serialization and Deserialization: Convert entity collections to and from binary forms.
///
/// ## Type Parameters:
/// - `K`: This represents the key or identifier for each entity. It must implement traits like
///   `Eq`, `Hash`, `Clone`, and `Debug` to ensure reliable storage and lookup properties.
/// - `V`: The type representing the entities themselves. They must adhere to conformants such as
///   implementing `IEntity`, `Clone`, and `Debug`.
///
/// ## Dependencies:
/// This trait heavily interacts with:
/// - **`IEntity`**: Ensures the types used as entities maintain consistent version management
///   and time tracking.
/// - **`IQuery`**: Defines the means for querying the collection effectively.
///
/// ## Example Use Case:
/// This abstraction may be utilized to systemize caching mechanisms where flexible storage
/// and streamlined retrieval of structured data (entities) are focal points. It interacts
/// with concurrent environments owing to its compatibility with `Arc`-wrapped entities.
///
/// ## Core Methods Overview:
///
/// | Method                   | Description                                                                                                   |
/// |--------------------------|---------------------------------------------------------------------------------------------------------------|
/// | `do_set`                 | Inserts or updates an entity in the collection.                                                              |
/// | `do_set_with_id`         | Adds or updates an entity identified by a unique id.                                                         |
/// | `do_get`                 | Retrieves an entity based on its identifier.                                                                 |
/// | `do_query`               | Searches entities matching a specific condition (query).                                                     |
/// | `do_del`                 | Deletes an entity identified by a key.                                                                       |
/// | `do_clear`               | Clears the entire collection.                                                                                |
/// | `to_bytes`               | Serializes the collection into a binary format for storage or transmission.                                  |
/// | `from_bytes`             | Deserializes a previously serialized collection into a usable format.                                        |
///
/// ## Notes:
/// - All methods must be implemented with thread safety and reliability in mind.
/// - The flexibility of generics allows this trait to adapt to a wide variety of applications where entity
///   management is a critical requirement.
///
/// For more detailed information, refer to the documentation of each method.

pub trait IMemory<K, V>
where
    K: std::cmp::Eq + std::hash::Hash + Clone + fmt::Debug,
    V: IEntity + Clone + fmt::Debug,
{
    /// Inserts or updates an entity in the collection.
    ///
    /// # Parameters
    ///
    /// * `entity` - An `Arc`-wrapped instance of the entity to be added or updated.
    fn do_set(&mut self, entity: Arc<V>);

    /// Inserts or updates an entity in the collection with its associated identifier.
    ///
    /// # Parameters
    ///
    /// * `id` - The unique identifier of the entity.
    /// * `entity` - An `Arc`-wrapped instance of the entity to be added or updated.
    fn do_set_with_id(&mut self, id: K, entity: Arc<V>);

    /// Retrieves an entity from the collection based on its identifier.
    ///
    /// # Parameters
    ///
    /// * `id` - A reference to the unique identifier of the entity.
    ///
    /// # Returns
    ///
    /// * `Option<&Arc<V>>` - A reference to the `Arc`-wrapped entity if found, otherwise `None`.
    fn do_get(&self, id: &K) -> Option<&Arc<V>>;

    /// Queries the collection for entities matching the specified query.
    ///
    /// # Parameters
    ///
    /// * `query` - A reference to an object implementing the `IQuery` trait.
    ///
    /// # Returns
    ///
    /// * `Vec<&Arc<V>>` - A list of references to `Arc`-wrapped entities that match the query criteria.
    fn do_query<Q>(&self, query: &Q) -> Vec<&Arc<V>>
    where
        Q: IQuery<K, V>;

    /// Deletes an entity from the collection based on its identifier.
    ///
    /// # Parameters
    ///
    /// * `id` - A reference to the unique identifier of the entity to be deleted.
    fn do_del(&mut self, id: &K);

    /// Clears the collection, removing all entities.
    fn do_clear(&mut self);

    /// Serializes the collection into a vector of bytes.
    ///
    /// # Returns
    ///
    /// * `Ok(Vec<u8>)` if serialization is successful.
    /// * `Err(Box<dyn Error>)` if serialization fails.
    fn to_bytes(&self) -> Result<Vec<u8>, Box<dyn Error>>;

    /// Deserializes a collection from a slice of bytes.
    ///
    /// # Parameters
    ///
    /// * `data` - A slice of bytes representing the serialized collection.
    ///
    /// # Returns
    ///
    /// * `Ok(Self)` if deserialization is successful.
    /// * `Err(Box<dyn Error>)` if deserialization fails.
    fn from_bytes(data: &[u8]) -> Result<Self, Box<dyn Error>>
    where
        Self: Sized;
}
// ---------------------------------------------------------------------------------------------------------------------------------------
