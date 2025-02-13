/*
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

///! This trait represents core foundational operations within the Evo namespace.
///! It provides methods to set, retrieve, query, and delete entities in a collection.
///! Designed to work with generics, allowing flexibility in the types used for
///! identifiers (keys) and entities (values).
///!
///! # Overview
///! The `IFoundation` trait enables the management of entity collections through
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
// ---------------------------------------------------------------------------------------------------------------------------------------
pub trait IFoundation {
    /// Sets an entity in the foundation using the entity's ID.
    ///
    /// # Arguments
    ///
    /// * `entity`: An implementation of the `IEntity` trait that defines the entity being set.
    ///
    /// # Type Parameters
    ///
    /// * `K`: Type of the key used for the entity's unique identifier.
    ///   It must implement `Eq`, `Hash`, `Clone`, and `Debug`.
    /// * `V`: Type of the entity, which must implement `IEntity<K>`,
    ///   as well as `Clone` and `Debug`.

    fn do_set<K, V>(&mut self, entity: V)
    where
        K: std::cmp::Eq + std::hash::Hash + Clone + fmt::Debug,
        V: IEntity<K> + Clone + fmt::Debug;

    /// Sets an entity with a specified ID in the foundation.
    ///
    /// # Arguments
    ///
    /// * `id`: The unique identifier for the entity.
    /// * `entity`: An implementation of the `IEntity` trait that defines the entity being set.
    ///
    /// # Type Parameters
    ///
    /// Same as [`do_set`].
    fn do_set_with_id<K, V>(&mut self, id: K, entity: V)
    where
        K: std::cmp::Eq + std::hash::Hash + Clone + fmt::Debug,
        V: IEntity<K> + Clone + fmt::Debug;

    /// Retrieves an entity from the foundation by its ID.
    ///
    /// # Arguments
    ///
    /// * `id`: A reference to the unique identifier of the entity.
    ///
    /// # Returns
    ///
    /// Optionally returns the entity if it exists in the foundation, otherwise `None`.
    ///
    /// # Type Parameters
    ///
    /// Same as [`do_set`].
    fn do_get<K, V>(&self, id: &K) -> Option<V>
    where
        K: std::cmp::Eq + std::hash::Hash + Clone + fmt::Debug,
        V: IEntity<K> + Clone + fmt::Debug;

    /// Runs a query on the foundation and retrieves matching entities.
    ///
    /// # Arguments
    ///
    /// * `query`: A reference to an implementation of the `IQuery` trait that defines
    ///   the criteria for matching entities.
    ///
    /// # Returns
    ///
    /// A vector containing all entities that match the query criteria.
    ///
    /// # Type Parameters
    ///
    /// * `Q`: Type of the query, which must implement the `IQuery` trait.
    /// * Other type parameters are the same as [`do_set`].

    fn do_query<K, V, Q>(&self, query: &Q) -> Vec<V>
    where
        K: std::cmp::Eq + std::hash::Hash + Clone + fmt::Debug,
        V: IEntity<K> + Clone + fmt::Debug,
        Q: IQuery<K, V>;

    /// Deletes an entity from the foundation by its ID.
    ///
    /// # Arguments
    ///
    /// * `id`: A reference to the unique identifier of the entity.
    ///
    /// # Type Parameters
    ///
    /// Same as [`do_set`].
    fn do_del<K, V>(&mut self, id: &K)
    where
        K: Eq + Hash + Clone + Debug,
        V: IEntity<K> + Clone + Debug;
}
// ---------------------------------------------------------------------------------------------------------------------------------------

*/
