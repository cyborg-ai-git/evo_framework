#!/bin/bash
#========================================================================================================================================
# CyborgAI CC BY-NC-ND 4.0 Creative Commons Attribution-NonCommercial-NoDerivatives 4.0 International  https://github.com/cyborg-ai-git 
#========================================================================================================================================

PACKAGE_NAME="$(basename "$(pwd)")"
DIRECTORY_BASE=$(dirname "$(realpath "$0")")
PACKAGE_NAME="./evo_framework"
clear

echo "🟢 RUN crate.io publish $ $DIRECTORY_BASE"
current_time=$(date +"%Y.%-m.%-d%H%M")

CURRENT_DIRECTORY=$(pwd)

cd "$DIRECTORY_BASE" || exit
sh ../run_git_push.sh

cd "$PACKAGE_NAME" || exit

cargo doc --no-deps --features doc-uml --open

cp -Rf "./target/doc" "../Documentation"

cd "$CURRENT_DIRECTORY" || exit