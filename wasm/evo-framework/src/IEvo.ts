// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

export const EVO_VERSION: bigint = 0n;

/**
 * Represents an evolutionary versioning trait.
 */
export interface IEvo {
    evoVersion(): bigint;
    getEvoVersion(): bigint;
}

export class EvoBase implements IEvo {
    static evoVersion(): bigint {
        return EVO_VERSION;
    }

    evoVersion(): bigint {
        return EVO_VERSION;
    }

    getEvoVersion(): bigint {
        return EVO_VERSION;
    }
}
