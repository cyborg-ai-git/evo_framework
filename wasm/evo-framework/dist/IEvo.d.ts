export declare const EVO_VERSION: bigint;
/**
 * Represents an evolutionary versioning trait.
 */
export interface IEvo {
    evoVersion(): bigint;
    getEvoVersion(): bigint;
}
export declare class EvoBase implements IEvo {
    static evoVersion(): bigint;
    evoVersion(): bigint;
    getEvoVersion(): bigint;
}
