// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

export type TypeID = Uint8Array; // 32 bytes

/**
 * A trait representing a generic entity with a unique identifier.
 */
export interface ID {
    getId(): TypeID;
    setId(id: TypeID): void;
}
