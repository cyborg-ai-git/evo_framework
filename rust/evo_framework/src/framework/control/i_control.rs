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
use crate::{EnumError, ID};
/// Defines the core lifecycle control interface for objects in the Evo framework.
///
/// # Overview
///
/// The IControl trait provides three key lifecycle methods:
///
/// - Initialization (`do_init`)
/// - Starting (`do_start`)
/// - Stopping (`do_stop`)
///
/// Each method returns a Result to properly handle potential errors during
/// lifecycle transitions.
///
/// # Trait Bounds
///
/// This trait extends IEvo and requires async functionality through the async_trait
/// attribute.
///
/// # Error Handling
///
/// All lifecycle methods return Results that wrap:
///
/// - Unit type `()` for success
/// - Boxed IError trait object for failures
///
/// # Threading Model
///
/// The trait is designed for use in async contexts and implementations must
/// ensure thread-safety.
#[async_trait::async_trait]
pub trait IControl: ID {
    /// Initializes the object and its resources.
    ///
    /// This method handles any one-time setup required before the object can be started.
    /// It is called once during the object's lifecycle, typically after construction
    /// but before any operational use.
    ///
    /// # Parameters
    ///
    /// * `&mut self` - Mutable reference to allow initialization of internal state
    ///
    /// # Returns
    ///
    /// * `Ok(())` - Initialization succeeded
    /// * `Err(EnumError)` - Initialization failed with specific error
    async fn do_init(&mut self) -> Result<(), EnumError> {
        Ok(())
    }

    /// Activates the object and begins its operational phase.
    ///
    /// This method transitions the object from an initialized but inactive state
    /// to an operational state. It may establish connections, spawn tasks, or
    /// begin processing.
    ///
    /// # Parameters
    ///
    /// * `&self` - Reference to the object instance
    ///
    /// # Returns
    ///
    /// * `Ok(())` - Start succeeded  
    /// * `Err(EnumError)` - Start failed with specific error
    async fn do_start(&self) -> Result<(), EnumError> {
        Ok(())
    }

    /// Deactivates the object and performs cleanup.
    ///
    /// This method gracefully shuts down the object's operations, releases
    /// resources, and returns it to an inactive state. It should handle cleanup
    /// of any resources or state established during start.
    ///
    /// # Parameters
    ///
    /// * `&self` - Reference to the object instance
    ///
    /// # Returns
    ///
    /// * `Ok(())` - Stop succeeded
    /// * `Err(EnumError)` - Stop failed with specific error
    async fn do_stop(&self) -> Result<(), EnumError> {
        Ok(())
    }
}
//--------------------------------------------------------------------------------------------------
