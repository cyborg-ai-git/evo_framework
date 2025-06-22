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
    doc = include_str!("./../../../../Documentation/data/evo_framework.svg")
)]
//!
//! [cyborgai_app_automation]:  https://github.com/cyborg-ai-git/evo_automation-rust

/// A trait representing the control lifecycle of objects in the Evo framework.
///
/// The IControl trait provides methods for managing an object's lifecycle through 
/// initialization, starting, and stopping phases. It extends the IEvo trait to
/// incorporate versioning capabilities alongside lifecycle control.
///
/// This trait uses async/await patterns to handle potentially long-running 
/// lifecycle operations without blocking. All methods provide default no-op
/// implementations that can be overridden as needed.
///
/// # Purpose
///
/// The trait enables standardized lifecycle management across different types
/// of objects in the framework. This includes:
///
/// - Initial setup and resource allocation
/// - Activation and deactivation of functionality
/// - Proper cleanup and resource release
///
/// # Thread Safety
///
/// Implementations should ensure thread-safety and idempotency for all lifecycle
/// methods. Multiple calls to the same method should be handled gracefully.
///
//--------------------------------------------------------------------------------------------------
use crate::framework::i_evo::IEvo;
//--------------------------------------------------------------------------------------------------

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
use async_trait::async_trait;
use crate::IError;

#[async_trait]
pub trait IControl: IEvo {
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
    /// * `Err(Box<dyn IError>)` - Initialization failed with specific error
    async fn do_init(&mut self) -> Result<(), Box<dyn IError>> {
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
    /// * `Err(Box<dyn IError>)` - Start failed with specific error
    async fn do_start(&self) -> Result<(), Box<dyn IError>> {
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
    /// * `Err(Box<dyn IError>)` - Stop failed with specific error
    async fn do_stop(&self) -> Result<(), Box<dyn IError>> {
        Ok(())
    }
}
//--------------------------------------------------------------------------------------------------