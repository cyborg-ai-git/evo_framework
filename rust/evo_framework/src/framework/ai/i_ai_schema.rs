//==================================================================================================
// CyborgAI 
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International  
// https://github.com/cyborg-ai-git
//==================================================================================================
//use std::borrow::Cow;
use std::fmt::Debug;
//==================================================================================================
pub trait IAiSchema: Debug + Send + Sync {

    fn get_ai_schema(id:&str) -> String;

    fn query_schema(id:&str) -> String;
}
//==================================================================================================