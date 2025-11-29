#!/bin/bash
#===================================================================================================
# CyborgAI
# CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
# https://github.com/cyborg-ai-git
#===================================================================================================

PROJECT_ROOT=$(dirname "$(dirname "$(realpath "$0")")")
TEST_PROJECT="$PROJECT_ROOT/test_unity/test_unity.csproj"

dotnet run --project "$TEST_PROJECT" -c Release -- "$@"