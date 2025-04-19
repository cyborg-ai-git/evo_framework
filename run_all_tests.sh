#!/bin/bash
#========================================================================================================================================
# CyborgAI CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International  https://github.com/cyborg-ai-git
#========================================================================================================================================

PACKAGE_NAME="$(basename "$(pwd)")"
DIRECTORY_BASE=$(dirname "$(realpath "$0")")
clear

echo "🟢 RUN tests $PACKAGE_NAME"
current_time=$(date +"%Y.%-m.%-d%H%M")

CURRENT_DIRECTORY=$(pwd)

cd "$DIRECTORY_BASE" || exit

for script in $(find "$DIRECTORY_BASE" -type f -name "run_tests.sh"); do
    echo "$script"
    sh "$script"
done

cd "$CURRENT_DIRECTORY" || exit
