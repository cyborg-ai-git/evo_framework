//==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
//==================================================================================================
// EVO version is implementation-specific, just test the types exist
mod tests {
    use evo_framework::*;
//--------------------------------------------------------------------------------------------------
    #[test]
    fn test_type_id_size() {
        let id: TypeID = [0u8; 32];
        assert_eq!(id.len(), 32);
    }
//--------------------------------------------------------------------------------------------------
    #[test]
    fn test_enum_error_values() {
        assert_eq!(EnumError::InternalError as i32, 0);
        assert_eq!(EnumError::NotValidKeypair as i32, 1);
        assert_eq!(EnumError::NotValidPk as i32, 2);
    }
//--------------------------------------------------------------------------------------------------
    #[test]
    fn test_enum_error_message_simple() {
        let error = EnumErrorMessage::Simple(
            EnumError::InternalError,
            "Test error".to_string(),
        );

        match error {
            EnumErrorMessage::Simple(error, message) => {
                assert_eq!(error, EnumError::InternalError);
                assert_eq!(message, "Test error");
            },
            _ => panic!("Expected Simple error variant"),
        }
    }
//--------------------------------------------------------------------------------------------------
    #[test]
    fn test_enum_error_message_stack() {
        let error = EnumErrorMessage::Stack(
            EnumError::NotValidApi,
            "API error".to_string(),
            "Stack trace here".to_string(),
        );

        match error {
            EnumErrorMessage::Stack(error, message, stack) => {
                assert_eq!(error, EnumError::NotValidApi);
                assert_eq!(message, "API error");
                assert_eq!(stack, "Stack trace here");
            },
            _ => panic!("Expected Stack error variant"),
        }
    }
//--------------------------------------------------------------------------------------------------
    #[test]
    fn test_enum_error_message_ai() {
        let error = EnumErrorMessage::Ai(
            EnumError::NotValidData,
            1,
            2,
            42,
            "AI error".to_string(),
        );

        match error {
            EnumErrorMessage::Ai(error, evo_version_val, level, line, message) => {
                assert_eq!(error, EnumError::NotValidData);
                assert_eq!(evo_version_val, 1);
                assert_eq!(level, 2);
                assert_eq!(line, 42);
                assert_eq!(message, "AI error");
            },
            _ => panic!("Expected Ai error variant"),
        }
    }
}
//==================================================================================================