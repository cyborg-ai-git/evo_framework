#!/bin/bash
#===================================================================================================
# CyborgAI 
# CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International  
# https://github.com/cyborg-ai-git
#===================================================================================================

echo "🐍 Running Python Tests..."

cd "$(dirname "$0")" || exit

echo "Installing test dependencies..."
pip install -q -r requirements-test.txt

echo "Running unit tests..."
pytest tests/ -v

echo ""
echo "Running benchmarks..."
pytest benchmarks/ --benchmark-only

#===================================================================================================
