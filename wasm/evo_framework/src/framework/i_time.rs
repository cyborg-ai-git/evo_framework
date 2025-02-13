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
///! The `ITime` trait provides an interface for managing time-related information in a structured and standardized way.
///!
///! Types that implement this trait can store a time value and provide methods to retrieve or update it. 
///! This is useful for entities that require a concept of time, such as temporal events or time-stamped entries.
// ---------------------------------------------------------------------------------------------------------------------------------------
pub trait ITime {
    /// Retrieves the time value associated with the entity.
    ///
    /// # Returns
    ///
    /// A `u64` representing the time value.
    fn get_time(&self) -> u64;

    /// Updates the time value associated with the entity.
    ///
    /// # Parameters
    ///
    /// * `time` - A `u64` representing the new time value to set.
    fn set_time(&mut self, time: u64);
}
// ---------------------------------------------------------------------------------------------------------------------------------------