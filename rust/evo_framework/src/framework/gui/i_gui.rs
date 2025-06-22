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
//==================================================================================================
use std::fmt::Debug;
use crate::framework::i_evo::IEvo;
use crate::framework::i_id::ID;
use crate::IError;
//==================================================================================================
/// A trait for implementing graphical user interface components.
///
/// The `IGui` trait provides a standard interface for GUI components that can be viewed,
/// hidden, and updated. It includes both lifecycle methods (view/hide) and update logic.
///
/// # Type Parameters
///
/// * `Input` - The type of input data the GUI component accepts
/// * `Output` - The type of output data the GUI component produces
///
/// # Required Traits
///
/// This trait requires implementations of:
/// * `ID` - For unique identification
/// * `IEvo` - For version information
/// * `Debug` - For debugging support
pub trait IGui<Input, Output>: ID + IEvo + Debug {
    /// Handles initialization when the GUI component becomes visible.
    ///
    /// Called when the component transitions to a visible state. Use this method
    /// to set up resources, initialize state, or prepare the component for display.
    ///
    /// # Returns
    ///
    /// * `Ok(())` - Initialization succeeded
    /// * `Err(Box<dyn IError>)` - Initialization failed
    fn on_view(&mut self) -> Result<(), Box<dyn IError>> {
        Ok(())
    }

    /// Handles cleanup when the GUI component is hidden.
    ///
    /// Called when the component transitions to a hidden state. Use this method
    /// to clean up resources or perform state cleanup.
    ///
    /// # Returns
    ///
    /// * `Ok(())` - Cleanup succeeded  
    /// * `Err(Box<dyn IError>)` - Cleanup failed
    fn on_hide(&mut self) -> Result<(), Box<dyn IError>> {
        Ok(())
    }

    /// Processes input data when the component becomes visible.
    ///
    /// Called to handle input data during the visibility transition. Implementations
    /// should process the input and return appropriate output.
    ///
    /// # Parameters
    ///
    /// * `obj` - Input data to process
    ///
    /// # Returns
    ///
    /// * `Ok(Output)` - Processing succeeded with output
    /// * `Err(Box<dyn IError>)` - Processing failed
    fn do_view(&mut self, obj: Input) -> Result<Output, Box<dyn IError>>;

    /// Processes input data when the component is hidden.
    ///
    /// Called to handle input data during the hiding transition. The default
    /// implementation does nothing.
    ///
    /// # Parameters
    ///
    /// * `_obj` - Input data to process
    ///
    /// # Returns
    ///
    /// * `Ok(())` - Processing succeeded
    /// * `Err(Box<dyn IError>)` - Processing failed
    fn do_hide(&mut self, _obj: Input) -> Result<(), Box<dyn IError>> {
        Ok(())
    }

    /// Updates the component state with new input data.
    ///
    /// Called periodically to process updates. Implementations should handle the
    /// input data and return updated output.
    ///
    /// # Parameters
    ///
    /// * `_obj` - Input data for the update
    ///
    /// # Returns
    ///
    /// * `Ok(Output)` - Update succeeded with output
    /// * `Err(Box<dyn IError>)` - Update failed
    fn do_update(&mut self, _obj: Input) -> Result<Output, Box<dyn IError>>;
}
//==================================================================================================