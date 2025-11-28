// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

export type TypeTime = bigint;

/**
 * Provides an interface for managing time-related information.
 */
export interface ITime {
    getTime(): TypeTime;
    setTime(time: TypeTime): void;
}
