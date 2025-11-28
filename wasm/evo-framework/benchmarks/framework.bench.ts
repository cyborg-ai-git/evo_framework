// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

import Benchmark from 'benchmark';
import { EVO_VERSION } from '../src/IEvo';
import { TypeID } from '../src/ID';
import { EnumError } from '../src/EnumError';
import { EnumErrorMessage } from '../src/EnumErrorMessage';

const suite = new Benchmark.Suite();

suite
    .add('EVO_VERSION access', function () {
        const version = EVO_VERSION;
    })
    .add('TypeID creation', function () {
        const id: TypeID = new Uint8Array(32);
    })
    .add('Simple error creation', function () {
        const error: EnumErrorMessage = {
            type: 'Simple',
            error: EnumError.InternalError,
            message: 'Test error'
        };
    })
    .add('Stack error creation', function () {
        const error: EnumErrorMessage = {
            type: 'Stack',
            error: EnumError.NotValidApi,
            message: 'API error',
            stack: 'Stack trace'
        };
    })
    .add('Ai error creation', function () {
        const error: EnumErrorMessage = {
            type: 'Ai',
            error: EnumError.NotValidData,
            evoVersion: 1n,
            level: 2,
            line: 42,
            message: 'AI error'
        };
    })
    .on('cycle', function (event: any) {
        console.log(String(event.target));
    })
    .on('complete', function (this: any) {
        console.log('Fastest is ' + this.filter('fastest').map('name'));
    })
    .run({ async: true });
