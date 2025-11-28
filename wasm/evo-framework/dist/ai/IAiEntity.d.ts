import { IEvo } from '../IEvo';
/**
 * An interface for entities that need to be compatible with AI systems.
 */
export interface IAiEntity extends IEvo {
    toAi(level: number): string;
}
