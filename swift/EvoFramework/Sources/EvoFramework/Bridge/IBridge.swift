// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

import Foundation

/// Provides functionality for managing connections and data transfer.
public protocol IBridge: ID {
    func getBridgeKind() -> UInt8
    func isConnected() -> Bool
    func doInit() async throws
    func doConnect() async throws
    func doDisconnect(idClient: TypeID?) async throws
    func doSend(idPeerTo: TypeID, data: Data) async throws
}
