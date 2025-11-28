import { EnumError } from './EnumError';
/**
 * EnumErrorMessage provides structured error messages.
 */
export type EnumErrorMessage = {
    type: 'Simple';
    error: EnumError;
    message: string;
} | {
    type: 'Stack';
    error: EnumError;
    message: string;
    stack: string;
} | {
    type: 'Ai';
    error: EnumError;
    evoVersion: bigint;
    level: number;
    line: number;
    message: string;
};
