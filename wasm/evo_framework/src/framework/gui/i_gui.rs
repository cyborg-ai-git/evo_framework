/*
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
    doc = include_str!("./../../../../Documentation/data/evo_framework.svg")
)]
//!
//! [cyborgai_app_automation]:  https://github.com/cyborg-ai-git/evo_automation-rust

///! A core trait for graphical objects in the Evo framework.
///! 
///! This trait provides an interface for graphical objects to interact with 
///! the underlying system, allowing the handling of initialization, updates
///! and cleanup tasks. Graphical objects implementing this trait are expected 
///! to provide concrete implementations for lifecycle methods (`on_view`
///! `on_hide`, and `on_update`) as well as functionalities from the `ID`
///! and `IEvo` traits.
///! 
///! # Associated Traits
///! - [`ID<K>`]: Used for managing unique identifiers of the graphical object.
///! - [`IEvo`]: Provides versioning and other Evo-specific functionalities for
///!   the graphical object.

///! # Notes
///! The `on_view`, `on_hide`, and `on_update` methods are designed as callbacks 
///! that the Evo framework will invoke during the object's lifecycle events.
// ---------------------------------------------------------------------------------------------------------------------------------------
use crate::framework::{i_evo::IEvo, ID};
// ---------------------------------------------------------------------------------------------------------------------------------------
pub trait IGui<K>: ID<K> + IEvo {

    ///! Invoked when the object becomes visible or active within the graphics system.
    ///! This method is typically used to handle initialization tasks or set up
    ///! logic specific to the object.
    ///!
    ///! # Parameters
    ///! - `obj`: An optional reference to custom context or additional data that may
    ///!          be needed for initialization.
    fn on_start(&mut self);

    ///! Invoked when the object is hidden or removed from the graphics system.
    ///! Commonly used for resource cleanup or de-initialization tasks.
    ///!
    ///! # Parameters
    ///! - `obj`: An optional reference to custom context or additional data that may
    ///!          be needed for cleanup.
    fn on_stop(&mut self);

    ///! Invoked when the object becomes visible or active within the graphics system.
    ///! This method is typically used to handle initialization tasks or set up
    ///! logic specific to the object.
    ///! 
    ///! # Parameters
    ///! - `obj`: An optional reference to custom context or additional data that may
    ///!          be needed for initialization.
    fn do_view(&mut self, obj: Option<&dyn std::any::Any>);

    ///! Invoked when the object is hidden or removed from the graphics system.
    ///! Commonly used for resource cleanup or de-initialization tasks.
    ///! 
    ///! # Parameters
    ///! - `obj`: An optional reference to custom context or additional data that may
    ///!          be needed for cleanup.
    fn do_hide(&mut self, obj: Option<&dyn std::any::Any>);

    ///! Called during periodic update cycles to enable the object to
    ///! perform runtime updates, logic processing, or respond to external changes.
    ///! 
    ///! # Parameters
    ///! - `obj`: An optional reference to custom context or additional data that may
    ///!          be useful during the update.
    fn do_update(&mut self, obj: Option<&dyn std::any::Any>);
}
// ---------------------------------------------------------------------------------------------------------------------------------------

 */