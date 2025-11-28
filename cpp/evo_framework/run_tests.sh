#!/bin/bash
#===================================================================================================
# CyborgAI 
# CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International  
# https://github.com/cyborg-ai-git
#===================================================================================================

echo "⚙️ Running C++ Tests..."

cd "$(dirname "$0")" || exit

echo "Building tests and benchmarks..."
mkdir -p build
cd build || exit
cmake ..
make

echo ""
echo "Running unit tests..."
./evo_tests

echo ""
echo "Running benchmarks..."
./evo_benchmarks

#===================================================================================================
