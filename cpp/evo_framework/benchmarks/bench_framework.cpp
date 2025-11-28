// ==================================================================================================
// CyborgAI
// CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
// https://github.com/cyborg-ai-git
// ==================================================================================================

#include <benchmark/benchmark.h>
#include "../include/evo_framework/IEvo.hpp"
#include "../include/evo_framework/ID.hpp"
#include "../include/evo_framework/EnumError.hpp"
#include "../include/evo_framework/EnumErrorMessage.hpp"

using namespace evo_framework;

static void BM_EvoVersion(benchmark::State& state) {
    for (auto _ : state) {
        benchmark::DoNotOptimize(EVO_VERSION);
    }
}
BENCHMARK(BM_EvoVersion);

static void BM_TypeIDCreation(benchmark::State& state) {
    for (auto _ : state) {
        TypeID id = {0};
        benchmark::DoNotOptimize(id);
    }
}
BENCHMARK(BM_TypeIDCreation);

static void BM_SimpleErrorCreation(benchmark::State& state) {
    for (auto _ : state) {
        SimpleErrorMessage error;
        error.error = EnumError::InternalError;
        error.message = "Test error";
        benchmark::DoNotOptimize(error);
    }
}
BENCHMARK(BM_SimpleErrorCreation);

static void BM_StackErrorCreation(benchmark::State& state) {
    for (auto _ : state) {
        StackErrorMessage error;
        error.error = EnumError::NotValidApi;
        error.message = "API error";
        error.stack = "Stack trace";
        benchmark::DoNotOptimize(error);
    }
}
BENCHMARK(BM_StackErrorCreation);

static void BM_AiErrorCreation(benchmark::State& state) {
    for (auto _ : state) {
        AiErrorMessage error;
        error.error = EnumError::NotValidData;
        error.evo_version_val = 1;
        error.level = 2;
        error.line = 42;
        error.message = "AI error";
        benchmark::DoNotOptimize(error);
    }
}
BENCHMARK(BM_AiErrorCreation);

BENCHMARK_MAIN();
