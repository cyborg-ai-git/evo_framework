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

///! A trait representing the control lifecycle of objects in the Evo framework.
///!
///! This trait extends [`IEvo`](crate::framework::i_evo::IEvo) and defines
///! methods for managing the lifecycle of objects, including initialization
///! and termination.
///!
///! Types implementing this trait should provide asynchronous implementations
///! for `on_start` and `on_stop` functions. These functions handle custom
///! logic for when an object starts or stops.
///
/// # Use Cases
///
/// - **Initialization**: Perform operations required to prepare the object before usage.
/// - **Termination**: Perform cleanup operations when the object is no longer needed.
///
// ---------------------------------------------------------------------------------------------------------------------------------------
use crate::framework::i_evo::IEvo;
// ---------------------------------------------------------------------------------------------------------------------------------------

/// The `IControl` trait represents the lifecycle control of objects within the Evo framework.
///
/// It extends the [`IEvo`](crate::framework::i_evo::IEvo) trait and provides asynchronous methods
/// for handling object-specific initialization and termination logic.
///
/// # Methods
///
/// - `on_start`: Invoked when the object starts. Allows the execution of initialization routines
///   or custom logic to prepare the object for use.
/// - `on_stop`: Invoked when the object stops. Facilitates cleanup operations or other termination logic.
///
/// # Errors
///
/// Both `on_start` and `on_stop` methods return:
///
/// - `Ok(())` upon success.
/// - `Err(Box<dyn std::error::Error>)` if errors occur during the operation.
///
/// Implementers of this trait should ensure thread-safety and idempotence for repeated calls to `on_start`
use async_trait::async_trait;
#[async_trait]
pub trait IControl: IEvo {
    /// # do_init
    /// Called when the object init. This can be used to initialize
    /// or perform logic setup specific to the object.
    ///
    /// ## Returns
    ///
    /// - `Ok(())` if the operation was successful.
    /// - `Err(Box<dyn std::error::Error>)` if an error occurs during the operation.
    ///
    async fn do_init(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        Ok(())
    }
    /// # on_start
    /// Called when the object starts.
    /// or perform logic setup specific to the object.
    ///
    /// # Returns
    ///
    /// - `Ok(())` if the operation was successful.
    /// - `Err(Box<dyn std::error::Error>)` if an error occurs during the operation.
    ///
    async fn do_start(&self) -> Result<(), Box<dyn std::error::Error>> {
        Ok(())
    }

    /// on_stop
    /// Called when the object stops. This can be used to clean up
    /// or perform shutdown logic specific to the object.
    ///
    /// # Returns
    ///
    /// - `Ok(())` if the operation was successful.
    /// - `Err(Box<dyn std::error::Error>)` if an error occurs during the operation.
    async fn do_stop(&self) -> Result<(), Box<dyn std::error::Error>> {
        Ok(())
    }
}
// ---------------------------------------------------------------------------------------------------------------------------------------
