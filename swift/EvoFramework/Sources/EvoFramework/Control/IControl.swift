// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

import Foundation

/// Defines the core lifecycle control interface for objects.
public protocol IControl: ID {
    func doInit() async throws
    func doStart() async throws
    func doStop() async throws
}
