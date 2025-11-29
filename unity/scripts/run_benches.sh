#!/bin/bash
#===================================================================================================
# CyborgAI
# CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International
# https://github.com/cyborg-ai-git
#===================================================================================================

DIRECTORY_BASE=$(dirname "$(realpath "$0")")

# Build the DLL first
"$DIRECTORY_BASE/run_build_dll.sh"

# Run benchmarks via console app
"$DIRECTORY_BASE/run_console.sh" bench
