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
/// Represents an evolutionary versioning trait.
///
/// The `IEvo` trait provides functionality to retrieve version information specific 
/// to an implementation. It includes a static method to get the global version 
/// of the framework and an instance method to retrieve the version specific to 
/// an entity implementing this trait.
// ---------------------------------------------------------------------------------------------------------------------------------------
pub trait IEvo {
    /// Retrieves the global evolutionary version of the framework.
    ///
    /// # Returns
    ///
    /// A `u64` representing the global version of the framework.
    fn get_evo_version() -> u64 where Self: Sized
    {
        crate::VERSION
    }

    /// Retrieves the version of the current instance.
    ///
    /// # Returns
    ///
    /// A `u64` representing the version specific to the current instance.
    fn get_version(&self) -> u64  where Self: Sized
    {
        Self::get_evo_version()
    }
}
// ---------------------------------------------------------------------------------------------------------------------------------------