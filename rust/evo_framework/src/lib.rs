//#========================================================================================================================================
//#   CyborgAI CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International  https://github.com/cyborg-ai-git
//#========================================================================================================================================

//--------------------------------------------------------------------------------------------------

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

//--------------------------------------------------------------------------------------------------
//Evo framework Evo Version
pub const EVO_VERSION: u64 = 2025211521;
//--------------------------------------------------------------------------------------------------
///mod
mod framework;

pub use framework::i_evo::IEvo;
pub use framework::i_id::TypeDefaultID;
pub use framework::i_id::ID;
pub use framework::i_query::IQuery;
pub use framework::i_time::ITime;
pub use framework::i_time::TypeTime;
pub use framework::i_error::IError;

//Control
pub use framework::control::i_control::IControl;

//Entity
pub use framework::entity::i_entity::IEntity;
pub use framework::entity::e_error_entity::EErrorEntity;
pub use framework::entity::enum_error_entity::EnumErrorEntity;

//Gui
pub use framework::gui::i_gui::IGui;
pub use framework::gui::e_error_gui::EErrorGui;
pub use framework::gui::enum_error_gui::EnumErrorGui;

//Memory
pub use framework::memory::i_memory::IMemory;

//Bridge
pub use framework::bridge::i_bridge::TypeBridgeKind;
pub use framework::bridge::i_bridge_event;
pub use framework::bridge::i_bridge::IBridge;

pub use framework::bridge::e_error_bridge::EErrorBridge;
pub use framework::bridge::enum_error_bridge::EnumErrorBridge;

//Utility
pub use framework::utility::iutility::IUtility;

//--------------------------------------------------------------------------------------------------
