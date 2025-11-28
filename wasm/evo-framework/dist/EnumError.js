"use strict";
// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================
Object.defineProperty(exports, "__esModule", { value: true });
exports.EnumError = void 0;
/**
 * EnumError represents various error conditions in the framework.
 */
var EnumError;
(function (EnumError) {
    EnumError[EnumError["InternalError"] = 0] = "InternalError";
    EnumError[EnumError["NotValidKeypair"] = 1] = "NotValidKeypair";
    EnumError[EnumError["NotValidPk"] = 2] = "NotValidPk";
    EnumError[EnumError["NotValidSk"] = 3] = "NotValidSk";
    EnumError[EnumError["NotValidPkSign"] = 4] = "NotValidPkSign";
    EnumError[EnumError["NotValidSkSign"] = 5] = "NotValidSkSign";
    EnumError[EnumError["NotValidToBytes"] = 6] = "NotValidToBytes";
    EnumError[EnumError["NotValidSharedKey"] = 7] = "NotValidSharedKey";
    EnumError[EnumError["NotValidFromBytes"] = 8] = "NotValidFromBytes";
    EnumError[EnumError["NotValidSign"] = 9] = "NotValidSign";
    EnumError[EnumError["NotValidData"] = 10] = "NotValidData";
    EnumError[EnumError["NotValidApi"] = 11] = "NotValidApi";
    EnumError[EnumError["NotValidEventPackage"] = 12] = "NotValidEventPackage";
    EnumError[EnumError["NotValidEventApi"] = 13] = "NotValidEventApi";
    EnumError[EnumError["NotValidMasterPeer"] = 14] = "NotValidMasterPeer";
    EnumError[EnumError["NotValidPeer"] = 15] = "NotValidPeer";
    EnumError[EnumError["NotValidPeerCertificate"] = 16] = "NotValidPeerCertificate";
    EnumError[EnumError["NotValidId"] = 17] = "NotValidId";
    EnumError[EnumError["NotValidInput"] = 18] = "NotValidInput";
    EnumError[EnumError["NotValidOutput"] = 19] = "NotValidOutput";
    EnumError[EnumError["NotValidDowncast"] = 20] = "NotValidDowncast";
    EnumError[EnumError["NotFoundPeer"] = 21] = "NotFoundPeer";
    EnumError[EnumError["NotFoundPeerCertificate"] = 22] = "NotFoundPeerCertificate";
    EnumError[EnumError["BridgeHandShaking"] = 23] = "BridgeHandShaking";
    EnumError[EnumError["BridgeConnect"] = 24] = "BridgeConnect";
    EnumError[EnumError["BridgeDisconnected"] = 25] = "BridgeDisconnected";
    EnumError[EnumError["BridgeSend"] = 26] = "BridgeSend";
    EnumError[EnumError["BridgeError"] = 27] = "BridgeError";
    EnumError[EnumError["BridgeNotFoundPeer"] = 28] = "BridgeNotFoundPeer";
    EnumError[EnumError["BridgeId"] = 29] = "BridgeId";
    EnumError[EnumError["FileRead"] = 30] = "FileRead";
    EnumError[EnumError["FileWrite"] = 31] = "FileWrite";
    EnumError[EnumError["FileAppend"] = 32] = "FileAppend";
    EnumError[EnumError["DeserOutOfBounds"] = 33] = "DeserOutOfBounds";
    EnumError[EnumError["DeserInvalidLength"] = 34] = "DeserInvalidLength";
    EnumError[EnumError["DeserInvalidUtf8"] = 35] = "DeserInvalidUtf8";
    EnumError[EnumError["DeserOverflow"] = 36] = "DeserOverflow";
    EnumError[EnumError["DeserEmptyBuffer"] = 37] = "DeserEmptyBuffer";
})(EnumError || (exports.EnumError = EnumError = {}));
