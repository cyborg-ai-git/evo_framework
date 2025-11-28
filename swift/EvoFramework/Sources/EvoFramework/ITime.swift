// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

import Foundation

public typealias TypeTime = UInt64

/// Provides an interface for managing time-related information.
public protocol ITime {
    func getTime() -> TypeTime
    mutating func setTime(_ time: TypeTime)
}
