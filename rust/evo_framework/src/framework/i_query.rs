//#========================================================================================================================================
//#   CyborgAI CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International  https://github.com/cyborg-ai-git
//#========================================================================================================================================

// ---------------------------------------------------------------------------------------------------------------------------------------
//! [cyborgai_app_automation]: v20251191054 ()
//! ## evo_framework
//! ### 202512321
//!
//! {_DOC_}
//!
#![cfg_attr(
    all(doc, feature = "doc-uml"),
    doc = include_str!("./../../../Documentation/data/evo_framework.svg")
)]
//!
//! [cyborgai_app_automation]:  https://github.com/cyborg-ai-git/evo_automation-rust
///! The `IQuery` trait defines the structure for creating query objects that can
///! be used to match keys and values in a collection of entities.
///!
///! # Overview
///!
///! This trait is designed for flexible querying of entities that implement the `IEntity` trait.
///! Implementors of this trait can define custom logic to determine whether a given key-value
///! pair matches specific criteria.
///!
///! # Generic Parameters
///!
///! * `K` - The type of the key used to identify entities. This type must be compatible
///!   with the associated key type of the `IEntity` trait.
///! * `V` - The type of the value, which must implement the `IEntity<K>` trait.
// ---------------------------------------------------------------------------------------------------------------------------------------
use crate::{IEntity, TypeDefaultID};
// ---------------------------------------------------------------------------------------------------------------------------------------
/// The `IQuery` trait allows the querying of entities based on specific conditions.
/// It is a flexible mechanism for filtering entities in a collection.
pub trait IQuery<V: IEntity> {
    /// Determines whether the given key-value pair satisfies the query criteria.
    ///
    /// # Arguments
    ///
    /// * `key` - A reference to the key associated with the entity.
    /// * `value` - A reference to the entity that implements the `IEntity` trait.
    ///
    /// # Returns
    ///
    /// * `true` if the key-value pair matches the query criteria.
    /// * `false` otherwise.
    fn matches(&self, key: &TypeDefaultID, value: &V) -> bool;
}
// ---------------------------------------------------------------------------------------------------------------------------------------
