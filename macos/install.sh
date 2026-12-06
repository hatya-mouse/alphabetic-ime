#!/bin/bash
set -euo pipefail

rm -rf ~/Library/Input\ Methods/Alphabetic\ IME.app
cp -r ./dist/Alphabetic\ IME.app ~/Library/Input\ Methods/Alphabetic\ IME.app
echo "Installation successful"
