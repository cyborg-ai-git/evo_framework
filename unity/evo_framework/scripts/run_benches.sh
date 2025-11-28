#!/bin/bash
#===================================================================================================
# CyborgAI 
# CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International  
# https://github.com/cyborg-ai-git
#===================================================================================================
PACKAGE_NAME="evo_framework"
DIRECTORY_BASE=$(dirname "$(realpath "$0")")
#--------------------------------------------------------------------------------------------------
#clear
#--------------------------------------------------------------------------------------------------
echo "🟢 RUN benchmarks for $PACKAGE_NAME (Unity C#)"
current_time=$(date +"%Y.%-m.%-d%H%M")
#--------------------------------------------------------------------------------------------------
echo "⚠️  Unity performance tests must be run from Unity Editor:"
echo "   1. Install Performance Testing package via Package Manager"
echo "   2. Window → General → Test Runner"
echo "   3. Run tests marked with [Performance] attribute"
echo "   4. View results in Window → Analysis → Performance Test Report"
#===================================================================================================
