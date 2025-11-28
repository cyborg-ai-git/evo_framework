cmake_minimum_required(VERSION 3.14)
project(EvoFrameworkTests)

set(CMAKE_CXX_STANDARD 17)

# Google Test
include(FetchContent)
FetchContent_Declare(
  googletest
  URL https://github.com/google/googletest/archive/release-1.12.1.zip
)
FetchContent_MakeAvailable(googletest)

# Google Benchmark
FetchContent_Declare(
  googlebenchmark
  URL https://github.com/google/benchmark/archive/v1.8.0.zip
)
FetchContent_MakeAvailable(googlebenchmark)

# Tests
add_executable(evo_tests tests/test_framework.cpp)
target_link_libraries(evo_tests gtest_main)
target_include_directories(evo_tests PRIVATE ${CMAKE_CURRENT_SOURCE_DIR})

# Benchmarks
add_executable(evo_benchmarks benchmarks/bench_framework.cpp)
target_link_libraries(evo_benchmarks benchmark::benchmark)
target_include_directories(evo_benchmarks PRIVATE ${CMAKE_CURRENT_SOURCE_DIR})

enable_testing()
add_test(NAME evo_tests COMMAND evo_tests)
