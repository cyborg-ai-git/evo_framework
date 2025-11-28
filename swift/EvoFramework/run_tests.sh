#!/bin/bash
#===================================================================================================
# CyborgAI 
# CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International  
# https://github.com/cyborg-ai-git
#===================================================================================================

echo "🕊️ Running Swift Tests..."

cd "$(dirname "$0")" || exit

echo "Running unit tests and performance tests..."
swift test --verbose

#===================================================================================================
