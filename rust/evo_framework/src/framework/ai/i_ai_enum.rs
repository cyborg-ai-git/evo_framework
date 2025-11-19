//==================================================================================================
// CyborgAI 
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International  
// https://github.com/cyborg-ai-git
//==================================================================================================
//use std::borrow::Cow;
use std::fmt::Debug;
use crate::IError;
//==================================================================================================
pub trait IAiEnum: Debug + Send + Sync {

    fn get_ai_id() -> &'static str;
    fn get_ai_schema() -> &'static str;
    fn to_ai(&self) ->String;
    fn from_ai( code: &str) ->Result<Self, Box<dyn IError>>
    where
        Self: Sized;
}
//==================================================================================================