//==================================================================================================
// CyborgAI 
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International  
// https://github.com/cyborg-ai-git
//==================================================================================================
use std::fmt::Debug;
use crate::IError;
//==================================================================================================
pub trait IAiApi: Debug + Send + Sync {

    fn do_init_ai(&self)-> Result<(), Box<dyn IError>>;
    fn get_ai_id() -> &'static str;
    fn get_ai_schema() ->  &'static str;
    fn do_ai_api(code: &str) -> Result<(), Box<dyn IError>>;
}
//==================================================================================================