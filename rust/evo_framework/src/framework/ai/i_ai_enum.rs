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

    /// get_ai_id
    /// return ENUM_ID
    fn get_ai_id() -> &'static str;

    fn get_ai_schema() -> &'static str;
    fn to_ai(&self) -> String;
    fn from_ai(code: &str) -> Result<Self, EnumErrorMessage>
    where
        Self: Sized;

    //----------------------------------------------------------------------------------------------
    // for Ai migration from JSON to EATS
    //----------------------------------------------------------------------------------------------
    /// ### to_ai_migra
    /// for Ai migration from JSON to EATS
    fn to_ai_migra(&self) -> String;

    /// ### from_ai_migra
    /// for Ai migration from JSON to EATS
    fn from_ai_migra(ai_entity: &str) -> Result<Self, EnumErrorMessage>
    where
        Self: Sized;
}
//==================================================================================================
