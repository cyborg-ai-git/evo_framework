// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

import Foundation

/// A protocol for implementing graphical user interface components.
public protocol IGui: ID, IEvo {
    associatedtype Input
    associatedtype Output
    
    func onView() async throws
    func onHide() async throws
    func doView(_ obj: Input) throws -> Output
    func doHide(_ obj: Input) async throws
    func doUpdate(_ obj: Input) throws -> Output
}
