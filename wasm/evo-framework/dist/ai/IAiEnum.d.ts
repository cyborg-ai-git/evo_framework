import { IEvo } from '../IEvo';
/**
 * Similar to IAiEntity, but specifically for enumerations.
 */
export interface IAiEnum extends IEvo {
    toAi(): string;
}
