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
    doc = include_str!("./../../../Documentation/data/evo_framework.svg")
)]
//!
//! [cyborgai_app_automation]:  https://github.com/cyborg-ai-git/evo_automation-rust

use std::fmt;

/// A trait representing a generic entity with a unique identifier.
///
/// This trait provides methods to retrieve and set the identifier of an entity. 
/// The identifier can be of any type that implements the generic type parameter `K`.

/// # Type Parameters
///
/// * `K` - The type of the unique identifier.
pub type TypeDefaultID = [u8; 32];
// ---------------------------------------------------------------------------------------------------------------------------------------
pub trait ID
{

   // type KType:  std::cmp::Eq + std::hash::Hash + Clone + fmt::Debug + 'static;
    /// Get the unique identifier of the entity.
    ///
    /// # Returns
    ///
    /// A value of type `KType` that represents the unique identifier.

    fn get_id(&self) -> TypeDefaultID;

    /// Set the unique identifier of the entity.
    ///
    /// # Parameters
    ///
    /// * `id` - A value of type `KType` representing the new unique identifier to be set.

    fn set_id(&mut self, id: TypeDefaultID);
}
// ---------------------------------------------------------------------------------------------------------------------------------------