//==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// github: https:#github.com/cyborg-ai-git
//==================================================================================================
#![doc(html_logo_url = "https://avatars.githubusercontent.com/u/129898917?v=4")]
#![doc(html_no_source)]
//! # Evo Framework
//!
//! A comprehensive cross-platform framework designed to provide unified access to system 
//! resources, communication protocols, and application development tools across different
//! platforms and environments.
//!
//! ## Architecture
//!
//! The Evo Framework employs an interface-based architecture that abstracts platform-specific
//! implementations behind common interfaces. This design allows applications to be written
//! against a stable API while enabling optimized implementations for each target platform.
//!
//! ## Core Components
//!
//! - **IEvo**: Primary interface for framework initialization and access
//! - **IID**: Interface for unique identification across systems
//! - **IQuery**: Interface for data querying operations
//! - **ITime**: Interface for time handling and synchronization
//! - **IError**: Interface for standardized error handling
//! - **IControl**: Interface for control flow management
//! - **IEntity**: Interface for entity definition and manipulation
//! - **IGui**: Interface for graphical user interface components
//! - **IMemory**: Interface for memory management
//! - **IBridge**: Interface for inter-system communication
//!
//! ## Cross-Platform Support
//!
//! The framework provides consistent implementations across:
//! - Native applications (Rust)
//! - Web applications (WebAssembly)
//! - Mobile platforms
//! - Game engines integration (Unity, Unreal)
//!
//! ## Version Information
//!
//! Current version: 202542355
//!
#![cfg_attr(
    all(doc, feature = "doc-uml"),
    doc = include_str!("../../../documentation/data/evo_framework.svg")
)]
//--------------------------------------------------------------------------------------------------
//Evo framework Evo Version
pub const EVO_VERSION: u64 = 202511240002;
//--------------------------------------------------------------------------------------------------
///mod
mod framework;
//..................................................................................................
pub use framework::i_evo::IEvo;
pub use framework::i_id::TypeID;
pub use framework::i_id::ID;
pub use framework::i_query::IQuery;
pub use framework::i_time::ITime;
pub use framework::i_time::TypeTime;
pub use framework::i_evo_serialize::IEvoSerialize;
pub use framework::error::enum_error_message::EnumErrorMessage;
pub use framework::error::enum_error::EnumError;
//..................................................................................................
//Ai for EATS
pub use framework::ai::i_ai_api::IAiApi;
pub use framework::ai::i_ai_entity::IAiEntity;
pub use framework::ai::i_ai_enum::IAiEnum;
//..................................................................................................
//Ai Migra from JSON to EATS
//TODO:to remove after migration to EATS
pub use framework::ai_migra::i_ai_entity_migra::IAiEntityMigra;
pub use framework::ai_migra::i_ai_enum_migra::IAiEnumMigra;
pub use framework::ai_migra::i_ai_api_migra::IAiApiMigra;
pub use framework::ai_migra::enum_json_value::EnumValueJSon;
pub use framework::ai_migra::i_ai_entity_migra::MapIdStr;
//..................................................................................................
//Api
//Inside evo_core_api
//..................................................................................................
//Control
pub use framework::control::i_control::IControl;
//..................................................................................................
//Entity
pub use framework::entity::i_entity::IEntity;
//..................................................................................................
//Gui
pub use framework::gui::i_gui::IGui;
//..................................................................................................
//Memory
pub use framework::memory::i_memory::IMemory;
//..................................................................................................
//Bridge
pub use framework::bridge::i_bridge::TypeBridgeKind;
pub use framework::bridge::i_bridge::IBridge;
//#=================================================================================================
