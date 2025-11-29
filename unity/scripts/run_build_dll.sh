#!/bin/bash
#===================================================================================================
# CyborgAI
# CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
# https://github.com/cyborg-ai-git
#===================================================================================================

PROJECT_ROOT=$(dirname "$(dirname "$(realpath "$0")")")
FRAMEWORK_DIR="$PROJECT_ROOT/evo"
OUTPUT_DIR="$PROJECT_ROOT/test_unity/dll"

echo "Building EvoFramework DLL..."
dotnet publish "$FRAMEWORK_DIR/evo_framework.csproj" -c Release -o "$OUTPUT_DIR"

echo "Build complete. DLL placed in $OUTPUT_DIR"