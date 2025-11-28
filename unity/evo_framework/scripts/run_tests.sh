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
echo "🟢 RUN tests for $PACKAGE_NAME (Unity C#)"
current_time=$(date +"%Y.%-m.%-d%H%M")
#--------------------------------------------------------------------------------------------------
echo "⚠️  Unity tests must be run from Unity Editor:"
echo "   1. Open project in Unity Editor"
echo "   2. Window → General → Test Runner"
echo "   3. Click 'Run All'"
echo ""
echo "For automated testing, use Unity's command-line test runner"
#===================================================================================================
