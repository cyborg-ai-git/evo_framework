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
    doc = include_str!("./../../../../Documentation/data/evo_framework.svg")
)]
//!
//! [cyborgai_app_automation]:  https://github.com/cyborg-ai-git/evo_automation-rust
// ---------------------------------------------------------------------------------------------------------------------------------------
use async_trait::async_trait;
// ---------------------------------------------------------------------------------------------------------------------------------------
///! Core trait for objects in the Evo framework.
///!
///! The `IUtility` trait provides a structure for implementing lifecycle methods
///! and ensuring a standardized initialization process for objects.
///! This is particularly useful for objects requiring custom setup logic
///! or additional context at the beginning of their lifecycle.
// ---------------------------------------------------------------------------------------------------------------------------------------
#[async_trait]
pub trait IUtility {
    /// Called when the object starts. This can be used to initialize
    /// or perform logic setup specific to the object.
    ///
    /// # Arguments
    /// # Remarks
    /// The `do_init` method allows customization of object initialization
    /// via the optional `obj` argument, which can be used to pass user-defined
    /// data or configurations for specific tasks.

    async fn do_init(&mut self) -> Result<(), Box<dyn std::error::Error>>;
}
// ---------------------------------------------------------------------------------------------------------------------------------------
