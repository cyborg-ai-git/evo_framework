#!/bin/bash
#===================================================================================================
# CyborgAI 
# CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International  
# https://github.com/cyborg-ai-git
#===================================================================================================

echo "🌐 Running TypeScript/Wasm Tests..."

cd "$(dirname "$0")" || exit

echo "Installing dependencies..."
npm install --silent

echo "Running unit tests..."
npm test

echo ""
echo "Running benchmarks..."
npm run bench

#===================================================================================================
