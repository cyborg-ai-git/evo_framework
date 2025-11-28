// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

import Foundation

/// EnumError represents various error conditions in the framework.
public enum EnumError: Int, IEvo {
    case internalError = 0
    case notValidKeypair = 1
    case notValidPk = 2
    case notValidSk = 3
    case notValidPkSign = 4
    case notValidSkSign = 5
    case notValidToBytes = 6
    case notValidSharedKey = 7
    case notValidFromBytes = 8
    case notValidSign = 9
    case notValidData = 10
    case notValidApi = 11
    case notValidEventPackage = 12
    case notValidEventApi = 13
    case notValidMasterPeer = 14
    case notValidPeer = 15
    case notValidPeerCertificate = 16
    case notValidId = 17
    case notValidInput = 18
    case notValidOutput = 19
    case notValidDowncast = 20
    case notFoundPeer = 21
    case notFoundPeerCertificate = 22
    case bridgeHandShaking = 23
    case bridgeConnect = 24
    case bridgeDisconnected = 25
    case bridgeSend = 26
    case bridgeError = 27
    case bridgeNotFoundPeer = 28
    case bridgeId = 29
    case fileRead = 30
    case fileWrite = 31
    case fileAppend = 32
    case deserOutOfBounds = 33
    case deserInvalidLength = 34
    case deserInvalidUtf8 = 35
    case deserOverflow = 36
    case deserEmptyBuffer = 37
}
