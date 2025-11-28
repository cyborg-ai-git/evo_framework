const Benchmark = require('benchmark');
const { EnumError, EnumErrorMessage } = require('../dist/index');

const suite = new Benchmark.Suite;

suite
    .add('EnumError Access', function () {
        const err = EnumError.InternalError;
    })
    .add('EnumErrorMessage Simple Creation', function () {
        const msg = {
            type: 'Simple',
            error: EnumError.InternalError,
            message: 'Test error'
        };
    })
    .on('cycle', function (event) {
        console.log(String(event.target));
    })
    .on('complete', function () {
        console.log('Fastest is ' + this.filter('fastest').map('name'));
    })
    .run({ 'async': true });
