// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

import Foundation

/// EnumErrorMessage provides structured error messages.
public enum EnumErrorMessage: IEvo {
    case simple(error: EnumError, message: String)
    case stack(error: EnumError, message: String, stack: String)
    case ai(error: EnumError, evoVersion: UInt64, level: UInt8, line: UInt32, message: String)
}
