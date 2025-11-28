import { ID } from '../ID';
/**
 * Defines the core lifecycle control interface for objects.
 */
export interface IControl extends ID {
    doInit(): Promise<void>;
    doStart(): Promise<void>;
    doStop(): Promise<void>;
}
