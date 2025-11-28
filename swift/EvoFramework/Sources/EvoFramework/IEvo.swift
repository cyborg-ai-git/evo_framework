// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

import Foundation

public let EVO_VERSION: UInt64 = 0

/// Represents an evolutionary versioning trait.
public protocol IEvo {
    static func evoVersion() -> UInt64
    func getEvoVersion() -> UInt64
}

public extension IEvo {
    static func evoVersion() -> UInt64 {
        return EVO_VERSION
    }
    
    func getEvoVersion() -> UInt64 {
        return EVO_VERSION
    }
}
