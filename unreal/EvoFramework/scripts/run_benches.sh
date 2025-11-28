#!/bin/bash
#===================================================================================================
# CyborgAI 
# CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International  
# https://github.com/cyborg-ai-git
#===================================================================================================
PACKAGE_NAME="EvoFramework"
DIRECTORY_BASE=$(dirname "$(realpath "$0")")
#--------------------------------------------------------------------------------------------------
#clear
#--------------------------------------------------------------------------------------------------
echo "🟢 RUN benchmarks for $PACKAGE_NAME (Unreal Engine)"
current_time=$(date +"%Y.%-m.%-d%H%M")
#--------------------------------------------------------------------------------------------------
echo "⚠️  Unreal performance tests must be run from Unreal Editor:"
echo "   1. Open project in Unreal Editor"
echo "   2. Tools → Test Automation"
echo "   3. Select 'EvoFramework.Performance' tests"
echo "   4. Click 'Start Tests'"
echo "   5. View results in Session Frontend → Automation"
echo ""
echo "Command-line: UnrealEditor.exe YourProject.uproject -ExecCmds=\"Automation RunTests EvoFramework.Performance\" -log"
#===================================================================================================
