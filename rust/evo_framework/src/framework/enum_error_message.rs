//==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// github: https://github.com/cyborg-ai-git
//==================================================================================================
use crate::{EnumError, IEvo};
//==================================================================================================
const EVO_VERSION: u64 = 711373832467698523;
//==================================================================================================
/// EnumErrorMessage
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum EnumErrorMessage {
    Simple(EnumError, String),
    Stack(EnumError, String, String),
    //error_code, evo_version, level, line, message
    Ai(EnumError, u64, u8, u32, String),
}
//--------------------------------------------------------------------------------------------------
impl IEvo for EnumErrorMessage {
    fn evo_version() -> u64
    where
        Self: Sized,
    {
        EVO_VERSION
    }

    fn get_evo_version(&self) -> u64 {
        EVO_VERSION
    }
}
//--------------------------------------------------------------------------------------------------
/// Implement Display for EnumErrorMessage to enable error formatting
impl std::fmt::Debug for EnumErrorMessage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EnumErrorMessage::Simple(error, message) => write!(f, "{}: {}", error, message),
            EnumErrorMessage::Stack(error, message, _) => {
                write!(f, "{:?}: {}", error, message)
            }
            EnumErrorMessage::Ai(error, evo_version, level, line, message) => {
                write!(f, "{:?} for {evo_version} [{level} {line}]: {}", error, message)
            }
        }
    }
}
//--------------------------------------------------------------------------------------------------
/// Implement Display for EnumErrorMessage to enable error formatting
impl std::fmt::Display for EnumErrorMessage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EnumErrorMessage::Simple(error, message) => write!(f, "{}: {}", error, message),
            EnumErrorMessage::Stack(error, message, _) => {
                write!(f, "{:?}: {}", error, message)
            }
            EnumErrorMessage::Ai(error, evo_version, level, line, message) => {
                write!(f, "{:?} for {evo_version} [{level} {line}]: {}", error, message)
            }
        }
    }
}
//--------------------------------------------------------------------------------------------------
impl Into<EnumError> for EnumErrorMessage {
    fn into(self) -> EnumError {
        match self {
            EnumErrorMessage::Simple(error, _) => error,
            EnumErrorMessage::Stack(error, _, _) => error,
            EnumErrorMessage::Ai(error, _, _, _, _) => error,
        }
    }
}
//==================================================================================================
