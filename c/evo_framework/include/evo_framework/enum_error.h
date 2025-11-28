/**
 * ==================================================================================================
 * CyborgAI
 * CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
 * https://github.com/cyborg-ai-git
 * ==================================================================================================
 */

#ifndef EVO_FRAMEWORK_ENUM_ERROR_H
#define EVO_FRAMEWORK_ENUM_ERROR_H

typedef enum {
    EnumError_InternalError = 0,
    EnumError_NotValidKeypair = 1,
    EnumError_NotValidPk = 2,
    EnumError_NotValidSk = 3,
    EnumError_NotValidPkSign = 4,
    EnumError_NotValidSkSign = 5,
    EnumError_NotValidToBytes = 6,
    EnumError_NotValidSharedKey = 7,
    EnumError_NotValidFromBytes = 8,
    EnumError_NotValidSign = 9,
    EnumError_NotValidData = 10,
    EnumError_NotValidApi = 11,
    EnumError_NotValidEventPackage = 12,
    EnumError_NotValidEventApi = 13,
    EnumError_NotValidMasterPeer = 14,
    EnumError_NotValidPeer = 15,
    EnumError_NotValidPeerCertificate = 16,
    EnumError_NotValidId = 17,
    EnumError_NotValidInput = 18,
    EnumError_NotValidOutput = 19,
    EnumError_NotValidDowncast = 20,
    EnumError_NotFoundPeer = 21,
    EnumError_NotFoundPeerCertificate = 22,
    EnumError_BridgeHandShaking = 23,
    EnumError_BridgeConnect = 24,
    EnumError_BridgeDisconnected = 25,
    EnumError_BridgeSend = 26,
    EnumError_BridgeError = 27,
    EnumError_BridgeNotFoundPeer = 28,
    EnumError_BridgeId = 29,
    EnumError_FileRead = 30,
    EnumError_FileWrite = 31,
    EnumError_FileAppend = 32,
    EnumError_DeserOutOfBounds = 33,
    EnumError_DeserInvalidLength = 34,
    EnumError_DeserInvalidUtf8 = 35,
    EnumError_DeserOverflow = 36,
    EnumError_DeserEmptyBuffer = 37
} EnumError;

#endif /* EVO_FRAMEWORK_ENUM_ERROR_H */
