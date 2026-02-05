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

use crate::framework::i_evo::IEvo;
use crate::framework::i_id::ID;
use crate::{EnumError, IEntity};
use std::fmt;
//==================================================================================================
use std::fmt::Debug;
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
pub trait IGuiEntity<Entity>
where
    Entity: IEntity,
{
    fn set_is_editable(is_editable: bool);

    fn get_is_editable() -> bool;

    fn set_is_visible(is_visible: bool);

    fn get_is_visible() -> bool;

    /// Entity to gui
    /// # Returns
    ///
    /// * `Ok(())` - Initialization succeeded
    /// * `Err(EnumError)` - Initialization failed
    fn to_gui(&mut self, entity: &mut Entity) -> Result<(), EnumError> {
        Ok(())
    }
}
//==================================================================================================
