//#=================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// github: https://github.com/cyborg-ai-git
//#=================================================================================================

/// EnumErrorGui represents a set of enumerated errors 
/// that can occur within the CyborgAI system.
///
/// # Variants
///
/// - `InternalError` (0):
///   This variant indicates an internal error occurred, 
///   typically used as a fallback or when no specific error is identified.
///
/// - `NotValidPinning` (1):
///   This variant indicates an error related to invalid pinning, 
///   typically caused when a pinning operation fails verification or is rejected.
///
/// - `NotValidData` (2):
///   This variant indicates an error caused by invalid data being processed 
///   or encountered during the execution of an operation.
///
/// # Traits
///
/// EnumErrorGui implements the following traits:
///
/// - `Copy` and `Clone`:
///   Allows for bitwise copying and duplication of the enum instance.
///   
/// - `Debug`:
///   Formats the enum value for debugging purposes.
///   
/// - `PartialEq` and `Eq`:
///   Enables equality and inequality comparisons between instances.
///   
/// - `PartialOrd` and `Ord`:
///   Allows for ordering comparisons of enum instances.
///   
/// - `Hash`:
///   Enables instances to be hashed, useful when being used as keys in hash maps or sets.
///
/// # Representation
///
/// The enum is represented as an 8-bit unsigned integer (`u8`) 
/// to enable seamless conversion between numeric values and the enum variants.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum EnumErrorGui {
    /// Internal error, used as a default or fallback (value: 0).
    InternalError = 0,

    /// Error caused by invalid pinning operations (value: 1).
    NotValidEvoVersion = 1,

    NotValidGui = 2,

    NotValidGuiElement = 3,

    /// Error caused by invalid or malformed data (value: 2).
    NotValidCallback = 4,
}

/// Provides a default value for EnumErrorGui.
///
/// By default, the value will be set to `EnumErrorGui::InternalError`.
impl Default for EnumErrorGui {
    fn default() -> Self {
        EnumErrorGui::InternalError
    }
}

/// Converts EnumErrorGui into its corresponding `u8` representation.
///
/// The variant value will be returned directly as its associated integer.
impl From<EnumErrorGui> for u8 {
    fn from(value: EnumErrorGui) -> u8 {
        value as u8
    }
}

/// Converts a `u8` value to its associated EnumErrorGui variant.
///
/// If the provided value does not correspond to any defined variant, 
/// the function will return `EnumErrorGui::InternalError` as a fallback.
impl From<u8> for EnumErrorGui {
    fn from(value: u8) -> EnumErrorGui {
        match value {
            0 => EnumErrorGui::InternalError,

            1 => EnumErrorGui::NotValidEvoVersion,

            2 => EnumErrorGui::NotValidGui,

            3 => EnumErrorGui::NotValidGuiElement,

            4 => EnumErrorGui::NotValidCallback,

            _ => EnumErrorGui::InternalError,
        }
    }
}

//--------------------------------------------------------------------------------------------------
