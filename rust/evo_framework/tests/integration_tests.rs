// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

use evo_framework::framework::i_evo::IEvo;

#[test]
fn test_evo_version() {
    assert_eq!(evo_framework::framework::i_evo::evo_version(), 0);
}

#[test]
fn test_type_id_size() {
    use evo_framework::framework::i_id::TypeID;
    let id: TypeID = [0u8; 32];
    assert_eq!(id.len(), 32);
}

#[test]
fn test_enum_error_values() {
    use evo_framework::framework::enum_error::EnumError;
    
    assert_eq!(EnumError::InternalError as i32, 0);
    assert_eq!(EnumError::NotValidKeypair as i32, 1);
    assert_eq!(EnumError::NotValidPk as i32, 2);
}

#[test]
fn test_enum_error_message_simple() {
    use evo_framework::framework::enum_error::EnumError;
    use evo_framework::framework::enum_error_message::EnumErrorMessage;
    
    let error = EnumErrorMessage::Simple {
        error: EnumError::InternalError,
        message: "Test error".to_string(),
    };
    
    match error {
        EnumErrorMessage::Simple { error, message } => {
            assert_eq!(error, EnumError::InternalError);
            assert_eq!(message, "Test error");
        },
        _ => panic!("Expected Simple error variant"),
    }
}

#[test]
fn test_enum_error_message_stack() {
    use evo_framework::framework::enum_error::EnumError;
    use evo_framework::framework::enum_error_message::EnumErrorMessage;
    
    let error = EnumErrorMessage::Stack {
        error: EnumError::NotValidApi,
        message: "API error".to_string(),
        stack: "Stack trace here".to_string(),
    };
    
    match error {
        EnumErrorMessage::Stack { error, message, stack } => {
            assert_eq!(error, EnumError::NotValidApi);
            assert_eq!(message, "API error");
            assert_eq!(stack, "Stack trace here");
        },
        _ => panic!("Expected Stack error variant"),
    }
}

#[test]
fn test_enum_error_message_ai() {
    use evo_framework::framework::enum_error::EnumError;
    use evo_framework::framework::enum_error_message::EnumErrorMessage;
    
    let error = EnumErrorMessage::Ai {
        error: EnumError::NotValidData,
        evo_version_val: 1,
        level: 2,
        line: 42,
        message: "AI error".to_string(),
    };
    
    match error {
        EnumErrorMessage::Ai { error, evo_version_val, level, line, message } => {
            assert_eq!(error, EnumError::NotValidData);
            assert_eq!(evo_version_val, 1);
            assert_eq!(level, 2);
            assert_eq!(line, 42);
            assert_eq!(message, "AI error");
        },
        _ => panic!("Expected Ai error variant"),
    }
}
