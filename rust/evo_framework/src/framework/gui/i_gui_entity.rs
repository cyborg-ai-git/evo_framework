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
/// The `IGuiEntity` trait provides a standard interface for GUI components that can be viewed, edited
///
///
/// # Type Parameters
///
/// * `IEntity` - The type of input data the GUI component accepts

/// # Required Traits
///
/// This trait requires implementations of:
/// * `IEntity` - For unique identification
pub trait IGuiEntity<Entity>
where
    Entity: IEntity,
{
    /// Entity to gui read only
    /// # Returns
    ///
    /// * `Ok(())` - Initialization succeeded
    /// * `Err(EnumError)` - Initialization failed
    fn to_gui_read(&mut self, entity: &Entity) -> Result<(), EnumError> {
        Ok(())
    }

    /// Entity to gui editable
    /// # Returns
    ///
    /// * `Ok(())` - Initialization succeeded
    /// * `Err(EnumError)` - Initialization failed
    fn to_gui_write(&mut self, entity: &mut Entity) -> Result<(), EnumError> {
        Ok(())
    }
}
//==================================================================================================
