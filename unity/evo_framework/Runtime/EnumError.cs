// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

namespace EvoFramework
{
    /// <summary>
    /// EnumError represents various error conditions in the framework.
    /// </summary>
    public enum EnumError
    {
        InternalError = 0,
        NotValidKeypair = 1,
        NotValidPk = 2,
        NotValidSk = 3,
        NotValidPkSign = 4,
        NotValidSkSign = 5,
        NotValidToBytes = 6,
        NotValidSharedKey = 7,
        NotValidFromBytes = 8,
        NotValidSign = 9,
        NotValidData = 10,
        NotValidApi = 11,
        NotValidEventPackage = 12,
        NotValidEventApi = 13,
        NotValidMasterPeer = 14,
        NotValidPeer = 15,
        NotValidPeerCertificate = 16,
        NotValidId = 17,
        NotValidInput = 18,
        NotValidOutput = 19,
        NotValidDowncast = 20,
        NotFoundPeer = 21,
        NotFoundPeerCertificate = 22,
        BridgeHandShaking = 23,
        BridgeConnect = 24,
        BridgeDisconnected = 25,
        BridgeSend = 26,
        BridgeError = 27,
        BridgeNotFoundPeer = 28,
        BridgeId = 29,
        FileRead = 30,
        FileWrite = 31,
        FileAppend = 32,
        DeserOutOfBounds = 33,
        DeserInvalidLength = 34,
        DeserInvalidUtf8 = 35,
        DeserOverflow = 36,
        DeserEmptyBuffer = 37
    }
}
