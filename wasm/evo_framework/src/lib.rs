//#========================================================================================================================================
//#   CyborgAI CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International  https://github.com/cyborg-ai-git
//#========================================================================================================================================
#![allow(dead_code)]
#![allow(missing_docs)]
// ---------------------------------------------------------------------------------------------------------------------------------------

#![doc(html_logo_url = "https://avatars.githubusercontent.com/u/129898917?v=4")]
#![doc(html_no_source)]
//! [cyborgai_app_automation]: v20251191054 ()
//! ## evo_framework
//! ### 202512321
//!
//! {_DOC_}
//!
#![cfg_attr(
    all(doc, feature = "doc-uml"),
    doc = include_str!("./../../Documentation/data/evo_framework.svg")
)]
//!
//! [cyborgai_app_automation]:  https://github.com/cyborg-ai-git/evo_automation-rust

// ---------------------------------------------------------------------------------------------------------------------------------------
const VERSION: u64 = 2025211521;
// ---------------------------------------------------------------------------------------------------------------------------------------
///mod
mod framework;
pub use evo_framework::{IEvo, ID, TypeDefaultID, ITime, IEntity, IQuery, IMemory, IGui, IUtility} ;

pub use framework::control::i_control::IControl;
pub use framework::bridge::i_bridge::IBridge;
pub use framework::bridge::i_bridge_event;
/*

 */
// ---------------------------------------------------------------------------------------------------------------------------------------