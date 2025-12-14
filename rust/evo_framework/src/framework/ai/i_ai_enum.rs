use crate::{EnumError, EnumErrorMessage, IEvo};
//==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
//==================================================================================================
//use std::borrow::Cow;
use std::fmt::Debug;
//==================================================================================================
pub trait IAiEnum: IEvo + Debug + Send + Sync {
    /// ai_id
    /// return API_ID
    fn ai_id() -> &'static str
    where
        Self: Sized;

    /// get_ai_id
    /// return ENTITY_ID
    fn get_ai_id(&self) -> &'static str;

    /// get_ai_schema
    /// return ENTITY_SCHEMA
    fn get_ai_schema() -> &'static str;

    /// to_ai
    /// return ENTITY to EATS
    fn to_ai(&self) -> String;

    /// from_ai
    /// return ENTITY
    fn from_ai(code: &str) -> Result<Self, EnumErrorMessage>
    where
        Self: Sized;
}
//==================================================================================================
