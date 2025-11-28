import { IEvo } from '../IEvo';
import { TypeID } from '../ID';
import { IEntity } from '../entity/IEntity';
/**
 * Defines the interface for interacting with AI capabilities.
 */
export interface IAiApi extends IEvo {
    getAiSchemas(): string;
    doInitAi(): void;
    getAiApi(idApi: bigint, aiEntity: string): [TypeID, IEntity];
}
