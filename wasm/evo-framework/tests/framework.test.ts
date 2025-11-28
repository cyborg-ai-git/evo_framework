// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

import { describe, it, expect } from '@jest/globals';
import { EVO_VERSION } from '../src/IEvo';
import { TypeID } from '../src/ID';
import { EnumError } from '../src/EnumError';
import { EnumErrorMessage } from '../src/EnumErrorMessage';

describe('EvoFramework', () => {
    describe('Version', () => {
        it('should have correct EVO_VERSION', () => {
            expect(EVO_VERSION).toBe(0n);
        });
    });

    describe('TypeID', () => {
        it('should have correct size', () => {
            const id: TypeID = new Uint8Array(32);
            expect(id.length).toBe(32);
        });
    });

    describe('EnumError', () => {
        it('should have correct values', () => {
            expect(EnumError.InternalError).toBe(0);
            expect(EnumError.NotValidKeypair).toBe(1);
            expect(EnumError.NotValidPk).toBe(2);
        });
    });

    describe('EnumErrorMessage', () => {
        it('should create Simple error', () => {
            const error: EnumErrorMessage = {
                type: 'Simple',
                error: EnumError.InternalError,
                message: 'Test error'
            };

            expect(error.type).toBe('Simple');
            expect(error.error).toBe(EnumError.InternalError);
            expect(error.message).toBe('Test error');
        });

        it('should create Stack error', () => {
            const error: EnumErrorMessage = {
                type: 'Stack',
                error: EnumError.NotValidApi,
                message: 'API error',
                stack: 'Stack trace'
            };

            expect(error.type).toBe('Stack');
            expect(error.error).toBe(EnumError.NotValidApi);
            expect(error.message).toBe('API error');
            expect(error.stack).toBe('Stack trace');
        });

        it('should create Ai error', () => {
            const error: EnumErrorMessage = {
                type: 'Ai',
                error: EnumError.NotValidData,
                evoVersion: 1n,
                level: 2,
                line: 42,
                message: 'AI error'
            };

            expect(error.type).toBe('Ai');
            expect(error.error).toBe(EnumError.NotValidData);
            expect(error.evoVersion).toBe(1n);
            expect(error.level).toBe(2);
            expect(error.line).toBe(42);
            expect(error.message).toBe('AI error');
        });
    });
});
